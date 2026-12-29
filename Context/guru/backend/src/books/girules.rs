//! The Global Investor Book of Investing Rules (many contributors), catalogue D053985, ruling R4 #1053. Book id `girules`. Lane K4.
//! Long / cash rules on the loaded instrument, signalled by US macro series; fills at the close.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "girules";

/// (id, name, rule, note)
static CARDS: [(&str, &str, &[&str], &str); 7] = [
    ("girules_bonds_high_yield", "Buy bonds when interest rates are at a 3-year high (Choudhry)", &["E|\"If interest rates are at historically high levels (go back say, three or five years) ... Jump on board\" (p.86).", "X|yield back to its average."],
     "Long the bond instrument. Unstated: high = the 10-year yield (DGS10) at or above its highest of the look-back (3 years printed); out when the yield falls to its look-back average (the book says only wait, and sell if confidence is lost); checked daily. Very few trades: 5 on TLT, too few to judge."),
    ("girules_money_bonds", "Money supply growth low and falling: buy bonds (Congdon)", &["E|\"if money supply growth is low and falling, buy bonds\" (p.97).", "X|\"high and rising, sell bonds\"."],
     "DATA MISSING until M2SL (ALFRED, staged in authors/data-1228/staged-fred) is installed. Long / cash on the bond instrument. Growth = M2 over a year earlier, each value used from its release date; the first release is used where later revisions differ. Unstated: M2 as the aggregate; high / low = above / below the average growth of the last 5 years; rising / falling = against 3 months earlier."),
    ("girules_macd_zero", "MACD crossovers beyond the zero line (John Murphy)", &["E|\"A buy signal occurs when the faster line crosses above the slower and both lines are below zero.\" (p.326)", "X|\"crosses below the slower from above the zero line\"."],
     "Unstated: MACD 12, 26, 9; long only (param side 1 = also short); daily bars (the book says weekly signals take precedence, not modelled)."),
    ("girules_gold_bonds", "Gold up over the past year: avoid bonds (O'Higgins)", &["E|\"If gold's price has risen over the past year, avoid bonds.\" (p.344)", "X|otherwise hold long-term T-bonds."],
     "Long / cash on the bond instrument (book: long T-bonds). Gold = spot gold read as DJIA divided by the Dow/gold ratio (to 2020). Unstated: checked at month end. Very few trades: 2 on TLT, too few to judge."),
    ("girules_earnings_aaa", "Earnings yield below the AAA yield: bonds instead of stocks (O'Higgins)", &["E|\"If the earnings yield ... is below the yield on AAA Corporate bonds, avoid stocks and put your money into long term 0% coupon U.S. T-Bonds.\" (p.344)", "X|otherwise the other side of the switch."],
     "On a bond instrument: long while stocks are avoided; on any other: long otherwise. Earnings yield = S&P four-quarter earnings (SHIL_EPS4Q, from release) over the monthly S&P composite price. a bond ETF such as TLT replaces zero-coupon bonds (declared adaptation). Unstated: that earnings series; checked at month end."),
    ("girules_yield_curve", "Inverted curve: long end; normal curve: middle (Warwick)", &["E|\"an inverted yield curve ... the long end ... will generate the best performance. In a normal yield curve scenario, the middle part\" (p.477)", "X|flat when the curve turns the other way."],
     "Run on the long end (TLT): long while the 3-month bill yields more than the 10-year note. Run on the middle (IEF, IEI): long while it does not. Unstated: checked at month end; which instruments stand for long and middle."),
    ("girules_credit_spread", "Credit spread: small caps when widening, large when narrowing (Warwick)", &["E|\"a growing economy is associated with a narrowing of the spread ... tilt your portfolio\" (p.477); small caps do better in recessions, large caps in good times.", "X|flat when the spread turns the other way."],
     "Run on a small-cap instrument (IWM, IJR): long while the spread widens; on a large-cap one: long while it narrows. Unstated: spread = Baa (BAA_M) less the 10-year yield; widening = above its value 6 months earlier; which instruments; checked at month end."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|c| StrategyDef { id: c.0, name: c.1, group: "The Global Investor Book of Investing Rules", dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false,
        needs_series: series_of(c.0), book: BOOK, session: 0, notes: c.3, claim: None, rules: c.2 }).collect()
}
fn series_of(id: &str) -> &'static [&'static str] {
    match id {
        "girules_bonds_high_yield" => &["DGS10"],
        "girules_money_bonds" => &["M2SL.Value", "M2SL.YearAgo"],
        "girules_gold_bonds" => &["DJ_INDUSTRIAL", "DOW_GOLD_RATIO"],
        "girules_earnings_aaa" => &["SHIL_EPS4Q", "SPCOMP_M", "AAA_M"],
        "girules_yield_curve" => &["DGS10", "DTB3"],
        "girules_credit_spread" => &["DGS10", "BAA_M"],
        _ => &[],
    }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    CARDS.iter().find(|c| c.0 == id).map(|c| ("girules_macro", "Investing Rules: macro switches", c.1))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    CARDS.iter().any(|c| c.0 == id).then(|| match id {
        "girules_bonds_high_yield" => vec![p("years", "Look-back years (printed 3 or 5)", 3., 1., 10., 1.)],
        "girules_macd_zero" => vec![p("side", "1 = also sell short", 0., 0., 1., 1.)],
        _ => vec![],
    })
}

/// A monthly value dated before the bar (month averages are used from the next bar on), NaN when older than two months.
fn monthly(x: &Ctx, name: &str) -> Vec<f64> {
    let full = super::full_series(name);
    x.r.iter().map(|r| full.and_then(|m| m.range(..r.date.clone()).next_back()).filter(|(d, _)| crate::day_number(&r.date) - crate::day_number(d) <= 62).map_or(f64::NAN, |(_, v)| *v)).collect()
}
/// Keep the state between month ends (the check is made on the last bar of each month).
fn month_end(x: &Ctx, want: &[i8]) -> Vec<i8> {
    let mut now = 0;
    (0..want.len()).map(|i| { if i + 1 < x.r.len() && x.r[i].date[..7] != x.r[i + 1].date[..7] { now = want[i]; } now }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !CARDS.iter().any(|c| c.0 == id) || from >= to || to >= x.r.len() { return None; }
    let n = to + 1;
    let ticker = x.r[0].ticker.as_str();
    let is = |list: &[&str]| list.iter().any(|&s| ticker == s);
    let series = |name: &str| x.series(name).map(|v| v.to_vec());
    let tgt: Vec<i8> = match id {
        "girules_bonds_high_yield" => {
            let Some(y) = series("DGS10") else { return Some(vec![]) };
            let w = (p.get("years").copied().unwrap_or(3.).round().max(1.) as usize) * 252;
            let mut held = 0;
            (0..n).map(|i| {
                if i >= w && y[i].is_finite() {
                    let past: Vec<f64> = y[i - w..i].iter().copied().filter(|v| v.is_finite()).collect();
                    if past.len() * 2 > w {
                        if y[i] >= past.iter().copied().fold(f64::MIN, f64::max) { held = 1; }
                        else if y[i] <= past.iter().sum::<f64>() / past.len() as f64 { held = 0; }
                    }
                }
                held
            }).collect()
        }
        "girules_money_bonds" => {
            let (Some(v), Some(ago)) = (series("M2SL.Value"), series("M2SL.YearAgo")) else { return Some(vec![]) };
            let g: Vec<f64> = v.iter().zip(&ago).map(|(a, b)| a / b - 1.).collect();
            let mut held = 0;
            (0..n).map(|i| {
                if i >= 1260 {
                    let past: Vec<f64> = g[i - 1260..i].iter().copied().filter(|v| v.is_finite()).collect();
                    if past.len() > 630 && g[i].is_finite() && g[i - 63].is_finite() {
                        let avg = past.iter().sum::<f64>() / past.len() as f64;
                        if g[i] < avg && g[i] < g[i - 63] { held = 1; } else if g[i] > avg && g[i] > g[i - 63] { held = 0; }
                    }
                }
                held
            }).collect()
        }
        "girules_macd_zero" => {
            let short = p.get("side").copied().unwrap_or(0.) >= 0.5;
            let ema = |v: &[f64], k: usize| { let a = 2.0 / (k as f64 + 1.0); let mut e = v.first().copied().unwrap_or(0.0); v.iter().map(|&q| { e += a * (q - e); e }).collect::<Vec<f64>>() };
            let line: Vec<f64> = ema(&x.c, 12).iter().zip(ema(&x.c, 26)).map(|(a, b)| a - b).collect();
            let sig = ema(&line, 9);
            let mut held = 0;
            (0..n).map(|i| {
                if i >= 35 {
                    let up = line[i] > sig[i] && line[i - 1] <= sig[i - 1];
                    let down = line[i] < sig[i] && line[i - 1] >= sig[i - 1];
                    if up && line[i] < 0. && sig[i] < 0. { held = 1; } else if down && line[i] > 0. && sig[i] > 0. { held = if short { -1 } else { 0 }; }
                }
                held
            }).collect()
        }
        "girules_gold_bonds" => {
            let (Some(dj), Some(ratio)) = (series("DJ_INDUSTRIAL"), series("DOW_GOLD_RATIO")) else { return Some(vec![]) };
            let gold: Vec<f64> = dj.iter().zip(&ratio).map(|(d, r)| d / r).collect();
            let want: Vec<i8> = (0..n).map(|i| (i >= 252 && gold[i] <= gold[i - 252]) as i8).collect();
            month_end(x, &want)
        }
        "girules_earnings_aaa" => {
            let Some(eps) = series("SHIL_EPS4Q") else { return Some(vec![]) };
            let (price, aaa) = (monthly(x, "SPCOMP_M"), monthly(x, "AAA_M"));
            let bond = is(&["TLT", "IEF", "IEI", "SHY", "AGG"]);
            let want: Vec<i8> = (0..n).map(|i| {
                let gap = eps[i] / price[i] - aaa[i] / 100.;
                (gap.is_finite() && (gap < 0.) == bond) as i8
            }).collect();
            month_end(x, &want)
        }
        "girules_yield_curve" => {
            let (Some(ten), Some(bill)) = (series("DGS10"), series("DTB3")) else { return Some(vec![]) };
            let long = is(&["TLT"]);
            if !long && !is(&["IEF", "IEI"]) { return Some(vec![]) }
            let want: Vec<i8> = (0..n).map(|i| (ten[i].is_finite() && bill[i].is_finite() && (bill[i] > ten[i]) == long) as i8).collect();
            month_end(x, &want)
        }
        _ => {
            let Some(ten) = series("DGS10") else { return Some(vec![]) };
            let baa = monthly(x, "BAA_M");
            let spread: Vec<f64> = baa.iter().zip(&ten).map(|(b, t)| b - t).collect();
            let small = is(&["IWM", "IJR"]);
            let want: Vec<i8> = (0..n).map(|i| (i >= 126 && spread[i].is_finite() && spread[i - 126].is_finite() && spread[i] != spread[i - 126] && (spread[i] > spread[i - 126]) == small) as i8).collect();
            month_end(x, &want)
        }
    };
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, false, "rule signal"))
}
