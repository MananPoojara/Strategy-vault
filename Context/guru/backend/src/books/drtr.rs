//! Charles Drummond, "How to Make Money in Futures ... and Lots of It" (1979; catalogue row D057839), the T.R. system (P&L chapter, pdf pp.250-254 and the phantom explanation p.598): an uptrend begins
//! when the last isolated or phantom high of a down market is passed on the upside and stays until prices fall below an isolated or phantom low; "everytime prices go thru a T.R. I'll enter the market just a tick
//! beyond the T.R.", stop buy and sell orders a tick above or below the T.R., always in the market, reversing at the opposite T.R. Book id `drtr`. Reference authors/conv-1123/K2/drtr_ref.py.
/// One close-filled trade of the close and date cards.
fn tr(dir: f64, ei: usize, epx: f64, xi: usize, xpx: f64, why: &str, kind: &'static str, open: bool) -> Trade {
    Trade { dir, legs: vec![Leg { i: ei, px: epx, w: 1.0 }], exit_i: xi, exit_px: xpx, reason: why.into(), entry_kind: kind, signal_i: ei, open, exits: vec![] }
}
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "drtr";
pub const ID: &str = "drtr_tr_sar";

/// R4 #1225: the close and date rules of the same book. All fills are at the close; continuous Norgate futures only (futures::CARDS_K6DRTR).
struct Card { id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str }
const RUN: &str = "Run on the Norgate back-adjusted continuous futures, every fill at the close, no commission or slippage. The book prints no test of this rule on these series, so nothing is compared.";
macro_rules! card {
    ($id:expr, $name:expr, $rules:expr, $choices:expr) => { Card { id: $id, name: $name, rules: $rules, notes: $choices } };
}
const CARDS: &[Card] = &[
    card!("drtr_month_odds", "Monthly odds: hold the month in the direction that came up in at least 65% of past years",
        &["E|\"this author prefers odds of at least 65 % or higher in favour of a long or short position\"; each month's price is compared with the previous month's (pp.121-122)",
          "X|The position is held for the month the odds describe (p.121)"],
        "Declared choices (3): every earlier year on the chart is counted (param years, 0 = all); at least 5 earlier years are needed (param minyears); entry at the last close of the month before, exit at the last close of the month. An unchanged month counts in the denominator only. Declared adaptation: the printed tables are monthly cash prices; month closes of the continuous futures are used."),
    card!("drtr_dot_turn", "Dot turn: stop and reverse when the three-day average of (H+L+C)/3 turns",
        &["E|\"It's not a bad idea to go with the dot\": dot turns up buy, turns down sell (pp.235-236)",
          "F|The dot is the average of (high+low+close)/3 of the last three days (pp.586-587)",
          "X|No separate exit is printed; our reading: the opposite dot turn closes and reverses the position"],
        "Declared choices (2): a turn is a change of direction of the dot (an unchanged dot keeps the direction); fill at the close of the day the turn is seen. Option dots_on (2 or 3, default off): take profit when price reaches the dot that many days on, on the straight line through the last two dots (pp.229-230); the next position waits for the next turn. The book's \"maybe short a little\" there is not traded."),
    card!("drtr_crest", "Dot crest challenge: a close beyond the last dot crest buys, a failed challenge sells",
        &["E|\"a price challenge to the crest creates a threat\"; close above the crest = the challenge succeeded, close below = the crest is valid (pp.233-236)",
          "F|Crest = a dot higher than the dots before and after it; troughs mirrored (pp.232-234)",
          "X|No separate exit is printed; our reading: the opposite signal closes and reverses the position"],
        "Declared choices (3): the last crest and the last trough known the day before are the ones challenged; a challenge comes from the other side (the close before was still below the crest, mirrored above the trough); exit and reverse on the opposite signal. Two opposite signals on one day are skipped."),
    card!("drtr_two_day_rev", "Two-day reversal: new high closing on top, then a retest closing at the bottom (and mirrored)",
        &["E|\"a 2-day reversal originates as a ... foin into new territory ... instead of closing near the bottom of the range, prices settle at the high of the range. ... during the next day's trading, the highest price is tested again ..., but prices close at opposite end of the range\" (p.538, pdf 551)",
          "X|No separate exit is printed; our reading: the opposite signal closes and reverses the position"],
        "Declared choices (4): new territory = above the highest high (below the lowest low) of the 20 days before (param lookback); the end of the range = the outer quarter (param frac); tested again = the second day reaches that outer quarter of the first day's range; exit and reverse on the opposite signal. The gap-open variant of the same page is not part of this card."),
    card!("drtr_three_day", "Three days up, sell; three days down, buy; out at the next close",
        &["E|\"Every day a market goes up three days in a row, they look for a place to sell\" (p.372, pdf 379); mirrored",
          "X|\"They look to take profits the next day, usually on close\" (p.372, pdf 379-381)"],
        "Declared choices (2): entry at the close of the third higher (lower) close, exactly the third, not a fourth; unchanged closes break the run (option ties=1 counts them). The trend-line entry and exit of the page need hand-drawn lines and are not run."),
    card!("drtr_weekdays", "Weekday habit: fade the day before on Tuesday and Thursday, follow it on Monday and Wednesday",
        &["E|\"Monday : is a trend following day ... Tuesday : sharp reversals occur often on this day. Wednesday : is a trend following day. Thursday : another reversal day\" (p.503, pdf 514)",
          "X|No separate exit is printed; our reading: the position is closed at the close of the named day"],
        "Declared choices (2): the direction of the day before is close against close; the position runs from that close to the close of the named day (none after an unchanged day). \"Friday is the strongest market day\" gives no direction and is not traded."),
    card!("drtr_shrinking", "Shrinking moves: buy when the daily declines get smaller, sell when the advances get smaller",
        &["E|\"When the market moves lower, but by a smaller amount each day, it cud be a signal for an uptrend. When the market moves up each day, but in smaller amounts, it's a fair bet that a downtrend is at hand.\" (p.504, pdf 515)",
          "X|No separate exit is printed; our reading: the opposite signal closes and reverses the position"],
        "Declared choices (3): three days in a row (param days); entry at the close; exit and reverse on the opposite signal."),
    card!("drtr_congestion", "Congestion: after two days one way, take the other side for one day",
        &["E|\"when a high and low price is not broken thru by subsequent closing prices and are both immediately followed by two consecutive closing prices in the opposite direction, a commodity is in congestion\" (p.150, pdf 157)",
          "E|\"if prices close higher than the previous day's closing two days in a row ... on the third day there is a 75 % chance that the price will close lower\" (p.153, pdf 160); mirrored",
          "X|Out at the next close"],
        "Declared choices (3): the newest qualifying high and low bound the congestion and one is dropped when a close passes it; entry at the close of the second day of any run that ends with two closes one way; unchanged closes break the run. Checked on each day's own data only."),
    card!("drtr_congestion_side", "Congestion break to the side of the dots: most closes above the dots buys the upside break",
        &["E|Congestion as defined on p.150 (pdf 157); the side of the dots on which most closes of the congestion lie gives the direction of the break (pp.262-264, pdf 269-271)",
          "F|The dot is the average of (high+low+close)/3 of the last three days (pp.586-587)",
          "X|No separate exit is printed; our reading: the position is held until the opposite signal"],
        "Declared choices (4): break = a close beyond the congestion high or low; closes are counted against their own day's dot from the older of the two bounding days to the day before the break; more than half is needed; fill at that close, held until the opposite signal."),
    card!("drtr_vftt_corn", "Voice from the Tomb, corn: buy 1 March, sell 20 May, buy 25 June, sell 10 August",
        &["E|\"The Voice from the Tomb\", Corn: BUY March 1st, SELL May 20th; BUY June 25th, SELL August 10th (table, p.561, pdf 574)",
          "X|No separate exit is printed beyond the dates: the position is closed on the printed sell date"],
        "Declared choices (2): the sell dates also go short until the next buy date (param short=0 only closes); a date without trading = the next trading day."),
    card!("drtr_dates", "Theoretical buying dates: cocoa, soybean meal and wheat in their printed seasons",
        &["E|\"Examples of theoretical buying dates\": cocoa 25 September to 30 November and 15 March to 15 May; soybean meal 5 October to 5 February; March wheat 15 June to 15 January (p.561, pdf 574)",
          "F|Option more=1: soybeans 15 February to 15 April, wheat 1 October to 1 December, and the calendar months wheat October long, corn October short, platinum September long, sugar September short (pp.557-558, pdf 570-571)",
          "F|Option table=1: buy in the usual low month and sell in the usual high month of the cash table (p.559, pdf 572)",
          "X|No separate exit is printed beyond the dates: the position is closed on the printed end date"],
        "Declared choices (1): a date without trading = the next trading day. Soybeans 1 October has no sell date and is not run; notes with only one end printed stay out. By default only cocoa, soybean meal and wheat trade; corn, platinum, sugar and soybeans trade with more=1. With table=1 (long only, a two-month entry = its first month; statement about cash prices run on futures, declared adaptation) live cattle, coffee, cotton, lean hogs and soybean oil trade as well."),
];

const NOTE: &str = "[HELD by R4 #175: the reversal stop is reached inside the entry bar in more than 5 percent of the trades on the 13 markets (authors/conv-1123/K2/drtr_diff.txt), over the 5 percent limit; the card publishes no figures] [Counted unstated choices, 5 (R4 #339/#373/#400/#974)] (1) Isolated highs and lows are the printed daily definitions (a daily high above the highs of the day before and after; lows mirrored). A phantom high is the high of a day whose low is below the lows of the day before and after and whose high is not isolated; a phantom low is the low of a day whose high is above both neighbours and whose low is not isolated (p.598: the day is hit low first, then crawls up to its high). The book draws phantoms from the intraday order, daily bars cannot show it, so this daily reading is a declared adaptation. (2) A T.R. is known from the close of the day after it; the trigger is the most recent known T.R. high (to buy) or low (to sell short), one market tick beyond it, as a stop order; a gap through the level fills at the open; both orders are live while flat. (3) Always in the market, one contract: the opposite T.R. reverses the position at the stop price, and if the same bar also reaches the new opposite trigger the reversal happens again in that bar. (4) No pyramid (the book calls the 1-2-4-5-7 pyramid 'a study', not a recommendation), no commission or slippage ('no accommodation was made for bad fills or commissions'). (5) Two orders equally near the open: the buy side. Run on the Norgate back-adjusted continuous contracts; the tick is the market tick of the futures table.";

pub fn catalogue() -> Vec<StrategyDef> {
    [StrategyDef { id: ID, name: "T.R. stop-and-reverse: stop one tick beyond the last isolated or phantom high or low", group: "Drummond · How to Make Money in Futures", session: 0,
        dir: "Long/Short", status: Status::NotTestable("held by R4 #175: on the 13 Norgate markets the position is reversed inside the entry bar in more than 5 percent of the trades (limit 5%), so the order of the stop entry and the opposite stop inside a daily bar decides those trades and daily bars cannot settle it; the printed 1975 table also lies before the data and its OCR is garbled"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Isolated high: is any daily high that has a lower daily high the day before it and a lower daily high the day after it\"; the isolated low mirrored; phantom highs and lows from the day's intraday sequence (pp.250-251, p.598)",
            "E|\"an uptrend begins when the last isolated/phantom high in a down market is penetrated on the upside\"; \"everytime prices go thru a T.R. I'll enter the market just a tick beyond the T.R.\", the stop buy or sell order \"a tick above/below the T.R.\" (pp.251-252)",
            "X|\"stays in effect until prices fall below an isolated/or phantom low, whereupon the new downtrend will stay in effect\" (p.251): reverse at the opposite T.R.",
        ],
        notes: NOTE, claim: None },
    ].into_iter().chain(CARDS.iter().map(|c| StrategyDef { id: c.id, name: c.name, group: "Drummond · How to Make Money in Futures", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: c.rules, notes: c.notes, claim: None })).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == ID { return Some(("drtr", "Drummond T.R. stop-and-reverse", "isolated and phantom highs and lows")); }
    CARDS.iter().find(|c| c.id == id).map(|c| (c.id, c.name, "Drummond close and date rules"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "drtr_month_odds" => return Some(vec![p("odds", "Odds, percent of past years", 65., 55., 90., 5.), p("years", "Past years counted (0 = all)", 0., 0., 40., 1.), p("minyears", "Past years needed", 5., 2., 20., 1.)]),
        "drtr_dot_turn" => return Some(vec![p("dots_on", "Profit at the dot this many days on (0 = off)", 0., 0., 3., 1.)]),
        "drtr_two_day_rev" => return Some(vec![p("lookback", "New high or low of this many days", 20., 5., 100., 5.), p("frac", "End of the range (fraction)", 0.25, 0.1, 0.5, 0.05)]),
        "drtr_three_day" => return Some(vec![p("ties", "Count unchanged closes (0/1)", 0., 0., 1., 1.)]),
        "drtr_shrinking" => return Some(vec![p("days", "Days in a row", 3., 2., 6., 1.)]),
        "drtr_vftt_corn" => return Some(vec![p("short", "Sell dates also go short (0/1)", 1., 0., 1., 1.)]),
        "drtr_dates" => return Some(vec![p("more", "Further dated notes (0/1)", 0., 0., 1., 1.), p("table", "Usual low and high months instead (0/1)", 0., 0., 1., 1.)]),
        "drtr_crest" | "drtr_weekdays" | "drtr_congestion" | "drtr_congestion_side" => return Some(vec![]),
        _ => {}
    }
    if id != ID { return None; }
    Some(vec![ParamDef { key: "tick", label: "Ticks beyond the T.R. (1 tick of the market)", def: 1., min: 0., max: 10., step: 1. }])
}

type Sig = Vec<Option<f64>>; // wanted position at each close: Some(+1/-1/0) = change to it, None = keep

/// Holds the wanted position from close to close; a change closes and (if not flat) opens at that close.
fn held(x: &Ctx, from: usize, to: usize, want: &Sig, why: &str) -> Vec<Trade> {
    let mut out = vec![];
    let mut pos: Option<(f64, usize)> = None;
    for t in from..=to {
        let Some(w) = want[t] else { continue };
        if pos.map_or(0., |q| q.0) == w { continue; }
        if let Some((d, e)) = pos.take() { out.push(tr(d, e, x.c[e], t, x.c[t], why, "close", false)); }
        if w != 0. && t < to { pos = Some((w, t)); }
    }
    if let Some((d, e)) = pos { out.push(tr(d, e, x.c[e], to, x.c[to], "open", "close", true)); }
    out
}

fn sign(v: f64) -> f64 { if v > 0. { 1. } else if v < 0. { -1. } else { 0. } }

/// Average of (H+L+C)/3 over three days of (high, low, close). The nine prices are summed and snapped to a millionth
/// before one division, so equal dots (and a close equal to a dot) compare equal: an unchanged dot keeps the direction.
fn dot(days: impl Iterator<Item = (f64, f64, f64)>) -> f64 { (days.map(|(h, l, c)| h + l + c).sum::<f64>() * 1e6).round() / 9e6 }

/// dot[t] = the dot of days t-2..t (NaN before).
fn dots(x: &Ctx) -> Vec<f64> {
    (0..x.c.len()).map(|t| if t < 2 { f64::NAN } else { dot((t - 2..=t).map(|k| (x.h[k], x.l[k], x.c[k]))) }).collect()
}

#[cfg(test)]
#[test]
fn equal_dots_compare_equal() {
    let a = [(0.1, 0.2, 0.3), (0.7, 0.8, 0.9), (1.1, 1.3, 1.7)];
    assert_eq!(dot(a.into_iter()), dot(a.into_iter().rev()));
    assert_eq!(dot([(83.45, 83.45, 83.45); 3].into_iter()), 83.45);
}

/// Congestion bounds after each close (p.150): (high, its day) and (low, its day). A high counts once two
/// lower closes follow it, a low once two higher closes follow; a close beyond one removes it.
fn congestion(x: &Ctx) -> Vec<(Option<(f64, usize)>, Option<(f64, usize)>)> {
    let c = &x.c;
    let (mut hi, mut lo) = (None::<(f64, usize)>, None::<(f64, usize)>);
    (0..c.len()).map(|t| {
        if t >= 2 {
            let k = t - 2;
            hi = hi.filter(|q| c[t] <= q.0);
            lo = lo.filter(|q| c[t] >= q.0);
            if c[k + 1] < c[k] && c[t] < c[k + 1] { hi = Some((x.h[k], k)); }
            if c[k + 1] > c[k] && c[t] > c[k + 1] { lo = Some((x.l[k], k)); }
        }
        (hi, lo)
    }).collect()
}

/// (month, day) windows, long or short, on one market; a window whose end is before its start runs over the new year.
fn windows(id: &str, sym: &str, p: &Params) -> Vec<((u32, u32), (u32, u32), f64)> {
    let on = |k: &str, d: f64| p.get(k).copied().unwrap_or(d) >= 0.5;
    let mut w = vec![];
    if id == "drtr_vftt_corn" {
        w = vec![((3, 1), (5, 20), 1.), ((6, 25), (8, 10), 1.)];
        if on("short", 1.) { w.extend([((5, 20), (6, 25), -1.), ((8, 10), (3, 1), -1.)]); }
    } else if on("table", 0.) {
        // p.559 (pdf 572): first day of the low month to first day of the next usual high month
        let months: &[(u32, u32)] = match sym { "&LE" => &[(11, 4)], "&CC" => &[(9, 12), (3, 5)], "&KC" => &[(4, 1), (11, 1)], "&ZC" => &[(11, 8)], "&CT" => &[(12, 7)], "&HE" => &[(11, 6)],
            "&ZS" => &[(6, 1), (10, 1)], "&ZL" => &[(10, 7)], "&ZM" => &[(12, 4)], "&SB" => &[(3, 9)], "&ZW" => &[(8, 1)], _ => &[] };
        w = months.iter().map(|&(a, b)| ((a, 1), (b, 1), 1.)).collect();
    } else {
        match sym {
            "&CC" => w = vec![((9, 25), (11, 30), 1.), ((3, 15), (5, 15), 1.)],
            "&ZM" => w = vec![((10, 5), (2, 5), 1.)],
            "&ZW" => w = vec![((6, 15), (1, 15), 1.)],
            _ => {}
        }
        if on("more", 0.) {
            match sym {
                "&ZS" => w.push(((2, 15), (4, 15), 1.)),
                "&ZW" => w.push(((10, 1), (12, 1), 1.)),
                "&ZC" => w.push(((10, 1), (11, 1), -1.)),
                "&PL" => w.push(((9, 1), (10, 1), 1.)),
                "&SB" => w.push(((9, 1), (10, 1), -1.)),
                _ => {}
            }
        }
    }
    w
}

/// The wanted position of one of the close and date cards.
fn want(id: &str, x: &Ctx, p: &Params) -> Sig {
    let n = x.c.len();
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let get = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let mut w: Sig = vec![None; n];
    match id {
        "drtr_month_odds" => {
            let ym = |t: usize| -> (i32, usize) { (x.r[t].date[..4].parse().unwrap_or(0), x.r[t].date[5..7].parse().unwrap_or(1)) };
            let (odds, years, min) = (get("odds", 65.) / 100., get("years", 0.) as usize, get("minyears", 5.) as usize);
            let mut hist: Vec<Vec<f64>> = vec![vec![]; 13]; // per calendar month: sign of each past year's change
            let mut prev_end: Option<f64> = None;
            for t in 0..n {
                let (y, m) = ym(t);
                if t + 1 < n && ym(t + 1) == (y, m) { continue; }
                // the calendar tells the last trading day of a month; the last bar of the file counts only when it closes the month
                if t + 1 == n && x.r[t].date[8..].parse().unwrap_or(0) < 28 { continue; }
                if let Some(pe) = prev_end { hist[m].push(sign(c[t] - pe)); }
                prev_end = Some(c[t]);
                let v = &hist[m % 12 + 1];
                let v = if years > 0 && v.len() > years { &v[v.len() - years..] } else { &v[..] };
                let share = |d: f64| v.iter().filter(|&&s| s == d).count() as f64 / v.len() as f64;
                w[t] = Some(if v.len() < min.max(1) { 0. } else if share(1.) >= odds - 1e-9 { 1. } else if share(-1.) >= odds - 1e-9 { -1. } else { 0. });
            }
        }
        "drtr_dot_turn" => {
            let d = dots(x);
            let mut dir = 0.;
            for t in 3..n {
                let s = sign(d[t] - d[t - 1]);
                if s != 0. && s != dir { if dir != 0. { w[t] = Some(s); } dir = s; }
            }
        }
        "drtr_crest" => {
            let d = dots(x);
            let (mut crest, mut trough): (Option<f64>, Option<f64>) = (None, None);
            for t in 4..n {
                // levels known at the close of t-1
                let k = t - 2;
                if k >= 3 && d[k] > d[k - 1] && d[k] > d[k + 1] { crest = Some(d[k]); }
                if k >= 3 && d[k] < d[k - 1] && d[k] < d[k + 1] { trough = Some(d[k]); }
                let up = crest.filter(|&v| c[t - 1] < v && h[t] >= v).and_then(|v| if c[t] > v { Some(1.) } else if c[t] < v { Some(-1.) } else { None });
                let dn = trough.filter(|&v| c[t - 1] > v && l[t] <= v).and_then(|v| if c[t] < v { Some(-1.) } else if c[t] > v { Some(1.) } else { None });
                w[t] = match (up, dn) { (Some(a), Some(b)) if a != b => None, (a, b) => a.or(b) };
            }
        }
        "drtr_two_day_rev" => {
            let (len, f) = (get("lookback", 20.) as usize, get("frac", 0.25));
            for t in len.max(1) + 1..n {
                let k = t - 1;
                let (r1, r2) = (h[k] - l[k], h[t] - l[t]);
                if r1 <= 0. || r2 <= 0. { continue; }
                let top = h[k] > h[k - len..k].iter().cloned().fold(f64::MIN, f64::max) && c[k] >= h[k] - f * r1 && h[t] >= h[k] - f * r1 && c[t] <= l[t] + f * r2;
                let bot = l[k] < l[k - len..k].iter().cloned().fold(f64::MAX, f64::min) && c[k] <= l[k] + f * r1 && l[t] <= l[k] + f * r1 && c[t] >= h[t] - f * r2;
                if top != bot { w[t] = Some(if top { -1. } else { 1. }); }
            }
        }
        "drtr_three_day" => {
            let ties = get("ties", 0.) >= 0.5;
            let up = |k: usize, d: f64| if ties { d * (c[k] - c[k - 1]) >= 0. } else { d * (c[k] - c[k - 1]) > 0. };
            for t in 4..n {
                // out at the next close
                w[t] = Some(0.);
                for d in [1., -1.] {
                    if (t - 2..=t).all(|k| up(k, d)) && !up(t - 3, d) { w[t] = Some(-d); }
                }
            }
        }
        "drtr_weekdays" => {
            // the position set at the close of t is for day t+1, whose weekday the calendar gives
            for t in 1..n {
                let next = x.r.get(t + 1).map(|r| (crate::day_number(&r.date) + 3).rem_euclid(7)); // Monday = 0
                let s = sign(c[t] - c[t - 1]);
                w[t] = next.map(|wd| match wd { 0 | 2 => s, 1 | 3 => -s, _ => 0. });
            }
        }
        "drtr_shrinking" => {
            let len = get("days", 3.).max(2.) as usize;
            for t in len..n {
                for d in [1., -1.] {
                    let mv = |k: usize| d * (c[k] - c[k - 1]);
                    if (t + 1 - len..=t).all(|k| mv(k) > 0.) && (t + 2 - len..=t).all(|k| mv(k) < mv(k - 1)) { w[t] = Some(-d); }
                }
            }
        }
        "drtr_congestion" | "drtr_congestion_side" => {
            let d = dots(x);
            let bounds = congestion(x);
            for t in 3..n {
                if id == "drtr_congestion" {
                    // out at the next close unless a new signal
                    w[t] = Some(0.);
                    if bounds[t].0.is_some() && bounds[t].1.is_some() {
                        if c[t] > c[t - 1] && c[t - 1] > c[t - 2] { w[t] = Some(-1.); }
                        if c[t] < c[t - 1] && c[t - 1] < c[t - 2] { w[t] = Some(1.); }
                    }
                    continue;
                }
                let (Some((hv, hk)), Some((lv, lk))) = bounds[t - 1] else { continue };
                let days: Vec<usize> = (hk.min(lk).max(2)..t).collect();
                let count = |s: f64| days.iter().filter(|&&k| sign(c[k] - d[k]) == s).count() * 2 > days.len();
                if c[t] > hv && count(1.) { w[t] = Some(1.); }
                if c[t] < lv && count(-1.) { w[t] = Some(-1.); }
            }
        }
        "drtr_vftt_corn" | "drtr_dates" => {
            let sym = x.r[0].ticker.split("(Norgate ").nth(1).map_or("", |s| s.trim_end_matches(')'));
            let wins = windows(id, sym, p);
            // position on a calendar day; the first bar on or after a date takes it
            for t in 0..n {
                let md: (u32, u32) = (x.r[t].date[5..7].parse().unwrap_or(1), x.r[t].date[8..].parse().unwrap_or(1));
                let inside = |a: (u32, u32), b: (u32, u32)| if a < b { md >= a && md < b } else { md >= a || md < b };
                w[t] = Some(wins.iter().find(|v| inside(v.0, v.1)).map_or(0., |v| v.2));
            }
        }
        _ => {}
    }
    w
}

/// Dot turn with the profit option: after an entry, out when price reaches the dot `on` days on (line through the last two dots).
fn dots_on(x: &Ctx, from: usize, to: usize, want: &Sig, on: f64) -> Vec<Trade> {
    let d = dots(x);
    let mut out = vec![];
    let mut pos: Option<(f64, usize)> = None;
    for t in from..=to {
        if let Some((dir, e)) = pos {
            let target = d[t - 1] + on * (d[t - 1] - d[t - 2]);
            let hit = dir * (target - x.c[e]) > 0. && if dir > 0. { x.h[t] >= target } else { x.l[t] <= target };
            if hit {
                let px = if dir > 0. { x.o[t].max(target) } else { x.o[t].min(target) };
                out.push(tr(dir, e, x.c[e], t, px, "dots on", "close", false));
                pos = None;
            }
        }
        let Some(w) = want[t] else { continue };
        if let Some((dir, e)) = pos.take() { out.push(tr(dir, e, x.c[e], t, x.c[t], "Dot turned", "close", false)); }
        if t < to { pos = Some((w, t)); }
    }
    if let Some((dir, e)) = pos { out.push(tr(dir, e, x.c[e], to, x.c[to], "open", "close", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if CARDS.iter().any(|c| c.id == id) {
        let w = want(id, x, p);
        let on = p.get("dots_on").copied().unwrap_or(0.);
        if id == "drtr_dot_turn" && on >= 1. { return Some(dots_on(x, from, to, &w, on)); }
        let why = match id { "drtr_month_odds" => "Month over", "drtr_three_day" | "drtr_congestion" => "Next close", "drtr_weekdays" => "Day over", "drtr_vftt_corn" | "drtr_dates" => "Date", _ => "Opposite signal" };
        // date and calendar cards hold their state from the first bar; signal cards wait for a signal
        return Some(held(x, from, to, &w, why));
    }
    if id != ID { return None; }
    let mk = crate::futures::MARKETS.iter().find(|m| crate::futures::ticker(m) == x.r[0].ticker.as_str());
    let tk = mk.map(|m| m.tick).unwrap_or(0.0) * p.get("tick").copied().unwrap_or(1.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let (mut tr_hi, mut tr_lo): (Option<f64>, Option<f64>) = (None, None); // most recent known T.R. high and low
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry price
    let push = |out: &mut Vec<Trade>, d: f64, e: usize, px: f64, t: usize, f: f64| out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: f, reason: "opposite T.R.".into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
    for t in 2..=to {
        // orders from the state at the close of t-1: up to two fills in the bar (a reversal and the reversal back)
        for _ in 0..2 {
            let buy = tr_hi.map(|v| v + tk); let sell = tr_lo.map(|v| v - tk);
            let long_ok = pos.map_or(true, |q| q.0 < 0.);
            let short_ok = pos.map_or(true, |q| q.0 > 0.);
            let hit_b = long_ok && buy.map_or(false, |b| h[t] >= b);
            let hit_s = short_ok && sell.map_or(false, |s| l[t] <= s);
            // both reached in one bar while flat or reversing: the one nearer the open first
            let take_buy = match (hit_b, hit_s) { (true, true) => crate::intraday_ep6::open_side(o[t], o[t] + (buy.unwrap() - o[t]).abs(), o[t] - (o[t] - sell.unwrap()).abs()) != std::cmp::Ordering::Greater, (b, _) => b }; // equal distances: buy (R4 #974)
            if !hit_b && !hit_s { break; }
            let (d, lvl) = if take_buy { (1., buy.unwrap()) } else { (-1., sell.unwrap()) };
            let px = if d > 0. { o[t].max(lvl) } else { o[t].min(lvl) };
            if let Some((pd, e, ppx)) = pos { if pd != d { push(&mut out, pd, e, ppx, t, px); pos = None; } }
            pos = Some((d, t, px));
        }
        // the close: T.R.s completed by bar t (the pivot day is t-1)
        let d = t - 1;
        let iso_h = h[d] > h[d - 1] && h[d] > h[t];
        let iso_l = l[d] < l[d - 1] && l[d] < l[t];
        if iso_h || (l[d] < l[d - 1] && l[d] < l[t]) { tr_hi = Some(h[d]); }
        if iso_l || (h[d] > h[d - 1] && h[d] > h[t]) { tr_lo = Some(l[d]); }
    }
    if let Some((d, e, px)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    out.retain(|q| q.legs[0].i >= from);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> { b.iter().enumerate().map(|(i, &(o, h, l, c))| crate::Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1e6) }).collect() }
    #[test]
    fn long_through_an_isolated_high_then_reverse_through_the_phantom_low() {
        // bar 2 is an isolated high (12 above 11 and 11.5): the T.R. high 12 is known from bar 4, bar 4 trades to 12.5 and buys at 12 (tick 0 on an unknown market).
        // Bar 4 is itself an isolated high (12.5 above 11.5 and 12.2) whose low 11.2 is not isolated: a phantom low, so the sell stop is 11.2 and bar 6 opens through it at 10.8, reversing short there.
        let r = rows(&[(10., 11., 9.5, 10.5), (10.5, 11., 10., 10.8), (10.8, 12., 10.5, 11.5), (11.2, 11.5, 10.8, 11.),
            (11.4, 12.5, 11.2, 12.4), (12., 12.2, 11., 11.), (10.8, 11., 10., 10.5), (10.6, 11., 10.2, 10.8), (10.5, 10.9, 9.5, 9.8), (9.8, 10., 9.4, 9.6)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 4, 12.));
        assert_eq!((t[0].exit_i, t[0].exit_px), (6, 10.8));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px), (-1., 6, 10.8));
    }

    #[test]
    fn three_up_sells_the_third_close_and_covers_the_next() {
        let r = rows(&[(10., 10., 10., 10.), (10., 10., 10., 10.), (11., 11., 11., 11.), (12., 12., 12., 12.), (13., 13., 13., 13.), (14., 14., 14., 14.), (14., 14., 14., 14.)]);
        let t = run("drtr_three_day", &Ctx::new(&r, &r, &[]), 0, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (-1., 4, 5));
    }

    #[test]
    fn shrinking_declines_buy_and_corn_dates_turn() {
        let r = rows(&[(20., 20., 20., 20.), (17., 17., 17., 17.), (15., 15., 15., 15.), (14., 14., 14., 14.), (15., 15., 15., 15.)]);
        let t = run("drtr_shrinking", &Ctx::new(&r, &r, &[]), 0, 4, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i), (1., 3));
        assert_eq!(windows("drtr_vftt_corn", "&ZC", &Params::new()).len(), 4);
        assert_eq!(windows("drtr_dates", "&ZC", &Params::new()).len(), 0);
    }

    #[test]
    fn equal_distances_to_both_stops_take_the_buy() {
        // one pivot gives T.R. high 1.3 and low 1.1; bar 3 opens at 1.2 and reaches both (1.3 - 1.2 > 1.2 - 1.1 as raw floats)
        let r = rows(&[(1.2, 1.25, 1.15, 1.2), (1.2, 1.3, 1.1, 1.2), (1.2, 1.25, 1.15, 1.2), (1.2, 1.35, 1.05, 1.2)]);
        let t = run(ID, &Ctx::new(&r, &r, &[]), 0, 3, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 3, 1.3));
    }
    #[test]
    fn congestion_needs_two_closes_the_other_way_and_drops_on_a_break() {
        // (open, high, low, close): a high day, two lower closes, a low day, two higher closes, then a close above the high
        let r = rows(&[(10., 12., 9., 11.), (10., 11., 9., 10.), (10., 10., 8., 9.), (9., 11., 9., 10.), (10., 11., 10., 10.5), (11., 14., 11., 13.)]);
        let x = Ctx::new(&r, &r, &[]);
        let b = congestion(&x);
        assert_eq!((b[2].0, b[4].1), (Some((12., 0)), Some((8., 2))));
        assert_eq!(b[5].0, None);
    }
}
