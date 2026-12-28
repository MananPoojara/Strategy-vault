//! Lawrence G. McMillan, "McMillan on Options" (2nd ed., Wiley 2004), Ch.5 Trading Systems and Strategies, "Other Seasonal Tendencies":
//! the late-October buy point (Table 5.7) and the late-January buy point (Tables 5.8 and 5.9). Book id `mcmop`. Lane K1 (20 Dec 2026, ledger D016961).
//! Printed pages: late October pp.434-436 (pdf p.457-459), late January pp.436-439. The book S&P 500 cash index is the vault SPX (index rule, SPX only).
//! Independent check: authors/conv-1123/K1/mcmop/mcmop_ref.py (plain Python csv/datetime, written from the book text).
//! Lane K2 (28 Dec 2026, R4 #1021): Arms Index averages, VXO spike peak, the autumn correction and three intermarket spreads (crate::spread).
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "mcmop";
const IDS: [&str; 3] = ["mcmop_oct27", "mcmop_jan_d5", "mcmop_jan_d4"];

const NOTE_OCT: &str = "[Adapted: 1 unstated detail] Printed (p.434): buy the S&P at the close on October 27 and sell at the close on November 2 (Table 5.7, S&P cash index 1978-2003, average +11.95 points, 1.84%); 'if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27. However, if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after'. A Friday November 1 exit reproduces the printed 1985 (+4.01 vs +4.00) and 1991 (+7.12 exact) results, so the printed table seems to have used a Friday exit, but the text says Monday after a weekend, and the card keeps the text rule (October 27 to November 2); 2003 and 1984 (+2.20 vs +2.13) stay unexplained. A weekday exchange holiday on either date is not covered by the weekend sentence: the entry moves to the last trading day on or before October 27 and the exit to the first trading day on or after November 2 (same direction as the printed weekend rule). The optional trailing stop and partial profit at three points ('I would use a trailing stop ... you might want to take partial profits', p.435) are advice, not part of Table 5.7, and are not coded. Book: S&P cash index and futures; SPY and the India index are a labelled application of the same dates.";
const NOTE_JAN: &str = "[Adapted: 1 unstated detail] Printed (p.436): 'buy \"the market\" on the eighteenth trading day of January, and sell your position out at the close of trading, five days later'. Table 5.8 lists the SPX buy level (the 18th trading day's close, 2004: 1128.4 on January 28) and the level five days later (1126.5 on February 4, the fifth trading day after the buy), 1986-2004. Fills on the closes. Unstated: which bar counts as the 18th trading day when the data calendar differs from the book's (the vault SPX January calendar has bars on closed days 1984-01-02 and 1986-01-01 and lacks 1995-01-19/20; the card counts the bars it is given and the data is not edited). The author's later advice (p.438) to use options and exit after day 4 is the separate card mcmop_jan_d4 (Table 5.9, 1999-2004). Run on the SPX close.";

const TRIN: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const VXO: &[&str] = &["VXO_OHLC.Close", "VXO_OHLC.High"];
const BREADTH: &[&str] = &["NYSE_ADV", "NYSE_DECL"];
const SPREADS: [&str; 3] = ["mcmop_xau_gold", "mcmop_xoi_crude", "mcmop_uty_bond"];
pub const POLICY_BASIS: &str = "McMillan on Options ch.5 'Intermarket Spreads' (pdf pp.434-445): a sector index against its futures market; the vault runs both legs on the S&P 500 calendar as a spread account (declared adaptation, R4 #340), UNVERIFIED";
pub fn is_spread(id: &str) -> bool { SPREADS.contains(&id) }

/// Cards added by R4 #1021: (id, name, group, direction, series, rules, note).
type New = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static [&'static str], &'static str);
const NEW: &[New] = &[
    ("mcmop_arms10", "McMillan Arms Index, 10-day average: buy above 1.20, sell below 0.80", "Ch.4 The Predictive Power of Options · Moving averages", "Long/Short", TRIN,
        &["F|Arms Index = (advances x declining volume) / (declines x advancing volume), 10-day average (pdf p.365)", "E|\"1.20 is oversold for the 10-day Arms Index, while 0.80 is overbought\" (pdf p.365): long when the average is above 1.20, short when below 0.80", "X|No exit is printed: held until the opposite signal (p.hold = a fixed number of days)"],
        "[3 unstated choices, UNVERIFIED] (1) the signal is the average being beyond the level (p.entry = 1: the close that comes back inside); (2) held until the opposite signal; (3) traded on the chosen index, long and short. Breadth is known after the close: next-open fills. The average uses the days that have all four NYSE figures. No result is printed."),
    ("mcmop_arms_peak", "McMillan longer Arms Index average: buy when it peaks, sell when it bottoms", "Ch.4 The Predictive Power of Options · Moving averages", "Long/Short", TRIN,
        &["F|\"I prefer to define a local maximum or minimum as a point, usually on the 21-day moving average, that is not exceeded for 10 trading days\" (pdf p.371)", "E|\"when the longer-term Arms Index moving averages peak, a market buy signal is at hand; when they bottom out, a market sell signal is generated\" (pdf pp.365-366)", "X|Stop and reverse"],
        "[2 unstated choices, UNVERIFIED] (1) a peak is the highest value of the 10 days before it and is not exceeded in the 10 days after it (the signal comes on the 10th day, next-open fill); a bottom likewise; (2) traded on the chosen index, long and short, until the opposite signal. 21 days is the book's usual length, 50 the other printed one. The book's probability forecast of the peak (pdf pp.368-372) is not coded. No result is printed."),
    ("mcmop_vxo_spike", "McMillan volatility spike peak: buy the market when VXO peaks in a falling market", "Ch.4 The Predictive Power of Options · Implied volatility", "Long", VXO,
        &["F|\"the spike peaks in VIX ... are buy signals, when accompanied by a rapidly declining market\" (pdf p.295)", "E|Buy after VXO has spiked and turned down (pdf pp.297-299)", "X|No exit is printed: held 20 days"],
        "[4 unstated choices, UNVERIFIED] (1) spike: VXO's high at least 1.2 times the average close of the 20 days before; (2) falling market: the index closes below its close 10 days earlier on the spike day; (3) peak: the first VXO close below the previous close, within 10 days of the spike (next-open fill); (4) exit after 20 days. The book's VIX is the OEX index now called VXO (held 1986 to 2021); it trades OEX, here the chosen index. No result is printed."),
    ("mcmop_autumn", "McMillan autumn correction: short on the breadth oscillator's sell signal between Labor Day and mid-October", "Ch.5 Trading Systems and Strategies · Other Seasonal Tendencies", "Short", BREADTH,
        &["F|Breadth oscillator M = 0.9 M + 0.1 (NYSE advances - declines), alert at 200, signal at 180 (pdf pp.389-390)", "E|Short on its sell signal in the window from Labor Day to mid-October (pdf pp.453-456)", "X|Cover on its buy signal"],
        "[3 unstated choices, UNVERIFIED] (1) the window runs from Labor Day to 15 October; (2) the oscillator alone decides, the put-call ratio series not being held; (3) a new sell signal in the same window is taken after a cover. The book trades SPX/OEX options; here the index, next-open fills."),
    ("mcmop_xau_gold", "McMillan gold stocks against gold: sell XAU and buy gold above 30 percent, the reverse below 25 percent", "Ch.5 Trading Systems and Strategies · Intermarket Spreads", "Long/Short", &["XAU_INDEX"],
        &["F|Ratio = XAU index / gold futures price, in percent (pdf pp.434-437)", "E|\"The peaks are most significant above 30 percent and the valleys below 25 percent\" (pdf p.437): short XAU, long gold above 30; long XAU, short gold below 25", "X|The example closes as the ratio falls back toward 28 (pdf p.434)", "A|Legs sized by the printed quotient: price x unit x 20-day volatility (pdf pp.435-436)"],
        "[3 unstated choices + declared adaptation (R4 #340), UNVERIFIED] (1) entry on the first close beyond the level (p.entry = 1: the close that comes back inside); (2) exit when the ratio is back at 27.5, between the two levels, or on the opposite signal; (3) XAU gets one unit of money and gold the volatility ratio (p.size = 1: equal money). The XAU index stands for its options; gold is the back-adjusted COMEX future, the ratio uses its quoted price. Since 2008 the ratio has mostly stayed far below 25, so the card then holds long XAU for years."),
    ("mcmop_xoi_crude", "McMillan oil stocks against crude oil: buy XOI and sell crude when the ratio comes down to 150", "Ch.5 Trading Systems and Strategies · Intermarket Spreads", "Long", &["XOI_INDEX"],
        &["F|Ratio = XOI index / crude oil futures price, on the chart's scale (x 10; pdf pp.438-442)", "E|\"the 150 level appears to be a tradeable spot\" (pdf p.441): buy XOI, sell crude", "X|No exit is printed: held 63 days (options of three or four months)"],
        "[3 unstated choices + declared adaptation (R4 #340), UNVERIFIED] (1) entry on the first close at or below 150; (2) exit after 63 days (p.exit = 1: when the ratio reaches 190, the printed example's 19.1); (3) XOI gets one unit of money and crude the 20-day volatility ratio (p.size = 1: equal money). The level was read off the book's 1992-2003 chart, so results before 2004 are hindsight. Crude is the back-adjusted future, the ratio uses its quoted price."),
    ("mcmop_uty_bond", "McMillan utility stocks against T-bonds: trade the ratio back from an old extreme", "Ch.5 Trading Systems and Strategies · Intermarket Spreads", "Long/Short", &["PHLX_UTILITY"],
        &["F|Ratio = PHLX Utility index / 30-year T-bond futures price (pdf pp.442-443)", "E|\"establish the spread at extremes in the ratio\" (pdf p.444): at an old low buy the utilities and sell bonds, at an old high the reverse", "X|\"if it blasts on through the old level, then you should probably stop yourself out\" (pdf p.444), \"perhaps at 2.5 or 2.4\" below a low near 2.6 (pdf p.445)"],
        "[4 unstated choices + declared adaptation (R4 #340), UNVERIFIED; the book calls this pair less consistent than the others] (1) old extreme: lowest / highest ratio of the 2520 days before (ten years, pdf p.444); (2) entry on the first close at or beyond it, not already past the stop; (3) exit when the ratio is back at the middle of that range as it stood at entry; (4) utilities get one unit of money and bonds the 20-day volatility ratio (p.size = 1: equal money). The stop is the printed 2.5 against 2.6 (3.8 percent beyond the old extreme), on closes. The index stands for its options; bonds are the back-adjusted future, the ratio uses its quoted price."),
];

fn weekday(y: i32, m: u32, d: u32) -> u32 { // 0 = Sunday (Sakamoto)
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + t[m as usize - 1] + d as i32) % 7) as u32
}
fn labor_day(y: i32) -> u32 { (1..=7).find(|&d| weekday(y, 9, d) == 1).unwrap_or(1) }

/// One position at a time on the traded series. `step(t, (open direction, entry bar))` is read at the close of t and says
/// whether to leave and which direction to enter; both fill at the next open. A signal for the other side reverses.
fn walk(x: &Ctx, from: usize, to: usize, mut step: impl FnMut(usize, Option<(f64, usize)>) -> (bool, f64)) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for t in 0..to {
        let (leave, want) = step(t, cur.as_ref().map(|c| (c.dir, c.legs[0].i)));
        if t < from { continue; }
        let f = t + 1;
        if cur.as_ref().is_some_and(|c| leave || (want != 0.0 && want != c.dir)) {
            out.push(finish(cur.take().unwrap(), f, x.o[f], t, "Exit at the open"));
        }
        if want != 0.0 && cur.is_none() { cur = Some(new_trade(want, f, x.o[f], "open", t)); }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// The average of the last n values that exist (R4 #933), on the bars that have one.
fn average(v: &[f64], n: usize) -> Vec<f64> {
    let mut seen: Vec<f64> = vec![];
    v.iter().map(|&a| {
        if !a.is_finite() { return f64::NAN; }
        seen.push(a);
        if seen.len() < n { f64::NAN } else { seen[seen.len() - n..].iter().sum::<f64>() / n as f64 }
    }).collect()
}

fn signals(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    match id {
        "mcmop_arms10" | "mcmop_arms_peak" => {
            let [Some(a), Some(d), Some(av), Some(dv)] = [0, 1, 2, 3].map(|k| x.series(TRIN[k])) else { return vec![] };
            let trin: Vec<f64> = (0..x.c.len()).map(|i| { let v = a[i] * dv[i] / (d[i] * av[i]); if v.is_finite() && v > 0.0 { v } else { f64::NAN } }).collect();
            if id == "mcmop_arms10" {
                let m = average(&trin, g("n", 10.) as usize);
                let (hi, lo, turn, hold) = (g("buy", 1.2), g("sell", 0.8), g("entry", 0.) == 1.0, g("hold", 0.) as usize);
                walk(x, from, to, |t, cur| {
                    let prev = if t > 0 { m[t - 1] } else { f64::NAN };
                    let want = if (!turn && m[t] > hi) || (turn && prev > hi && m[t] <= hi) { 1.0 } else if (!turn && m[t] < lo) || (turn && prev < lo && m[t] >= lo) { -1.0 } else { 0.0 };
                    let leave = hold > 0 && cur.is_some_and(|(_, e)| t + 1 >= e + hold);
                    (leave, if leave { 0.0 } else { want })
                })
            } else {
                let m = average(&trin, g("n", 21.) as usize);
                let wait = g("wait", 10.) as usize;
                // the bars that have a value, so "10 days" counts days with breadth
                let have: Vec<usize> = (0..m.len()).filter(|&i| m[i].is_finite()).collect();
                let mut want = vec![0.0; m.len()];
                for k in 2 * wait..have.len() {
                    let mid = m[have[k - wait]];
                    let others = || (k - 2 * wait..=k).filter(move |&j| j != k - wait);
                    if others().all(|j| m[have[j]] < mid) { want[have[k]] = 1.0; } else if others().all(|j| m[have[j]] > mid) { want[have[k]] = -1.0; }
                }
                walk(x, from, to, |t, _| (false, want[t]))
            }
        }
        "mcmop_vxo_spike" => {
            let (Some(c), Some(h)) = (x.series(VXO[0]), x.series(VXO[1])) else { return vec![] };
            let (size, fall, hold) = (g("size", 1.2), g("fall", 10.) as usize, g("hold", 20.) as usize);
            let mut armed: Option<usize> = None;
            walk(x, from, to, |t, cur| {
                let leave = cur.is_some_and(|(_, e)| t + 1 >= e + hold);
                if t < 20.max(fall) { return (leave, 0.0); }
                let base = c[t - 20..t].iter().sum::<f64>() / 20.0;
                if h[t] >= size * base && x.c[t] < x.c[t - fall] { armed = Some(t); }
                let buy = armed.is_some_and(|a| t - a <= 10 && c[t] < c[t - 1]);
                if buy { armed = None; }
                (leave, if buy && cur.is_none() { 1.0 } else { 0.0 })
            })
        }
        _ => {
            let (Some(adv), Some(dec)) = (x.series(BREADTH[0]), x.series(BREADTH[1])) else { return vec![] };
            let mut turn = vec![(false, false); x.c.len()];
            for (t, _, sell, buy) in crate::books::mcnyo::turns(adv, dec, 0.1, 200., 180., to) { turn[t] = (sell, buy); }
            let (start, end, again) = (g("start", 0.) as i64, g("end", 15.) as u32, g("again", 1.) == 1.0);
            let mut taken = 0;
            walk(x, from, to, |t, cur| {
                let (m, d) = md(&x.r[t].date);
                let y: i32 = x.r[t].date[0..4].parse().unwrap_or(0);
                let window = (m == 9 && i64::from(d) >= i64::from(labor_day(y)) + start) || (m == 10 && d <= end);
                let short = turn[t].0 && window && cur.is_none() && (again || taken != y) && t >= from;
                if short { taken = y; }
                (turn[t].1 && cur.is_some(), if short { -1.0 } else { 0.0 })
            })
        }
    }
}

/// 20-day volatility of daily returns ending at joint day k; `base` = the price the change is a fraction of.
fn vol(px: &[f64], base: &[f64], j: &[usize], k: usize) -> f64 {
    if k < 20 { return f64::NAN; }
    let r: Vec<f64> = (k - 19..=k).map(|i| (px[j[i]] - px[j[i - 1]]) / base[j[i - 1]]).collect();
    let m = r.iter().sum::<f64>() / 20.0;
    (r.iter().map(|v| (v - m).powi(2)).sum::<f64>() / 19.0).sqrt()
}

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    SPREADS.contains(&id).then(|| pair(id, x, from, to, p))
}

fn pair(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map_or(true, |r| r.ticker != "SPX" && r.ticker != crate::futures::SPX_TICKER) { return Err("not_testable: the intermarket spread runs only in the S&P 500 context".into()); }
    let (series, sym, scale) = match id { "mcmop_xau_gold" => ("XAU_INDEX", "&GC", 100.0), "mcmop_xoi_crude" => ("XOI_INDEX", "&CL", 10.0), _ => ("PHLX_UTILITY", "&ZB", 1.0) };
    let a = x.series(series).ok_or_else(|| format!("needs_data: the {series} index is not loaded"))?;
    let (Some(rows), Some(quoted)) = (crate::futures::rows(sym), crate::futures::quoted_close(sym)) else { return Err(format!("needs_data: the {sym} futures are not loaded")) };
    let adj: std::collections::BTreeMap<&str, f64> = rows.iter().map(|r| (r.date.as_str(), r.close)).collect();
    let b: Vec<f64> = x.r.iter().map(|r| adj.get(r.date.as_str()).copied().unwrap_or(f64::NAN)).collect();
    let q: Vec<f64> = x.r.iter().map(|r| quoted.get(&r.date).copied().filter(|v| *v > 0.0).unwrap_or(f64::NAN)).collect();
    let j: Vec<usize> = spread::joint(&[a, &b, &q]).into_iter().filter(|&i| i <= to).collect();
    let ratio: Vec<f64> = j.iter().map(|&i| scale * a[i] / q[i]).collect();
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (turn, equal) = (g("entry", 0.) == 1.0, g("size", 0.) == 1.0);
    let look = g("look", 2520.) as usize;
    // (direction: +1 = long the index, short the future; joint entry day; leg size of the future; exit level; stop level)
    let mut cur: Option<(f64, usize, f64, f64, f64)> = None;
    let mut out = vec![];
    let mut close = |c: (f64, usize, f64, f64, f64), k: usize, open: bool| {
        let (dir, e, n, _, _) = c;
        let (i, o) = (j[e], j[k]);
        let legs = [Leg { qty: 1.0 / a[i], px: a, base: a, mult: 1.0 }, Leg { qty: -n / q[i], px: &b, base: &q, mult: 1.0 }];
        let side = if dir > 0.0 { "long" } else { "short" };
        if let Some(pos) = spread::position(&legs, dir, i, o, format!("{side} {series} against {sym}, ratio {:.2} at entry, {:.2} at {}", ratio[e], ratio[k], x.r[o].date), open) { out.push(pos); }
    };
    for k in 1..j.len() {
        let (r, prev) = (ratio[k], ratio[k - 1]);
        let (mut want, mut level, mut stop) = (0.0, f64::NAN, f64::NAN);
        match id {
            "mcmop_xau_gold" => {
                let (hi, lo) = (g("high", 30.), g("low", 25.));
                if (!turn && r > hi && prev <= hi) || (turn && prev > hi && r <= hi) { (want, level) = (-1.0, (hi + lo) / 2.0); }
                if (!turn && r < lo && prev >= lo) || (turn && prev < lo && r >= lo) { (want, level) = (1.0, (hi + lo) / 2.0); }
            }
            "mcmop_xoi_crude" => {
                let lo = g("low", 150.);
                if r <= lo && prev > lo { want = 1.0; }
            }
            _ => if k > look {
                let range = |end: usize| ratio[end - look..end].iter().fold((f64::MAX, f64::MIN), |m, &v| (m.0.min(v), m.1.max(v)));
                let ((l, h), (lp, hp)) = (range(k), range(k - 1));
                let s = 1.0 - 2.5 / 2.6;
                if r <= l && prev > lp && r >= l * (1.0 - s) { (want, level, stop) = (1.0, (l + h) / 2.0, l * (1.0 - s)); }
                if r >= h && prev < hp && r <= h * (1.0 + s) { (want, level, stop) = (-1.0, (l + h) / 2.0, h * (1.0 + s)); }
            }
        }
        if j[k] < from { continue; }
        if let Some(c) = cur {
            let (dir, e, _, level, stop) = c;
            let done = match id {
                "mcmop_xau_gold" => (dir > 0.0 && r >= level) || (dir < 0.0 && r <= level) || (want != 0.0 && want != dir),
                "mcmop_xoi_crude" => if g("exit", 0.) == 1.0 { r >= g("target", 190.) } else { k >= e + g("hold", 63.) as usize },
                _ => (dir > 0.0 && (r >= level || r < stop)) || (dir < 0.0 && (r <= level || r > stop)),
            };
            if done { close(c, k, false); cur = None; }
        }
        if cur.is_none() && want != 0.0 {
            let n = if equal { 1.0 } else { vol(a, a, &j, k) / vol(&b, &q, &j, k) };
            if n.is_finite() && n > 0.0 { cur = Some((want, k, n, level, stop)); }
        }
    }
    // R4 #929: a position entered on or before `to` is reported open
    if let Some(c) = cur { close(c, j.len() - 1, true); }
    Ok(out)
}

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Ch.5 Trading Systems and Strategies · Other Seasonal Tendencies", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    let mut all = vec![
        d(IDS[0], "S&P late-October buy point: long the close of October 27, sell the close of November 2", &[
            "E|\"if you buy the S&P futures on the close of trading on October 27 and sell them on November 2\" (p.434); \"if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27\" (p.434)",
            "X|\"if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after that weekend\" (p.434): exit on the close"], NOTE_OCT),
        d(IDS[1], "S&P late-January buy point: long the close of the 18th trading day of January, sell five days later", &[
            "E|\"buy 'the market' on the eighteenth trading day of January\" (p.436): buy on that day's close",
            "X|\"sell your position out at the close of trading, five days later\" (p.436; Table 5.8 'Five Days Later'): exit on the close of the 5th trading day after the buy"], NOTE_JAN),
        d(IDS[2], "S&P late-January buy point, preferred version: exit at the end of day 4", &[
            "E|\"buy 'the market' on the eighteenth trading day of January\" (p.436): buy on that day's close",
            "X|\"the preferred system is now to be adjusted to exit after four days\" (p.439; Table 5.9 'Result at End of Day 4'): exit on the close of the 4th trading day after the buy"], NOTE_JAN),
    ];
    all.extend(NEW.iter().map(|&(id, name, group, dir, series, rules, notes)| StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: series, book: BOOK, rules, notes, claim: None }));
    all
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "mcmop_oct27" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late October (Oct 27 - Nov 2)")),
        "mcmop_jan_d5" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 5")),
        "mcmop_jan_d4" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 4")),
        "mcmop_arms10" => Some(("mcmop_arms", "McMillan on Options: Arms Index averages", "10-day, fixed levels")),
        "mcmop_arms_peak" => Some(("mcmop_arms", "McMillan on Options: Arms Index averages", "Longer average, peaks and bottoms")),
        "mcmop_vxo_spike" => Some(("mcmop_vxo_spike", "McMillan on Options: volatility spike peak", "VXO")),
        "mcmop_autumn" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Autumn correction (short)")),
        "mcmop_xau_gold" => Some(("mcmop_spread", "McMillan on Options: intermarket spreads", "XAU against gold")),
        "mcmop_xoi_crude" => Some(("mcmop_spread", "McMillan on Options: intermarket spreads", "XOI against crude oil")),
        "mcmop_uty_bond" => Some(("mcmop_spread", "McMillan on Options: intermarket spreads", "Utilities against T-bonds")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let entry = || p("entry", "Entry: 0 = first close beyond the level, 1 = close back inside", 0., 0., 1., 1.);
    let size = || p("size", "Leg sizes: 0 = volatility ratio, 1 = equal money", 0., 0., 1., 1.);
    Some(match id {
        "mcmop_arms10" => vec![p("n", "Average days (printed 10)", 10., 5., 30., 1.), p("buy", "Buy above (printed 1.20)", 1.2, 1.0, 1.6, 0.05), p("sell", "Sell below (printed 0.80)", 0.8, 0.5, 1.0, 0.05), entry(), p("hold", "Exit after days (0 = opposite signal)", 0., 0., 100., 1.)],
        "mcmop_arms_peak" => vec![p("n", "Average days (21 usual, 50 printed)", 21., 10., 100., 1.), p("wait", "Days not exceeded (printed 10)", 10., 3., 20., 1.)],
        "mcmop_vxo_spike" => vec![p("size", "Spike: high over the 20-day average close, times", 1.2, 1.05, 2.0, 0.05), p("fall", "Falling market: days looked back", 10., 3., 40., 1.), p("hold", "Days held", 20., 5., 100., 1.)],
        "mcmop_autumn" => vec![p("start", "Window starts, days after Labor Day", 0., -7., 14., 1.), p("end", "Window ends, day of October", 15., 1., 31., 1.), p("again", "Re-entry in the same window (1 = yes)", 1., 0., 1., 1.)],
        "mcmop_xau_gold" => vec![p("high", "Sell XAU above (printed 30)", 30., 15., 45., 1.), p("low", "Buy XAU below (printed 25)", 25., 5., 30., 1.), entry(), size()],
        "mcmop_xoi_crude" => vec![p("low", "Buy at or below (printed 150)", 150., 80., 250., 5.), p("exit", "Exit: 0 = after days, 1 = at the target ratio", 0., 0., 1., 1.), p("hold", "Days held", 63., 10., 250., 1.), p("target", "Target ratio (example 190)", 190., 150., 300., 5.), size()],
        "mcmop_uty_bond" => vec![p("look", "Days that make the old extreme (ten years)", 2520., 250., 2520., 10.), size()],
        _ => return None,
    })
}

fn md(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from > to || to >= x.c.len() || SPREADS.contains(&id) { return None; }
    if NEW.iter().any(|n| n.0 == id) { return Some(signals(id, x, from, to, p)); }
    if !IDS.contains(&id) { return None; }
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        let (m, dd) = md(&x.r[i].date);
        let year = &x.r[i].date[0..4];
        // trading-day number inside January, counted back from this bar so it does not depend on `from`
        let jan_n = if m == 1 { let mut k = i; while k > 0 && x.r[k - 1].date[0..7] == x.r[i].date[0..7] { k -= 1; } i - k + 1 } else { 0 };
        if let Some((_, e)) = cur.as_ref() {
            let done = match id {
                "mcmop_oct27" => (m, dd) >= (11, 2) || x.r[*e].date[0..4] != *year,
                "mcmop_jan_d5" => i >= e + 5,
                _ => i >= e + 4,
            };
            if done { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, "Exit (close)")); }
            continue;
        }
        let enter = match id {
            "mcmop_oct27" => (m, dd) <= (10, 27) && m == 10 && x.r.get(i + 1).map_or(false, |n| n.date[0..4] == *year && md(&n.date) > (10, 27)),
            _ => jan_n == 18,
        };
        if enter && i < to { cur = Some((new_trade(1.0, i, x.c[i], "close", i), i)); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, c: f64) -> Row { Row { ticker: "T".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn october_weekend_rolls_back_for_entry_and_forward_for_exit() {
        // 1986: Oct 27 is a Monday (trade that day); 1980: Oct 27 Monday too. 2002: Oct 27 Sunday -> buy Friday Oct 25; Nov 2 Saturday -> sell Monday Nov 4.
        let r = vec![bar("2002-10-24", 10.), bar("2002-10-25", 11.), bar("2002-10-28", 12.), bar("2002-10-31", 12.5), bar("2002-11-01", 13.), bar("2002-11-04", 14.), bar("2002-11-05", 15.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mcmop_oct27", &x, 0, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 5, 14.));
    }
    #[test]
    fn january_buys_the_eighteenth_trading_day_and_exits_four_or_five_days_later() {
        // 20 weekday-only January bars (Jan 1 holiday style: start Jan 2)
        let days: Vec<String> = (2..=31).filter(|d| { let w = (d + 2) % 7; w != 0 && w != 6 }).map(|d| format!("2004-01-{:02}", d)).collect();
        let mut r: Vec<Row> = days.iter().enumerate().map(|(k, d)| bar(d, 100. + k as f64)).collect();
        r.push(bar("2004-02-02", 200.));
        let x = Ctx::new(&r, &r, &[]);
        let t5 = run("mcmop_jan_d5", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let t4 = run("mcmop_jan_d4", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t5[0].legs[0].i, 17);
        assert_eq!(t5[0].exit_i, 22.min(r.len() - 1));
        assert_eq!(t4[0].exit_i, 21);
    }
    fn bars(n: usize, ticker: &str) -> Vec<Row> { (0..n).map(|i| Row { ticker: ticker.into(), date: format!("{}-{:02}-{:02}", 2000 + i / 336, 1 + i / 28 % 12, 1 + i % 28), open: 100., high: 100., low: 100., close: 100., volume: None }).collect() }
    #[test]
    fn arms10_buys_above_120_and_reverses_below_080() {
        let r = bars(60, "T");
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(TRIN[0].into(), vec![100.; 60]);
        x.extra.insert(TRIN[1].into(), vec![100.; 60]);
        x.extra.insert(TRIN[2].into(), vec![100.; 60]);
        // TRIN = declining / advancing volume = 1.5, then 0.2
        x.extra.insert(TRIN[3].into(), (0..60).map(|i| if i < 30 { 150. } else { 20. }).collect());
        let t = run("mcmop_arms10", &x, 0, 59, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t[0].dir > 0. && t[0].legs[0].i == 10 && t[1].dir < 0. && t[0].exit_i == t[1].legs[0].i && t[1].open);
    }
    #[test]
    fn labor_day_is_the_first_monday_of_september() {
        assert_eq!((labor_day(2025), labor_day(2026), labor_day(1997)), (1, 7, 1));
    }
    #[test]
    fn xoi_spread_buys_when_the_ratio_first_reaches_150_and_holds() {
        let r = bars(100, "SPX");
        let crude: &'static Vec<Row> = Box::leak(Box::new(bars(100, "CL").into_iter().enumerate().map(|(i, mut c)| { c.close = if i < 30 { 20. } else { 30. }; c }).collect()));
        let quoted: &'static std::collections::BTreeMap<String, f64> = Box::leak(Box::new(crude.iter().map(|c| (c.date.clone(), c.close)).collect()));
        crate::futures::TEST_ROWS.with(|t| t.borrow_mut().insert("&CL", crude.as_slice()));
        crate::futures::TEST_RAW.with(|t| t.borrow_mut().insert("&CL", quoted));
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("XOI_INDEX".into(), vec![400.; 100]); // 400 / 20 x 10 = 200, then 400 / 30 x 10 = 133
        let p: Params = [("size".to_string(), 1.), ("hold".to_string(), 10.)].into_iter().collect();
        let got = positions("mcmop_xoi_crude", &x, 0, 99, &p).unwrap().unwrap();
        assert!(got.len() == 1 && got[0].entry_i == 30 && got[0].exit_i == 40 && !got[0].open);
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && !is_spread(def.id),
    label: "McMillan states these rules for the S&P 500 and the OEX (cash index, futures, options). SPY and the other US and India indices, ETFs and stocks are a declared application of the same rule or calendar dates, not the author's test.",
    basis: "McMillan on Options (2nd ed., 2004), Ch.5 Other Seasonal Tendencies, Tables 5.7-5.9, reviewed in authors/rev/REV-1220i.md with an independent plain-Python reference (K1/mcmop/mcmop_ref.py). The later timing cards (R4 #1021, lane K2) are not part of that review; their own reference is conv-1123/k2-1021/ref.py",
};
