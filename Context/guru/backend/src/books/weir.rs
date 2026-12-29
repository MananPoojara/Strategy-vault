//! Lane K4 (19 Dec 2026, D016335; lead assignment 06:44): Deborah Weir, "Timing the Market" (Wiley 2004). Two printed rules with printed trade tables, book id `weir`:
//! (1) ch.13 pp.148-150, Table 13.1: the S&P 500 traded on the MACD line, "buy when the line crosses zero and moves up, and sell when it crosses zero and descends" (12-day and 26-day exponential averages);
//! (2) ch.5 p.56, Table 5.1: "sell stocks when the 10-year note reached 10 percent and then bought stocks when the note retreated below that amount" (FRED DGS10, R4 #372 lag).
//! The 10-year minus 3-month spread sign (ch.2 pp.27-28) is not coded: the book calls buy and sell "terms of art" and its dates do not follow the sign changes. Reference authors/catalog-1214/k4/weir_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "weir";
pub const ID_MACD: &str = "weir_macd_zero";
pub const ID_NOTE: &str = "weir_ten_year_10pct";
// Lane K2 (29 Dec 2026, R4 #1208): the yield-curve, fed-funds, put/call, moving-average, gold and duration rules.
// A yield of day t is usable from the close of t+1 (R4 #372); monthly Moody's yields of month m-1 from the 2nd trading day of month m.
// Reference authors/conv-1123/weir/weir2_ref.py. 4473 (REITs when the curve inverts) is not coded: no REIT ticker to trade.
pub const ID_CURVE: &str = "weir_yield_curve";
pub const ID_COMP: &str = "weir_yield_composite";
pub const ID_FED: &str = "weir_fed_rescue";
pub const ID_VIX: &str = "weir_vix_ma";
pub const ID_PC: &str = "weir_put_call";
pub const ID_MA: &str = "weir_ma_cross";
pub const ID_GOLD: &str = "weir_steep_gold";
pub const ID_DUR: &str = "weir_duration";
pub const K2_IDS: &[&str] = &[ID_CURVE, ID_COMP, ID_FED, ID_VIX, ID_PC, ID_MA, ID_GOLD, ID_DUR];
pub const POLICY_KIND: (&str, &[&str]) = ("index_or_etf", &["index", "etf"]);
pub const POLICY_BASIS: &str = "Weir, Timing the Market (2006) ch.13 pp.148-150 and ch.5 p.56: rules for the S&P 500 (MACD line crossing zero; the 10-year note at 10 percent); run on the S&P 500 and its ETF only, UNVERIFIED";

const NOTE_MACD: &str = "[HELD, no figures published (lead ruling 0j rule 3): no stated reading reproduces the printed Table 13.1] The book prints (ch.13, pp.148-150): the 12-day and 26-day exponential averages of the S&P 500; \"the trigger for a trade occurs when the moving average crosses zero: buy when the line crosses zero and moves up, and sell when it crosses zero and descends\". Table 13.1 lists nine signals from 22 Apr to 31 Oct 2002 (buy 22 Apr 1107.64, sell 1 May 1086.17, buy 15 May 1091.07, sell 5 Jun 1049.90, buy 26 Jun 973.52, sell 8 Jul 976.98, buy 1 Aug 884.66, sell 3 Sep 878.02, buy 11 Oct 835.32; the active portfolio -5 percent, the passive -22 percent); the printed levels are the S&P 500 closes of those days. Readings tried against the table on the S&P 500: the plain 12/26 line crossing zero (exponential averages) gives only buy 19 Aug and sell 4 Sep in that window; the histogram (line minus its 9-day exponential average) matches two of the nine printed signals exactly (3 Sep sell, 11 Oct buy); no stated length of the two averages or of the signal line was found to give the printed dates. The printed trades therefore cannot be tied to a stated rule, and the card stays NotTestable with the mismatch stated (R4 #339/#484). The coded code is the plain line as printed, with a signal parameter for the histogram, kept for the reference only.";
const NOTE_NOTE: &str = "[Rule with a printed trade table not reproduced; 2 card-specific unstated choices (R4 #339/#372/#936), declared adaptation (R4 #340)] The book prints (ch.5, p.56, Table 5.1): \"If you had done nothing more than sell stocks when the 10-year note reached 10 percent and then bought stocks when the note retreated below that amount\"; the table lists Oct 1979 sell (10.30), Jun 1980 buy (9.78), Jul 1980 sell (10.25), Aug 1987 buy (8.76), 15 Oct 1987 sell (10.19), 1 Nov 1987 buy (8.86). Counted choices: (1) the note is looked at daily on FRED DGS10 (the table dates read like monthly looks, so a monthly look is another reading); (2) a value of exactly 10 counts as reached (a sell). The first known value is not a retreat below 10: nothing is bought until the note has been at 10 or more and then retreats (R4 #936). On the fund (SPY, from 1993) the note has been below 10 percent throughout, the last crossing came before the data begins, so there is no trade. Not counted: a day without a print keeps the state (data); R4 #372 lag: the print of day t is public from the close of t+1 and the order fills at the open after that (#404 fill). Declared adaptation (R4 #340): price only, no dividends and no bond leg (the book adds the note's coupon). The table is not reproduced: the vault's S&P 500 starts in 1983; the first value at or above 10 percent in October 1987 is the 14 Oct print of 10.13 (the 15 Oct print is 10.18, not the printed 10.19), which sells at the 16 Oct open; the daily rule buys back at the 22 Oct open after the print of 9.40 on 20 Oct, the printed buy is 1 Nov at 8.86; and the printed Aug 1987 buy follows the note's fall below 10 percent in 1985 by about two years (our rule is long from 5 Nov 1985 after three short whipsaws in mid-1985).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: ID_MACD, name: "Weir MACD line zero cross on the S&P 500: long above zero, cash below", group: "Weir · Timing the Market",
            session: 0, dir: "Long", status: Status::NotTestable("Withheld (0j rule 3): the printed Table 13.1 (nine signals, 22 Apr to 31 Oct 2002) is not reproduced by the plain 12/26 line (two signals in that window) nor by the 12/26/9 histogram (two of nine printed dates); no stated reading fits, so no figures are published"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
                "F|the MACD line = 12-day exponential average minus 26-day exponential average of the closes (ch.13 p.148)",
                "E|buy when the line crosses zero and moves up (p.149)",
                "X|sell (to cash) when it crosses zero and descends (p.149)"],
            notes: NOTE_MACD, claim: None },
        StrategyDef { id: ID_NOTE, name: "Weir 10-year note at 10 percent: out of stocks at 10 percent or more, back in below", group: "Weir · Timing the Market",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DGS10"], book: BOOK, rules: &[
                "F|the 10-year Treasury note yield (ch.5 Table 5.1)",
                "E|buy stocks when the note retreats below 10 percent (p.56)",
                "X|sell stocks when the 10-year note reaches 10 percent (p.56)"],
            notes: NOTE_NOTE, claim: None },
        card(ID_CURVE, "Weir yield curve: out of stocks when 10-year minus 3-month is negative, back when the money-market curve is normal", &["DGS10", "DTB3", "DTB6", "DGS1"], &[
            "F|10-year note minus 3-month bill, and the 3-month, 6-month and 1-year yields (ch.2-3, pp.27-53)",
            "X|sell stocks when the 10-year minus 3-month spread is negative",
            "E|buy back when it is positive again and 3 months < 6 months < 1 year (p.52-53)"],
          "[Unverified; 2 choices] Daily yields (the book: investors use daily rates). (1) One negative day sells, one day with both entry conditions buys, no holding period; (2) fill at the next open. Option confirm = 0 is the chapter 2 rule without the money-market test. 6-month is FRED DTB6 (discount basis, like DTB3), 1-year is DGS1. Compare with Table 8.1 (p.85): our data starts later than the 1960 table, and Table 8.1 applies all four Part One conditions (card weir_yield_composite). Checked on the S&P 500 (reference): sold at the open of 31 Jul 2000 as the book does (1 Aug 2000); the book's October 1989 sale does not appear; bought back 12 Apr 2001, and many one-to-three day exits follow from acting on one negative day."),
        card(ID_COMP, "Weir Part One rule: funds rate, money-market curve, quality spread and 10-year minus 3-month together", &["DGS10", "DTB3", "DTB6", "DGS1", "DFF", "BAA_M", "AAA_M"], &[
            "E|buy when the funds rate is declining, 3 months < 6 months < 1 year, quality spreads are shrinking and the 10-year minus 3-month spread is positive (p.84)",
            "X|sell when the funds rate is rising, the spread is negative and quality spreads are expanding (p.84)",
            "X|or when the 10-year note yields more than 10 percent (p.84)"],
          "[Unverified; 3 choices] The book gives no measure for declining, rising, shrinking or expanding: (1) one month against the month before (funds rate: average of the last 21 prints against the 21 before; quality spread: the last two published months); (2) quality spread = Moody's Baa minus Aaa monthly yields; (3) fill at the next open. Read as written: the three sell conditions are joined by and, the 10 percent rule stands alone. Table 8.1 compared on the S&P 500 (reference): sold 16 Oct 1987 as printed (15 Oct); bought back 4 Nov 1987 (printed 20 Oct); no October 1989 or July 1998 sale; sold 6 Sep 2000 (printed 1 Aug 2000); bought 14 Jun 2001 (printed 20 Sep 2001)."),
        card(ID_FED, "Weir Federal Reserve rescue: buy after a crash once the funds rate drops half a point", &["DFF"], &[
            "F|a stock market crash, then the effective funds rate (p.92)",
            "E|buy when the funds rate has fallen by at least 0.5 point within a few days of the crash",
            "X|no exit is printed on p.92: held 252 sessions (our choice)"],
          "[Unverified; 3 choices] (1) Crash = a close 4.5 percent or more below the previous close; (2) a few days = the crash day and the 5 sessions after it, measured from the funds rate of the day before the crash; (3) no exit is printed on p.92: held 252 sessions. The effective rate (FRED DFF) moves by more than half a point on ordinary days around quarter ends, so a fall is not always a Federal Reserve decision. Compared with the three printed buys on the S&P 500: bought 22 Oct 1987 (printed 20 Oct) and 19 Sep 2001 (printed 20 Sep); no trade for 4 Sep 1998, the funds rate did not fall half a point within the five sessions."),
        card(ID_VIX, "Weir VIX 12 and 26 day averages: out when they cross up together, back in when they cross down", &[], &[
            "F|12-day and 26-day moving averages of the VIX (p.143)",
            "X|sell the S&P 500 when the 12-day is above the 26-day and both are rising",
            "E|buy when the 12-day is below the 26-day and both are falling"],
          "[Unverified; 2 choices] (1) Exponential averages (the next chapter uses the same 12 and 26 as exponential averages; option ma = 0 simple); (2) fill at the next open. Starts in cash until the first buy. pp.127 and 167 read a change in the VIX's direction with the 12/26 lines as well. Checked on 2002: sold 4 Jun (printed early June), bought back 19 Aug (printed early August)."),
        card(ID_PC, "Weir put/call ratio: buy at 100 percent or more, sell at 60 percent or less (SPY option volume)", &["OPT_PCR"], &[
            "F|put volume divided by call volume on S&P 500 options (p.116, p.151)",
            "E|buy when the ratio is at or above 100 percent",
            "X|sell when it is 60 percent or less"],
          "[Unverified; 2 choices, declared stand-in] The book's ratio is for S&P 500 index options; ours is the day's SPY option volume from 2008. SPY puts outweigh calls on most days (at or above 100 percent on 4244 of 4514 days, at or below 60 percent on 43), so the card is in the market nearly all the time: the printed levels are not calibrated to this series. (1) One day at the level acts; (2) fill at the next open. Option avg = 1: the 5-day and 120-day averages of the ratio crossing and moving together (pp.125-126)."),
        card(ID_MA, "Weir S&P 500 12 and 26 day averages crossing and moving together", &[], &[
            "F|12-day and 26-day moving averages of the S&P 500 (p.144)",
            "E|buy when they cross and move up together",
            "X|sell when they cross and move down together"],
          "[Unverified; 2 choices] (1) Exponential averages (option ma = 0 simple); (2) fill at the next open. Option fast = 3, slow = 6 is the pair of p.145. The book reads 2002: sell early April near 1130, buy in August near 962. Checked on 2002: sold at the open of 8 Apr at 1122 (printed early April near 1130), bought 20 Aug at 949 (printed August near 962)."),
        card(ID_GOLD, "Weir steep curve: gold when 10-year minus 3-month is above 3 points", &["DGS10", "DTB3"], &[
            "E|buy gold when the 10-year minus 3-month spread is more than 3 percent (pp.239-240)",
            "X|sell, back to stocks, when the spread is back to normal (p.286)"],
          "[Unverified; 2 choices] (1) Normal = 1.3 points (p.286; option exit = 1, p.239 says a little over 1 percent); (2) fill at the next open. Gold futures; yields of day t used from the close of t+1."),
        card(ID_DUR, "Weir duration: long Treasury bonds when the curve inverts, out when it normalizes", &["DGS10", "DTB3"], &[
            "E|increase duration when the yield curve inverts (p.285)",
            "X|shorten and take profits when the curve normalizes"],
          "[Unverified; 2 choices] (1) Normalizes = the 10-year minus 3-month spread is positive again (option exit = 1.3, the normal slope of p.286); (2) fill at the next open. Which bond is not stated: run it on the &ZB or &ZN future."),
    ]
}
fn card(id: &'static str, name: &'static str, needs: &'static [&'static str], rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Weir · Timing the Market", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: id == ID_VIX, needs_series: needs, book: BOOK, rules, notes, claim: None }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let (i, n) = match id { ID_MACD => (ID_MACD, "Weir MACD zero cross"), ID_NOTE => (ID_NOTE, "Weir 10-year note 10 percent"), ID_CURVE => (ID_CURVE, "Weir yield curve"), ID_COMP => (ID_COMP, "Weir Part One rule"), ID_FED => (ID_FED, "Weir Federal Reserve rescue"), ID_VIX => (ID_VIX, "Weir VIX averages"), ID_PC => (ID_PC, "Weir put/call ratio"), ID_MA => (ID_MA, "Weir S&P 500 averages"), ID_GOLD => (ID_GOLD, "Weir steep curve gold"), ID_DUR => (ID_DUR, "Weir duration"), _ => return None };
    Some((i, n, "Weir"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let q = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let avg = || vec![q("fast", "Fast average (printed 12)", 12., 2., 60., 1.), q("slow", "Slow average (printed 26)", 26., 3., 130., 1.), q("ma", "Average: 1 exponential, 0 simple", 1., 0., 1., 1.)];
    match id {
        ID_CURVE => Some(vec![q("confirm", "Buy back only when 3m < 6m < 1y: 1 yes (ch.3), 0 no (ch.2)", 1., 0., 1., 1.)]),
        ID_COMP => Some(vec![q("level", "10-year note sell level (printed 10)", 10., 3., 15., 0.5)]),
        ID_FED => Some(vec![q("crash", "Crash: one-day fall in percent", 4.5, 2., 25., 0.5), q("drop", "Funds rate fall in points (printed one half)", 0.5, 0.25, 3., 0.25), q("days", "Sessions after the crash day", 5., 1., 20., 1.), q("hold", "Sessions held", 252., 5., 1260., 1.)]),
        ID_VIX | ID_MA => Some(avg()),
        ID_PC => Some(vec![q("buy", "Buy at this put/call percent or more (printed 100)", 100., 50., 400., 5.), q("sell", "Sell at this percent or less (printed 60)", 60., 20., 200., 5.), q("avg", "0 the ratio itself, 1 the 5 and 120 day averages crossing together", 0., 0., 1., 1.)]),
        ID_GOLD => Some(vec![q("entry", "Spread in points to buy (printed 3)", 3., 1., 5., 0.1), q("exit", "Spread in points to sell (printed about 1.3)", 1.3, 0., 3., 0.1)]),
        ID_DUR => Some(vec![q("exit", "Spread in points at which the curve is normal again (0 = positive)", 0., 0., 3., 0.1)]),
        ID_MACD => Some(vec![ParamDef { key: "fast", label: "Fast exponential average (printed 12)", def: 12., min: 2., max: 30., step: 1. }, ParamDef { key: "slow", label: "Slow exponential average (printed 26)", def: 26., min: 5., max: 60., step: 1. }, ParamDef { key: "signal", label: "Signal average of the line: 0 = the plain line crossing zero (printed), 9 = the histogram (line minus its 9-day average)", def: 0., min: 0., max: 20., step: 1. }, ParamDef { key: "fill", label: "Fill: 0 open after the signal close, 1 the signal close", def: 0., min: 0., max: 1., step: 1. }]),
        ID_NOTE => Some(vec![ParamDef { key: "level", label: "Yield level in percent (printed 10)", def: 10., min: 3., max: 15., step: 0.5 }]),
        _ => None,
    }
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0); let mut o = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { o.push(if i == 0 { x } else { a * x + (1.0 - a) * o[i - 1] }); }
    o
}

/// 1 after a `buy` row, 0 after a `sell` row (sell wins), else unchanged; cash at the start.
fn state(n: usize, f: impl Fn(usize) -> (bool, bool)) -> Vec<i8> {
    let mut st = 0i8;
    (0..n).map(|i| { let (buy, sell) = f(i); if sell { st = 0 } else if buy { st = 1 } st }).collect()
}
/// Average over the finite values only (a blank day stays blank); NaN until `n` values.
fn average(v: &[f64], n: usize, exp: bool) -> Vec<f64> {
    let k: Vec<usize> = (0..v.len()).filter(|&i| v[i].is_finite()).collect();
    let w: Vec<f64> = k.iter().map(|&i| v[i]).collect();
    let m = if exp { ema(&w, n) } else { (0..w.len()).map(|i| w[i.saturating_sub(n - 1)..=i].iter().sum::<f64>() / n as f64).collect() };
    let mut out = vec![f64::NAN; v.len()];
    for (j, &i) in k.iter().enumerate() { if j + 1 >= n { out[i] = m[j]; } }
    out
}
/// (fast above slow and both rising, fast below slow and both falling) on row i.
fn together(f: &[f64], s: &[f64], i: usize) -> (bool, bool) {
    if i == 0 { return (false, false); }
    (f[i] > s[i] && f[i] > f[i - 1] && s[i] > s[i - 1], f[i] < s[i] && f[i] < f[i - 1] && s[i] < s[i - 1])
}
/// Mean of the finite values in v[i-n..i] (the prints known at the close of row i); NaN under half of them.
fn mean_before(v: &[f64], i: usize, n: usize) -> f64 {
    if i < n { return f64::NAN; }
    let w: Vec<f64> = v[i - n..i].iter().cloned().filter(|a| a.is_finite()).collect();
    if w.len() * 2 < n { f64::NAN } else { w.iter().sum::<f64>() / w.len() as f64 }
}
/// Moody's Baa minus Aaa of the last two months published by row i (R4 #372): (latest, the one before).
fn quality(aaa: &std::collections::BTreeMap<String, f64>, baa: &std::collections::BTreeMap<String, f64>, prev: &str, date: &str) -> Option<(f64, f64)> {
    let cut = if prev.get(..7) == date.get(..7) { date } else { prev };
    let mut it = aaa.range(..cut.to_string()).rev().filter_map(|(d, a)| baa.get(d).map(|b| (d, b - a)));
    let (last, before) = (it.next()?, it.next()?);
    (crate::day_number(date) - crate::day_number(last.0) <= 75).then_some((last.1, before.1))
}

fn run_k2(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let n = to + 1;
    let trades = |tgt: Vec<i8>, past: usize, why: &str| {
        let tgt = super::past_targets(tgt, past, from);
        crate::books::rbtie::target_trades(x, &tgt, from, to, true, why)
    };
    match id {
        ID_VIX | ID_MA => {
            let v = if id == ID_VIX { &x.vix.close } else { &x.c };
            let exp = g("ma") > 0.5;
            let (f, s) = (average(v, g("fast").round().max(1.) as usize, exp), average(v, g("slow").round().max(1.) as usize, exp));
            // the VIX reads the other way round: rising together means out
            let tgt = state(n, |i| { let (up, down) = together(&f, &s, i); if id == ID_VIX { (down, up) } else { (up, down) } });
            trades(tgt, 0, if id == ID_VIX { "the VIX averages crossed up and rose together" } else { "the averages crossed down and fell together" })
        }
        ID_PC => {
            let Some(r) = x.series("OPT_PCR") else { return vec![] };
            if g("avg") > 0.5 {
                let (f, s) = (average(r, 5, false), average(r, 120, false));
                return trades(state(n, |i| together(&f, &s, i)), 0, "the put/call averages crossed down and fell together");
            }
            let (buy, sell) = (g("buy") / 100., g("sell") / 100.);
            trades(state(n, |i| (r[i] >= buy, r[i] <= sell)), 0, "the put/call ratio fell to the sell level")
        }
        ID_FED => {
            let Some(f) = x.series("DFF") else { return vec![] };
            let (crash, drop, days, hold) = (g("crash") / 100., g("drop"), g("days").round() as usize, g("hold").round().max(1.) as usize);
            let mut tgt = vec![0i8; n];
            for k in 1..n {
                if x.c[k] / x.c[k - 1] - 1. > -crash { continue; }
                // the print of session j is known at the close of j+1
                if let Some(j) = (k..=k + days).take_while(|j| j + 1 < n).find(|&j| f[j] <= f[k - 1] - drop + 1e-9) {
                    let end = (j + 1 + hold).min(n);
                    tgt[j + 1..end].fill(1);
                }
            }
            trades(tgt, 0, "the holding period ended")
        }
        _ => {
            let names: &[&str] = match id { ID_GOLD | ID_DUR => &["DGS10", "DTB3"], ID_CURVE => &["DGS10", "DTB3", "DTB6", "DGS1"], _ => &["DGS10", "DTB3", "DTB6", "DGS1", "DFF"] };
            let Some((past, y)) = super::history(x, names) else { return vec![] };
            let len = past + n;
            let spread = |i: usize| if i == 0 { f64::NAN } else { y[0][i - 1] - y[1][i - 1] };
            let normal = |i: usize| i > 0 && y[1][i - 1] < y[2][i - 1] && y[2][i - 1] < y[3][i - 1];
            match id {
                ID_GOLD => { let (e, ex) = (g("entry"), g("exit")); trades(state(len, |i| (spread(i) > e, spread(i) <= ex)), past, "the yield curve was back to its normal slope") }
                ID_DUR => { let ex = g("exit"); trades(state(len, |i| (spread(i) < 0., spread(i) > ex)), past, "the yield curve normalized") }
                ID_CURVE => { let c = g("confirm") > 0.5; trades(state(len, |i| (spread(i) > 0. && (!c || normal(i)), spread(i) < 0.)), past, "the 10-year minus 3-month spread turned negative") }
                _ => {
                    let (Some(aaa), Some(baa)) = (super::full_series("AAA_M"), super::full_series("BAA_M")) else { return vec![] };
                    let all = super::history_dates(x, names[0]);
                    let dates = &all[all.len() - x.r.len() - past..];
                    let level = g("level");
                    let tgt = state(len, |i| {
                        if i == 0 { return (false, false); }
                        let (ff, ff0) = (mean_before(&y[4], i, 21), mean_before(&y[4], i.saturating_sub(21), 21));
                        let q = quality(aaa, baa, &dates[i - 1], &dates[i]);
                        let note = y[0][i - 1];
                        let buy = ff < ff0 && normal(i) && spread(i) > 0. && note <= level && q.is_some_and(|(a, b)| a < b);
                        let sell = note > level || (ff > ff0 && spread(i) < 0. && q.is_some_and(|(a, b)| a > b));
                        (buy, sell)
                    });
                    trades(tgt, past, "the Part One sell conditions were met")
                }
            }
        }
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if K2_IDS.contains(&id) {
        if to >= x.c.len() || from > to { return None; }
        return Some(run_k2(id, x, from, to, &|k| super::jb624::getp(id, p, k)));
    }
    if (id != ID_MACD && id != ID_NOTE) || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let n = x.c.len();
    let mut tgt = vec![0i8; n];
    if id == ID_MACD {
        let (f, s) = (g("fast").round().max(1.) as usize, g("slow").round().max(2.) as usize);
        let sg = g("signal").round().max(0.) as usize;
        let (a, b) = (ema(&x.c, f), ema(&x.c, s));
        let line: Vec<f64> = a.iter().zip(&b).map(|(p, q)| p - q).collect();
        let sig = if sg > 0 { ema(&line, sg) } else { vec![0.; n] };
        let mut st = 0i8;
        for i in 0..n { if i + 1 >= s + sg.saturating_sub(1) { let m = line[i] - sig[i]; if m > 0. { st = 1 } else if m < 0. { st = 0 } } tgt[i] = st; }
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, g("fill") < 0.5, "the MACD line crossed zero downward"));
    }
    let Some(dg) = x.extra.get("DGS10") else { return Some(vec![]) };
    let lv = g("level");
    let mut st = 0i8;
    for i in 0..n { if dg[i].is_finite() { st = if dg[i] < lv { 1 } else { 0 }; } tgt[i] = st; }
    // R4 #936: the first known state is not a retreat below the level
    if let Some(k) = dg.iter().position(|v| v.is_finite()) { crate::books::rbtie::drop_first_state(&mut tgt, k); }
    // R4 #372: the print of day t is public from the close of t+1; the order fills at the open after that
    let tgt: Vec<i8> = std::iter::once(0).chain(tgt.iter().cloned()).take(n).collect();
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, true, "the 10-year note reached 10 percent"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> { c.iter().enumerate().map(|(i, &p)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: p, high: p, low: p, close: p, volume: None }).collect() }
    #[test]
    fn macd_is_long_after_an_upward_zero_cross_and_cash_after_a_downward_one() {
        // flat, rise, fall: the line crosses above zero in the rise and below zero in the fall
        let c: Vec<f64> = (0..30).map(|_| 100.).chain((1..=20).map(|i| 100. + i as f64)).chain((1..=30).map(|i| 120. - i as f64)).collect();
        let r = rows(&c); let x = Ctx::new(&r, &r, &[]);
        let t = run(ID_MACD, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].legs[0].i >= 30 && t[0].legs[0].i < 36 && !t[0].open, "{t:?}");
    }
    #[test]
    fn the_note_rule_sells_at_ten_percent_and_buys_below_with_the_lag() {
        let c: Vec<f64> = (0..12).map(|i| 100. + i as f64).collect();
        let mut dg = vec![9.0; 12]; dg[0] = 10.2; dg[4] = 10.0; dg[5] = 10.5; dg[6] = 9.9;
        let r = rows(&c); let mut x = Ctx::new(&r, &r, &[]); x.extra.insert("DGS10".into(), dg);
        let t = run(ID_NOTE, &x, 0, 11, &Params::new()).unwrap();
        // the 9.0 print at bar 1 is the first retreat: bought at the open of bar 3; the 10.0 print at bar 4 sells at the open of bar 6; the 9.9 print at bar 6 buys at the open of bar 8
        assert_eq!(t.len(), 2, "{t:?}");
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[1].legs[0].i), (3, 6, 8));
        x.extra.insert("DGS10".into(), vec![9.0; 12]); // R4 #936: below from the first value is no retreat
        assert!(run(ID_NOTE, &x, 0, 11, &Params::new()).unwrap().is_empty());
        let y = Ctx::new(&r, &r, &[]); assert!(run(ID_NOTE, &y, 0, 11, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn states_averages_and_the_fed_rescue() {
        assert_eq!(state(5, |i| (i == 1 || i == 3, i == 2 || i == 3)), vec![0, 1, 0, 0, 0]);
        let a = average(&[1., f64::NAN, 3., 5.], 2, false);
        assert!(a[0].is_nan() && a[1].is_nan() && a[2] == 2. && a[3] == 4.);
        // crash at bar 2, the funds rate half a point lower on bar 3: known at the close of 4, bought at the open of 5, held 3 sessions
        let c = [100., 100., 90., 90., 91., 92., 93., 94., 95., 96., 97., 98.];
        let r = rows(&c); let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DFF".into(), vec![7.5, 7.5, 7.5, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0]);
        let mut p = Params::new(); p.insert("hold".into(), 3.);
        let t = run(ID_FED, &x, 0, 11, &p).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 5, 8));
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DGS10=<DGS10.csv> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/weir_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out), Ok(dt)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP"), std::env::var("K4_DGS10")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let mut x = Ctx::new(&r, &r, &[]);
        let m: std::collections::BTreeMap<String, f64> = std::fs::read_to_string(dt).unwrap().lines().skip(1).filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); Some((c.get(0)?.to_string(), c.get(1)?.parse().ok()?)) }).collect();
        x.extra.insert("DGS10".into(), r.iter().map(|w| m.get(&w.date).copied().unwrap_or(f64::NAN)).collect());
        let mut s = String::new();
        for (id, tag, kv) in [(ID_MACD, "", ""), (ID_MACD, "|fill=1", "fill=1"), (ID_MACD, "|fast=5", "fast=5"), (ID_MACD, "|signal=9", "signal=9"), (ID_NOTE, "", ""), (ID_NOTE, "|level=8", "level=8")] {
            let mut p = Params::new();
            if let Some((k, vv)) = kv.split_once('=') { p.insert(k.into(), vv.parse().unwrap()); }
            for tr in run(id, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{id}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
