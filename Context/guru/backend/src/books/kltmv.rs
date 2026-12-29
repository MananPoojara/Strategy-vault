//! George Kleinman, "The Most Valuable Technical Tool" (TMVTT) in two editions: (1) Commodity Futures and Options (FT, 2004) ch.10 "How I use TMVTT" pp.193-206 (WMA rules 1-4);
//! (2) Trading Commodities and Financial Futures, 3rd ed. (FT Prentice Hall 2005) ch.10 pp.187-196 (23/30 EMA band, set-up bar). Research share `USB HDD 2/tRADING KNO-2/George Kleinman - ...`
//! (scans, RapidOCR text of the chapters in authors/conv-1123/K1/rc/). Book id `kltmv`. Lane K1 (24 Nov 2026, R4 #398 tier 6): the continuous contracts of the markets the books show
//! (Norgate, futures::CARDS). Signals are read at a close and filled at the next close (R4 #374). Helper books::tselhs::Book. Reference authors/code-1123/ref/kltmv_ref.py.
use super::tselhs::Book;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const IDS: &[&str] = &["kltmv_wma", "kltmv_ema_band"];
/// Option cards of ch.5-7 (lane K4, R4 #1198).
pub const OPTS: &[&str] = &["kltmv_vol_premium", "kltmv_report_straddle", "kltmv_ratio_write", "kltmv_ratio_spread", "kltmv_backspread"];
const NOTE_OPT: &str = " [Declared] Real quotes of SPY, QQQ, IWM: bought at the ask, sold at the bid (the 16:00 snapshot); at expiry the intrinsic value. One position at a time. The book's examples are futures options; the ETFs are an adaptation.";
const NOTE_WMA: &str = "[Declared adaptation, R4 #340 / #398] Kleinman, Commodity Futures and Options ch.10 pp.193-206: Rule 1 the 30-day weighted moving average (WMA, weights 1..n) designates an up trend after 2 consecutive closes above it, Rule 2 a down trend after 2 consecutive closes below it, each holding until the opposite designation; Rule 3 the 2-day WMA crossing above the 9-day is a buy signal, accepted if the trend is up; Rule 4 the cross below is a sell signal, accepted if the trend is down; a sell signal in an up trend liquidates the long and the book goes short only once the down designation is met (p.190-191). Run on the Norgate continuous contracts (live cattle, wheat: the markets of the book's printed examples). Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): signals are read at a close and filled at the NEXT close (R4 #374); no signal before 30 closes exist (data warm-up). Unstated card-specific choices (4, each one choice, #400): (1) the book's 'if rule 2 is subsequently met ... we then go short' is read as: flat, the 2-day WMA still below the 9-day, and the down trend newly designated on that bar gives the short; the book's 'and vice versa' (p.191: 'it is possible to have a sell signal and no short position and vice versa') is the source of the mirror long case, nothing is invented for it; (2) the weighted average uses weights 1..n; (3) no trend is designated before two closes of the same side exist; (4) the opposite accepted signal is the only exit (the book prints no stop). Honest total: 4 card-specific choices. Near-twins: none in the live catalogue for the Kleinman 30-day WMA / 2-9 WMA rule (kltmv_ema_band is the other edition's different 23/30 EMA band system).";
const NOTE_EMA: &str = "[Declared adaptation, R4 #340 / #398] Kleinman, Trading Commodities and Financial Futures 3rd ed. ch.10 pp.190-196: daily charts with a 23- and a 30-day EMA band; buy signal: the market closes above BOTH averages (the set-up bar) and subsequently exceeds the set-up bar's high; sell signal: closes below both, then exceeds the set-up bar's low; always in the market (hypothetically reverse on every signal), printed per-contract results for crude oil, soybeans and the euro in 2003. Run on the Norgate continuous contracts of those markets. Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): signals are read at a close and filled at the NEXT close (R4 #374); no signal before 30 closes exist (data warm-up); the EMAs use 2/(n+1) smoothing seeded with the first close (standard indicator seed). Unstated card-specific choices (4, each one choice, #400; audit count 5, item 5, the EMA seed, moved to engine defaults per #404): (1) the signal is the bar whose high (low) trades beyond the set-up bar's extreme (the printed buy/sell stop is read at bar level, filled at the next close); (2) the set-up bar is the MOST RECENT close beyond both averages, so a later close beyond the band replaces it, on either side; (3) a close inside the band neither cancels nor replaces the set-up bar; (4) one signal per set-up bar, then the set-up is cleared. Honest total: 4 card-specific choices. The books' dollar figures are per delivery contract while ours is the back-adjusted continuous series (a data statement, not a rule choice). Near-twins: none in the live catalogue for the Kleinman 23/30 EMA band rule (kltmv_wma is the other edition's different weighted-average system).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| StrategyDef { id, name, group: "Kleinman TMVTT (moving-average systems)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kltmv", rules, notes, claim: None };
    vec![
        d("kltmv_wma", "Kleinman TMVTT (Commodity Futures and Options): 30-day WMA trend designation (2 closes) and 2/9-day WMA crossover signals accepted with the trend", &[
            "F|\"If the market is trading (on the close) above the 30WMA line for at least 2 consecutive days, the long-term trend is designated as up. It has to close 2 consecutive days below the line to signal the long-term trend down.\" (p.194)",
            "E|\"When the 2-day WMA crosses the 9-day WMA in an upward direction, a buy signal is generated: the trade is accepted if the long-term trend is up\"; the cross down is a sell signal accepted if the trend is down (p.195-196)",
            "X|\"If we are in a long-term uptrend ... and the 2-day crosses down, we have a sell signal but will not go short. We will liquidate the long position and remain on the sidelines. If rule 2 is subsequently met ... we then go short.\" (p.196)"], NOTE_WMA),
        d("kltmv_ema_band", "Kleinman TMVTT (Trading Commodities and Financial Futures 3rd ed.): 23/30-day EMA band, set-up bar and breakout of its extreme, stop and reverse", &[
            "F|\"On the daily chart, the market must first close above the band. (That's both the 23 and 30 moving averages.) This day forms what is called the set-up bar.\" (p.191)",
            "E|\"The market subsequently must exceed the high price of the set-up bar\" (buy); sell: closes below both averages, then exceeds the low of the set-up bar (p.191)",
            "X|\"If you hypothetically took every buy signal reverse every time a sell signal was generated, and then reverse again on a new buy\" (p.191); no other exit"], NOTE_EMA),
            StrategyDef { id: "kltmv_vol_premium", name: "Sell the at-the-money straddle while implied volatility is high, buy it while the market is quiet", group: "Kleinman options · Volatility and premiums (pdf p.86-87)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kltmv",
            rules: &["F|\"When volatility is high, option prices are expensive, and although it takes guts, this is generally the time to sell.\" (p.87); \"Never sell a quiet market.\"", "E|implied volatility above the high number: sell the at-the-money call and put; below the quiet number: buy them", "X|held to expiry"],
            notes: "Choices (4): high = implied volatility above 25%; quiet = below 12%; expiry = first at least 30 days away; exit at expiry. The author also warns against selling while volatility is rising (p.110).", claim: None },
        StrategyDef { id: "kltmv_report_straddle", name: "Straddle before the employment report: drop the loser, stop on the winner at its break-even", group: "Kleinman options · Buying a straddle (pdf p.101-103)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["EMPSIT"], book: "kltmv",
            rules: &["E|buy the at-the-money call and put before a major report", "X|\"You could place a stop on the call at break even (for the call)\" (p.102-103), after the losing side is cut"],
            notes: "Choices (4): bought at the close 1 session before the report day; expiry = first at least 7 days after the report; the losing leg is sold at the close of the report day; the winner is held to expiry unless the break-even stop fires. Employment report dates only: the card ends with them, last report held 4 December 2020.", claim: None },
        StrategyDef { id: "kltmv_ratio_write", name: "Ratio write 2 to 1: long the underlying, short two out-of-the-money calls (puts when short)", group: "Kleinman options · Ratios (pdf p.104-105)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kltmv",
            rules: &["E|\"you buy December cotton at 8055, and you simultaneously sell two December 86 calls\" (p.104); \"A ratio put writer (short ... also selling two December puts)\" (p.105)", "X|held to expiry, as in the example"],
            notes: "Choices (3): strikes 7% out of the money (the example's distance); expiry = first at least 75 days away (about three months); nothing is done near the break-even points. The author says the position must be managed (p.105) without printing how. An expiry at least 75 days away is listed on 2,170 of 4,514 SPY days and 1,754 of 3,700 QQQ days (the longest listed expiry is 74 days at the median). Trades: 72 on SPY, 59 on QQQ.", claim: None },
        StrategyDef { id: "kltmv_ratio_spread", name: "Ratio spread 2 to 1: buy one call just above the market, sell two higher ones, for a credit or even", group: "Kleinman options · Ratio spreads (pdf p.105)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kltmv",
            rules: &["F|\"if you can establish the spread at a credit initially, there is no downside risk\" (p.105)", "E|buy one call just above the market, sell two higher-strike calls, only for a credit or even (puts mirrored)", "X|held to expiry"],
            notes: "Choices (3): sold strike at least 4% beyond the bought one (the example: 700 and 725); expiry = first at least 75 days away; exit at expiry. An expiry at least 75 days away is listed on 2,170 of 4,514 SPY days and 1,754 of 3,700 QQQ days (the longest listed expiry is 74 days at the median). Trades: calls 21 SPY, 23 QQQ; puts 69 SPY, 58 QQQ.", claim: None },
        StrategyDef { id: "kltmv_backspread", name: "Backspread: sell one near-the-money call, buy two higher ones, for a credit, in a volatile market", group: "Kleinman options · Backspreads (pdf p.105-106)", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "kltmv",
            rules: &["F|\"It should be used when the outlook is for a relatively large move in a volatile market\" (p.106)", "E|\"You sell an 1100 call ... and you buy two 1200 calls\" for a credit (p.106; puts when bearish)", "X|held to expiry"],
            notes: "Choices (4): volatile = implied volatility above 20%; bought strikes at least 9% beyond the sold one (the example: 1100 and 1200); expiry = first at least 75 days away (\"It generally makes more sense with more time\"); exit at expiry. An expiry at least 75 days away is listed on 2,170 of 4,514 SPY days and 1,754 of 3,700 QQQ days (the longest listed expiry is 74 days at the median). Trades: calls 29 SPY, 36 QQQ; puts 28 SPY, 35 QQQ.", claim: None },
    ]
    .into_iter()
    .map(|mut s| { if OPTS.contains(&s.id) { s.notes = Box::leak(format!("{}{NOTE_OPT}", s.notes).into_boxed_str()); } s })
    .collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if OPTS.contains(&id) { return Some(("kltmv_options", "Kleinman options", "Rule")); }
    IDS.contains(&id).then(|| ("kltmv", "Kleinman TMVTT", if id == "kltmv_wma" { "30-day WMA trend + 2/9 WMA cross" } else { "23/30 EMA band set-up bar" }))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "kltmv_vol_premium" => Some(vec![p("high", "Sell above this implied volatility %", 25., 10., 80., 1.), p("quiet", "Buy below this implied volatility %", 12., 3., 40., 1.), p("days", "Expiry at least (days)", 30., 7., 200., 1.), p("otm", "Strikes out of the money %", 0., 0., 10., 0.5),
            p("exit", "0 expiry, 1 volatility leaves its state, 2 cut at a set loss", 0., 0., 2., 1.), p("loss", "Set loss, % of the premium", 50., 10., 200., 5.)]),
        "kltmv_report_straddle" => Some(vec![p("before", "Sessions before the report", 1., 1., 5., 1.), p("days", "Expiry at least (days after report)", 7., 1., 90., 1.)]),
        "kltmv_ratio_write" => Some(vec![p("side", "0 long + calls, 1 short + puts", 0., 0., 1., 1.), p("otm", "Strikes out of the money %", 7., 1., 20., 0.5), p("days", "Expiry at least (days)", 75., 20., 200., 1.)]),
        "kltmv_ratio_spread" => Some(vec![p("side", "0 calls, 1 puts", 0., 0., 1., 1.), p("wing", "Sold strike beyond the bought %", 4., 1., 20., 0.5), p("days", "Expiry at least (days)", 75., 20., 200., 1.)]),
        "kltmv_backspread" => Some(vec![p("side", "0 calls, 1 puts", 0., 0., 1., 1.), p("wing", "Bought strikes beyond the sold %", 9., 1., 20., 0.5), p("days", "Expiry at least (days)", 75., 20., 200., 1.), p("vol", "Implied volatility above %", 20., 0., 80., 1.)]),
        "kltmv_wma" => Some(vec![p("fast", "Fast WMA (2)", 2., 1., 10., 1.), p("mid", "Middle WMA (9)", 9., 3., 30., 1.), p("slow", "Trend WMA (30)", 30., 10., 100., 1.), p("confirm", "Closes to designate the trend (2)", 2., 1., 5., 1.)]),
        "kltmv_ema_band" => Some(vec![p("fast", "Fast EMA (23)", 23., 5., 60., 1.), p("slow", "Slow EMA (30)", 30., 10., 100., 1.),
            p("stop", "Report protection: stop, dollars per contract (0 = none, as ch.10; futures only)", 0., 0., 10000., 100.),
            p("side", "Own view: 0 = both sides, 1 = long only, -1 = short only", 0., -1., 1., 1.)]),
        _ => None,
    }
}

fn wma(c: &[f64], n: usize) -> Vec<f64> {
    let den = (n * (n + 1) / 2) as f64;
    (0..c.len()).map(|t| if t + 1 < n { f64::NAN } else { (0..n).map(|k| (k + 1) as f64 * c[t + 1 - n + k]).sum::<f64>() / den }).collect()
}
fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0);
    let mut o: Vec<f64> = Vec::with_capacity(c.len());
    for (i, v) in c.iter().enumerate() { o.push(if i == 0 { *v } else { a * v + (1.0 - a) * o[i - 1] }); }
    o
}

/// One position at a time. Legs are (contract, quantity); `stock` is the underlying held with them.
pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if !OPTS.contains(&id) { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let defs = params(id).unwrap_or_default();
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| defs.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let day_no = |i: usize| opt::day_no(opt::ymd(&x.r[i].date));
    let report = id == "kltmv_report_straddle";
    // report bars: the first bar carrying a new release date
    let reports: Vec<usize> = if report {
        let Some(rel) = x.series("EMPSIT") else { return Some(Err("needs the employment report dates (EMPSIT)".into())) };
        (1..=to).filter(|&r| rel[r].is_finite() && rel[r] != rel[r - 1]).collect()
    } else { vec![] };
    let mut w = opt::Window::new(chain, x, 64);
    let mut out = Vec::new();
    let mut i = from;
    while i < to {
        let day = w.at(i).to_vec();
        let s0 = x.c[i];
        let due = if report {
            let Some(&r) = reports.iter().find(|&&r| r == i + g("before") as usize) else { i += 1; continue };
            day_no(r) + g("days") as i64
        } else { day_no(i) + g("days") as i64 };
        let Some(e) = opt::expiries(&day).into_iter().find(|&e| opt::day_no(e) >= due) else { i += 1; continue };
        let side = g("side") >= 0.5;
        let calls = opt::strikes(&day, e, false);
        let puts = opt::strikes(&day, e, true);
        let atm = |put: bool| opt::nearest(if put { &puts } else { &calls }, s0);
        // first listed strike at least `pct` % beyond `from_px`, on the call or put side
        let beyond = |put: bool, from_px: f64, pct: f64| {
            if put { puts.iter().rev().copied().find(|k| *k <= from_px * (1. - pct / 100.)) } else { calls.iter().copied().find(|k| *k >= from_px * (1. + pct / 100.)) }
        };
        let iv = || crate::books::fontanills::atm_iv(&day, s0, e, (opt::day_no(e) - day_no(i)) as f64 / 365.).map(|v| v.0 * 100.);
        let c = |put, strike| Contract { expiry: e, put, strike };
        let (mut stock, mut state) = (0.0, 0.0);
        let legs: Option<Vec<(Contract, f64)>> = match id {
            "kltmv_vol_premium" => iv().and_then(|v| {
                state = if v > g("high") { -1.0 } else if v < g("quiet") { 1.0 } else { return None };
                let otm = g("otm");
                let k = |put| if otm > 0. { beyond(put, s0, otm) } else { atm(put) };
                Some(vec![(c(false, k(false)?), state), (c(true, k(true)?), state)])
            }),
            "kltmv_report_straddle" => atm(false).map(|k| vec![(c(false, k), 1.0), (c(true, k), 1.0)]),
            "kltmv_ratio_write" => beyond(side, s0, g("otm")).map(|k| { stock = if side { -1.0 } else { 1.0 }; vec![(c(side, k), -2.0)] }),
            "kltmv_ratio_spread" => {
                let near = if side { puts.iter().rev().copied().find(|k| *k < s0) } else { calls.iter().copied().find(|k| *k > s0) };
                near.and_then(|a| Some(vec![(c(side, a), 1.0), (c(side, beyond(side, a, g("wing"))?), -2.0)]))
            }
            _ => iv().filter(|v| *v > g("vol")).and_then(|_| {
                let a = atm(side)?;
                Some(vec![(c(side, a), -1.0), (c(side, beyond(side, a, g("wing"))?), 2.0)])
            }),
        };
        let Some(legs) = legs else { i += 1; continue };
        let quotes: Vec<(f64, f64)> = legs.iter().filter_map(|l| two_sided(&mut w, i, l.0)).collect();
        if quotes.len() != legs.len() { i += 1; continue; }
        // price paid for a bought leg (ask), received for a sold one (bid)
        let entry: Vec<f64> = legs.iter().zip(&quotes).map(|(l, q)| if l.1 > 0. { q.1 } else { q.0 }).collect();
        let cost: f64 = legs.iter().zip(&entry).map(|(l, px)| l.1 * px).sum();
        // ratio spread and backspread only for a credit or even (p.105-106)
        if matches!(id, "kltmv_ratio_spread" | "kltmv_backspread") && cost > 0. { i += 1; continue; }
        let gross: f64 = legs.iter().zip(&entry).map(|(l, px)| l.1.abs() * px).sum();
        let report_bar = if report { i + g("before") as usize } else { 0 };
        let last = opt::last_day(x, e);
        let mut value: Vec<f64> = entry.clone(); // what each leg is worth now (exit side of the quote)
        let mut closed = vec![false; legs.len()];
        let mut pnl = vec![0.0];
        let (mut j, mut open, mut armed, mut why, mut pend) = (i, true, false, String::new(), false);
        for k in i + 1..=to {
            j = k;
            let q: Vec<Option<(f64, f64)>> = legs.iter().map(|l| two_sided(&mut w, k, l.0)).collect();
            for n in 0..legs.len() { if !closed[n] { if let Some((b, a)) = q[n] { value[n] = if legs[n].1 > 0. { b } else { a }; } } }
            let expiry = last.is_some_and(|d| k >= d);
            if expiry { for n in 0..legs.len() { if !closed[n] { value[n] = opt::intrinsic(legs[n].0, x.c[k]); closed[n] = true; } } }
            let total: f64 = stock * (x.c[k] - s0) + legs.iter().enumerate().map(|(n, l)| l.1 * (value[n] - entry[n])).sum::<f64>();
            pnl.push(total);
            if expiry { open = false; why = if why.is_empty() { "expiry".into() } else { why }; break; }
            if report && k >= report_bar {
                if closed.iter().all(|c| !c) && q.iter().all(Option::is_some) {
                    let loser = if value[0] - entry[0] < value[1] - entry[1] { 0 } else { 1 };
                    closed[loser] = true;
                    armed = value[1 - loser] > entry[1 - loser];
                } else if let Some(n) = closed.iter().position(|c| !c) {
                    if q[n].is_some() && armed && value[n] <= entry[n] { open = false; why = "break-even stop on the winner".into(); break; }
                    armed |= value[n] > entry[n];
                }
            }
            if id == "kltmv_vol_premium" && g("exit") >= 0.5 {
                if g("exit") >= 1.5 { pend |= total < -gross * g("loss") / 100.; }
                else if let Some(v) = crate::books::fontanills::atm_iv(w.at(k), x.c[k], e, (opt::day_no(e) - day_no(k)) as f64 / 365.) {
                    pend = if state < 0. { v.0 * 100. <= g("high") } else { v.0 * 100. >= g("quiet") };
                }
                if pend && q.iter().all(Option::is_some) { open = false; why = if g("exit") >= 1.5 { "set loss".into() } else { "volatility left its state".into() }; break; }
            }
        }
        let dir = match id { "kltmv_report_straddle" => 1.0, "kltmv_vol_premium" => -state, _ => if side { -1.0 } else { 1.0 } };
        let what: Vec<String> = legs.iter().zip(&entry).map(|(l, px)| format!("{:+} {} {} at {px:.2}", l.1, l.0.strike, if l.0.put { "put" } else { "call" })).collect();
        out.push(opt::Pos { dir, s0, entry_i: i, exit_i: j, pnl, traded: [gross, legs.iter().zip(&value).map(|(l, v)| l.1.abs() * v).sum()], open,
            reason: format!("{} · {} exp {e} (underlying {s0:.2})", if open { "open".into() } else { why }, what.join(", ")) });
        i = j + 1;
    }
    Some(Ok(out))
}

/// (bid, ask) of one contract, None without a two-sided quote.
fn two_sided(w: &mut crate::options::Window, k: usize, c: crate::options::Contract) -> Option<(f64, f64)> {
    w.quote(k, c).filter(|q| q.ask > 0.0 && q.ask >= q.bid && q.bid >= 0.0).map(|q| (q.bid, q.ask))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if let Some(r) = option_positions(id, x, from, to, p) { return Some(crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def).round().max(1.0) as usize;
    let (c, h, l) = (&x.c, &x.h, &x.l);
    let mut pos = Book::new();
    let mut pend = 0.0f64; // +1 / -1 reverse into, 2 = liquidate only
    let apply = |pos: &mut Book, pend: &mut f64, t: usize| {
        if *pend == 2.0 { pos.exit(t, c[t], "liquidated by the sell signal"); } else if *pend != 0.0 { pos.enter(*pend, t, c[t], "close"); }
        *pend = 0.0;
    };
    if id == "kltmv_wma" {
        let (n1, n2, n3, k) = (g("fast"), g("mid"), g("slow"), g("confirm"));
        let (w1, w2, w3) = (wma(c, n1), wma(c, n2), wma(c, n3));
        let mut trend = 0.0f64;
        for t in 0..=to {
            if t >= from { apply(&mut pos, &mut pend, t); }
            if t < n3 { continue; }
            let prev_trend = trend;
            if t + 1 >= k && (t + 1 - k..=t).all(|j| !w3[j].is_nan() && c[j] > w3[j]) { trend = 1.0; }
            else if t + 1 >= k && (t + 1 - k..=t).all(|j| !w3[j].is_nan() && c[j] < w3[j]) { trend = -1.0; }
            if t < from || t >= to { continue; }
            let up = w1[t] > w2[t] && w1[t - 1] <= w2[t - 1];
            let dn = w1[t] < w2[t] && w1[t - 1] >= w2[t - 1];
            let sig = if up && trend > 0.0 { 1.0 } else if dn && trend < 0.0 { -1.0 } else { 0.0 };
            if sig != 0.0 { if sig != pos.side() { pend = sig; } }
            else if dn && pos.side() > 0.0 { pend = 2.0; }
            else if up && pos.side() < 0.0 { pend = 2.0; }
            else if pos.side() == 0.0 && trend != prev_trend && ((trend < 0.0 && w1[t] < w2[t]) || (trend > 0.0 && w1[t] > w2[t])) { pend = trend; }
        }
    } else {
        let (n1, n2) = (g("fast"), g("slow"));
        let (e1, e2) = (ema(c, n1), ema(c, n2));
        let start = n1.max(n2);
        // report-protection variant (pdf p.96-97, R4 #1198), both off by default
        let (stop, side) = (p.get("stop").copied().unwrap_or(0.), p.get("side").copied().unwrap_or(0.).round());
        let mut setup: Option<(f64, f64)> = None; // (side, extreme of the set-up bar)
        for t in 0..=to {
            if stop > 0. && pos.side() != 0. && pos.entry_bar().is_some_and(|e| e < t) {
                let d = pos.side();
                let level = pos.entry_px() - d * crate::futures::usd_points(x, pos.entry_bar()?, stop)?;
                if if d > 0. { l[t] <= level } else { h[t] >= level } { pos.exit(t, if d > 0. { x.o[t].min(level) } else { x.o[t].max(level) }, "protection stop"); }
            }
            if side != 0. && pend == -side { pend = 2.0; } // the side not held only liquidates
            if t >= from { apply(&mut pos, &mut pend, t); }
            if t < start { continue; }
            if t >= from && t < to {
                if let Some((s, ex)) = setup {
                    // a bar after the set-up bar whose high (low) trades beyond the set-up extreme
                    if (s > 0.0 && h[t] > ex) || (s < 0.0 && l[t] < ex) { if s != pos.side() { pend = s; } setup = None; }
                }
            }
            if c[t] > e1[t] && c[t] > e2[t] { setup = Some((1.0, h[t])); }
            else if c[t] < e1[t] && c[t] < e2[t] { setup = Some((-1.0, l[t])); }
        }
    }
    Some(pos.done(to, c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weighted_average_weights_recent_days_more() {
        // 3-day WMA of 1,2,3 = (1*1 + 2*2 + 3*3) / 6
        assert!((wma(&[1.0, 2.0, 3.0], 3)[2] - 14.0 / 6.0).abs() < 1e-12);
        assert!(params("kltmv_wma").is_some() && params("x").is_none() && family_of("kltmv_ema_band").is_some());
    }
    #[test]
    fn both_rules_trade_both_sides() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        for id in IDS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.len() > 3 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.), "{id}");
        }
    }
}
