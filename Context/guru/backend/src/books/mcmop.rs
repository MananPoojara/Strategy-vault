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

const POSTEXP: &str = "mcmop_postexp";
const NOTE_POSTEXP: &str = "[Adapted: 1 unstated detail] Printed (pdf p.172-178, Steps 1-3): take the largest change of the Wednesday, Thursday and Friday closes of expiration week from the previous Friday's close; trade only if it is at least 1.50 OEX points; short after a rise, buy after a fall; intraday stop 3.10 points (2.20 is the second printed setting); otherwise close the following Friday (Thursday on a holiday). Entry is on the expiration Friday close (p.176 'bought OEX on Friday night'). Unstated: a gap through the stop fills at the open. The book is on the OEX; run on SPX only (the adapted index), because the levels are OEX points (R4 #1109). The point values are the printed ones from the 1980s-90s, when the OEX traded near 200-600, so at today's levels both are far smaller in percent. Printed results (133 trades; 3.10 stop: 69 profitable, +135.11 points; 2.20: 61, +139.08) have not been compared.";
const HUGHOG: &str = "mcmop_hug_hog";
const NOTE_HUGHOG: &str = "[Adapted: 3 unstated details] Printed (pdf p.412-419): buy February unleaded gasoline futures and sell February heating oil against them 23 trading days after the end of August, exit 92 trading days after the 7th day of September (day 99, mid-January), stop about 2.00 points (cents per gallon) from entry. Labelled changes: RBOB (from 2005) instead of the old unleaded contract, so the printed 1992-2003 years cannot be compared; continuous back-adjusted series instead of the February contracts. Unstated: one contract against one; the stop is tested on the close; no re-entry after a stop before the next year. The book's 3.00 stop for volatile years and its trailing stop 'perhaps 2.00 points or so' are not coded (the stop parameter can be set to 3).";
const VXG: &str = "Ch.4 Implied Volatility · Trading Volatility Directly";
const VXSEASON: &str = "mcmop_vx_season";
const VXLEVEL: &str = "mcmop_vx_level";
const NOTE_VXSEASON: &str = "[Adapted: 3 unstated details] Printed (pdf p.304): buy VIX futures in July, reverse to short in October, cover in late December. Unstated: the July day (first trading day, at the close), the October day (first trading day, at the close) and the December day (first trading day on or after the 20th, at the close). Continuous back-adjusted VIX futures from March 2004, not one chosen contract month. The book prints no results; its composite chart is of the VXO index, not of futures. In the project run the account is wiped out on 16 October 2008 (the 10th trade lost more than the remaining equity) and the run stops there.";
const NOTE_VXLEVEL: &str = "[Adapted: 4 unstated details] Printed (pdf p.304): \"Another strategy would be to buy VIX when it is low (in the 10-to-15 area) and sell it when it's high (above 40)\". Choices: the cash CBOE VIX close is the signal and the continuous VIX future is traded; buy at 15 or below; 'sell' closes the long (no short); orders at the next open. The book prints no results and no stop.";
const NOTE_OCT: &str = "[Adapted: 1 unstated detail] Printed (p.434): buy the S&P at the close on October 27 and sell at the close on November 2 (Table 5.7, S&P cash index 1978-2003, average +11.95 points, 1.84%); 'if October 27 falls on a weekend, you buy the S&Ps at close of trading on the Friday before October 27. However, if November 2 falls on a weekend, you don't sell until the close of trading on the Monday after'. A Friday November 1 exit reproduces the printed 1985 (+4.01 vs +4.00) and 1991 (+7.12 exact) results, so the printed table seems to have used a Friday exit, but the text says Monday after a weekend, and the card keeps the text rule (October 27 to November 2); 2003 and 1984 (+2.20 vs +2.13) stay unexplained. A weekday exchange holiday on either date is not covered by the weekend sentence: the entry moves to the last trading day on or before October 27 and the exit to the first trading day on or after November 2 (same direction as the printed weekend rule). The optional trailing stop and partial profit at three points ('I would use a trailing stop ... you might want to take partial profits', p.435) are advice, not part of Table 5.7, and are not coded. Book: S&P cash index and futures; SPY and the India index are a labelled application of the same dates.";
const NOTE_JAN: &str = "[Adapted: 1 unstated detail] Printed (p.436): 'buy \"the market\" on the eighteenth trading day of January, and sell your position out at the close of trading, five days later'. Table 5.8 lists the SPX buy level (the 18th trading day's close, 2004: 1128.4 on January 28) and the level five days later (1126.5 on February 4, the fifth trading day after the buy), 1986-2004. Fills on the closes. Unstated: which bar counts as the 18th trading day when the data calendar differs from the book's (the vault SPX January calendar has bars on closed days 1984-01-02 and 1986-01-01 and lacks 1995-01-19/20; the card counts the bars it is given and the data is not edited). The author's later advice (p.438) to use options and exit after day 4 is the separate card mcmop_jan_d4 (Table 5.9, 1999-2004). Run on the SPX close.";

const TRIN: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const VXO: &[&str] = &["VXO_OHLC.Close", "VXO_OHLC.High"];
const BREADTH: &[&str] = &["NYSE_ADV", "NYSE_DECL"];
const SPREADS: [&str; 3] = ["mcmop_xau_gold", "mcmop_xoi_crude", "mcmop_uty_bond"];
pub const POLICY_BASIS: &str = "McMillan on Options ch.5 'Intermarket Spreads' (pdf pp.434-445): a sector index against its futures market; the vault runs both legs on the S&P 500 calendar as a spread account (declared adaptation, R4 #340), UNVERIFIED";
pub fn is_spread(id: &str) -> bool { SPREADS.contains(&id) || id == HUGHOG }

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
pub(crate) fn walk(x: &Ctx, from: usize, to: usize, mut step: impl FnMut(usize, Option<(f64, usize)>) -> (bool, f64)) -> Vec<Trade> {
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
pub(crate) fn average(v: &[f64], n: usize) -> Vec<f64> {
    let mut seen: Vec<f64> = vec![];
    v.iter().map(|&a| {
        if !a.is_finite() { return f64::NAN; }
        seen.push(a);
        if seen.len() < n { f64::NAN } else { seen[seen.len() - n..].iter().sum::<f64>() / n as f64 }
    }).collect()
}

/// +1 on the day a peak is confirmed (higher than the `wait` values before and after it), -1 for a bottom.
/// Days without a value are skipped, so "10 days" counts days with data.
pub(crate) fn turns_confirmed(m: &[f64], wait: usize) -> Vec<f64> {
    let have: Vec<usize> = (0..m.len()).filter(|&i| m[i].is_finite()).collect();
    let mut want = vec![0.0; m.len()];
    for k in 2 * wait..have.len() {
        let mid = m[have[k - wait]];
        let others = || (k - 2 * wait..=k).filter(move |&j| j != k - wait);
        if others().all(|j| m[have[j]] < mid) { want[have[k]] = 1.0; } else if others().all(|j| m[have[j]] > mid) { want[have[k]] = -1.0; }
    }
    want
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
                let want = turns_confirmed(&m, wait);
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
    if id == HUGHOG { return Some(hughog(x, from, to, p.get("stop").copied().filter(|v| *v > 0.).unwrap_or(2.0) / 100.)); }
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
        StrategyDef { dir: "Long/Short", group: "Ch.3 Index Futures and Index Option Expiration", ..d(POSTEXP, "OEX post-expiration reversal: fade the expiration-week move, hold one week", &[
            "E|\"If the absolute value of the largest change is less than 1.50 OEX points, then don't make a trade\"; \"If the largest change was positive ... short the market. If the largest change was negative ... buy the market\" (pdf p.177)",
            "X|\"Use an intraday stop of 3.10 OEX points if the market moves against you. Otherwise hold the trade until the following Friday\" (pdf p.177)"], NOTE_POSTEXP) },
        StrategyDef { dir: "Long", group: "Ch.5 Trading Systems and Strategies · Intermarket Spreads", ..d(HUGHOG, "Unleaded gasoline / heating oil seasonal spread: long RBOB, short heating oil, early October to mid-January", &[
            "E|\"we'd want to enter the spread in September, 7 trading days into the month ... the entry point in early October—23 trading days after the end of August—is nearly as good\" (pdf p.414): long unleaded, short heating oil",
            "X|\"exit it 92 trading days later, in mid-January\"; \"I usually recommend using a stop about 2.00 points from entry\" (pdf p.414)"], NOTE_HUGHOG) },
        StrategyDef { dir: "Long/Short", group: VXG, ..d(VXSEASON, "VIX futures seasonal: long in July, short in October, out in late December", &[
            "E|\"looking to buy them in July and reverse to a short position in October\" (pdf p.304); the book says speculators \"might be able to rely on\" the composite chart",
            "X|\"covering in late December\" (pdf p.304)"], NOTE_VXSEASON) },
        StrategyDef { dir: "Long", group: VXG, needs_vix: true, ..d(VXLEVEL, "VIX futures by level: buy with VIX at 15 or below, sell above 40", &[
            "E|\"buy VIX when it is low (in the 10-to-15 area)\" (pdf p.304): buy the VIX future after a VIX close of 15 or below",
            "X|\"sell it when it's high (above 40)\" (pdf p.304): close the long after a VIX close above 40"], NOTE_VXLEVEL) },
        StrategyDef { dir: "Long/Short", group: "Ch.5 Trading Systems and Strategies · TICKI", status: Status::NeedsData("intraday TICKI readings (net upticks of the 30 Dow stocks) with S&P 500 futures intraday; TICKI history is not held"),
            ..d("mcmop_ticki", "TICKI day-trading system on S&P futures: fade a +22 / -22 reading once it falls back to 12", &[
            "E|sell S&P futures when TICKI reaches +22 and falls back to +12; buy on the mirror -22 / -12 (pdf p.380-386)",
            "X|the close, a TICKI re-test, or 0.20 beyond the program extreme; no entry after 15:30, stop after two losses (pdf p.380-386)"], "Includes the reversal corollary after two losses (pdf p.387-388).") },
    ];
    all.extend(NEW.iter().map(|&(id, name, group, dir, series, rules, notes)| StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: series, book: BOOK, rules, notes, claim: None }));
    all
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "mcmop_oct27" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late October (Oct 27 - Nov 2)")),
        "mcmop_jan_d5" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 5")),
        "mcmop_jan_d4" => Some(("mcmop_seasonal", "McMillan on Options: seasonal buy points", "Late January, exit day 4")),
        HUGHOG => Some((HUGHOG, "McMillan unleaded / heating oil spread", "seasonal, early October to mid-January")),
        VXSEASON => Some((VXSEASON, "McMillan VIX futures season", "July long, October short")),
        VXLEVEL => Some((VXLEVEL, "McMillan VIX level", "buy 15, sell 40")),
        "mcmop_ticki" => Some(("mcmop_ticki", "McMillan TICKI system", "tick-reading fade")),
        POSTEXP => Some((POSTEXP, "McMillan post-expiration reversal", "expiration-week fade")),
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
    if id == HUGHOG { return Some(vec![p("stop", "Stop, cents per gallon from entry (printed 2.00; 3.00 in volatile years)", 2.0, 0.5, 20.0, 0.5)]); }
    if id == VXLEVEL { return Some(vec![p("lo", "Buy after a VIX close at or below (printed area 10-15)", 15.0, 8.0, 30.0, 1.0), p("hi", "Sell after a VIX close above (printed 40)", 40.0, 20.0, 80.0, 1.0)]); }
    if id == POSTEXP { return Some(vec![p("stop", "Stop, index points (printed 3.10; second setting 2.20)", 3.1, 0.5, 100.0, 0.1), p("move", "Smallest expiration-week move, index points (printed 1.50)", 1.5, 0.0, 100.0, 0.1)]); }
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

/// (entry, exit, stopped) joint positions: in on the 23rd bar from 1 September, out on the 99th or at the stop on a close.
/// `d` = first leg minus second leg, one value per joint bar.
fn hughog_trades(months: &[u32], d: &[f64], stop: f64) -> Vec<(usize, Option<usize>, bool)> {
    let (mut out, mut n, mut open) = (Vec::new(), 0usize, None);
    for k in 1..d.len() {
        if months[k] == 9 && months[k - 1] == 8 { n = 0; }
        else if n == 0 { continue; }
        n += 1;
        if let Some(e) = open {
            let stopped = d[k] - d[e] <= -stop;
            if stopped || n >= 99 { out.push((e, Some(k), stopped)); open = None; }
        } else if n == 23 { open = Some(k); }
    }
    if let Some(e) = open { out.push((e, None, false)); }
    out
}

fn hughog(x: &Ctx, from: usize, to: usize, stop: f64) -> Result<Vec<crate::options::Pos>, String> {
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == "&RB")
        .ok_or_else(|| "not_testable: this spread runs only in the Norgate &RB context, with &HO as the second leg".to_string())?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == "&HO").ok_or_else(|| "needs_data: the &HO contract is not defined".to_string())?;
    let miss = || "needs_data: the &HO leg (back-adjusted and unadjusted close) is not loaded".to_string();
    let c1 = &x.c[..];
    let raw1 = x.series("RAW.Close").ok_or_else(miss)?;
    let (c2, raw2) = (x.series("&HO.Close").ok_or_else(miss)?, x.series("&HO.RAW.Close").ok_or_else(miss)?);
    let j: Vec<usize> = crate::spread::joint(&[c1, raw1, c2, raw2]).into_iter().filter(|&i| i <= to).collect();
    let months: Vec<u32> = j.iter().map(|&i| md(&x.r[i].date).0).collect();
    let d: Vec<f64> = j.iter().map(|&i| c1[i] - c2[i]).collect();
    let mut out = Vec::new();
    for (e, exit, stopped) in hughog_trades(&months, &d, stop) {
        let (e, open, exit) = (j[e], exit.is_none(), j[exit.unwrap_or(j.len() - 1)]);
        if e < from { continue; }
        let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[e].date), crate::futures::usd_per_point(mb, &x.r[e].date)) else {
            return Err(format!("needs_data: no contract multiplier on {}", x.r[e].date)) };
        let legs = [crate::spread::Leg { qty: 1., px: c1, base: raw1, mult: ua }, crate::spread::Leg { qty: -1., px: c2, base: raw2, mult: ub }];
        let why = if open { "still open at the last bar" } else if stopped { "stop" } else { "exit on day 99 from 1 September" };
        out.push(crate::spread::position(&legs, 1., e, exit, format!("long &RB, short &HO at the {} close; {why}", x.r[e].date), open)
            .ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))?);
    }
    Ok(out)
}

/// Day-of-month of the third Friday of a date's month.
fn third_friday(date: &str) -> u32 {
    let first = super::sctraub::weekday(&format!("{}-01", &date[..7])); // 0 = Monday
    1 + (4 - first).rem_euclid(7) as u32 + 14
}

fn postexp(x: &Ctx, from: usize, to: usize, stop_pts: f64, min_move: f64) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from..=to {
        let date = &x.r[i].date;
        let day = md(date).1;
        let f = third_friday(date);
        // day-of-month of the next bar if it is in the same month, else past the month end
        let next = x.r.get(i + 1).map(|n| if n.date[..7] == date[..7] { md(&n.date).1 } else { 99 });
        if let Some(t) = cur.take() {
            let stop = t.legs[0].px - t.dir * stop_pts;
            let adverse = if t.dir > 0.0 { x.l[i] } else { x.h[i] };
            if t.dir * (adverse - stop) <= 0.0 {
                let px = if t.dir * (x.o[i] - stop) <= 0.0 { x.o[i] } else { stop };
                out.push(finish(t, i, px, i, "Stop"));
            } else if day == f + 7 || next.is_some_and(|n| n > f + 7) {
                out.push(finish(t, i, x.c[i], i, "Following Friday (close)"));
            } else { cur = Some(t); }
            continue;
        }
        // last bar of expiration week
        if i == to || day > f || day + 1 < f || !next.is_some_and(|n| n > f) { continue; }
        let mut k = i;
        while k > 0 && x.r[k].date[..7] == date[..7] && md(&x.r[k].date).1 + 4 >= f { k -= 1; }
        let base = x.c[k];
        let mut change = 0.0_f64;
        for j in k + 1..=i {
            if md(&x.r[j].date).1 + 2 >= f && (x.c[j] - base).abs() > change.abs() { change = x.c[j] - base; }
        }
        if change.abs() >= min_move && change != 0.0 { cur = Some(new_trade(-change.signum(), i, x.c[i], "close", i)); }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Long from the first July bar, short from the first October bar, flat on the first bar from 20 December; all at closes.
fn vx_season(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for i in from.max(1)..=to {
        let ((m, d), (pm, pd)) = (md(&x.r[i].date), md(&x.r[i - 1].date));
        let new_year = x.r[i].date[..4] != x.r[i - 1].date[..4];
        let cover = (m == 12 && d >= 20 && !(pm == 12 && pd >= 20)) || new_year;
        let (july, october) = (m == 7 && pm != 7, m == 10 && pm != 10);
        if cover || october {
            if let Some(t) = cur.take() { out.push(finish(t, i, x.c[i], i, if october { "Reverse in October (close)" } else { "Cover in late December (close)" })); }
        }
        if i < to && (july || october) { cur = Some(new_trade(if july { 1.0 } else { -1.0 }, i, x.c[i], "close", i)); }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Long after a VIX close at or below `lo`, out after one above `hi`; orders at the next open.
fn vx_level(x: &Ctx, vix: &[f64], from: usize, to: usize, lo: f64, hi: f64) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for t in from..to {
        let v = vix.get(t).copied().unwrap_or(f64::NAN);
        match cur.take() {
            Some(c) if v > hi => out.push(finish(c, t + 1, x.o[t + 1], t, "VIX above the sell level (next open)")),
            Some(c) => cur = Some(c),
            None => if v > 0.0 && v <= lo { cur = Some(new_trade(1.0, t + 1, x.o[t + 1], "open", t)); }
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

fn md(d: &str) -> (u32, u32) { (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == POSTEXP {
        if from > to || to >= x.c.len() { return None; }
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(postexp(x, from, to, g("stop", 3.1), g("move", 1.5)));
    }
    if id == VXSEASON || id == VXLEVEL {
        if from > to || to >= x.c.len() { return None; }
        if id == VXSEASON { return Some(vx_season(x, from, to)); }
        return Some(vx_level(x, &x.vix.close, from, to, p.get("lo").copied().unwrap_or(15.0), p.get("hi").copied().unwrap_or(40.0)));
    }
    if from > to || to >= x.c.len() || is_spread(id) { return None; }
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
    fn hug_hog_enters_day_23_and_leaves_on_day_99_or_the_stop() {
        let months: Vec<u32> = std::iter::once(8).chain(std::iter::repeat(9).take(21)).chain(std::iter::repeat(10).take(100)).collect();
        let mut d = vec![0.0; months.len()];
        assert_eq!(hughog_trades(&months, &d, 0.02), vec![(23, Some(99), false)]);
        d[40] = -0.02;
        assert_eq!(hughog_trades(&months, &d, 0.02), vec![(23, Some(40), true)]);
    }
    #[test]
    fn postexpiration_shorts_the_printed_example_and_stops() {
        // p.176 example 1 (third Friday 17 Sep 2004): 530, then 528.35, 533.25, 529.50 -> +3.25 -> short at 529.50
        let v = [("2004-09-10", 530.), ("2004-09-15", 528.35), ("2004-09-16", 533.25), ("2004-09-17", 529.5), ("2004-09-20", 531.), ("2004-09-21", 533.), ("2004-09-22", 528.)];
        let r: Vec<Row> = v.iter().map(|z| bar(z.0, z.1)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = postexp(&x, 0, 6, 3.1, 1.5);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, -1.0, 3, 5, 533.));
        assert!(postexp(&x, 0, 6, 3.1, 4.0).is_empty());
    }
    #[test]
    fn vx_season_and_level_orders() {
        let d = ["2005-06-30", "2005-07-01", "2005-09-30", "2005-10-03", "2005-12-19", "2005-12-20", "2005-12-21"];
        let r: Vec<Row> = d.iter().enumerate().map(|(k, d)| bar(d, 10. + k as f64)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = vx_season(&x, 0, 6);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[1].dir, t[1].legs[0].i, t[1].exit_i), (2, 1.0, 1, 3, -1.0, 3, 5));
        let v = [20., 14., 30., 41., 20., 12., 12.];
        let t = vx_level(&x, &v, 0, 6, 15., 40.);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[1].legs[0].i), (2, 2, 4, 6));
    }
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
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && !is_spread(def.id) && ![VXSEASON, VXLEVEL, "mcmop_ticki"].contains(&def.id), // K2 review pending
    label: "McMillan states these rules for the S&P 500 and the OEX (cash index, futures, options). SPY and the other US and India indices, ETFs and stocks are a declared application of the same rule or calendar dates, not the author's test.",
    basis: "McMillan on Options (2nd ed., 2004), Ch.5 Other Seasonal Tendencies, Tables 5.7-5.9, reviewed in authors/rev/REV-1220i.md with an independent plain-Python reference (K1/mcmop/mcmop_ref.py). The later timing cards (R4 #1021, lane K2) are not part of that review; their own reference is conv-1123/k2-1021/ref.py",
};
