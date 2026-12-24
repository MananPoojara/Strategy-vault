//! Vijay Singal, *Beyond the Random Walk: A Guide to Stock Market Anomalies and Low-Risk Investing*
//! (Oxford University Press, 2004). Book id `vsbrw`. Source: research drive
//! "USB HDD 2/tRADING KNO-2/Vijay Singal - Beyond Random Walk/Beyond the Random Walk.pdf" (scanned, 402 pdf pages,
//! read in place: the copy into Books/ was refused, see library/vsbrw/README.md "COPY PENDING").
//! Live: the two index trades of Ch 2 "The December Effect: The Trading Process and Implementation" (p.34-37):
//! buy the S&P 500 / Nasdaq 100 at the close of the seventh last trading day of December and sell at the close of
//! the second last trading day (the book's stated strategy, Tables 2.5-2.6), and the full-month alternative the
//! chapter also reports (position at the end of November, held to the end of December: Table 2.6 "S&P 500 Dec.
//! Return"). Every other anomaly in the book needs individual stocks, mutual-fund NAVs, insider filings, index
//! change announcements, merger terms or currency futures (NeedsData), or is explicitly declared untradable
//! (NotTestable). India = instrument swap only (same calendar positions on the Indian index).
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "vsbrw";
/// Admitted ids (authors/lanea/singles/decisions.json).
pub const REVIEWED_LANEA: &[&str] = &["vsbrw_dec5", "vsbrw_decmonth"];
pub fn reviewed_lanea(id: &str) -> bool { REVIEWED_LANEA.contains(&id) }

const DEC_NOTE: &str = "Trading days are counted from the exchange calendar of the ticker being tested (the December bars of \
that year). A year is used only when its December is complete in the data (a later month exists), so the 7th-last day is known. \
Book instruments: SPDR, March S&P 500 futures, Vanguard/Dreyfus/Scudder S&P 500 index funds and the Nasdaq 100 index (Tables 2.5-2.6, \
1988-2001); here SPX / NDX price indexes (no dividends, so S&P rows run ~0.05-0.1 pt below the book's total returns) and NIFTY 50 \
(instrument swap). All fills at the close. The book reports gross five-day returns and a 0.1% round-trip cost for SPDRs (p.36).";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, status, rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim,
    };
    vec![
        d("vsbrw_dec5", "December effect: seventh-last to second-last trading day of December", "Ch 2 · The December effect (p.34-37)", "Long", Live,
          &["E|\"Buy SPDR, go long in S&P 500 index futures, buy an index mutual fund, or buy the Nasdaq 100 toward the close of trading on the seventh last trading day in December.\" (p.36, rule 1)",
            "X|\"Close the position toward the close of trading on the second last trading day in December. Buying on the seventh last trading day and selling on the second last trading gives the five-day return for capturing the December effect.\" (p.36-37, rule 2)",
            "F|Five-day December return \"measured from the close of the seventh trading day before the end of the year to the close of the second trading day before the end of the year\" (Table 2.3 note, p.29); \"excluding the last day\" (Tables 2.5-2.6 notes, p.35)."],
          DEC_NOTE, claim("14 (1988-2001)", "", "S&P 500 +1.88% / Nasdaq 100 +3.17% per year", "5 days", "Table 2.6 p.35: S&P 500 Dec. 5-Day Return 1988-2001 = 1.88%; Nasdaq 100 = 3.17% (3.18% 1993-2001)")),
        d("vsbrw_decmonth", "December effect: whole month of December", "Ch 2 · The December effect (p.34-37)", "Long", Live,
          &["E|\"There are two alternatives for trading on the December effect: either take a position at the beginning of December or take a position six trading days prior to the end of December\" (p.34): position taken at the close of the last trading day of November.",
            "X|\"results for both the full month and the five-day period are reported\" (p.34): Table 2.6 \"S&P 500 Dec. Return\" = total return for the month of December (p.35) -> sell at the close of the last trading day of December.",
            "F|Read: Table 2.6's month column matches SPX from the last November close to the last December close (e.g. 1991 SPX +11.16% vs book 11.43% total return, 1996 -2.15% vs -1.98%), not to the second-last day (Table 2.5's futures column uses the second-last day, p.35)."],
          DEC_NOTE, claim("14 (1988-2001)", "", "S&P 500 +2.64% per year", "1 month", "Table 2.6 p.35: S&P 500 Dec. Return 1988-2001 = 2.64% (futures, Table 2.5: 2.09%)")),
        d("vsbrw_january", "January effect (small loser stocks)", "Ch 2 · The January effect (p.23-37)", "Long", NotTestable("the book states the January effect cannot be arbitraged and gives no trading rule (\"it is not possible to arbitrage the January effect, though investors can change their trading patterns\", p.23, 33, 37); the anomaly itself needs the bottom size-decile loser stocks (CRSP), not an index"),
          &["F|\"Small loser stocks are known to appreciate considerably in January\" (p.23); \"the January effect occurs only in the bottom 20 percent of all stocks\" (p.33)",
            "X|Advice only: \"Instead of selling losers in December, they should wait until January ... investors should advance their purchases, if any, of small-cap stocks from January to December\" (p.37)"], "", None),
        d("vsbrw_weekend", "Weekend effect (Friday minus Monday return)", "Ch 3 · The weekend effect (p.40-55)", "Long", NotTestable("the book says \"it is not possible to generate large tradable profits from the weekend effect based on financial instruments available at the present time\" (p.49) and \"No efficient trading strategies exist\" (p.53); its stock screen (p.48-52) has no entry/exit rule and needs Nasdaq short-interest and option-volume data"),
          &["F|\"The weekend effect is best defined as a Friday's return minus the following Monday's return\" (p.40); Table 3.2 (p.50): Russell 2000 weekend effect 0.167% 1992-2001",
            "X|Advice only: \"whenever it is possible to alter the timing of trades, investors should sell on Fridays and buy on Mondays\" (p.53)"], "", None),
        d("vsbrw_drift", "Short-term price drift after news", "Ch 4 · Short-term price drift (p.56-77)", "Long/Short", NeedsData("individual stocks with large one-day price moves and the news type behind each move (earnings, analyst ratings, other news); the vault has no stock news feed"),
          &["F|Table 0.1 (p.xii): daily, individual stocks; short-selling only for stocks with negative news; 30-38% annualized in real-time data"], "", None),
        d("vsbrw_industry_mom", "Momentum in industry portfolios", "Ch 5 · Momentum in industry portfolios (p.78-103)", "Long", NeedsData("monthly returns of sector / industry mutual funds (Fidelity Select and Rydex sector funds); no sector funds in the vault"),
          &["F|Table 0.1 (p.xii): mutual funds, 10-12 transactions a year, about 10% per year abnormal return in real-time data"], "", None),
        d("vsbrw_fund_nav", "Mispricing of mutual funds (stale international NAVs)", "Ch 6 · Mispricing of mutual funds (p.104-133)", "Long", NeedsData("daily NAVs of international mutual funds and the 4 p.m. US market move; not in the vault"),
          &["F|Table 0.1 (p.xiii): event based, mutual funds, 15-50 transactions a year, 5-7% annualized"], "", None),
        d("vsbrw_insiders", "Trading by insiders", "Ch 7 · Trading by insiders (p.134-162)", "Long/Short", NeedsData("SEC insider-trading filings (Form 4) and the individual stocks' prices"),
          &["F|Table 0.1 (p.xiii): daily, individual stocks, 30-57% annualized in real-time data"], "", None),
        d("vsbrw_sp500_changes", "Changes to the S&P 500 index", "Ch 8 · Changes to the S&P 500 index (p.163-195)", "Long/Short", NeedsData("S&P 500 addition/deletion announcement and effective dates with the added/deleted stocks' prices"),
          &["F|Table 0.1 (p.xiii): event based, individual stocks, about 50 transactions a year"], "", None),
        d("vsbrw_merger_arb", "Merger arbitrage", "Ch 9 · Merger arbitrage (p.196-231)", "Long/Short", NeedsData("merger announcements, deal terms (cash/stock ratio) and target/acquirer prices"),
          &["F|Table 0.1 (p.xiii): event based, individual stocks, short selling only for stock mergers, 16% annualized"], "", None),
        d("vsbrw_international", "International investing and the home bias", "Ch 10 · International investing (p.232-258)", "Long", NotTestable("portfolio diversification advice; no trading rule (Table 0.1: abnormal return \"Not available\")"),
          &["F|Table 0.1 (p.xiii): continuous, mutual funds / ADRs / ETFs"], "", None),
        StrategyDef { needs_series: &["FX3M_USD_release", "FX3M_JPY_release", "FX3M_GBP_release", "FX3M_CHF_release", "FX3M_CAD_release", "FX3M_EUR_release"],
          ..d("vsbrw_forward_bias", "Bias in currency forward rates (hold the currency whose rate differs most from the dollar's)", "Ch 11 · Bias in currency forward rates (p.259-283)", "Long/Short", Live, &[
            "E|\"Select the currency that has the highest difference in interest rates relative to the U.S. dollar, whether below or above\" (pdf p.316), at each month end; long its future if its rate is higher, short if lower (step 2)",
            "X|\"At the end of the following month, close the position\" (pdf p.316, step 3) and choose again"],
            FWD_NOTE, claim("", "", "Annual excess return 9.3% (Table 11.5, Jan 2000-Jun 2002, five currency futures)", "", "p.281 (printed), trading strategy without refinement")) },
        d("vsbrw_other", "Other possible mispricings (Value Line, IPOs, spin-offs, buybacks, ...)", "Ch 13 · Other possible mispricings (p.298-317)", "Long/Short", NotTestable("short descriptions of academic findings without trading rules (p.298-317)"),
          &["F|\"This chapter briefly discusses many other mispricings that have not been disproved by academic research\" (p.298)"], "", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "vsbrw_dec5" => ("vsbrw_december", "Singal December effect", "Last five days"),
        "vsbrw_decmonth" => ("vsbrw_december", "Singal December effect", "Whole month"),
        "vsbrw_january" | "vsbrw_weekend" => ("vsbrw_calendar", "Singal calendar anomalies", ""),
        "vsbrw_drift" | "vsbrw_industry_mom" | "vsbrw_fund_nav" | "vsbrw_insiders" | "vsbrw_sp500_changes" | "vsbrw_merger_arb"
        | "vsbrw_international" | "vsbrw_forward_bias" | "vsbrw_other" => ("vsbrw_other", "Singal other anomalies", ""),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "vsbrw_dec5" => Some(vec![
            p("entry_from_end", "Buy at the close of the Nth last trading day of December", 7.0, 2.0, 22.0, 1.0),
            p("exit_from_end", "Sell at the close of the Nth last trading day of December", 2.0, 1.0, 21.0, 1.0),
        ]),
        "vsbrw_decmonth" | "vsbrw_forward_bias" => Some(vec![]),
        _ => None,
    }
}

const FWD_NOTE: &str = "Month end: take the previous month's average interest rate of Japan, Britain, Switzerland, Canada, the euro area and the United States; pick the currency whose rate differs most from the dollar's; long its futures if higher, short if lower; close at the next month end (pdf p.316-320). The refinement with steady-state rates (Table 11.6) is not coded. Choices the book does not state: (1) the rate is the previous month's average, known on the decision day (the book takes IMF monthly averages without saying when they were known); (2) Norgate continuous contracts are used, not the book's contract month; the % return is the price change over the unadjusted entry price; (3) Euro area 3-month Euribor stands in for the German mark interbank rate (Jan 2000: 3.34% here, 2.64% in the book); (4) if any of the six rates is missing, no currency is traded that month (and a month before 1999 that picks the euro, which has no futures yet, is not traded). Every Yen (&6J) and Euro FX (&6E) trade here is also a trade of the same month and direction in the Satchell carry-sign cards (satac_fx_frb_jpy, satac_fx_frb_eur). Rates: US Treasury bill (FRED TB3MS), UK bill (Bank of England IUMAAJNB, ends June 2017, so the card stops in August 2017), Japan overnight call (Bank of Japan), Swiss 3-month (SNB), Canada 3-month bill (Statistics Canada), Euribor (ECB, from 1994; Euro futures from 1999). Each market's page shows only the months that currency was picked. Second source (FRED/OECD from 1999) agrees within 0.05 points for the euro and yen; it differs more for the pound (up to 0.31), franc (up to 2.12) and Canadian dollar (up to 0.47), being other instruments.";

/// The five currencies in the order of `needs_series` after the dollar, with their Norgate futures.
const FWD: [(&str, &str); 5] = [("&6J", "FX3M_JPY_release"), ("&6B", "FX3M_GBP_release"), ("&6S", "FX3M_CHF_release"), ("&6C", "FX3M_CAD_release"), ("&6E", "FX3M_EUR_release")];

/// The currency whose rate is furthest from the dollar's: (index, +1 above / -1 below). None if a rate is missing.
fn pick(usd: f64, other: [f64; 5]) -> Option<(usize, f64)> {
    if !usd.is_finite() || other.iter().any(|v| !v.is_finite()) { return None; }
    let k = (0..5).max_by(|&a, &b| (other[a] - usd).abs().total_cmp(&(other[b] - usd).abs()))?;
    (other[k] != usd).then(|| (k, (other[k] - usd).signum()))
}

/// One trade a month on this contract, only in the months its currency is the one picked.
fn forward_bias(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let Some(me) = x.r.first().and_then(|r| FWD.iter().position(|c| r.ticker.ends_with(&format!("(Norgate {})", c.0)))) else { return vec![] };
    let (Some(usd), Some(other)) = (x.series("FX3M_USD_release"), FWD.iter().map(|c| x.series(c.1)).collect::<Option<Vec<_>>>()) else { return vec![] };
    let ym = |i: usize| &x.r[i].date[..7];
    // the last loaded bar is a month end only when the next bar is in another month
    let ends: Vec<usize> = (0..=to).filter(|&i| x.r.get(i + 1).is_some_and(|n| n.date[..7] != *ym(i))).collect();
    let mut out = vec![];
    for (w, &m) in ends.iter().enumerate() {
        if m < from || m >= to { continue; }
        let Some((k, dir)) = pick(usd[m], std::array::from_fn(|c| other[c][m])) else { continue };
        if k != me { continue; }
        let (end, open) = match ends.get(w + 1) { Some(&n) => (n, false), None => (to, true) };
        out.push(crate::books::lg3k::tr(dir, m, x.c[m], end, x.c[end], if open { "open" } else { "next month-end close" }, "close", open));
    }
    out
}

#[cfg(test)]
mod forward_tests {
    #[test]
    fn picks_the_widest_gap_to_the_dollar_on_either_side() {
        assert_eq!(super::pick(5.0, [0.1, 5.7, 1.7, 5.0, 3.3]), Some((0, -1.0)));
        assert_eq!(super::pick(1.0, [0.1, 3.9, 1.7, 1.0, 3.3]), Some((1, 1.0)));
        assert_eq!(super::pick(1.0, [0.1, f64::NAN, 1.7, 1.0, 3.3]), None);
    }
    #[test]
    fn holds_the_picked_future_from_month_end_to_month_end_and_skips_months_without_a_rate() {
        use crate::{connors::Ctx, Row};
        let r: Vec<Row> = ["2000-01-28", "2000-01-31", "2000-02-29", "2000-03-31", "2000-04-03"].iter().enumerate()
            .map(|(k, d)| Row { ticker: "Japanese Yen (Norgate &6J)".into(), date: d.to_string(), open: 100.0 + k as f64, high: 100.0 + k as f64, low: 100.0 + k as f64, close: 100.0 + k as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("FX3M_USD_release".into(), vec![5.0; 5]);
        for (name, v) in super::FWD.iter().zip([0.1, 5.5, 5.0, 5.0, 5.0]) { x.extra.insert(name.1.into(), vec![v; 5]); }
        x.extra.get_mut("FX3M_CAD_release").unwrap()[2] = f64::NAN;
        let t = super::forward_bias(&x, 0, 4);
        let got: Vec<_> = t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.open)).collect();
        assert_eq!(got, vec![(-1.0, 1, 2, false), (-1.0, 3, 4, true)]);
    }
}

fn ym(d: &str) -> (i32, u32) { (d[0..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(0)) }

fn trade(x: &Ctx, a: usize, b: usize, why: &str) -> Trade {
    Trade { dir: 1.0, legs: vec![Leg { i: a, px: x.c[a], w: 1.0 }], exit_i: b, exit_px: x.c[b], reason: why.into(), entry_kind: "close", signal_i: b, open: false, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == "vsbrw_forward_bias" { return Some(if from > to || to >= x.c.len() { vec![] } else { forward_bias(x, from, to) }); }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let n = x.c.len();
    if n == 0 || to >= n || from > to { return Some(vec![]); }
    // December bar ranges per year, only for years whose December is complete (a later bar exists).
    // The exchange calendar is known in advance, so the full bar list is used; trades are cut at `to` below.
    let mut decs: Vec<(usize, usize)> = vec![]; // (first Dec bar, last Dec bar)
    let mut i = 0;
    while i < n {
        if ym(&x.r[i].date).1 == 12 {
            let y = ym(&x.r[i].date).0;
            let a = i;
            while i + 1 < n && ym(&x.r[i + 1].date) == (y, 12) { i += 1; }
            if i + 1 < n { decs.push((a, i)); }
        }
        i += 1;
    }
    let mut out = vec![];
    for &(a, b) in &decs {
        let cnt = b + 1 - a;
        let (ei, xi, why) = match id {
            "vsbrw_dec5" => {
                let (e, k) = (g("entry_from_end").round() as usize, g("exit_from_end").round() as usize);
                if e == 0 || k == 0 || k >= e || e > cnt { continue; }
                (b + 1 - e, b + 1 - k, match k { 1 => "close of the last trading day of December", 2 => "close of the 2nd last trading day of December", 3 => "close of the 3rd last trading day of December", 4 => "close of the 4th last trading day of December", 5 => "close of the 5th last trading day of December", _ => "close of an earlier trading day of December" })
            }
            "vsbrw_decmonth" => {
                if a == 0 || ym(&x.r[a - 1].date).1 != 11 { continue; } // last November bar must exist
                (a - 1, b, "close of the last trading day of December")
            }
            _ => return None,
        };
        if ei < from || ei > to || ei == to { continue; }
        let mut t = trade(x, ei, xi, why);
        if xi > to { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; }
        out.push(t);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(dates: &[&str]) -> Vec<Row> {
        dates.iter().enumerate().map(|(k, d)| Row { ticker: "T".into(), date: d.to_string(), open: 100.0 + k as f64, high: 101.0 + k as f64, low: 99.0 + k as f64, close: 100.0 + k as f64, volume: None }).collect()
    }
    #[test]
    fn seventh_to_second_last_december_day() {
        let mut d: Vec<String> = vec!["2001-11-29".into(), "2001-11-30".into()];
        for day in [3, 4, 5, 6, 7, 10, 11, 12, 13, 14, 17, 18, 19, 20, 21, 24, 26, 27, 28, 31] { d.push(format!("2001-12-{day:02}")); }
        d.push("2002-01-02".into());
        let dr: Vec<&str> = d.iter().map(String::as_str).collect();
        let r = rows(&dr);
        let x = Ctx::new(&r, &[], &[]);
        let n = r.len();
        let t = run("vsbrw_dec5", &x, 0, n - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(x.r[t[0].legs[0].i].date, "2001-12-20"); // 7th last: 20,21,24,26,27,28,31
        assert_eq!(x.r[t[0].exit_i].date, "2001-12-28");
        let m = run("vsbrw_decmonth", &x, 0, n - 1, &Params::new()).unwrap();
        assert_eq!((x.r[m[0].legs[0].i].date.as_str(), x.r[m[0].exit_i].date.as_str()), ("2001-11-30", "2001-12-31"));
    }
}

// Instrument admission: Vijay Singal (vsbrw, lane A) 2026-10-26 (lane B) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/lanea/singles/decisions.json); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="vsbrw" && crate::books::vsbrw::reviewed_lanea(def.id),
    label: "Singal's December trade was written for the S&P 500 (SPDR, futures, index funds) and the Nasdaq 100; Runs on indices, ETFs and single stocks (US and India) are a declared application, one unit per trade.",
    basis: "Vijay Singal / Beyond the Random Walk (2004)",
};
