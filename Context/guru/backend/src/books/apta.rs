//! Gerald Appel, Technical Analysis: Power Tools for Active Investors (FT Prentice Hall, 2005).
//! Only the fully specified timing models are Live; chart reading, cycles, T-formations and
//! regime judgement are NotTestable; models needing data the vault lacks are NeedsData.
//! Page refs are printed pages (PDF page = printed + 24). Sources and checks: library/apta/.
use crate::connors::{sma, Claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

/// Admitted 2026-10-24 (authors/appel/admission/SOURCE-CONTRACT.md): independent ledgers, US and India, 0 mismatches.
pub const REVIEWED: &[&str] = &["apta_mrv", "apta_ma200_dji", "apta_ma100_dji", "apta_triple_mom", "apta_roc15", "apta_six_best", "apta_six_worst", "apta_breadth_impulse", "apta_breadth_impulse_nse", "apta_breadth_macd", "apta_breadth_macd_nse", "apta_vix35", "apta_macd",
    "apta_nasdaq_nyse_rs" /* lane F3 (13 Nov 2026, R4 #294 (2)): Norgate $COMP / $NYA, independent reference titles-1030/F3w */,
    "apta_ad_roc", "apta_macd_fullsell", "apta_ma50_pullback" /* lane K4 (31 Dec 2026, R4 #1275): independent reference ref-stack/apta_ref.py */];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub const BOOK: &str = "apta";

// ------------------------------------------------------------------ shared helpers (also used by apmacd)

/// Exponential average with smoothing constant 2/(n+1), started from the simple average of the first
/// n finite values (Appel's "preferable alternative", p.136; TAG96 booklet p.33). NaN inputs keep the
/// previous value; NaN until seeded.
pub fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let k = 2.0 / (n as f64 + 1.0);
    let (mut out, mut e, mut cnt, mut sum) = (vec![f64::NAN; v.len()], f64::NAN, 0usize, 0.0);
    for (i, &x) in v.iter().enumerate() {
        if x.is_finite() {
            if cnt < n {
                cnt += 1;
                sum += x;
                if cnt == n {
                    e = sum / n as f64;
                }
            } else {
                e += k * (x - e);
            }
        }
        out[i] = e;
    }
    out
}

/// Same smoothing, started from the first finite value (the book's worked worksheet, p.144).
/// NaN days (no breadth data) stay NaN and leave the average unchanged.
pub fn ema_first(v: &[f64], n: usize) -> Vec<f64> {
    let k = 2.0 / (n as f64 + 1.0);
    let mut e = f64::NAN;
    v.iter()
        .map(|&x| {
            if !x.is_finite() {
                return f64::NAN;
            }
            e = if e.is_finite() { e + k * (x - e) } else { x };
            e
        })
        .collect()
}

fn ymd(s: &str) -> (i64, u32, u32) {
    (s[0..4].parse().unwrap_or(0), s[5..7].parse().unwrap_or(0), s[8..10].parse().unwrap_or(0))
}

/// Days since 1970-01-01 (Howard Hinnant's days_from_civil).
fn days(s: &str) -> i64 {
    let (y, m, d) = ymd(s);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// Bars the rules are evaluated on: tf 0 = every day, 1 = last bar of each Monday-Friday week,
/// 2 = last bar of each month. The final bar of the data counts as a week end only on a Friday
/// (an unfinished week/month is not a weekly/monthly close).
#[cfg(test)]
pub fn tests_friday(k: usize) -> String { let d = 5 + 7 * k as u32; let (m, dd) = if d > 31 { (2, d - 31) } else { (1, d) }; format!("2001-{m:02}-{dd:02}") }
pub fn bars(x: &Ctx, tf: u8) -> Vec<usize> {
    let n = x.r.len();
    let key = |i: usize| -> i64 {
        let d = &x.r[i].date;
        match tf {
            1 => (days(d) + 3).div_euclid(7), // 1970-01-01 was a Thursday; weeks start Monday
            _ => {
                let (y, m, _) = ymd(d);
                y * 12 + m as i64
            }
        }
    };
    if tf == 0 {
        return (0..n).collect();
    }
    (0..n)
        .filter(|&i| if i + 1 < n { key(i + 1) != key(i) } else { tf == 1 && (days(&x.r[i].date) + 3).rem_euclid(7) == 4 })
        .collect()
}

fn mk(i: usize, px: f64) -> Trade {
    Trade { dir: 1.0, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: String::new(),
        entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

/// Long-only, one position, every fill at the close of the signal bar. `step(k, i, holding)` returns
/// Some(reason) to buy (flat) or sell (holding) on bar idx[k] = i. The rule state runs from the first
/// bar so signals never depend on the chosen start; a position the rules hold at `from` is not
/// reported (flat at the start) and entries on the last bar are not taken.
pub fn run_long(x: &Ctx, idx: &[usize], from: usize, to: usize, mut step: impl FnMut(usize, usize, bool) -> Option<String>) -> Vec<Trade> {
    let (mut out, mut cur, mut virt) = (vec![], None::<Trade>, false);
    for (k, &i) in idx.iter().enumerate() {
        if i > to {
            break;
        }
        let holding = virt || cur.is_some();
        if let Some(why) = step(k, i, holding) {
            if holding {
                if let Some(mut t) = cur.take() {
                    t.exit_i = i;
                    t.exit_px = x.c[i];
                    t.signal_i = i;
                    t.reason = why;
                    out.push(t);
                }
                virt = false;
            } else if i >= from && i < to {
                cur = Some(mk(i, x.c[i]));
            } else {
                virt = true;
            }
        }
    }
    if let Some(mut t) = cur {
        t.exit_i = to;
        t.exit_px = x.c[to];
        t.signal_i = to;
        t.reason = "open".into();
        t.open = true;
        out.push(t);
    }
    out
}

/// Appel's MACD buy/sell procedure (TA ch.8 p.169-196; TAG96 booklet p.34-35), one rule set applied
/// throughout (the choice of rule set by market trend is judgement and is left to the caller).
pub struct Macd {
    pub buy: (usize, usize, usize),  // fast EMA, slow EMA, signal EMA of the buying MACD
    pub sell: (usize, usize, usize), // same for the selling MACD
    pub both_above: bool,            // sell needs BOTH lines above 0 since the buy (booklet) instead of the selling line only (TA)
    pub sell_on_buy: bool,           // declining-trend rule: sell on the buying MACD
    pub stop: bool,                  // MACD stop: buying MACD below the low that immediately preceded the buy
    pub tf: u8,
}

pub fn macd_run(x: &Ctx, from: usize, to: usize, m: &Macd) -> Vec<Trade> {
    let idx = bars(x, m.tf);
    let cl: Vec<f64> = idx.iter().map(|&i| x.c[i]).collect();
    let line = |(f, s, g): (usize, usize, usize)| {
        let (a, b) = (ema(&cl, f), ema(&cl, s));
        let l: Vec<f64> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
        let sg = ema(&l, g);
        (l, sg)
    };
    let ((bm, bs), (sm, ss)) = (line(m.buy), line(m.sell));
    let (mut below0, mut ok_s, mut ok_b, mut run_min, mut trough) = (false, false, false, f64::INFINITY, f64::NAN);
    let cross_up = |l: &[f64], s: &[f64], k: usize| k > 0 && l[k - 1] <= s[k - 1] && l[k] > s[k];
    let cross_dn = |l: &[f64], s: &[f64], k: usize| k > 0 && l[k - 1] >= s[k - 1] && l[k] < s[k];
    run_long(x, &idx, from, to, |k, _, holding| {
        if !(bm[k].is_finite() && bs[k].is_finite() && sm[k].is_finite() && ss[k].is_finite()) || k == 0 || !bs[k - 1].is_finite() || !ss[k - 1].is_finite() {
            return None;
        }
        // lowest buying-MACD level of the latest stretch below its signal line = "the low that immediately preceded the buy"
        if bm[k] <= bs[k] {
            run_min = if bm[k - 1] > bs[k - 1] { bm[k] } else { run_min.min(bm[k]) };
        }
        if !holding {
            if bm[k] < 0.0 {
                below0 = true;
            }
            if below0 && cross_up(&bm, &bs, k) {
                trough = run_min;
                ok_s = sm[k] > 0.0;
                ok_b = bm[k] > 0.0;
                return Some("buy".into());
            }
            return None;
        }
        ok_s |= sm[k] > 0.0;
        ok_b |= bm[k] > 0.0;
        let why = if m.stop && bm[k] < trough {
            Some("MACD stop: buying MACD below its pre-buy low")
        } else if m.sell_on_buy {
            (ok_b && cross_dn(&bm, &bs, k)).then_some("buying MACD crossed below its signal line")
        } else {
            (ok_s && (!m.both_above || ok_b) && cross_dn(&sm, &ss, k)).then_some("selling MACD crossed below its signal line")
        };
        why.map(|w| {
            below0 = false;
            w.to_string()
        })
    })
}

// ------------------------------------------------------------------ catalogue

const NYSE: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
pub const NHNL_SERIES: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"];
/// Lane Q3 (18 Nov 2026, R4 #340/#346): NSE daily counts of stocks at a new adjusted 52-week high / low (NSE CM_52_wk_High_low files, extra_data/india/NSE_NHNL.csv).
pub const NHNL_SERIES_NSE: &[&str] = &["NSE_NHNL.NH", "NSE_NHNL.NL"];
pub fn nhnl_series(id: &str) -> &'static [&'static str] { if id.ends_with("_nse") { NHNL_SERIES_NSE } else { NHNL_SERIES } }
fn nhnl_nse_ticker(t: &str) -> bool { matches!(t, "NIFTY 50" | "NIFTYBANK" | "NIFTY BANK" | "NIFTYMIDCAP100" | "NIFTY MIDCAP 100") }
const NSE: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines"];

const IMPULSE: &[&str] = &[
    "F|\"Divide the number of issues that advance each day by the sum of the number of issues that advance and the number that decline\" (p.143)",
    "F|\"Maintain a ten-day exponential average of the daily ratios ... smoothing constant of .1818\" (p.143); started from the first day's ratio as in the worksheet (p.144)",
    "E|\"The capability of the ten-day exponential average of daily ratios to rise to .615 or higher represents a stock market buy signal.\" (p.143) Buy on that day's close.",
    "X|\"This buy signal remains in effect until the ten-day exponential average of the daily ratios declines to .490 or below\" (p.143). Sell on that day's close.",
];
const IMPULSE_MACD: &[&str] = &[
    "E|\"As before, you buy when the 10-day exponential average of the ratio, advancing issues/advancing + declining issues, rises to 61.5% or higher. There are no other buy entries.\" (p.197)",
    "X|\"you sell when the 10-day exponential average ... falls to 49% or lower. Providing That... The 19- to 39-day MACD of prices ... must not lie above 1%. Both conditions must exist simultaneously\" (p.197)",
    "F|MACD % = (19-day EMA - 39-day EMA) / 19-day EMA x 100 (p.197 text). The worked example divides by the 39-day EMA (100 / 6,400 = 1.56%); p.denom=39 selects the example's reading.",
    "F|Breadth average as in the Daily-Based Breadth Impulse Signal (p.143-144). The MACD is taken on the traded index (book: NYSE Index prices).",
];
const MACD_TA: &[&str] = &[
    "F|Buying MACD = 12-day EMA - 26-day EMA of closes with a 9-day EMA signal line; selling MACD = 19-day EMA - 39-day EMA with a 9-day signal line (\"Use the 12-26 combination for buying. Use the 19-39 combination for selling\", neutral to somewhat positive trends, p.175; signal lines p.174-175)",
    "E|Buy when the buying MACD crosses from below to above its signal line (p.169), provided it has been below 0 at some time since the most recent sell signal (p.170, p.196). Buy on the close.",
    "X|Sell when the selling MACD crosses from above to below its signal line, provided it has been above 0 at some time since the buy (\"the MACD line that you are using for selling must have crossed above 0 before generating a valid sell signal\", p.174; p.170, p.196). Sell on the close.",
    "X|\"Sell stops also take place if, following a purchase, the buying MACD level falls to below its previous low point, even if the area above 0 has not been reached.\" (p.196) Previous low = lowest buying-MACD value of the stretch below its signal line that ended with the buy.",
    "F|Exponential averages started from a simple average (p.136). p.tf=1/2 runs the same rules on weekly/monthly closes (p.186-189).",
];

fn c(t: &'static str, w: &'static str, a: &'static str, h: &'static str, p: &'static str) -> Option<Claim> {
    Some(Claim { trades: t, win: w, avg: a, hold: h, period: p })
}

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, series: &'static [&'static str], vix, rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir: "Long", status, needs_volume: false, needs_vix: vix, needs_series: series,
        book: BOOK, rules, notes, claim,
    };
    use Status::*;
    vec![
        // ---- Ch 3: moving averages, rates of change
        d("apta_ma200_dji", "Dow 200-day moving average crossings", "Ch 3 · Moving averages: myths and misconceptions", Live, &[], false,
            &["E|\"buying the Dow Industrials when its daily close exceeds its 200-day moving average\" (p.48). Buy on the close.",
              "X|\"and selling at the close of days when its close declines to below the 200-day moving average\" (p.48)",
              "F|Simple moving average of daily closes (Ch 3 uses simple averages unless stated)."],
            "Book tests the Dow Industrials 1/5/1970-1/13/2004 (p.48) to show crossings add little; run on DJI/SPX/NIFTY. Not a recommendation in the book.",
            c("120", "21.7%", "+14.1% winners / -1.2% losers", "68.6% invested", "Dow 1/5/1970-1/13/2004")),
        d("apta_ma100_dji", "Dow 100-day moving average crossings", "Ch 3 · Moving averages: myths and misconceptions", Live, &[], false,
            &["E|\"The second strategy employs the same rules but is applied to crossings of the 100-day moving average.\" (p.48) Buy on the close above the 100-day SMA.",
              "X|Sell at the close of a day that closes below the 100-day SMA (p.48)."],
            "Same test as the 200-day model (p.48).",
            c("195", "22.6%", "+18.7% winners / -1.1% losers", "65.5% invested", "Dow 1/5/1970-1/13/2004")),
        d("apta_triple_mom", "Triple Momentum Nasdaq Index Trading Model", "Ch 3 · Triple Momentum", Live, &[], false,
            &["F|\"a 5-day rate of change of the daily closing prices of the Nasdaq Composite, a 15-day rate of change measurement, and a 25-day rate of change measurement ... maintained as percentage changes\" (p.59); ROC = (close / close n days ago - 1) x 100",
              "F|\"add the percentage-based levels for the 5-day, 15-day, and 25-day rates of change ... the Triple Momentum figure for the day\" (p.59)",
              "E|\"You buy when the Triple Momentum Level ... crosses from below to above 4%.\" (p.60) Buy on the close.",
              "X|\"You sell when the Triple Momentum Level ... crosses from above to below 4%.\" (p.60) \"there are no further rules\" (p.60)"],
            "Book index: Nasdaq Composite 1972-May 2004. Lane U4 (Q30): runs on the Nasdaq Composite itself (Norgate $COMP close, 1971-02-05..2020-09-04), plus SPX, NDX, NIFTY as a declared application. Year-by-year table p.60-61.",
            c("288 (8.9/yr)", "54.4%", "+4.6% winners / -0.9% losers", "45.9% invested", "Nasdaq Composite 1972-5/5/2004")),
        d("apta_roc15", "15-day rate of change zero crossings", "Ch 3 · Triple Momentum (single-ROC comparison)", Live, &[], false,
            &["E|\"if the Nasdaq Composite was purchased on days that the 15-day rate of change alone rose from below to above 0\" (p.61). Buy on the close.",
              "X|\"and sold on days that it fell below 0\" (p.61)"],
            "Comparison case printed next to Triple Momentum (p.61).",
            c("307", "44.3%", "", "", "Nasdaq Composite 1972-2004 (+18.3%/yr, max DD -28.6%)")),
        // ---- Ch 5: seasonal
        d("apta_six_best", "Best six months (October close to May 4)", "Ch 5 · The best six-month period", Live, &[], false,
            &["E|\"Enter Market the Last Trading Day of October\" (Table 5.2, p.92). Buy on that day's close.",
              "X|\"Exit Closest Trading Day Before or on May 4\" (Table 5.2, p.92). Sell on that day's close."],
            "Table 5.2: S&P 500 excluding dividends, 1969-May 2004. Book credits Hirsch / Sy Harding (p.93). Similar idea to kftsm_hirsch (Nov 1-Apr 30), different dates.",
            c("35", "80.0%", "+7.48%", "", "S&P 500 1969-May 2004 (6.91%/yr compounded)")),
        d("apta_six_worst", "Worst six months (May 4 to October)", "Ch 5 · The worst six-month period", Live, &[], false,
            &["E|\"buying on the closing date closest to May 4\" (p.92); taken as the same day Table 5.2 exits (last trading day on or before May 4).",
              "X|\"and selling on the next-to-last trading day of October\" (p.92). Sell on the close."],
            "Table 5.3 (p.92), shown as the contrast to Table 5.2.",
            c("35", "62.9%", "+0.7%", "", "S&P 500 1970-Sep 2004 (0.3%/yr compounded)")),
        d("apta_turn_of_month", "Turn of the month / pre-holiday", "Ch 5 · Calendar-based cycles", NotTestable("no exact rule: \"the last and next-to-last trading days of each month and the first two to four trading days ... (the exact combinations have varied somewhat over the years)\" (p.90)"), &[], false,
            &["E|Greatest gains \"during the last and next-to-last trading days of each month and the first two to four trading days of subsequent months\" (p.90)", "E|Above-average strength the days before holidays and three days after (p.90)"],
            "Observation, no fixed entry/exit days.", None),
        d("apta_presidential", "Presidential election cycle", "Ch 5 · The presidential stock market cycle", NotTestable("no trading rule: Table 5.5 gives average gains by year of the cycle only; \"some portfolio managers\" hold only in favourable years (p.94) without dates"), &[], false,
            &["F|Pre-election years best, election years second, post-election and midterm years weakest (p.93-94, Table 5.5)"], "Statistics only.", None),
        d("apta_cycles_tform", "Time cycles and T-formations", "Ch 5 · Time cycles, T-formations", NotTestable("discretionary: cycle lows, A-B segments and T-formation centres are chosen by eye (\"something of a judgment call\", p.109)"), &[], false,
            &["F|T-formation: distance A-X equals distance X-B (p.108-109)"], "Chart reading.", None),
        // ---- Ch 2: mood indicators
        d("apta_nasdaq_nyse_rs", "Nasdaq/NYSE Index relative strength", "Ch 2 · Market mood indicators", Live, &["NASDAQ_COMP", "NYSE_COMP"], false,
            &["F|Weekly Nasdaq Composite close / NYSE Index close; ten-week simple average of the ratio (p.31)", "E|Ratio above its ten-week average = Nasdaq leads = invested (p.31)", "X|Ratio below its average = out; trades at the week's close (Table 2.1, p.32)"],
            "Lane F3 (R4 #294 (2)): the Nasdaq Composite and NYSE Composite closes come from the Norgate US indices (snapshot 8 Sep 2020, data to 2020-09-04). Each Monday-Friday week's last bar: ratio = Nasdaq Composite / NYSE Index close (Step 2, p.31), its average = the mean of the last ten weekly ratios (Step 3); above the average = buy (or stay) at that week's close, below = sell at that week's close (Step 4, Table 2.1 p.32); a ratio exactly equal to its average keeps the position [book silent]. The book trades the Nasdaq Composite, the S&P 500 and the NYSE Index (Table 2.1); runs on other US indices, ETFs and stocks are a declared application.",
            c("130", "54.6%", "+3.4%", "54.9% invested", "Nasdaq Composite 4/8/1971-12/12/2003")),
        d("apta_monetary", "Intermediate Monetary Filter (3- and 5-year note yields)", "Ch 2 · Market mood indicators", Live, &["DGS3", "DGS5"], false,
            &["F|Weekly yield = the average of the week's daily 3-year and 5-year Treasury note yields, the two then averaged (p.37; the p.38-39 sample weeks equal FRED DGS3/DGS5 weekly means; the p.37 table prints other 5-year values for 26 Dec 2003 and 2 Jan 2004)",
              "E|Average lower than 33 weeks earlier = rate trend favourable = invested (p.37)",
              "X|Average higher than 33 weeks earlier = unfavourable (p.37; step 4 there says only \"neutral\"): in cash, as the p.39 table (52.7% invested) implies",
              "F|R4 #372: Friday's yield is usable from the close of the next day, so the order fills at the close of the first bar of the following week"],
            "US only. Weekly means use the yield prints on the instrument's own trading days. Data check on the Nasdaq Composite, 4/8/1971-12/12/2003 (independent script): 36 trades, 63.9% profitable, average +12.6% against 36, 63.9%, +13.2% printed. [Unstated choices, honest count 4] (1) the weekly value is the mean of the daily prints; (2) the order fills at the close of the first bar of the next week; (3) an average equal to the one 33 weeks earlier keeps the position; (4) unfavourable means cash. Engine conventions: the 33-week comparison is computed on the yields' own history before the instrument's first bar, and a buy already in force there is not entered (the first trade is the next new buy). The combined rule with the Nasdaq/NYSE ratio (p.39) is not coded.",
            c("36", "63.9%", "+13.2%", "52.7% invested", "Nasdaq Composite 4/8/1971-12/12/2003")),
        d("apta_rs_funds", "Relative strength mutual fund selection", "Ch 1 · No-frills investment strategy", NeedsData("quarterly returns and volatility rankings of a mutual fund universe (not in the vault)"), &[], false,
            &["F|Rank funds of similar volatility by quarterly performance (p.18-19)", "E|Buy several funds in the top decile; rerank quarterly (p.18-21)"], "Fund universe needed.", None),
        // ---- Ch 6: breadth
        d("apta_breadth_impulse", "Daily-Based Breadth Impulse Signal · NYSE breadth", "Ch 6 · Daily-Based Breadth Impulse", Live, NYSE, false, IMPULSE,
            "NYSE advances/declines (extra_data/us, 1965-2020) drive the signal; any index can be held (book: NYSE Index, Nasdaq Composite). Trade list p.144-145.",
            c("26", "84.6%", "+5.24% winners / -2.37% losers", "7.6% invested", "NYSE Index 12/1970-6/14/2004")),
        d("apta_breadth_impulse_nse", "Daily-Based Breadth Impulse Signal · NSE breadth", "Ch 6 · Daily-Based Breadth Impulse", Live, NSE, false, IMPULSE,
            "India mapping: NSE advances/declines instead of NYSE (extra_data/india, 1999-), same thresholds.", None),
        d("apta_breadth_macd", "MACD-filtered Breadth Thrust · NYSE breadth", "Ch 8 · Converting the Daily Breadth Thrust Model", Live, NYSE, false, IMPULSE_MACD,
            "Trade list Table 8.1 (p.197-198, NYSE Index) and 8.2 (p.199, Nasdaq).",
            c("24", "75%", "+9.4% winners / -2.6% losers", "18.3% invested", "NYSE Index 1970-2004")),
        d("apta_breadth_macd_nse", "MACD-filtered Breadth Thrust · NSE breadth", "Ch 8 · Converting the Daily Breadth Thrust Model", Live, NSE, false, IMPULSE_MACD,
            "India mapping: NSE advances/declines, MACD of the traded Indian index.", None),
        d("apta_nhnl", "New highs / (new highs + new lows) 90% model", "Ch 6 · New high/new low indicator", Live, NHNL_SERIES, false,
            &["F|Ten-day arithmetic mean of daily NYSE new highs / (new highs + new lows), p.124.", "E|Buy at 90% or higher (p.124 prose); entry_strict=1 uses above 90% (Table 6.1 caption p.125).", "X|Sell strictly below the selected 90/85/80/75/70% (p.125); default 85%."],
            "UNVERIFIED local-data application on SPX with the loaded NYSE 52-week counts. An independent source-derived reference matched 43 trade records across eight parameter/window comparisons on the checked configuration; this does not reproduce the book's 1970-2004 study or validate other input sources. The HTTP API requires at least two selected sessions. Adapted: 2 unstated details: same-close fills and flat at selected start; nine immediately preceding valid observations warm the first average. No values or gaps are filled.", c("55 (sell <85%)", "49.1%", "", "21.0% invested", "S&P 500 1970-2004")),
        d("apta_nhnl_nse", "New highs / (new highs + new lows) 90% model · NSE counts", "Ch 6 · New high/new low indicator", Live, NHNL_SERIES_NSE, false,
            &["F|Ten-day arithmetic mean of daily new highs / (new highs + new lows), p.124; here the counts are NSE stocks (series EQ and BE) at a new adjusted 52-week high / low.", "E|Buy at 90% or higher (p.124 prose); entry_strict=1 uses above 90% (Table 6.1 caption p.125).", "X|Sell strictly below the selected 90/85/80/75/70% (p.125); default 85%."],
            "Declared adaptation under R4 #340, UNVERIFIED (lane Q3): the book counts NYSE new 52-week highs and lows; here the counts are the NSE's own daily CM_52_wk_High_low files (stocks of series EQ and BE whose adjusted 52-week high / low is dated that session, each day's own listed stocks), run on NIFTY 50, NIFTYBANK or NIFTYMIDCAP100. The series starts 2019-10-16 and has gaps (days without a published file stay gaps); the run uses the longest stretch with nine clean prior observations. Thresholds (90% / 85%) are the book's NYSE levels applied unchanged; the NSE ratio has a different distribution. No book result exists for NSE. Adapted: same-close fills and flat at selected start.", None),
        d("apta_weekly_impulse", "Weekly Impulse Continuation Signal", "Ch 6 · Weekly Impulse Signal", NeedsData("weekly NYSE advances/declines measured week-close to week-close and issues traded (not a sum of daily data; not in extra_data)"), &[], false,
            &["F|(weekly advances - declines) / issues traded; six-week EMA (.286) (p.138)", "E|Buy when the average rises to 25% or higher (p.139)", "X|Sell when it falls below -5% (p.139); fills at the next Monday's close (p.140)"],
            "Needs series NYSE_WADV, NYSE_WDECL, NYSE_WISSUES.", c("", "", "+16.62%", "21.9% invested", "NYSE Index 1970-2003")),
        d("apta_ad_roc", "21-day change of the NYSE advance-decline line, oversold turn", "Ch 6 · Advance-decline line", Live, NYSE, false,
            &["F|21-day rate of change of the advance-decline line: today's level of the line minus its earlier level (p.130); the line adds advances minus declines each day.",
              "E|Buy at the close of the day the change turns up after it has been at or below -10,000 (\"approached or fell to below -10,000 and then turned up\", p.130; levels -9,000 to -10,000 \"at the present time (2004)\").",
              "A|The level is -10,000 and the turn is the first day the change is higher than the day before; the book says \"about\" and gives no trigger (R4 #1073)",
              "X|The book gives no sell rule here; the exit used is the declared choice below.",
              "A|Sell at the close of the day the change reaches +9,000, the book's overbought band (p.130). The book gives no sell rule and calls such readings probably too early for aggressive selling (R4 #1073)",
              "A|21 trading days back. The book's sentence says \"22 days before\", read as counting today (R4 #1073)"],
            "Opened on 31 Dec 2026 (R4 #1275). NYSE advances/declines (extra_data/us, 1965-2020); US only, because the printed levels belong to the NYSE issue count of 2004 and earlier years moved in narrower ranges (p.130), so there are few or no signals before the late 1990s. No book result.", None),
        // ---- Ch 7: sentiment and volatility
        d("apta_trin", "TRIN climactic levels", "Ch 7 · TRIN", NotTestable("thresholds change over time (\"It might be necessary ... to re-evaluate buying parameters from time to time\", p.153); buy at the level or after a peak is optional"), &[], false,
            &["F|10-day average TRIN 1.30 (past) / 1.50 (recent), 35-day average 1.30-1.35 (p.152)"], "No fixed rule.", None),
        d("apta_vix35", "VIX above 35 buy zone, hold to 18", "Ch 7 · The Volatility Index", Live, &["VIX.Close"], true,
            &["E|\"Be prepared to enter the stock market as VIX readings cross from below to above 35\" (p.156); \"You can purchase as VIX rises through that area\" (p.155). Buy on the close of that day.",
              "X|\"it has been safe in the past to hold stocks at least until VIX declines to 18 or lower\" (p.155). Sell on the close of the first day VIX closes at or below 18. [The book calls this the end of the safe period, not a sell signal; it is the only exit it gives]"],
            "VIX daily close (CBOE VIX in the US run, India VIX in the India run); p.vxo=1 uses the old VIX (VXO) the book says was VIX before 2003 (p.154). Book: signals 1990-2004 profitable in 1990, 1991, 1997, 1998, 2001, 2002 (p.155).", None),
        d("apta_mrv", "Major Reversal Volatility Model", "Ch 7 · Major Reversal Volatility Model", Live, &[], false,
            &["F|\"At the end of each week, calculate the weekly percentage change in the Nasdaq Composite ... the absolute percentage change\"; \"Maintain a ten-week moving average of the absolute weekly percentage changes\" (p.157)",
              "E|\"The ten-week average ... must rise to 3% or above, but not to above 6%\"; \"A buy signal is generated when the ten-week average declines by at least half of 1% from its peak reading.\" (p.157) Buy on the week's close.",
              "F|\"If the ten-week average ... rises to above 6%, no buy signal can take place until it has first fallen to below 3%, risen to above 3% (but not as high as 6%), and then fallen by half of 1% from its peak.\" (p.157)",
              "F|After a signal the next one needs a fresh peak: the average must turn up (rise week over week) and then fall 0.5 from its new peak. [Book silent; Table 7.1 shows repeat signals 12/24/87-2/12/88 and 3/28-5/10-7/5-12/20/02 without a drop below 3%]",
              "X|\"There are no sell rules.\" (p.157) Exit on the close p.hold weeks later (default 52, the longest horizon of Table 7.1; 5/10/20/40 also printed). [Book silent on exit]",
              "A|The book has no sell rules (p.157). The holding period and the re-arm rule are our choices (R4 #1073), so the results are no test of a book exit"],
            "Weekly bars = last trading day of each week. Book index: Nasdaq Composite (run on NDX/SPX/NIFTY). One position at a time: signals while holding are skipped (the book counts every signal). Table 7.1 p.162.",
            c("18", "82.4% (52 wk)", "+26.6% (52 wk)", "52 weeks", "Nasdaq Composite 1970-2004")),
        // ---- Ch 8: MACD
        d("apta_macd", "MACD 12-26 buy / 19-39 sell (neutral-trend rules)", "Ch 8 · MACD", Live, &[], false, MACD_TA,
            "Applies the book's neutral-to-somewhat-positive rule set at all times. Not included (judgement): choosing 6-19 / 12-26 by the 50-day MA trend, bypassing the first sell without negative divergences, the 50-day MA back-up stop, trendline and cycle confirmations (p.174-196). No published statistics.", None),
        d("apta_macd_judgement", "MACD trend-adaptive rules (divergences, bypassed sells)", "Ch 8 · MACD", NotTestable("trend is \"actually, a somewhat subjective exercise\" (p.174); divergences, trendlines and cycles are chart judgement"), &[], false,
            &["F|Trend by the 50-day MA: very positive -> 6-19 buy; neutral -> 12-26 buy, 19-39 sell; negative -> 12-26 both (p.175)", "X|Bypass the first sell if no negative divergences; always take the second (p.177, 196)"], "Judgement layers of the MACD method.", None),
        d("apta_macd_fullsell", "Full-fledged MACD sell (19-39 falling below 0) as a stay-out filter", "Ch 8 · More active selling", Live, &[], false,
            &["X|Sell at the close when the 19-39 day MACD line is falling and below 0: \"a full-fledged MACD sell signal\" (p.185).",
              "E|Buy at the close when the MACD line turns up, even below 0: the signal \"is cancelled when the MACD line turns up\" (p.185).",
              "A|Buy at the cancellation. The book adds that \"you might await buy signals from more rapid MACD combinations\" (p.185) (R4 #1073)",
              "A|Falling / turning up = lower / higher than the day before; an unchanged line keeps the position (R4 #1073)"],
            "Opened on 31 Dec 2026 (R4 #1275). Exponential averages as in the other Appel MACD cards (p.136). No book result.", None),
        d("apta_ma50_pullback", "Buy the dip to the 10-day average in a rising 50-day trend", "Ch 3 · The intermediate-term moving average", Live, &[], false,
            &["E|\"When intermediate trends are strong, the strategy of choice is usually to buy when prices fall to or below the shorter-term moving averages.\" (p.45) Buy on the close.",
              "A|Strong = the 50-day simple average is higher than 10 days earlier; the book gives no measure (R4 #1073)",
              "A|The shorter-term average is the 10-day simple average, the one the page's chart discusses (R4 #1073)",
              "X|The book gives no sell rule here; the exit used is the declared choice below.",
              "A|Sell at the close of the day the 50-day average is no longer higher than 10 days earlier; the book gives no exit (R4 #1073)",
              "A|Long only: the mirrored selling rule for downtrends (p.45) is not traded (R4 #1073)"],
            "Added on 31 Dec 2026 (R4 #1275). No book result.", None),
        // ---- Ch 4 and 9: chart patterns, channels
        d("apta_patterns", "Chart patterns, wedges, angle changes", "Ch 4 · Power tool chart patterns", NotTestable("discretionary chart reading (trendlines, wedges, head and shoulders)"), &[], false,
            &["E|Buy at lower wedge boundary / when the upper trendline is penetrated (p.70-71)"], "Chart reading.", None),
        d("apta_ma_channels", "Moving average trading channels", "Ch 9 · Moving average trading channels", NotTestable("offsets chosen to hold \"approximately 85-90%\" of prices and rules are tendencies (\"As a general rule ... probably\", p.203, 217)"), &[], false,
            &["E|\"it is safe to buy penetrations of the lower bands\" (p.217)"], "Interpretation guide.", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "apta_ma200_dji" => ("apta_ma", "Moving average crossings", "200-day"),
        "apta_ma100_dji" => ("apta_ma", "Moving average crossings", "100-day"),
        "apta_triple_mom" => ("apta_roc", "Rate of change models", "Triple Momentum 5+15+25 > 4%"),
        "apta_roc15" => ("apta_roc", "Rate of change models", "15-day ROC > 0"),
        "apta_six_best" => ("apta_season", "Seasonal six-month periods", "Best six months"),
        "apta_six_worst" => ("apta_season", "Seasonal six-month periods", "Worst six months"),
        "apta_turn_of_month" | "apta_presidential" | "apta_cycles_tform" => ("apta_cycles", "Calendar and time cycles", ""),
        "apta_nasdaq_nyse_rs" | "apta_monetary" | "apta_rs_funds" => ("apta_mood", "Market mood indicators", ""),
        "apta_breadth_impulse" => ("apta_impulse", "Daily Breadth Impulse", "NYSE breadth"),
        "apta_breadth_impulse_nse" => ("apta_impulse", "Daily Breadth Impulse", "NSE breadth"),
        "apta_breadth_macd" => ("apta_impulse", "Daily Breadth Impulse", "MACD-filtered · NYSE breadth"),
        "apta_breadth_macd_nse" => ("apta_impulse", "Daily Breadth Impulse", "MACD-filtered · NSE breadth"),
        "apta_nhnl" => ("apta_nhnl", "NYSE New High / New Low", ""),
        "apta_nhnl_nse" => ("apta_nhnl", "NYSE New High / New Low", "NSE counts"),
        "apta_weekly_impulse" | "apta_ad_roc" => ("apta_breadth", "Breadth models", ""),
        "apta_ma50_pullback" => ("apta_ma", "Moving average crossings", "10-day pullback in a rising 50-day"),
        "apta_trin" | "apta_vix35" | "apta_mrv" => ("apta_vol", "Sentiment and volatility", ""),
        "apta_macd" | "apta_macd_judgement" | "apta_macd_fullsell" => ("apta_macd", "MACD", ""),
        "apta_patterns" | "apta_ma_channels" => ("apta_charts", "Chart reading", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let impulse = || vec![p("ema_n", "Breadth EMA days", 10., 5., 20., 1.), p("buy", "Buy when EMA % rises to", 61.5, 55., 70., 0.5), p("sell", "Sell when EMA % falls to", 49., 40., 55., 0.5)];
    Some(match id {
        "apta_ma200_dji" => vec![p("ma", "Simple moving average days", 200., 50., 300., 10.)],
        "apta_ma100_dji" => vec![p("ma", "Simple moving average days", 100., 50., 300., 10.)],
        "apta_triple_mom" => vec![p("r1", "ROC 1 days", 5., 2., 10., 1.), p("r2", "ROC 2 days", 15., 10., 20., 1.), p("r3", "ROC 3 days", 25., 20., 40., 1.), p("level", "Sum crosses %", 4., 0., 10., 0.5)],
        "apta_roc15" => vec![p("n", "ROC days", 15., 5., 30., 1.), p("level", "Crosses %", 0., -2., 2., 0.5)],
        "apta_six_best" | "apta_six_worst" => vec![p("may_day", "May date (last trading day on or before)", 4., 1., 15., 1.)],
        "apta_nhnl" | "apta_nhnl_nse" => vec![p("exit", "Sell strictly below % (70, 75, 80, 85, 90)",85.,70.,90.,5.), p("entry_strict", "Entry: 0 at/above 90%, 1 above 90%",0.,0.,1.,1.),
            p("entry", "Entry rule: 0 the 90% model, 1 below 25% then up 10 points, 2 back up through 30%, 3 up through 70%",0.,0.,3.,1.), p("alt_exit", "Entry rules 1-3 only: sell on a fall through % (70 or 80)",70.,70.,80.,10.)],
        "apta_breadth_impulse" | "apta_breadth_impulse_nse" => impulse(),
        "apta_breadth_macd" | "apta_breadth_macd_nse" => {
            let mut v = impulse();
            v.extend([p("fast", "MACD fast EMA", 19., 10., 26., 1.), p("slow", "MACD slow EMA", 39., 26., 52., 1.), p("macd_max", "Sell only with MACD % below", 1., 0., 3., 0.25),
                p("denom", "MACD % divided by EMA (19 text / 39 example)", 19., 19., 39., 20.),
                p("from", "Buy only if EMA % was at or below this within the days before (0 = off)", 0., 0., 50., 0.5), p("within", "Days for that move", 10., 1., 30., 1.)]);
            v
        }
        "apta_vix35" => vec![p("buy", "Buy when VIX crosses above", 35., 25., 45., 1.), p("safe", "Hold until VIX at or below", 18., 12., 25., 1.),
            p("vxo", "Use the old VIX (VXO, S&P 100 options; US only): 1 yes, 0 no", 0., 0., 1., 1.)],
        "apta_mrv" => vec![p("avg_n", "Weeks in average", 10., 5., 20., 1.), p("lo", "Average must reach %", 3., 2., 4., 0.25), p("hi", "Not above %", 6., 4., 8., 0.5),
            p("drop", "Buy after a decline from the peak of", 0.5, 0.25, 1., 0.25), p("hold", "Hold weeks [book silent]", 52., 5., 52., 1.)],
        "apta_nasdaq_nyse_rs" => vec![p("n", "Weeks in the ratio's average", 10., 4., 30., 1.), p("monetary", "Also require the 3/5-year yield filter to be favourable: 1 yes, 0 no", 0., 0., 1., 1.)],
        "apta_macd_fullsell" => vec![],
        "apta_ad_roc" => vec![p("n", "Days back", 21., 10., 22., 1.), p("low", "Arm at or below minus", 10000., 5000., 12000., 500.), p("high", "Sell at or above plus", 9000., 5000., 12000., 500.)],
        "apta_ma50_pullback" => vec![p("ma", "Trend average days", 50., 30., 100., 5.), p("short", "Pullback average days", 10., 5., 21., 1.), p("slope", "Rising over days", 10., 1., 20., 1.)],
        "apta_monetary" => vec![],
        "apta_macd" => vec![p("bf", "Buy MACD fast EMA", 12., 6., 13., 1.), p("bs", "Buy MACD slow EMA", 26., 19., 26., 1.), p("bsig", "Buy signal line EMA", 9., 6., 9., 1.),
            p("sf", "Sell MACD fast EMA", 19., 12., 19., 1.), p("ss", "Sell MACD slow EMA", 39., 26., 39., 1.), p("ssig", "Sell signal line EMA", 9., 6., 9., 1.),
            p("stop", "MACD stop (1 on, 0 off)", 1., 0., 1., 1.), p("tf", "Bars: 0 daily, 1 weekly, 2 monthly", 0., 0., 2., 1.)],
        _ => return None,
    })
}

fn roc(c: &[f64], n: usize) -> Vec<f64> {
    (0..c.len()).map(|i| if i >= n { (c[i] / c[i - n] - 1.0) * 100.0 } else { f64::NAN }).collect()
}

/// EMA of advances / (advances + declines); days without breadth data are NaN.
pub fn impulse_ema(a: &[f64], d: &[f64], n: usize) -> Vec<f64> {
    let r: Vec<f64> = a.iter().zip(d).map(|(a, d)| if a + d > 0.0 { a / (a + d) } else { f64::NAN }).collect();
    ema_first(&r, n)
}

/// Requires actual, nonnegative daily counts and a positive denominator, including the warm-up.
pub fn nhnl_input_issue(id: &str, x: &Ctx, from: usize, to: usize) -> Option<&'static str> {
    if from < 9 || from > to || to >= x.r.len() { return Some("Requires nine actual consecutive count observations before the selected start."); }
    let ns=nhnl_series(id);
    let (Some(h),Some(l))=(x.series(ns[0]),x.series(ns[1])) else {return Some(if id.ends_with("_nse") {"Requires the NSE new-high and new-low count series (extra_data/india/NSE_NHNL.csv)."} else {"Requires NYSE new-high and new-low count series (US indices). The NSE twin apta_nhnl_nse runs the same rule on the NSE's own daily 52-week high / low counts (2019-10 onward; R4 #340, declared adaptation, UNVERIFIED)."})};
    if (from-9..=to).any(|i| !h.get(i).zip(l.get(i)).is_some_and(|(&a,&b)| a.is_finite() && b.is_finite() && a>=0. && b>=0. && a.fract()==0. && b.fract()==0. && (a+b).is_finite() && a+b>0.)) {
        return Some("Missing or invalid new-high/new-low counts in the selected interval or its nine-bar warm-up; no values are filled.");
    }
    None
}
pub fn nhnl_params_issue(p: &Params) -> Option<&'static str> {
    let exit=p.get("exit").copied().unwrap_or(85.);
    let strict=p.get("entry_strict").copied().unwrap_or(0.);
    let entry=p.get("entry").copied().unwrap_or(0.);
    let alt=p.get("alt_exit").copied().unwrap_or(70.);
    if ![70.,75.,80.,85.,90.].contains(&exit) || ![0.,1.].contains(&strict) || ![0.,1.,2.,3.].contains(&entry) || ![70.,80.].contains(&alt) {Some("Choose a printed exit level and entry equality option.")} else {None}
}

/// Weekly means of the 3- and 5-year yields: the number of weeks before the first bar, all the means, and for each later one the bar it is known on.
fn monetary_weeks(x: &Ctx) -> Option<(usize, Vec<f64>, Vec<usize>)> {
    let (past, y) = super::history(x, &["DGS3", "DGS5"])?; // R4 #933
    let (y3, y5) = (&y[0], &y[1]);
    let mean = |a: usize, b: usize| { let v: Vec<f64> = (a..b).filter(|&j| y3[j].is_finite() && y5[j].is_finite()).map(|j| (y3[j] + y5[j]) / 2.).collect(); (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64) };
    let week = |d: &str| (days(d) + 3).div_euclid(7);
    // the yields' own complete weeks before the week of the first bar; that week's earlier prints join its mean below
    let old: Vec<i64> = super::full_series("DGS3").map_or(vec![], |m| m.keys().take(past).map(|d| week(d)).collect());
    let (mut avg, mut at, mut a) = (vec![], vec![], 0);
    while a < past && old[a] < week(&x.r[0].date) {
        let b = a + old[a..].iter().take_while(|w| **w == old[a]).count();
        avg.extend(mean(a, b));
        a = b;
    }
    let h_weeks = avg.len();
    let wk = bars(x, 1);
    for (k, &i) in wk.iter().enumerate() {
        let start = if k == 0 { a } else { past + wk[k - 1] + 1 };
        if let Some(v) = mean(start, past + i + 1).filter(|_| i + 1 < x.r.len()) { avg.push(v); at.push(i + 1); }
    }
    Some((h_weeks, avg, at))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() {
        return None;
    }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let c = &x.c;
    let daily: Vec<usize> = (0..x.r.len()).collect();
    let on = |v: f64| v.is_finite();
    Some(match id {
        "apta_nhnl" | "apta_nhnl_nse" => {
            let nse = id.ends_with("_nse");
            if x.native_market.is_some() || !x.r.first().is_some_and(|r| if nse { nhnl_nse_ticker(&r.ticker) } else { r.ticker=="SPX" }) { return None; }
            if nhnl_input_issue(id, x, from, to).is_some() || nhnl_params_issue(p).is_some() { return None; }
            let (past,y)=super::history(x,nhnl_series(id))?; let (h,l)=(&y[0],&y[1]); // R4 #933
            // Compensated summation reduces drift on threshold ties; no rounding or epsilon.
            let average=|i:usize| { let (mut sum,mut correction)=(0.0,0.0);
                for j in i-9..=i { let v=h[j]/(h[j]+l[j]); let y=v-correction; let t=sum+y; correction=(t-sum)-y; sum=t; }
                sum/10. };
            let entry=g("entry") as u8;
            if entry>0 {
                let level=g("alt_exit")/100.;
                let mut low=f64::INFINITY; // entry 1: lowest average since it fell below 25%
                let mut step=|j:usize| -> (bool,bool) {
                    if j<10 {return (false,false);}
                    let (a,q)=(average(j),average(j-1));
                    if !a.is_finite()||!q.is_finite() {low=f64::INFINITY; return (false,false);}
                    let buy=match entry { 1 => { if a<0.25 {low=low.min(a);} let fire=a>=low+0.10-1e-12; if fire {low=f64::INFINITY;} fire }
                        2 => q<0.30 && a>=0.30, _ => q<=0.70 && a>0.70 };
                    (buy, q>=level && a<level)
                };
                let mut held=(0..past).fold(false,|held,j| { let (b,s)=step(j); if held {!s} else {b} });
                return Some(run_long(x,&daily,from,to,|_,i,h| {
                    let (b,s)=step(past+i);
                    if held {held=!s; None} else if !h && b {Some("new-high ratio buy signal".into())} else if h && s {Some("new-high ratio fell through the exit level".into())} else {None}
                }));
            }
            let enters=|avg:f64| if g("entry_strict")>=1. {avg>0.9} else {avg>=0.9};
            // R4 #926: a purchase standing before the window is not entered; a data gap leaves it unknown, so clears it
            let mut held=(9..past+from).fold(false,|held,i| { let a=average(i); if !a.is_finite() { false } else if held { !(a<g("exit")/100.) } else { enters(a) } });
            let mut out=Vec::new(); let mut cur:Option<Trade>=None;
            for i in from..=to {
                let avg=average(past+i);
                if held { held=!(avg<g("exit")/100.); continue; }
                if let Some(mut t)=cur.take() {
                    if avg<g("exit")/100. {t.exit_i=i;t.exit_px=c[i];t.signal_i=i;t.reason="new-high ratio below exit level".into();out.push(t);} else {cur=Some(t);}
                } else if enters(avg) {cur=Some(mk(i,c[i]));}
            }
            if let Some(mut t)=cur {t.exit_i=to;t.exit_px=c[to];t.signal_i=to;t.reason="open".into();t.open=true;out.push(t);}
            out
        }
        "apta_ma200_dji" | "apta_ma100_dji" => {
            // exact-tie safe window sum (apwms::sma): a close equal to the average is not "above" or "below" it (p.48); the
            // running sum of connors::sma drifts by 1e-14 and turned decimal ties into trades (fixed 2026-10-24, authors/appel)
            let ma = super::apwms::sma(c, u("ma"));
            run_long(x, &daily, from, to, |_, i, h| {
                if !on(ma[i]) {
                    None
                } else if !h && c[i] > ma[i] {
                    Some("close above the moving average".into())
                } else if h && c[i] < ma[i] {
                    Some("close below the moving average".into())
                } else {
                    None
                }
            })
        }
        "apta_triple_mom" | "apta_roc15" => {
            let s: Vec<f64> = if id == "apta_triple_mom" {
                let (a, b, d) = (roc(c, u("r1")), roc(c, u("r2")), roc(c, u("r3")));
                (0..c.len()).map(|i| a[i] + b[i] + d[i]).collect()
            } else {
                roc(c, u("n"))
            };
            let lv = g("level");
            run_long(x, &daily, from, to, |_, i, h| {
                if !on(s[i]) {
                    None
                } else if !h && s[i] > lv {
                    Some("momentum crossed above the level".into())
                } else if h && s[i] < lv {
                    Some("momentum crossed below the level".into())
                } else {
                    None
                }
            })
        }
        "apta_six_best" | "apta_six_worst" => {
            let md = (5u32, g("may_day").round() as u32);
            let n = x.r.len();
            let mon = |i: usize| ymd(&x.r[i].date).1;
            let may = |i: usize| {
                let (_, m, dd) = ymd(&x.r[i].date);
                let (_, m2, d2) = ymd(&x.r[i + 1].date);
                (m, dd) <= md && (m2, d2) > md
            };
            let last_oct = |i: usize, k: usize| mon(i) == 10 && i + k < n && mon(i + k) != 10 && (k == 1 || mon(i + 1) == 10);
            let best = id == "apta_six_best";
            run_long(x, &daily, from, to, |_, i, h| {
                if i + 1 >= n {
                    return None;
                }
                let (oct, mayx) = (last_oct(i, if best { 1 } else { 2 }), may(i));
                match (best, h) {
                    (true, false) if oct => Some("last trading day of October".into()),
                    (true, true) if mayx => Some(format!("last trading day on or before May {}", md.1)),
                    (false, false) if mayx => Some("trading day closest to May 4".into()),
                    (false, true) if oct => Some("next-to-last trading day of October".into()),
                    _ => None,
                }
            })
        }
        "apta_breadth_impulse" | "apta_breadth_impulse_nse" | "apta_breadth_macd" | "apta_breadth_macd_nse" => {
            let names = if id.ends_with("_nse") { NSE } else { NYSE };
            let Some((past, ad)) = super::history(x, names) else { return Some(vec![]) }; // R4 #933
            let e = impulse_ema(&ad[0], &ad[1], u("ema_n"));
            let (buy, sell) = (g("buy") / 100.0, g("sell") / 100.0);
            let filt: Vec<f64> = if id.contains("macd") {
                let (f, s) = (ema(c, u("fast")), ema(c, u("slow")));
                let den = if g("denom") >= 29.0 { &s } else { &f };
                (0..c.len()).map(|i| (f[i] - s[i]) / den[i] * 100.0).collect()
            } else {
                vec![f64::NEG_INFINITY; c.len()]
            };
            let mx = if id.contains("macd") { g("macd_max") } else { f64::INFINITY };
            // R4 #926: a buy still in force from the history is not entered; shortcut: there is no price there, so the history exit ignores the MACD filter
            // Zweig's printed thrust (option): the rise to the buy level starts from `from` not more than `within` days back
            let (low, within) = if id.contains("macd") { (g("from") / 100.0, u("within")) } else { (0.0, 0) };
            let thrust = |k: usize| low <= 0.0 || e[k.saturating_sub(within)..k].iter().any(|&q| q <= low);
            let mut held = e[..past].iter().enumerate().fold(false, |h, (k, &v)| if v >= buy && (h || thrust(k)) { true } else if v <= sell { false } else { h });
            run_long(x, &daily, from, to, |_, i, h| {
                let v = e[past + i];
                if held {
                    held = !(v <= sell && filt[i] < mx);
                    None
                } else if !on(v) {
                    None
                } else if !h && v >= buy && thrust(past + i) {
                    Some("breadth EMA rose to the buy level".into())
                } else if h && v <= sell && filt[i] < mx {
                    Some(if mx.is_finite() { format!("breadth EMA at/below sell level and MACD below {mx}%") } else { "breadth EMA fell to the sell level".into() })
                } else {
                    None
                }
            })
        }
        "apta_vix35" => {
            let src = if g("vxo") > 0.5 { "VXO_OHLC.Close" } else { "VIX.Close" };
            let Some(v) = x.series(src) else { return Some(vec![]) };
            let (buy, safe) = (g("buy"), g("safe"));
            let mut prev = f64::NAN;
            run_long(x, &daily, from, to, |_, i, h| {
                if !on(v[i]) {
                    return None;
                }
                let (pv, now) = (prev, v[i]);
                prev = now;
                if !h && pv <= buy && now > buy {
                    Some("VIX crossed above the buy level".into())
                } else if h && now <= safe {
                    Some("VIX at or below the safe level".into())
                } else {
                    None
                }
            })
        }
        "apta_mrv" => {
            let idx = bars(x, 1);
            let w: Vec<f64> = (0..idx.len()).map(|k| if k > 0 { (c[idx[k]] / c[idx[k - 1]] - 1.0).abs() * 100.0 } else { f64::NAN }).collect();
            let avg = sma(&w, u("avg_n"));
            let (lo, hi, drop, hold) = (g("lo"), g("hi"), g("drop"), u("hold"));
            // state: 0 idle, 1 armed (tracking the peak), 2 blocked (was above hi), 3 after a signal (waiting for a turn up)
            let (mut st, mut peak, mut entry_k) = (0u8, f64::NAN, 0usize);
            run_long(x, &idx, from, to, |k, _, h| {
                let a = avg[k];
                let mut fire = false;
                if on(a) {
                    if a > hi {
                        st = 2;
                    } else {
                        match st {
                            2 if a < lo => st = 0,
                            3 if k > 0 && a > avg[k - 1] && a >= lo => (st, peak) = (1, a),
                            3 if a < lo => st = 0,
                            0 if a >= lo => (st, peak) = (1, a),
                            1 => {
                                peak = peak.max(a);
                                if a <= peak - drop + 1e-12 {
                                    (st, fire) = (3, true);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                if h {
                    (k >= entry_k + hold).then(|| format!("{hold} weeks after the signal"))
                } else if fire {
                    entry_k = k;
                    Some("volatility average fell 0.5 from its peak".into())
                } else {
                    None
                }
            })
        }
        "apta_nasdaq_nyse_rs" => {
            // lane F3 (R4 #294 (2)): weekly Nasdaq/NYSE ratio vs its ten-week simple average (p.31, Steps 1-4)
            let Some((past, y)) = super::history(x, &["NASDAQ_COMP", "NYSE_COMP"]) else { return Some(vec![]) }; // R4 #933
            let (nq, ny) = (&y[0], &y[1]);
            let wk = bars(x, 1);
            let old = super::history_weeks(&super::history_dates(x, "NASDAQ_COMP"), past, |j| nq[j].is_finite() && ny[j].is_finite());
            // each index's weekly close = its last close inside the traded instrument's week (a holiday bar without one looks back)
            let h = old.len();
            let r: Vec<f64> = old.iter().map(|&j| nq[j] / ny[j]).chain(wk.iter().enumerate().map(|(k, &i)| {
                let start = if k == 0 { 0 } else { past + wk[k - 1] + 1 };
                (start..=past + i).rev().find(|&j| nq[j].is_finite() && ny[j].is_finite()).map_or(f64::NAN, |j| nq[j] / ny[j])
            })).collect();
            let n = u("n");
            let avg: Vec<f64> = (0..r.len()).map(|k| if k + 1 >= n { r[k + 1 - n..=k].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect();
            // R4 #926: a purchase still standing from the weeks before bar 0 is not entered; wait for its sell
            let mut held = (0..h).fold(false, |held, k| if !on(r[k]) || !on(avg[k]) { held } else if held { r[k] >= avg[k] } else { r[k] > avg[k] });
            // option (p.40): long only while the yield filter is favourable too, both read at the week's close
            let joint = g("monetary") > 0.5;
            let money = if joint { Some(monetary_weeks(x)?) } else { None };
            let (mut m, mut fav) = (33, false);
            let mut yields = |upto: Option<usize>| money.as_ref().is_none_or(|(hw, v, at)| {
                while m < v.len() && (m < *hw || upto.is_some_and(|i| at[m - hw] <= i)) {
                    if v[m] < v[m - 33] - 1e-9 { fav = true } else if v[m] > v[m - 33] + 1e-9 { fav = false }
                    m += 1;
                }
                fav
            });
            let mut rs = held;
            held = held && yields(None);
            run_long(x, &wk, from, to, |k, i, holding| {
                let k = h + k;
                if on(r[k]) && on(avg[k]) { if r[k] > avg[k] { rs = true } else if r[k] < avg[k] { rs = false } }
                let long = yields(Some(i)) && rs;
                if held { held = long; None }
                else if !holding && long { Some(if joint { "Nasdaq/NYSE ratio and yield filter both favourable: buy at the week's close" } else { "Nasdaq/NYSE ratio above its ten-week average: buy at the week's close" }.into()) }
                else if holding && !long { Some(if joint { "Nasdaq/NYSE ratio or yield filter unfavourable: sell at the week's close" } else { "Nasdaq/NYSE ratio below its ten-week average: sell at the week's close" }.into()) }
                else { None }
            })
        }
        "apta_monetary" => {
            // lane K1: weekly mean of the 3- and 5-year yields against 33 weeks earlier (p.37); R4 #372 fill on the next week's first close
            let (h_weeks, avg, at) = monetary_weeks(x)?;
            // R4 #926: a buy still in force from the history weeks is not entered
            let mut held = (33..h_weeks).fold(false, |h, k| if avg[k] < avg[k - 33] - 1e-9 { true } else if avg[k] > avg[k - 33] + 1e-9 { false } else { h });
            run_long(x, &at, from, to, |k, _, h| {
                let k = h_weeks + k;
                if k < 33 { None }
                else if held { held = !(avg[k] > avg[k - 33] + 1e-9); None }
                else if !h && avg[k] < avg[k - 33] - 1e-9 { Some("3/5-year yield average below 33 weeks earlier: buy".into()) }
                else if h && avg[k] > avg[k - 33] + 1e-9 { Some("3/5-year yield average above 33 weeks earlier: sell".into()) }
                else { None }
            })
        }
        "apta_macd_fullsell" => {
            let line: Vec<f64> = ema(c, 19).iter().zip(&ema(c, 39)).map(|(a, b)| a - b).collect();
            run_long(x, &daily, from, to, |_, i, h| {
                if i == 0 || !on(line[i - 1]) { return None; }
                if h && line[i] < 0.0 && line[i] < line[i - 1] { Some("19-39 MACD falling below 0".into()) }
                else if !h && line[i] > line[i - 1] { Some("19-39 MACD turned up".into()) }
                else { None }
            })
        }
        "apta_ad_roc" => {
            let Some((past, ad)) = super::history(x, NYSE) else { return Some(vec![]) };
            let net: Vec<f64> = ad[0].iter().zip(&ad[1]).map(|(a, d)| a - d).collect();
            let n = u("n");
            // change of the A-D line over n days = the sum of the last n daily net advances; a missing day leaves it unknown
            let roc = |j: usize| if j + 1 >= n { net[j + 1 - n..=j].iter().sum::<f64>() } else { f64::NAN };
            let (low, high) = (-g("low"), g("high"));
            let (mut armed, mut prev) = (false, f64::NAN);
            let mut step = |j: usize| -> (bool, bool) {
                let v = roc(j);
                if !on(v) { (armed, prev) = (false, f64::NAN); return (false, false); }
                let buy = armed && v > prev;
                if buy { armed = false }
                if v <= low { armed = true }
                prev = v;
                (buy, v >= high)
            };
            let mut held = (0..past).fold(false, |h, j| { let (b, s) = step(j); if h { !s } else { b } });
            run_long(x, &daily, from, to, |_, i, h| {
                let (b, s) = step(past + i);
                if held { held = !s; None }
                else if !h && b { Some("A-D line change turned up from oversold".into()) }
                else if h && s { Some("A-D line change reached the overbought level".into()) }
                else { None }
            })
        }
        "apta_ma50_pullback" => {
            let (ma, short, slope) = (super::apwms::sma(c, u("ma")), super::apwms::sma(c, u("short")), u("slope"));
            run_long(x, &daily, from, to, |_, i, h| {
                if i < slope || !on(ma[i - slope]) || !on(short[i]) { return None; }
                let rising = ma[i] > ma[i - slope];
                if !h && rising && c[i] <= short[i] { Some("close at or below the short average in a rising trend".into()) }
                else if h && !rising { Some("trend average no longer rising".into()) }
                else { None }
            })
        }
        "apta_macd" => macd_run(x, from, to, &Macd {
            buy: (u("bf"), u("bs"), u("bsig")), sell: (u("sf"), u("ss"), u("ssig")),
            both_above: false, sell_on_buy: false, stop: g("stop") > 0.5, tf: g("tf").round().clamp(0., 2.) as u8,
        }),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn apta_monetary_33_weeks_tie_and_next_week_fill() {
        // one bar a week; average yield 6 in week 0, then 5, then 6 from week 36
        // 40 Fridays from 5 Jan 2001
        let friday = |k: usize| { let (mut m, mut d) = (1, 5 + 7 * k); for len in [31, 28, 31, 30, 31, 30, 31, 31, 30] { if d <= len { break; } d -= len; m += 1; } format!("2001-{m:02}-{d:02}") };
        let r: Vec<crate::Row> = (0..40).map(|k| crate::Row { ticker: "SPX".into(), date: friday(k), open: 10., high: 10., low: 10., close: 10., volume: None }).collect();
        let mut x = crate::books::Ctx::new(&r, &r, &[]);
        let v: Vec<f64> = (0..40).map(|k| if k == 0 || k >= 36 { 6. } else { 5. }).collect();
        x.extra.insert("DGS3".into(), v.iter().map(|y| y - 1.).collect());
        x.extra.insert("DGS5".into(), v.iter().map(|y| y + 1.).collect());
        let t = super::run("apta_monetary", &x, 0, 39, &Default::default()).unwrap();
        // week 33 is below week 0: buy on week 34's bar; week 34 ties week 1: hold; week 36 is higher: sell on week 37's bar
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].open), (1, 34, 37, false));
    }
    #[test]
    fn f3_nasdaq_nyse_rs_weekly_ratio_vs_ten_week_average() {
        // 12 Fridays; Nasdaq/NYSE ratio flat at 1 for ten weeks, then up (buy at week 11's close), then down (sell at week 12's)
        let r: Vec<crate::Row> = (0..12).map(|k| crate::Row { ticker: "SPX".into(), date: crate::books::apta::tests_friday(k), open: 10., high: 10., low: 10., close: 10. + k as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let nq: Vec<f64> = (0..12).map(|k| if k == 10 { 120. } else if k == 11 { 80. } else { 100. }).collect();
        x.extra.insert("NASDAQ_COMP".into(), nq);
        x.extra.insert("NYSE_COMP".into(), vec![100.; 12]);
        let t = run("apta_nasdaq_nyse_rs", &x, 0, 11, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].open), (10, 11, false));
        // apsmts cats and dogs on the same series: .20 EMA from the first ratio; up week 11 -> buy, down week 12 -> sell
        let t = crate::books::apsmts::run("apsmts_cats_dogs", &x, 0, 11, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 10, 11));
    }
    use super::*;
    use crate::Row;
    fn rows(cl: &[f64]) -> Vec<Row> {
        cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + (i / 28) % 12, 1 + i % 28),
            open: c, high: c, low: c, close: c, volume: None }).collect()
    }
    #[test]
    fn nhnl_selected_start_equality_and_strict_exit() {
        let mut r = rows(&[100.; 25]); for row in &mut r {row.ticker="SPX".into();}
        let mut x = Ctx::new(&r, &r, &[]);
        // Exactly 90% for the first ten bars, then 80%. Flat at selected start.
        let mut highs = vec![9.; 25];
        let mut lows = vec![1.; 25];
        for i in 10..25 { highs[i]=8.; lows[i]=2.; }
        x.extra.insert("NYSE_NEW_HIGHS".into(), highs);
        x.extra.insert("NYSE_NEW_LOWS".into(), lows);
        let t=run("apta_nhnl", &x, 9, 24, &Params::new()).unwrap();
        assert_eq!(t.len(),1);
        assert_eq!((t[0].legs[0].i,t[0].exit_i,t[0].open),(9,15,false)); // 85% at 14 is not below
        let t=run("apta_nhnl", &x, 9, 24, &Params::from([("entry_strict".into(),1.)])).unwrap();
        assert!(t.is_empty()); // caption > 90%, not equality
        for (level,exit,open) in [(90.,10,false),(85.,15,false),(80.,24,true),(75.,24,true),(70.,24,true)] {
            let t=run("apta_nhnl",&x,9,24,&Params::from([("exit".into(),level)])).unwrap();
            assert_eq!((t[0].exit_i,t[0].open),(exit,open),"{level}");
        }
        // A selected start with nine valid observations begins flat even if a prior buy was possible.
        let t=run("apta_nhnl", &x, 10, 24, &Params::new()).unwrap();
        assert!(t.is_empty());
    }
    #[test]
    fn r4_1275_cards_date_signal_i_on_the_exit_bar() {
        // rises, then falls: the trade closes (or is open at the last bar)
        let px: Vec<f64> = (0..300).map(|i| 100. + if i < 200 { i as f64 + (i % 7) as f64 } else { 400. - i as f64 }).collect();
        let r = rows(&px);
        let x = Ctx::new(&r, &r, &[]);
        for id in ["apta_macd_fullsell", "apta_ma50_pullback"] {
            let got = run(id, &x, 0, 299, &Params::new()).unwrap();
            assert!(!got.is_empty(), "{id}");
            for t in &got { assert_eq!(t.signal_i, t.exit_i, "{id}"); }
        }
    }

    #[test]
    fn nhnl_terminal_bar_entry_is_reported_as_open() {
        let mut r=rows(&[100.; 12]); for row in &mut r {row.ticker="SPX".into();} r[11].close=103.;r[11].open=103.;r[11].high=103.;r[11].low=103.;
        let mut x=Ctx::new(&r,&r,&[]);
        let mut highs=vec![8.;12]; let mut lows=vec![2.;12];
        // Nine ratios of 8/9 followed by 1.0 reach 90% on the terminal bar;
        // the preceding average is below 90%.
        highs[11]=10.; lows[11]=0.;
        for i in 2..11 {highs[i]=8.; lows[i]=1.;}
        x.extra.insert("NYSE_NEW_HIGHS".into(),highs);x.extra.insert("NYSE_NEW_LOWS".into(),lows);
        let trades=run("apta_nhnl",&x,10,11,&Params::new()).unwrap();
        assert_eq!(trades.len(),1);let t=&trades[0];
        assert_eq!((t.legs[0].i,t.signal_i,t.exit_i,t.open),(11,11,11,true));
        assert_eq!((t.legs[0].px,t.exit_px),(103.,103.));
        assert_eq!(t.reason,"open");
        let account=crate::normalized_run(&x,trades,10,11,0.).unwrap();
        assert_eq!(account.trades.len(),1);assert!(account.trades[0].open);
        assert_eq!(account.trades[0].legs[0].i,11);
        assert!(run("apta_nhnl",&x,10,11,&Params::from([("entry_strict".into(),1.)])).unwrap().is_empty());
    }
    #[test]
    fn nhnl_refuses_missing_or_invalid_warmup_and_window() {
        let mut r=rows(&[100.; 25]); for row in &mut r {row.ticker="SPX".into();} let mut x=Ctx::new(&r,&r,&[]);
        x.extra.insert("NYSE_NEW_HIGHS".into(),vec![9.;25]);
        x.extra.insert("NYSE_NEW_LOWS".into(),vec![1.;25]);
        assert!(run("apta_nhnl",&x,8,24,&Params::new()).is_none());
        x.extra.get_mut("NYSE_NEW_HIGHS").unwrap()[4]=f64::NAN;
        assert!(run("apta_nhnl",&x,10,24,&Params::new()).is_none());
        assert!(run("apta_nhnl",&x,14,24,&Params::new()).is_some());
        x.extra.get_mut("NYSE_NEW_LOWS").unwrap()[18]=0.;
        x.extra.get_mut("NYSE_NEW_HIGHS").unwrap()[18]=0.;
        assert!(run("apta_nhnl",&x,14,24,&Params::new()).is_none());
        x.extra.get_mut("NYSE_NEW_HIGHS").unwrap()[18]=8.5;
        assert!(run("apta_nhnl",&x,14,24,&Params::new()).is_none());
    }
    #[test]
    fn nhnl_admission_is_spx_only_and_readiness_checks_the_warmup() {
        let mut r=rows(&[100.; 30]); for row in &mut r {row.ticker="SPX".into();}
        let mut x=Ctx::new(&r,&r,&[]);
        x.extra.insert("NYSE_NEW_HIGHS".into(),vec![9.;30]);
        x.extra.insert("NYSE_NEW_LOWS".into(),vec![1.;30]);
        let def=catalogue().into_iter().find(|d| d.id=="apta_nhnl").unwrap();
        assert_eq!(family_of(def.id).unwrap().0,"apta_nhnl");
        assert!(!crate::instrument_policy::reviewed_cash_rule(&def)); // arbitrary selected runs are not individually certified
        assert!(crate::instrument_policy::check(&def,"SPX",false).is_none());
        for ticker in ["SPY","NDX","NIFTY 50","AAPL"] {assert!(crate::instrument_policy::check(&def,ticker,ticker=="AAPL").is_some());}
        let wrong=rows(&[100.; 30]); let mut wrong_ctx=Ctx::new(&wrong,&wrong,&[]);
        wrong_ctx.extra.insert("NYSE_NEW_HIGHS".into(),vec![9.;30]); wrong_ctx.extra.insert("NYSE_NEW_LOWS".into(),vec![1.;30]);
        assert!(run("apta_nhnl",&wrong_ctx,9,29,&Params::new()).is_none());
        assert!(crate::instrument_policy::metadata_json(&def).contains("\"independent_selected_ledger_checked\":false"));
        assert!(crate::readiness::check(&x,&def,9,29,&Params::new()).is_none());
        x.extra.get_mut("NYSE_NEW_HIGHS").unwrap()[4]=f64::NAN;
        assert_eq!(crate::readiness::check(&x,&def,10,29,&Params::new()).unwrap().status,"needs_data");
        assert!(crate::readiness::check(&x,&def,14,29,&Params::new()).is_none());
        assert_eq!(crate::readiness::check(&x,&def,14,29,&Params::from([("exit".into(),82.)])).unwrap().status,"not_testable");
    }
    #[test]
    fn nhnl_nse_twin_runs_on_nse_counts_and_indices_only_and_leaves_the_nyse_rule_alone() {
        let mk=|tk:&str|{let mut r=rows(&[100.; 30]); for row in &mut r {row.ticker=tk.into();} r};
        let (r,rs)=(mk("NIFTY 50"),mk("SPX"));
        let mut x=Ctx::new(&r,&r,&[]);
        let mut hi=vec![9.;30]; let mut lo=vec![1.;30]; for i in 20..30 {hi[i]=7.; lo[i]=3.;}
        x.extra.insert("NSE_NHNL.NH".into(),hi.clone()); x.extra.insert("NSE_NHNL.NL".into(),lo.clone());
        let def=catalogue().into_iter().find(|d| d.id=="apta_nhnl_nse").unwrap();
        let t=run("apta_nhnl_nse",&x,9,29,&Params::new()).unwrap();
        assert_eq!(t.len(),1); assert_eq!((t[0].legs[0].i,t[0].exit_i,t[0].open),(9,22,false)); // 10-day mean: 7 bars at .9 + 3 at .7 = .84 < .85 at bar 22 (ratio .7 from bar 20)
        for tk in ["NIFTY 50","NIFTYBANK","NIFTYMIDCAP100"] {assert!(crate::instrument_policy::check(&def,tk,false).is_none(),"{tk}");}
        for tk in ["SPX","SPY","NDX"] {assert!(crate::instrument_policy::check(&def,tk,false).is_some(),"{tk}");}
        assert!(crate::instrument_policy::check(&def,"RELIANCE",true).is_some());
        assert!(crate::readiness::check(&x,&def,9,29,&Params::new()).is_none());
        x.extra.get_mut("NSE_NHNL.NL").unwrap()[3]=f64::NAN;
        assert_eq!(crate::readiness::check(&x,&def,9,29,&Params::new()).unwrap().status,"needs_data");
        // NYSE series do not feed the twin, NSE series do not feed the NYSE rule, and SPX is refused for the twin
        let mut y=Ctx::new(&rs,&rs,&[]); y.extra.insert("NSE_NHNL.NH".into(),hi); y.extra.insert("NSE_NHNL.NL".into(),lo);
        assert!(run("apta_nhnl_nse",&y,9,29,&Params::new()).is_none() && run("apta_nhnl",&y,9,29,&Params::new()).is_none());
        let mut z=Ctx::new(&r,&r,&[]); z.extra.insert("NYSE_NEW_HIGHS".into(),vec![9.;30]); z.extra.insert("NYSE_NEW_LOWS".into(),vec![1.;30]);
        assert!(run("apta_nhnl_nse",&z,9,29,&Params::new()).is_none());
    }
    /// Lane U4 (Q30) reference feed: `APTA_DUMP=outdir APTA_DIR=<futures/norgate-us-indices-20200908> APTA_ADV=<NYSE_ADV_DEC.csv> [APTA_FROM=1970-12-01 APTA_TO=2004-06-14]
    /// cargo test --release apta_u4_dump -- --ignored` writes <id>.tsv (entry date, price, exit date, price, open) for the four cards on their book index.
    #[test]
    #[ignore]
    fn apta_u4_dump() {
        let (Ok(out), Ok(dir), Ok(adv)) = (std::env::var("APTA_DUMP"), std::env::var("APTA_DIR"), std::env::var("APTA_ADV")) else { return };
        let mut data = std::collections::BTreeMap::new();
        crate::futures::load_nya(std::path::Path::new(&dir), &mut data);
        crate::futures::load_comp(std::path::Path::new(&dir), &mut data);
        let ab: std::collections::BTreeMap<String, (f64, f64)> = std::fs::read_to_string(adv).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect(); Some((f[0].to_string(), (f[1].parse().ok()?, f[2].parse().ok()?))) }).collect();
        let (lo, hi) = (std::env::var("APTA_FROM").unwrap_or("0000".into()), std::env::var("APTA_TO").unwrap_or("9999".into()));
        for (tk, ids) in [(crate::futures::NYA_TICKER, vec!["apta_breadth_impulse", "apta_breadth_macd"]), (crate::futures::COMP_TICKER, vec!["apta_roc15", "apta_triple_mom"])] {
            let rows = &data[tk];
            let mut x = Ctx::new(rows, rows, &[]);
            x.extra.insert("NYSE_ADV_DEC.Advances".into(), rows.iter().map(|r| ab.get(&r.date).map_or(f64::NAN, |v| v.0)).collect());
            x.extra.insert("NYSE_ADV_DEC.Declines".into(), rows.iter().map(|r| ab.get(&r.date).map_or(f64::NAN, |v| v.1)).collect());
            let (a, b) = (rows.iter().position(|r| r.date >= lo).unwrap(), rows.iter().rposition(|r| r.date <= hi).unwrap());
            for id in ids {
                let def = catalogue().into_iter().find(|d| d.id == id).unwrap();
                assert!(crate::instrument_policy::check(&def, tk, false).is_none(), "{id} on {tk}");
                let t = run(id, &x, a, b, &Params::new()).unwrap();
                let mut o = String::new();
                for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\n", rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open); }
                std::fs::write(format!("{out}/{id}.tsv"), o).unwrap();
            }
        }
    }
    #[test]
    fn ema_is_seeded_by_the_simple_average_and_uses_2_over_n_plus_1() {
        let e = ema(&[1., 2., 3., 4.], 3);
        assert!(e[1].is_nan());
        assert_eq!(e[2], 2.0);
        assert!((e[3] - 3.0).abs() < 1e-12); // 2 + 0.5*(4-2)
        // worksheet p.144: .517 then .621 -> .536
        let w = ema_first(&[0.517, 0.621], 10);
        assert!((w[1] - 0.5359).abs() < 1e-3);
    }
    #[test]
    fn triple_momentum_buys_above_and_sells_below_four_percent() {
        let mut cl = vec![100.0; 40];
        for (k, v) in cl.iter_mut().enumerate().skip(30) {
            *v = 100.0 + 2.0 * (k - 29) as f64; // rally
        }
        cl.extend([95.0; 30]);
        let r = rows(&cl);
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("apta_triple_mom", &x, 0, cl.len() - 1, &Params::new()).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].legs[0].i, 30); // 5d ROC 2% + 15d 2% + 25d 2% = 6% > 4 on the first up day
        assert!(!ts[0].open && ts[0].exit_i == 40);
    }
    #[test]
    fn weekly_bars_end_on_the_last_trading_day_of_each_week() {
        let r: Vec<Row> = ["2024-01-04", "2024-01-05", "2024-01-08", "2024-01-12", "2024-01-15"].iter()
            .map(|d| Row { ticker: "T".into(), date: d.to_string(), open: 1., high: 1., low: 1., close: 1., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(bars(&x, 1), vec![1, 3]); // Fri 5th, Fri 12th; Mon 15th is unfinished
        assert_eq!(bars(&x, 2), Vec::<usize>::new());
    }
}

// Instrument admission: Appel 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/appel/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"apta"|"apmacd"|"apwms"|"apsmts"|"apoi") && (crate::books::apta::reviewed(def.id) || crate::books::apmacd::reviewed(def.id) || crate::books::apwms::reviewed(def.id) || crate::books::apsmts::reviewed(def.id) || crate::books::apoi::reviewed(def.id)),
    label: "Gerald Appel tested these models on the Dow, the NYSE Index, the Nasdaq Composite or the S&P 500 with NYSE breadth; index, ETF and stock runs (US and India, India with NSE breadth and India VIX) are a declared application, not the author's test. Cash-index shorts are hypothetical exposure.",
    basis: "Gerald Appel: Technical Analysis - Power Tools (2005) 200/100-day Dow crossings, Triple Momentum, 15-day ROC, best/worst six months, Daily Breadth Impulse (with the MACD filter), VIX 35/18, MACD 12-26/19-39; the 1996 MACD booklet rule sets and A-D super stay-in; Winning Market Systems TRIN, up/down volume, Shadow Line, 10-day A-D total and Haurlan indices; Stock Market Trading Systems (with Hitschler) penetration, confirming, shifting, MMACDTS, lead-time, chord, A-D overbought/oversold and 25-day channel systems; Opportunity Investing presidential strategies. Reviewed in authors/appel/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Close fills; no costs; the book's statistics are not reproduced.",
};
