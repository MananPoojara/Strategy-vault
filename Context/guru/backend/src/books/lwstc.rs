//! Larry Williams, "Sure Thing Commodity Trading" (seminar manual, 2006, 91 pp). Book id `lwstc`.
//! Source copy: Books/Larry Williams/Sure Thing Commodity Trading.pdf (text, read in full). Two Live cards (below); the other rules are catalogue only: they need
//! futures/COT/sentiment data, have no stated exit, or are already in the vault; see library/lwstc/README.md.
//! Lane K6 (16 Dec 2026, row D038705, audit-found) adds two Live futures cards: the 18-day average two-bar system (printed p.62-63, pdf p.64-65) and the soybean 30 October seasonal (printed p.42, pdf p.44). Reference authors/conv-1214/K6/lwstc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwstc";


const N18: &str = "[Stated rule with printed results + 4 counted unstated choices (#339/#400)] Williams prints the rule (p.62) and a results table of 13 futures, 'taking all buys and sells without any setup criteria', in thousands of dollars over ten years of unstated dates (p.63: copper 29.2, Swiss franc 48.9, British pound 132.9, corn 35.8, gold 83.4, yen 147.5, coffee 188.0, heating oil 30.2, soybeans 87.9, euro 30.5, sugar 96.0, wheat 41.5, T-bonds 44.8); the test years, costs and roll are not printed, so ours is shown beside them and not matched. Counted choices: (1) the exit is the opposite signal (stop and reverse; the table takes all buys and sells and no other exit is printed); (2) the entry is a stop order for the bar after the two qualifying bars only, filled at the level or at the open when the bar opens beyond it; (3) 'two consecutive days with lows above the 18-day average' compares each day's low with that day's 18-day average of closes, an inside day is a lower high with a higher low than the day before; (4) costs, slippage and the contract roll are not modelled (continuous back-adjusted daily bars). Run on the Norgate continuous contracts of the table markets, no amounts.";
const SOY: &str = "[Stated seasonal with printed counts + 3 counted unstated choices (#339/#400)] 'From 1959 forward Soy Beans have rallied in 33 of the 43 years, for at least 5 days starting on October 30th. The average gain was 2%, the average loss -1.3%. A ten day hold had 34 out of 43 winning years and showed an average gain of 2.8%.' (p.42). Counted choices: (1) buy at the open of 30 October, or of the first trading day after it; (2) sell at the close of the 5th trading day counting the entry day (option hold 10 for the printed ten-day hold); (3) the printed 33 of 43 and 34 of 43 are the author's own counts from 1959 and are shown beside ours on the Norgate soybean contract (&ZS, from 1959 where held); no stop, no costs.";
const LUMBER: &str = "[Stated seasonal with printed result + 4 counted unstated choices (#339/#400)] 'Lumber, since 1975, has rallied 77% of the years from the end of October for 20 days and has shown an average gain of 5.4%' (p.42). The page names no author for the figure (the paragraph before it, p.41, cites Jake Bernstein's data) and no end year. Counted choices: (1) 'end of October' is the last trading day of October; (2) buy at that day's close; (3) the 20 days are trading days, not calendar days; (4) the entry close is day 0, so the exit is the close 20 bars later, not 19. Run on the Norgate lumber continuous contract (&LBS, held from 1979, so 1975-78 cannot be tested); no stop, no costs. The monthly list on p.40 also says the November lumber rally starts about the 20th, later than this window.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{NeedsData, NotTestable};
    let d = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    let live = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        live("lwstc_ma18_two_bar", "18-day average two-bar system: buy the high of two bars with lows above the average, sell the low of two bars with highs below it, stop and reverse", "Section 2 · Entry techniques", &["E|\"A buy signal will require that we have two consecutive days with lows that are above the 18 day moving average of closing prices. Neither of these days can be an inside day ... we will go long at the highest high of these two bars.\" (p.62)", "X|Sell signal: two consecutive days with highs below the 18-day average, not inside days, short at the lowest low of the two bars (p.62); the results table takes all buys and sells (p.63): stop and reverse"], N18),
        live("lwstc_lumber_oct", "Lumber seasonal: long from the end of October for 20 trading days", "Section 1 · Seasonal trading", &["E|\"Lumber, since 1975, has rallied 77% of the years from the end of October for 20 days and has shown an average gain of 5.4%\" (p.42): buy at the close of the last trading day of October", "X|Time exit at the close 20 trading days later (p.42)"], LUMBER),
        live("lwstc_soy_oct30", "Soybean seasonal: long from 30 October, out after 5 days (10-day option)", "Section 1 · Seasonal trading", &["E|\"From 1959 forward Soy Beans have rallied in 33 of the 43 years, for at least 5 days starting on October 30th.\" (p.42)", "X|Time exit after 5 trading days; \"A ten day hold had 34 out of 43 winning years and showed an average gain of 2.8%\" (p.42)"], SOY),
        d("lwstc_setups", "Set-up markets: WillVal, commercials (COT), large traders, public sentiment, ADX +60, pinch/paunch", "Section 1 · Set ups",
            NeedsData("Needs commodity and gold/bond/dollar futures (WillVal), Market Vane / Genesis sentiment (not held; futures and CFTC COT are); and \"the best plays come from a cluster of at least four\" set-ups (p.5), a judgement; no entry or exit."),
            &["F|WillVal: commodity / gold x 100, 2- and 22-period averages, 3-year %R; highs ~75, lows ~15 (p.6-7)", "F|COT index 3-year look-back, > 75% bullish, < 25% bearish; 12-month highs/lows; the Crouch (p.15-17)",
              "F|Large trader index (15 weeks) > 80% at tops, < 20% at bottoms (p.18)", "F|ADX > 60 near tops/bottoms; paunch: weekly 7-bar ADX above 40 with stochastic < 25% \"does not cause the entry\" (p.31-35)"], ""),
        d("lwstc_seasonals_oi_spreads", "Seasonal trades, open interest play, price premiums", "Section 1 · Set ups",
            NeedsData("Needs commodity futures, open interest and nearby/deferred contract spreads; the monthly lists give no buy/sell dates (p.38). The dated soybean and lumber sentences on p.42 are coded as lwstc_soy_oct30 and lwstc_lumber_oct."),
            &["F|Monthly tendencies and \"most reliable trades\" lists (p.39-41); soybeans from Oct 30 rallied 33 of 43 years for 5 days, avg +2% / -1.3% (p.42); lumber from end of October 77% for 20 days, +5.4% (p.42)",
              "F|OI decline ~20% in a consolidation after an uptrend = rally (p.56); premium coming on = bullish (p.58)"], ""),
        d("lwstc_entries", "Channel breakout, 18-day MA two-bar entry, qualified trend line, swing points, volatility breakout, 60/40 oscillator, Van Div", "Section 2 · Entry techniques",
            NotTestable("Entries to be taken only in a set-up market and without stated exits; trend lines and \"when primed\" are judgement. The Turtle rules quoted (20-day breakout / 10-day stop, 50-day / 20-day, p.60) are already coded as cov_turtle_s1/s2. The 18-day rule is the live card lwstc_ma18_two_bar (p.62-63)."),
            &["E|\"two consecutive days with lows that are above ... the 18 day moving average ... Neither of these days can be an inside day ... go long at the highest high of these two bars\" (p.62)",
              "E|\"buy at the opening price of the next day plus 90% of the previous day's range\" when \"primed\" (p.67)"],
            "18-day results table (p.63): profits in $000 over 10 years, e.g. B Pound 132.9, J Yen 147.5, Coffee 188.0 (commodities, all buys and sells; exit not stated)."),
        d("lwstc_exits", "Dollar stop, 3-bar exit (WillStop), Target Shooter", "Section 3 · Exit techniques",
            NotTestable("Exits only, used \"then and only then\" in a \"Rock and Roll\" market out of a trading range (p.70): judgement; target shooter needs intermediate highs/lows drawn by eye."),
            &["X|\"I'm willing to use a stop of about $1,500\" (p.70)", "X|3-bar: lowest true low of the last three non-inside days counted back from the highest close, a tick below (p.70)"], ""),
        d("lwstc_money_mgmt", "Money management, Monday gap bailout example, failure-day patterns, ProGo, specialist trap", "Sections 4-5",
            NotTestable("Money management is sizing, not a rule. The Monday gap bailout example (172 trades, 69%, $460.47, p.79) is lwicw_mon_gap_bail. Oops!, fake out, naked close, smash day and specialist trap have entries but no exits (lwicw_failure_days); ProGo crossing rules were \"provided at the seminar\" (p.85)."),
            &["E|Original Oops!, fake out, naked close, smash day (p.82-84); specialist trap after a 6-20 day box (p.87)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    id.starts_with("lwstc_").then_some(("lwstc", "Sure Thing Commodity Trading", match id { "lwstc_lumber_oct" => "Lumber end of October seasonal", "lwstc_ma18_two_bar" => "18-day average two-bar, stop and reverse", "lwstc_soy_oct30" => "Soybean 30 October seasonal", _ if id.contains("setups") || id.contains("seasonals") => "Needs data", _ => "Not testable" }))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "lwstc_ma18_two_bar" => Some(vec![p("n", "Moving average of closes (printed 18)", 18., 5., 60., 1.)]),
        "lwstc_lumber_oct" => Some(vec![p("hold", "Trading days held (printed 20)", 20., 1., 40., 1.)]),
        "lwstc_soy_oct30" => Some(vec![p("hold", "Trading days held (printed 5; the ten-day hold 10)", 5., 1., 20., 1.)]),
        _ => None,
    }
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let mut out: Vec<Trade> = Vec::new();
    match id {
        "lwstc_lumber_oct" => {
            let hold = g("hold", 20.);
            for i in from..=to {
                // the last October bar: the next bar is in another month
                if x.r[i].date[5..7] != *"10" || x.r.get(i + 1).is_none_or(|n| n.date[5..7] == *"10") { continue; }
                let xi = i + hold;
                if xi > to { break; }
                out.push(Trade { dir: 1., legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: "held days".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
            }
            Some(out)
        }
        "lwstc_soy_oct30" => {
            let hold = g("hold", 5.);
            let mut last_year = String::new();
            for i in from.max(1)..=to {
                let d = &x.r[i].date;
                if d[5..] >= *"10-30" && d[5..] <= *"11-05" && d[..4] != last_year[..] && (x.r[i - 1].date[5..] < *"10-30" || x.r[i - 1].date[..4] != d[..4]) {
                    last_year = d[..4].to_string();
                    let xi = i + hold - 1;
                    if xi > to { break; }
                    out.push(Trade { dir: 1., legs: vec![Leg { i, px: x.o[i], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: "held days".into(), entry_kind: "open", signal_i: i, open: false, exits: vec![] });
                }
            }
            Some(out)
        }
        "lwstc_ma18_two_bar" => {
            let n = g("n", 18.);
            let ma = crate::connors::sma(&x.c, n);
            let inside = |i: usize| x.h[i] < x.h[i - 1] && x.l[i] > x.l[i - 1];
            let mut pos: Option<(f64, usize, f64)> = None;
            for i in from.max(n + 2)..=to {
                // signal on the two bars ending at i - 1, order live for bar i only
                let t = i - 1;
                let ok = !inside(t) && !inside(t - 1);
                let (mut buy, mut sell) = (None, None);
                if ok && x.l[t] > ma[t] && x.l[t - 1] > ma[t - 1] { buy = Some(x.h[t].max(x.h[t - 1])); }
                if ok && x.h[t] < ma[t] && x.h[t - 1] < ma[t - 1] { sell = Some(x.l[t].min(x.l[t - 1])); }
                let ev = match (buy.filter(|v| x.h[i] >= *v), sell.filter(|v| x.l[i] <= *v)) { (Some(b), _) => Some((1., b.max(x.o[i]))), (None, Some(s)) => Some((-1., s.min(x.o[i]))), _ => None };
                if let Some((d, px)) = ev {
                    if pos.map_or(true, |q| q.0 != d) {
                        if let Some((pd, e, ep)) = pos { out.push(Trade { dir: pd, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: px, reason: "opposite signal".into(), entry_kind: "limit", signal_i: i, open: false, exits: vec![] }); }
                        pos = Some((d, i, px));
                    }
                }
            }
            if let Some((d, e, ep)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "limit", signal_i: to, open: true, exits: vec![] }); }
            Some(out)
        }
        _ => None,
    }
}
