//! Mark Boucher, "The Hedge Fund Edge: Maximum Profit/Minimum Risk Global Trend Trading Strategies"
//! (Wiley 1999). Book id "mbhfe". Library notes: library/mbhfe/README.md.
//! Page refs are the printed pages (PDF page = (printed + 14) / 2 in the two-up scan).
//! Live: the two NYSE breadth thrust models of Ch 4 (System Spreadsheets 4.2 and 4.3), plus NSE breadth variants.
//! Everything else in the book is a macro / fundamental / foreign-index filter (NeedsData) or a discretionary pattern
//! (NotTestable). Duplicates not repeated here: OTC 7.9% model = mmft_nasdaq79, DJ20 bond ROC = mmft_bond_roc,
//! Appendix A "flag within a flag" = ats_flag_within_a_flag.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mbhfe";
/// Admitted ids (authors/boucher/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["mbhfe_upvol77", "mbhfe_upvol77_nse", "mbhfe_ad11", "mbhfe_ad11_nse"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const UPVOL_NYSE: &[&str] = &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const UPVOL_NSE: &[&str] = &["NSE_ADV_DEC.UpVolume", "NSE_ADV_DEC.DownVolume"];
const AD_NYSE: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
const AD_NSE: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines"];

const UPVOL_RULES: &[&str] = &[
    "F|\"Here you are simply taking the five-day moving average of advancing volume and dividing it by the five-day moving average of total volume.\" (p.136) Total volume = up volume + down volume: \"Data Used: Daily NYSE Up Volume and Down Volume\" (System Spreadsheet 4.2, p.138). [Fitted reading: up/(up+down) reproduces the printed entry dates; adding unchanged volume does not - p.unch=1 adds it, NYSE only]",
    "E|\"System Description: Buy S&P when the 5-day moving average of the percent of total volume that is up volume > 77%.\" (System Spreadsheet 4.2, p.138) Buy on the signal day's close (the printed entry prices are that day's S&P close).",
    "X|\"Exit after three months.\" (System Spreadsheet 4.2, p.138) [Fitted reading: 63 trading days after entry - the printed exits are 63 sessions after entry in 8 of 9 trades; a calendar 3 months misses 3 of them]. Exit on the close.",
    "F|One position at a time: signals while long are ignored (the printed list has no overlapping trades).",
];
const AD_RULES: &[&str] = &[
    "F|\"Simply take the 11-day moving average of advances and divide it by the 11-day moving average of declines\" (p.136) (Spreadsheet 4.3 says \"11-day average of the advance/decline ratio\"; the p.136 ratio of averages reproduces all 8 printed entry dates our breadth covers, the average of daily ratios does not).",
    "E|\"System Description: Buy when the 11-day average of the advance/decline ratio > 1.9.\" (System Spreadsheet 4.3, p.139) \"This gets bullish on moves over 1.9.\" (p.136-139) Buy the S&P on the signal day's close.",
    "X|\"Exit three months later.\" (System Spreadsheet 4.3, p.139) [Fitted reading: 63 trading days, as for Spreadsheet 4.2]. Exit on the close.",
    "F|One position at a time: signals while long are ignored.",
];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, series: &'static [&'static str], rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: series, book: BOOK, rules, notes, claim,
    };
    let nd = |id, name, group, why, rules, notes, claim| d(id, name, group, "Long", Status::NeedsData(why), &[], rules, notes, claim);
    use Status::*;
    vec![
        // ---- Ch 4 · technical breadth models (Live)
        d("mbhfe_upvol77", "Up volume > 77% of total volume (5-day) · NYSE breadth", "Ch 4 · Macro technical tools: breadth", "Long", Live, UPVOL_NYSE, UPVOL_RULES,
          "Book: S&P 500 1/4/43-12/31/97 with NYSE up/down volume (Spreadsheet 4.2 prints all 23 trades). Vault: NYSE breadth 1965-2020 (extra_data/us), so the S&P entries 1984-1997 can be checked trade by trade on SPX (DJI from 1970). Run on SPX/SPY/DJI. India: mbhfe_upvol77_nse.",
          claim("23", "71.9% (printed; the list shows 16 of 23)", "+6.7% (153.70% total)", "1,522 days in trade", "S&P 500 1/4/43-12/31/97: 25.3% annual rate when invested, max DD 10.5% (Spreadsheet 4.2)")),
        d("mbhfe_upvol77_nse", "Up volume > 77% of total volume (5-day) · NSE breadth (India)", "Ch 4 · Macro technical tools: breadth", "Long", Live, UPVOL_NSE, UPVOL_RULES,
          "India mapping: NSE up volume / (up + down volume) from extra_data/india/NSE_ADV_DEC.csv (1999-) instead of NYSE; trade NIFTY 50 / NIFTY BANK. 77% and 63 days kept (no re-scaling). NSE has no unchanged-volume column, so p.unch has no effect.",
          None),
        d("mbhfe_ad11", "11-day advance/decline ratio > 1.9 · NYSE breadth", "Ch 4 · Macro technical tools: breadth", "Long", Live, AD_NYSE, AD_RULES,
          "Book: S&P 500 1/29/43-12/31/97 with NYSE advances/declines (Spreadsheet 4.3 prints all 20 trades). Vault NYSE breadth starts 1965, so 1967-1991 entries can be checked (S&P prices on SPX from 1983).",
          claim("20", "85% (17 of 20 in the list)", "+7.67% (153.46% total)", "1,317 days in trade", "S&P 500 1/29/43-12/31/97: 29.2% annual rate when invested, 9% of days invested (Spreadsheet 4.3)")),
        d("mbhfe_ad11_nse", "11-day advance/decline ratio > 1.9 · NSE breadth (India)", "Ch 4 · Macro technical tools: breadth", "Long", Live, AD_NSE, AD_RULES,
          "India mapping: NSE advances/declines (extra_data/india/NSE_ADV_DEC.csv, 1999-) instead of NYSE; 1.9 and 63 days kept.", None),
        // ---- Ch 2 · monetary and economic gauges (macro data)
        StrategyDef { needs_series: &["DTB3"], ..d("mbhfe_tbill_roc", "3-month T-bill yield 12-month ROC 6% (Spreadsheets 2.1-2.2)", "Ch 2 · Liquidity: monetary gauges", "Long", Live, &[],
           &["E|\"Buy S&P when the 12-month rate of change of 3-Month T-Bill Yield < 6.0%.\" (Spreadsheet 2.1, p.64)",
             "X|\"Exit when > 6.0%.\" (Spreadsheet 2.1, p.64)",
             "E|Printed twin (option invert = 1): \"Buy S&P when the 12-month rate of change of 3-Month T-Bill Yield > 6.0%. Exit when < 6.0%.\" (Spreadsheet 2.2, p.66)",
             "A|[Declared reading 1, lane H1b 19 Nov 2026, R4 #339/#343/#346, #372] a month's value of a rate = the last published FRED daily print inside that calendar month (3-month bill: DTB3, discount basis, the held series in place of the book's bill yield, R4 #340); the signal is read on the month's last trading day, but the rate of day t is public only from the close of the next trading day (R4 #372), so the month-end state is usable at that close and the order fills at the FOLLOWING open (t+2); option fill = 1 fills at the open right after the month-end (one day ahead on the rates), option fill = 2 at the month-end close as the printed trade lists do (two days ahead); no print in a month = no signal and the previous state is kept (nothing filled)",
                          "A|[Declared reading 2] 12-month rate of change = percent change of the rate against the month-end 12 calendar months earlier ('today's 3-month T-bill rate 4.26 percent and one year ago 4 percent ... risen 6.5 percent', p.64); a zero rate a year earlier gives no signal; a value exactly on the threshold keeps the previous state (the spreadsheets print '< 6.0%' to buy and '> 6.0%' to exit)",
             "A|[Declared adaptation, R4 #340] price index return instead of the book's S&P monthly closes (same series type); the cash leg earns nothing"],
           "Book (p.64-67, Spreadsheets 2.1/2.2, 1/29/43-12/31/97, monthly S&P closes): 2.1 18.8% a year, 44% of days invested, 36 trades; 2.2 2.2% a year. Runs on the held index / ETF price series from SPX 1983 (SPY 1993) with FRED daily rates (DTB3 from 1954, DGS30 from 1977-02-15, DGS10 from 1962); the book window starts 1943 on S&P monthly closes, so the printed trade list is compared only for its post-1983 segment and the card stays UNVERIFIED (R4 #368 (1), #370). Out of the market = flat with no interest (the printed table's cash leg is not simulated). Indices only (R4 #364 (2)); the India engine holds no US rates and refuses it.",
           claim("", "", "", "", "S&P 1/29/43-12/31/97: 18.8% a.r. when ROC < 6%, 2.2% when > 6% (p.64-67)")) },
        StrategyDef { needs_series: &["DGS30", "DGS10"], ..d("mbhfe_tbond_roc", "30-year Treasury yield 12-month ROC 9% (Spreadsheets 2.5-2.6)", "Ch 2 · Liquidity: monetary gauges", "Long", Live, &[],
           &["E|\"Buy S&P when the 12-month rate of change of 30-Year Treasury Bond Yield < 9%.\" (Spreadsheet 2.5, p.70)",
             "X|\"Exit when > 9%.\" (Spreadsheet 2.5, p.70)",
             "E|Printed twin (option invert = 1): \"Buy S&P when the 12-month rate of change of 30-Year Treasury Bond Yield > 9%. Exit when < 9%.\" (Spreadsheet 2.6, p.70)",
             "A|[Declared reading 1, lane H1b 19 Nov 2026, R4 #339/#343/#346, #372] a month's value of the yield = the last published FRED DGS30 daily print inside that calendar month (30-year Treasury constant-maturity yield); the signal is read on the month's last trading day, but the rate of day t is public only from the close of the next trading day (R4 #372), so the month-end state is usable at that close and the order fills at the FOLLOWING open (t+2); option fill = 1 fills at the open right after the month-end (one day ahead on the rates), option fill = 2 at the month-end close as the printed trade lists do (two days ahead); no print in a month = no signal and the previous state is kept (nothing filled)",
                          "A|[Declared reading 2] 12-month rate of change = percent change of the yield against the month-end 12 calendar months earlier, the form of the book's worked example for the bill ('4.26 percent and one year ago 4 percent ... risen 6.5 percent', p.64) applied to the 30-year yield; a zero yield a year earlier gives no signal; a value exactly on the 9% threshold keeps the previous state (Spreadsheet 2.5 prints '< 9%' to buy and '> 9%' to exit, p.70)",
             "A|[Declared adaptation, R4 #340 (data substitution)] the 30-year yield is FRED DGS30 (held complete from 1977-02-15; the series carries prints for 2002-02-19..2006-02-08, the years the Treasury issued no 30-year bond, as FRED publishes them, which the book's 1997 data could not contain). If a month-pair (now and 12 months earlier) had no DGS30 value on either side the 10-year yield DGS10 would be used for BOTH sides (never one series against the other); that fallback does not trigger in the held file. February 2002 uses the 2002-02-28 print; the cash leg earns nothing"],
           "Book (p.70-71, Spreadsheets 2.5/2.6, 1/29/43-12/31/97): 2.5 14.8% a year, 64% invested; 2.6 -0.9% a year. Runs on the held index / ETF price series from SPX 1983 (SPY 1993) with FRED daily rates (DTB3 from 1954, DGS30 from 1977-02-15, DGS10 from 1962); the book window starts 1943 on S&P monthly closes, so the printed trade list is compared only for its post-1983 segment and the card stays UNVERIFIED (R4 #368 (1), #370). Out of the market = flat with no interest (the printed table's cash leg is not simulated). Indices only (R4 #364 (2)); the India engine holds no US rates and refuses it.",
           claim("", "", "", "", "S&P 1/29/43-12/31/97: 14.8% a.r. (< 9%) vs -0.9% (> 9%) (p.70-71)")) },
        StrategyDef { needs_series: &["DTB3", "DGS30", "DGS10"], ..d("mbhfe_yield_curve", "Yield curve: 30-year / 3-month ratio (Spreadsheets 2.7-2.8)", "Ch 2 · Liquidity: monetary gauges", "Long", Live, &[],
           &["E|\"Buy S&P when the ratio of 30-Year Treasury Bonds Yields to 3-Month Treasury Bills is < 1.\" (Spreadsheet 2.7, p.72)",
             "X|\"Exit when the ratio > 1.\" (Spreadsheet 2.7, p.72)",
             "E|Printed twin (options invert = 1, threshold = 1.15): \"Buy S&P when the ratio ... is > 1.15. Exit when the ratio < 1.15.\" (Spreadsheet 2.8, p.72)",
             "A|[Declared reading 1, lane H1b 19 Nov 2026, R4 #339/#343/#346, #372] the ratio uses each month's last published daily FRED print (DGS30 over DTB3, discount basis); the signal is read on the month's last trading day, but the rate of day t is public only from the close of the next trading day (R4 #372), so the month-end state is usable at that close and the order fills at the FOLLOWING open (t+2); option fill = 1 fills at the open right after the month-end (one day ahead on the rates), option fill = 2 at the month-end close as the printed trade lists do (two days ahead); no print or a zero bill rate = no signal and the previous state is kept; a ratio exactly on the threshold keeps the previous state",
             "A|[Declared adaptation, R4 #340 (data substitution)] DGS30 is held complete from 1977-02-15 (including 2002-02-19..2006-02-08 as FRED publishes them); in a month without a DGS30 print the 10-year DGS10 would be used for the ratio (never triggers in the held file); the cash leg earns nothing"],
           "Book (p.72-73, Spreadsheets 2.7/2.8, 1/29/43-12/31/97): 2.7 -7.5% a year, 14% invested, 12 trades; 2.8 19.1% a year, 63% invested. Runs on the held index / ETF price series from SPX 1983 (SPY 1993) with FRED daily rates (DTB3 from 1954, DGS30 from 1977-02-15, DGS10 from 1962); the book window starts 1943 on S&P monthly closes, so the printed trade list is compared only for its post-1983 segment and the card stays UNVERIFIED (R4 #368 (1), #370). Out of the market = flat with no interest (the printed table's cash leg is not simulated). Indices only (R4 #364 (2)); the India engine holds no US rates and refuses it.",
           claim("", "", "", "", "S&P 1/29/43-12/31/97: -7.5% a.r. (< 1.0) vs 19.1% (> 1.15) (p.72-73)")) },
        nd("mbhfe_monetary_composite", "Monetary composite (Spreadsheet 2.9)", "Ch 2 · Liquidity: monetary gauges",
           "monthly T-bill yield, Dow Jones 20 Bond Average and 30-year Treasury yield - not in the vault",
           &["E|\"Buy S&P when 3-Month T-Bill Yield 12-Month ROC <= 6.0%, Dow Jones 20 Bond Average 12-Month ROC > -1.5%, and 30-Year Treasury Bond Rate 12-Month ROC < 9%. Exit when any of these is no longer true.\" (Spreadsheet 2.9, p.74)"],
           "", claim("", "", "", "", "S&P 1/43-12/97: 20.1% a.r. when invested")),
        StrategyDef { needs_series: &["BOU_CUMFN"], ..d("mbhfe_capacity_util", "Capacity utilization 81.5% / 88.5% (Spreadsheets 2.10-2.11)", "Ch 2 · Economic gauges", "Long", Live, &[],
           &["E|\"Buy S&P when the Capacity Utilization Rate < 81.5%. Exit when > 81.5%.\" (Spreadsheet 2.10, p.78; default)",
             "E|[Option] \"Buy S&P when the Capacity Utilization Rate > 88.5%. Exit when < 88.5%.\" (Spreadsheet 2.11, p.78; the book's weak side)",
             "X|\"Exit when > 81.5%.\" (2.10); \"Exit when < 88.5%.\" (2.11)"],
           "Monthly: at each month-end close the latest released figure decides; fills at the next open. Unstated in the book, our choices: (1) manufacturing capacity utilization (FRED CUMFNS, SIC), seasonally adjusted - the total-industry series starts only in 1967, after the book's first trades; (2) in 2.11 a value of exactly 88.5 keeps the position; (3) a month with no figure by the next month-end (June 2014) keeps the position. In 2.10 exactly 81.5 buys (heading and prose say 81.5 or less; the rule line says <). Declared adaptations: figures before April 2014 are today's revised values (hindsight): 795 of 874 months use today's revised values, only 79 months (April 2014 on) are first releases (ALFRED has no earlier vintages). The book uses the month's own figure at that month-end, before it is published, so this card trades about one month later; figures from April 2014 are as ALFRED showed them at the end of the following month; each is dated the 20th of the following month, a nominal date (the real release dates were not checked one by one). Price only, no dividends, no interest while out, no costs, data from 1948 (the book says 1943, its first printed trade is 1952) to 2020-09-04; the book fills at the month-end close, this card at the next open (the Norgate $SPX file has no separate open before 1962, so those fills are at the next trading day's close). The Federal Reserve G.17 file agrees with today's values (same Fed source as FRED, a transcription check only). The book does not name its series, and two trades here in 1948-50 are not in its list. Against the printed lists, from 1952 to 1997: 2.10 14 trades against 16, 16.7% a year while long against 20.4%; 2.11 3 trades against 4, 0.8% against -6.3%; trading days in the market 5,097 against 5,493 printed (2.10) and 780 against 828 (2.11). For comparison, outside the engine, with the book's own timing and today's figures: 2.10 14 trades, 20.6%, 11 of the 16 printed entry months; 2.11 3 trades, -3.0%, 3 of 4.",
           claim("", "", "", "", "S&P 1/29/43-12/31/97: 20.4% a.r. while long, 38% of days (below 81.5%, 2.10) vs -6.3% (above 88.5%, 2.11)")) },
        StrategyDef { needs_series: &["BOU_INDPRO12"], ..d("mbhfe_ind_production", "Industrial production 12-month rate of change (Spreadsheets 2.12-2.13)", "Ch 2 · Economic gauges", "Long", Live, &[],
           &["E|\"Buy S&P when the 12-month rate of change of the Industrial Production Index close < 5.6%. Exit when > 5.6%.\" (Spreadsheet 2.12, p.80; default); the text reads \"at 5.6 percent or less\"",
             "E|[Option] \"Buy S&P when the 12-month rate of change of the Industrial Production Index close > 7.0%. Exit when < 7.0%.\" (Spreadsheet 2.13, p.81; the book's weak side)",
             "X|\"Exit when > 5.6%.\" (2.12); \"Exit when < 7.0%.\" (2.13)"],
           "Monthly: at each month-end close the latest released figure decides; fills at the next open. Unstated in the book, our choices: (1) the seasonally adjusted total index (FRED INDPRO); (2) the change is month against the same month a year earlier, both read from the same release; (3) in 2.13 a value of exactly 7.0 keeps the position; (4) a month with no figure by the next month-end keeps the position. In 2.12 exactly 5.6 buys (heading and prose say 5.6 or less; the rule line says <). Declared adaptations: the book uses the month's own figure at that month-end, before it is published, so this card trades about one month later; each figure is the one ALFRED showed at the end of the following month, dated the 20th of that month. The 20th is a nominal date: ALFRED's own date is later for 109 months; for August 1945, November 1950 and April 1952 it falls after the decision day, and leaving those values out changes no trade. The value stored is the 12-month change in %. Eight months in 1950-1953 had no figure by the following month-end. Figures up to December 1959 are whole index numbers. Price only, no costs, data to 2020-09-04; the book fills at the month-end close, this card at the next open (the Norgate $SPX file has no separate open before 1962, so those fills are at the next trading day's close). No dividends, no interest while out. First-release values have ALFRED as their only source (the Federal Reserve check covers today's values only and is the same Fed source as FRED, a transcription check). Against the printed lists, to 1997: 2.12 from 1967 14 trades against 12, 12.3% a year while long against 13.2%; 2.13 from 1950 14 trades against 21, 3.3% against 1.1%; time in the market 45% against 43% printed (2.12) and 19.8% against 25% (2.13). For comparison, outside the engine, with the book's own timing and today's revised figures: 2.12 13 trades, 12.8%, 10 of the 12 printed entry months; 2.13 23 trades, 2.8%, 17 of 21. So the differences come largely from the publication lag and the revisions, though not wholly.",
           claim("", "", "", "", "S&P 1/31/45-12/31/97: 13.2% a.r. while long, 43% of days (5.6% or less, 2.12) vs 1.1% (above 7.0%, 2.13)")) },
        StrategyDef { needs_series: &["BOU_UNEMP29"], ..d("mbhfe_unemployment", "Unemployment vs 29 months ago (Spreadsheets 2.14-2.15)", "Ch 2 · Economic gauges", "Long", Live, &[],
           &["E|\"Buy when current unemployment > that 29 months ago. Exit when current unemployment < unemployment rate 29 months ago.\" (Spreadsheet 2.14, p.82; default)",
             "E|[Option] \"Buy when current unemployment < that 29 months ago. Exit when current unemployment > unemployment rate 29 months ago.\" (Spreadsheet 2.15, p.83; the book's weak side)",
             "X|\"Exit when current unemployment < unemployment rate 29 months ago.\" (2.14); \"Exit when current unemployment > unemployment rate 29 months ago.\" (2.15)"],
           "Monthly: at each month-end close the latest released figure decides; fills at the next open. Unstated in the book, our choices: (1) a rate equal to the one 29 months earlier keeps the position; (2) the seasonally adjusted civilian rate (FRED UNRATE); (3) 29 months ago is 29 calendar months before the month of the figure, both read from the same release. Declared adaptations: figures for June 1950 to January 1960 come from the first ALFRED copy (March 1960), which includes later revisions (hindsight): 116 of 846 months. The book uses the month's own rate at that month-end, before it is published, so this card trades about one month later; each figure is the one ALFRED showed at the end of the following month, dated the 20th of that month (the September 2013 figure was released on 22 October). The first figure used is June 1950 (released July 1950); the book's table starts in 1947 and prints no trade before October 1953. Price only, no costs, data to 2020-09-04; the book fills at the month-end close, this card at the next open (the Norgate $SPX file has no separate open before 1962, so those fills are at the next trading day's close). First-release values have ALFRED as their only source (the BLS check covers today's values only and is the same BLS source as FRED, a transcription check). Ties and 0.1-point revisions move trades. The extra trades against the book mostly come from the publication lag and the first releases: to 1997 this card has 11 trades against 9 printed (extra: 1950-51, 1969-11 to 1970-01 and 1993-11 to 1994-01; the two printed trades of 1962 and 1963 are one here, 1962-08 to 1963-05). For comparison, outside the engine, with the book's own timing and today's revised rates: 2.14 gives 9 trades and 17.4% a year, 2.15 (to 1992) 8 trades and 4.0%. On the same window this card's 2.15 gives 9 trades, 55% of days, 4.7% a year. The value stored is the rate minus the rate 29 months earlier, in points.",
           claim("", "", "", "", "S&P 2.14 (rising unemployment) 1/31/47-12/31/97: 9 trades, 38% of days, 16.1% a.r. while long; 2.15 (falling) 1/31/47-12/31/92: 8 trades, 50% of days, 4.4%")) },
        StrategyDef { needs_series: &["CPIAUCNS_yoy_release", "BOU_GDPQ"], ..d("mbhfe_cpi_gdp", "CPI inflation 3.2% and quarterly GDP growth 4% (Spreadsheets 2.16-2.17)", "Ch 2 · Economic gauges", "Long", Live, &[],
           &["E|\"Buy S&P when CPI Inflation < 3.2% and Quarterly GDP Growth < 4%. Exit when both move above their respective thresholds.\" (Spreadsheet 2.16, p.84; default); the text reads \"less than or equal to\" for both",
             "E|[Option] \"Buy S&P when CPI Inflation > 3.2% and Quarterly GDP Growth > 4%. Exit when both fall below their respective thresholds.\" (Spreadsheet 2.17, p.84; the book's weak side)",
             "X|\"Exit when both move above their respective thresholds.\" (2.16); \"Exit when both fall below their respective thresholds.\" (2.17)"],
           "Monthly: at each month-end close the latest published CPI figure and the latest published GDP quarter decide; fills at the next open (the Norgate $SPX file has no separate open before 1962, so those fills are at the next trading day's close). One figure low and one high keeps the position. Unstated in the book, our choices: (1) CPI inflation is the 12-month change of the not seasonally adjusted CPI; (2) quarterly GDP growth is the annualized change of real GDP on the quarter before. NOT REPRODUCED: none of the 9 printed 2.16 entry months comes out, neither here nor with today's figures at the book's own timing; other readings of the two series tried outside the engine matched at most 6 of the 17 printed entry and exit months. Declared adaptations: the book does not say it waits for publication, this card does; GDP from the fourth quarter of 1991 is as first released (ALFRED), earlier quarters are today's revised values (ALFRED has no earlier GDP vintages), dated the 28th of the month after the quarter; the run starts in 1949 (the book in 1959, its first printed trade is 1971). Price only, no dividends, no interest while out, no costs, data to 2020-09-04. The Bureau of Economic Analysis file agrees with today's GDP values.",
           claim("", "", "", "", "S&P 4/30/59-12/31/97: 19.2% a.r. while long, 21% of days (2.16) vs 2.9%, 43% (2.17)")) },
        StrategyDef { needs_series: &["BOU_CPI_FASTSLOW"], ..d("mbhfe_cpi_fast_slow", "CPI fast vs slow rate of change (Spreadsheets 2.18-2.19)", "Ch 2 · Economic gauges", "Long", Live, &[],
           &["E|\"Buy when the fast CPI ROC < slow CPI ROC where fast CPI ROC is the CPI rate of change from 11 months ago and slow CPI ROC is the ROC of the average of the past 13 months to the average of the prior 13 months.\" (Spreadsheet 2.18, p.87)",
             "X|\"Exit when fast CPI ROC > slow CPI ROC.\" (Spreadsheet 2.18, p.87); the text p.86 counts fast 'above or equal' to slow as the cautious side, so a tie also exits"],
           "Monthly: at each month-end close the latest released CPI figure decides; fills at the next open (the Norgate $SPX file has no separate open before 1962, so those fills are at the next trading day's close). Unstated in the book, our choices: (1) the past-13-month average includes the current month; (2) CPI = BLS CPI-U, not seasonally adjusted (CPIAUCNS); (3) October 2025 CPI was never published: months are counted by the calendar, and every month whose averages need it (November 2025 to November 2027; September 2026 is blocked too, through the 6-month leg's CPI 11 months earlier) gives no signal, so the position is kept; the first usable figure after the gap is December 2027. Declared adaptations: the book uses the month's own CPI at that month-end, before it is published, so this card trades about one month later; first-release values (ALFRED vintages; January and February 1949 from the April 1949 vintage). Release dates before 1994 rest on ALFRED alone: dating them one day later changes 8 of 43 trades, all before 1968. The card starts with the January 1949 figure, released in March 1949; the book's table starts in 1943. The value stored is fast ROC minus slow ROC in %.",
           claim("", "", "", "", "S&P 1/29/43-12/31/97: 13.2% a year while long (sum of trade returns / years in trades), long 64% of days (Spreadsheet 2.18, p.87); 1.0% for fast > slow (2.19, p.88)")) },
        StrategyDef { needs_series: &["CRB_INDEX"], ..d("mbhfe_crb_roc", "CRB index 12-month ROC (Spreadsheets 2.20-2.22)", "Ch 2 · Economic gauges", "Long", Live, &[],
           &["E|\"Buy S&P when the 12-month rate of change of the CRB Index < -1%. Exit when > -1%.\" (Spreadsheet 2.20, p.89; default)",
             "E|[Option] \"Buy S&P when 5% > 12-month rate of change of the CRB Index < -1. Exit when CRB Index is outside this range.\" (Spreadsheet 2.21, p.90; its title reads 5% >= ROC > -1%; no held value lands on a level)",
             "E|[Option] \"Buy S&P when the 12-month rate of change of the CRB Index > 5%. Exit when < 5%.\" (Spreadsheet 2.22, p.91; the book's weak side)",
             "X|\"Exit when > -1%.\" (2.20); \"Exit when CRB Index is outside this range\" (2.21); \"Exit when < 5%.\" (2.22)"],
           "Monthly: decided at each month's last close. Unstated in the book, our choices: (1) the monthly CRB value is the month's last close (not a monthly average); (2) a value equal to a level keeps the position; (3) the 12-month change is the month-end value against the month-end value 12 months earlier, in percent; (4) a month-end with no CRB print uses the last earlier print of that month (28 November 2003 and 31 December 2004). Declared adaptations: the book's trades are at the month-end close, ours fill at the next open; the held series is today's Refinitiv/CoreCommodity CRB index (Norgate $CRB) from 1994, so the first decision is January 1995; the book's 1977-1997 results are not reproduced.",
           claim("10", "9 / 1", "+201.44% (sum of trade changes; 21.5% a year while invested)", "-", "S&P 500 1/31/77-12/31/97 (Spreadsheet 2.20; 43% of days invested)")) },
        nd("mbhfe_sensitive_materials", "Sensitive Materials Index 18-month ROC 18% (Spreadsheets 2.23-2.24)", "Ch 2 · Economic gauges",
           "monthly Sensitive Materials Index - not in the vault",
           &["E|\"Buy S&P when the 18-month rate of change of the Sensitive Materials Index close is < 18%. Exit when > 18%.\" (Spreadsheet 2.23, p.92)"],
           "", claim("", "", "", "", "S&P 1/31/57-12/31/97: 18.4% a.r. vs -10.4%")),
        StrategyDef { needs_series: crate::books::nfgu::PAL_SERIES, ..d("mbhfe_sp_40wk_rates", "S&P > 40-week MA and T-bill or T-bond yield < its 40-week MA (Spreadsheet 2.25)", "Ch 2 · Liquidity: trend + rates", "Long", Live, &[],
           &["E|\"Buy S&P 500 when S&P 500 > S&P 500 40-week moving average (MA) and either 3-month T-Bill Yield is < 3-month T-Bill Yield 40-week MA or T-Bond Yield < T-Bond Yield 40-week MA.\" (Spreadsheet 2.25, p.102; the text p.102 words it as the bond or T-bill MARKET above its own 40-week average)",
             "X|\"Exit S&P 500 when the above criteria are not met and hold 3-month T-Bills.\" (p.102)",
             "A|[Declared adaptation, R4 #340 (data substitution), and declared reading 1, lane U3 19 Nov 2026, R4 #343/#346] 'T-Bond Yield' is not defined; read as the 10-year constant-maturity Treasury yield (FRED DGS10, 1962-) in place of the 30-year bond (DGS30 has no print 2002-02-19..2006-02-08); 3-month bill = FRED DTB3, discount basis",
             "A|[Declared reading 2] weekly bars as in nfgu_pal_model: a week ends on its last trading day; the S&P close is that day's close and a yield is the last published daily value of the week; no value from another week, no interpolation. Timing: Treasury.gov publishes a day's rate the same evening, the H.15 copy (FRED) the next business day; the engine uses the Friday value for the next bar's open",
             "A|[Publication lag, R4 #372] the H.15 / FRED print of day t is published on the afternoon of the next business day, so the week-end state is used only from the close of the first trading day after the week's last print and the order fills at the open after that (parameter lag = 1, default). lag = 0 is the earlier reading (state used at the week's last close, fill at the next open) and looks ahead on the rates [labelled option, not the default].",
             "A|[Declared reading 3] 'MA' = simple average of the weekly values including the current week; a week without every input (including the 40-week warm-up) gives no signal and keeps the previous state",
             "A|[Declared reading 4] orders fill at the next bar's open after the week's last close (option fill = 1: at that last close, as the printed table's entry prices look; that option uses the week's last yield print, which FRED/H.15 publishes the next business day, so it looks one day ahead on the rates); 'hold 3-month T-Bills' while out is not simulated: out of the market = flat with no interest (the printed table's T-bill legs are shown separately, 0.0% each)"],
           "Second printed source (lane K6, REV-1216l): the same Boucher rule with a 1944-1997 trade list (89 percent of years profitable, CAR 10.24 percent against 8.50 percent for the S&P 500) is printed again in the TradingMarkets 2001 Strategies Workbook, p.106-109 (catalogue row D042289); it is not a separate card. Book: S&P 500 1/31/43-12/31/97, weekly closes, 10.2% compound a.r. (Master p.364; Spreadsheet 2.25 p.103 prints the trade list with T-bill legs). The vault's S&P context starts 1983 and DTB3 / DGS10 in 1954 / 1962, so the book window is not covered and no figure is compared: UNVERIFIED. Indices only (R4 #364 (2)); the India engine holds no US rates and refuses it. adapted: 4 labelled readings plus one declared data substitution (R4 #340).",
           claim("", "", "", "", "S&P 1/2/43-12/31/97: 10.2% compound (Master p.364)")) },
        nd("mbhfe_global_40wk", "Global countries: index and bond or short-rate prices over 40-week MAs", "Ch 2-3 · Global liquidity model",
           "weekly stock indexes, bond yields and short rates for the world's markets - not in the vault",
           &["E|\"We will only invest in markets where either their bond prices are above the 40-week moving average (or bond interest rates are below 40-wk MA) or their short-rate prices are above the 40-week MA (or short rates below 40-wk MA), and their equity index is above its 40-week moving average.\" (p.102)"],
           "Book: compound 12.6% vs 8.5% US / 8.8% global (p.102-106).", None),
        nd("mbhfe_global_rs_4040", "40/40 global relative-strength country portfolio", "Ch 4 · Relative strength",
           "weekly stock index, bond and bill prices for many countries - not in the vault",
           &["F|Countries qualify when the stock index and (bond or bill prices) are above their 40-week MAs; rank by six-month RS of index averaged with interest-rate RS (p.146)",
             "E|\"invested 20 percent in each of the top five markets ... a maximum of 25 percent in each market ... residual in T-bills\"; rebalance January 1 and July 1; exit a country dropped from the table (p.146)",
             "F|Book's RS: (2 x (1-wk RS + 5-wk RS + 8-wk RS + 13-wk RS) + (26-wk RS + 40-wk RS + 52-wk RS)) / 11 (p.148)"],
           "Figure 4.1: drawdown cut from 54% to 12.2%, reliability ~80% (p.148).", None),
        // ---- Ch 4 · sentiment / employment
        StrategyDef { needs_series: &["BOU_UMCSENT"], ..d("mbhfe_consumer_sentiment", "Consumer sentiment 99.5 (Spreadsheets 4.4-4.5)", "Ch 4 · Sentiment", "Long", Live, &[],
           &["E|\"Buy S&P when the consumer sentiment index is ≤ 99.5. Exit when > 99.5.\" (Spreadsheet 4.5, p.142, default)",
             "E|\"Buy S&P when the consumer sentiment index is > 99.5.\" (Spreadsheet 4.4, p.140, option)",
             "X|4.5: exit when the index is > 99.5; 4.4: exit when it is 99.5 or less."],
           "Monthly: at each month-end close the latest released figure decides; fills at the next open. 99.5 itself buys in 4.5 (heading, rule and prose: below or equal). Unstated in the book, our choice: (1) a month without a survey keeps the last reading (before 1978 the survey was not monthly). Declared adaptations: each month's final figure is dated the 1st of the following month, a nominal date chosen to be cautious (Michigan release dates were not checked), so this card trades about one month after the book. Data from November 1952 (the book's tables start in January 1957) to 2020-09-04. Price only, no dividends, no interest while out, no costs. The book fills at the month-end close, this card at the next open (the Norgate $SPX file has no separate open before 1962, so those fills are at the next trading day's close). The University of Michigan's own file agrees with all 679 months (FRED copies it, so this checks transcription only). Outside the engine, with the book's own timing, all 7 printed entry and all 7 printed exit months of each spreadsheet come out, and the 4.5 trades add to the printed 551.9%.",
           claim("", "", "", "", "S&P 1/31/57-12/31/97: 14.2% a.r. while long, 91% of days (99.5 or less, 4.5) vs -2.5%, 7% of days (above 99.5, 4.4)")) },
        nd("mbhfe_help_wanted", "Help Wanted Index ROC (Spreadsheets 4.6-4.7)", "Ch 4 · Sentiment",
           "monthly Help Wanted Advertising Index - not in the vault",
           &["E|\"When the 17-month Rate of Change in the Help Wanted Advertising Index is less than or equal to -21 percent\" buy the S&P (Spreadsheet 4.6, p.142)",
             "E|\"Buy S&P when the 16-month rate of change of the Help Wanted Index > 24%. Exit when < 24%.\" (Spreadsheet 4.7, p.144)"],
           "", claim("", "", "", "", "S&P 1/31/51-12/31/97: 27.8% a.r. vs -2.1%")),
        // ---- Ch 8 · other asset classes
        StrategyDef { needs_series: &["DGS30", "DTB3", "DJ_UTILITY"], ..d("mbhfe_bond_bill_utility", "Bond-Bill-Utility bond model (Spreadsheet 8.1)", "Ch 8 · Bonds", "Long", Live, &[],
           &["E|\"you buy bonds when the 30-year government bond yield is below its 10-week moving average and either (a) the 3-month government T-bill yield is below its 38-week moving average, or (b) the Dow Jones Utility Average Index is above its 10-week moving average.\" (p.300)",
             "X|Exit the bond total return index and hold T-bills when the conditions fail (Spreadsheet 8.1, p.301)"],
           "Weekly: each week's last value of FRED DGS30, FRED DTB3 and the Dow Jones Utility Average (Norgate $DJU); long while the rule holds, else flat. Unstated in the book, our choices: (1) simple averages that include the current week; (2) a week's value is its last published daily print; (3) a week missing an input keeps the position; (4) the bill yield is the FRED DTB3 secondary-market (discount-basis) rate. No 30-year yield was issued between 19 February 2002 and 8 February 2006, yet FRED's DGS30 file carries a value on every business day there; those official values are used. Publication lag (declared, R4 #372): a FRED rate is public the next business day, so the week-end state is used from the close of the next trading day and fills at the following open. Declared adaptations: the book holds a bond total-return index built from the Dow Jones 20 Bond index (not held) and earns T-bill interest while out; this card holds the US T-Bond futures contract (Norgate &ZB, from 10 March 1978; the weekly averages start with its first week, so the first trade is on 30 January 1979) and earns nothing while out, so its returns are not the book's. The printed weekly table (1943-1997) is compared only from 1978.",
           claim("", "", "", "", "1/2/43-12/31/97, bond total return with T-bills: 8.72% compound a year, maximum drawdown 3.2% (bonds held throughout: 5.71%, 21.1%) (Spreadsheet 8.1, p.307)")) },
        nd("mbhfe_gold_system", "Gold system: GMI, gold and silver over their MAs (Spreadsheet 8.2)", "Ch 8 · Gold",
           "weekly Barron's Gold Mining Index, gold and silver prices - not in the vault",
           &["E|\"Buy GMI Index when GMI Index > GMI Index 16-week MA and gold prices > gold price 68-week MA and silver prices > 12-week MA. Exit GMI and buy 3-month T-bills when these conditions are no long true.\" (Spreadsheet 8.2, p.312)"],
           "", claim("", "", "", "", "GMI 3/1/75-12/31/97: 8.7% compound (Master p.364)")),
        nd("mbhfe_k_ratio", "Kaeppel/Davis/Freeburg K-ratio gold system", "Ch 8 · Gold",
           "weekly Barron's Gold Mining Index and Handy & Harman gold price - not in the vault",
           &["F|\"K-ratio = Barron's Gold Mining Index (GMI) divided by Handy Harmon's gold bullion price, on a weekly basis.\" (p.310)",
             "E|Long-term: \"Buy when the 46-week MA falls below the lower SD line [2.3 SD] and then rises above it again. Sell when the 46-week MA rises above the upper SD line and then falls below it again.\" (p.311)",
             "E|Intermediate: 4-week MA with 1.3 SD bands, \"Buy when the 4-week MA moves above the upper SD band and then falls below it; and sell when the 4-week MA moves below the lower SD band and then moves above it\"; take any buy and any exit (p.311)"],
           "", claim("", "2/3 profitable", "", "13 weeks", "Gold shares late 1975-1997: 28.8% GPA, max DD 21% (p.311)")),
        nd("mbhfe_gmi_momentum", "GMI-Bullion-Swiss Franc momentum model", "Ch 8 · Gold",
           "weekly Gold Mining Index, gold bullion and Swiss franc - not in the vault",
           &["E|\"Buy when the weekly GMI close is 8 percent above a weekly GMI low close; and the Swiss Franc (versus dollar) is above its 9 wk MA; and gold bullion is higher than it was 26 weeks ago.\" (p.312)",
             "X|\"Once long exit when the GMI weekly falls 8 percent or more\" from a weekly high close (p.312)"],
           "", claim("", "59%", "", "", "Since 1975: 21.3% GPA, max DD 19%, invested 29% (p.312)")),
        nd("mbhfe_commodity_model", "Industrial commodity cycle model (OECD + CRB metals / raw industrials)", "Ch 8 · Commodities",
           "OECD industrial production / leading indicator diffusion and weekly CRB metals and raw industrials indexes - not in the vault",
           &["F|\"an increase in the Organization for Economic Cooperation and Development (OECD) industrial production figures; or a rising OECD Leading Economic Indicator Diffusion Index\" (p.326)",
             "E|\"a weekly close by the CRB metals index that is 5 percent or more above the lowest weekly close since the uptrend began; and (b) a weekly close by the CRB raw industrial index that is 4 percent or more above the lowest weekly close\" (p.326)",
             "X|\"Exit on any move down by the weekly CRB metals index close by 5 percent or more from its highest weekly close since the uptrend began, and a move down by the CRB raw industrial index weekly close of 4 percent\" (p.326)"],
           "", None),
        // ---- Ch 7 · stock selection (stock universe + fundamentals)
        d("mbhfe_flag_breakout", "Flag pattern breakout in runaway stocks with fuel (Figure 7.11)", "Ch 7 · Stock trading method", "Long",
          NotTestable("needs a fundamentals-screened stock universe (\"Has fuel\", RS, EPS, institutional ownership), the flag's \"sharp run up\" is not quantified, and the only exits are fundamental (RS < 60, P/E, earnings, institutions) or chart patterns"),
          &[],
          &["F|\"1. Has fuel; maximum fuel is better. 2. At least 5 runaway characteristics, usually, 10 or more.\" (Figure 7.11, p.274)",
            "F|\"First, there must be a sharp run up in the price followed by a tight consolidation. The consolidation needs to have at least four weeks in the pattern with the highs within 3 ticks of the highest high of the first two weeks of the pattern. The flag cannot correct 37% or more of the previous move\" (p.274)",
            "E|\"The pattern is triggered when one of four accumulation indicators (OBV, WAD, SWAD, or VOLAC) breaks out to new highs before price breaks above the flag highs. At that time, enter a buy stop a few ticks above the flag high with an OPS a few ticks below the flag low.\" (p.274)",
            "X|Simple exit rules 1-9 (p.280): trail the OPS under each 20-day consolidation; sell when RS < 60; half profits at P/E > 2 x S&P P/E or P/E = growth rate or institutions > 40%; earnings misses; 10% below the 200-day MA; weekly head-and-shoulders / double top; negative reaction to good news"],
          "Book: >72% of these patterns profitable 1992-1997 on PSL stock lists (p.276).", None),
        d("mbhfe_ma200_reaction", "40-week MA reaction buy in runaway fuel stocks (Figure 7.12)", "Ch 7 · Stock trading method", "Long",
          NotTestable("needs runaway fuel stocks (fundamental screen); stop and entry offsets are in stock points tied to price bands, and the exits are the fundamental exit rules"),
          &[],
          &["E|\"buy runaway fuel stocks whenever they decline to within one point of the 40-week MA with an OPS three points below the MA on the week the buy is triggered. (Use 1.5 points for stocks where the high prior to the decline is under 10; six points under MA when stock's high is 60 or more, etc.)\" (Figure 7.12, p.274)"],
          "\"about 10 percent less reliable than the flag pattern\" (p.276).", None),
        d("mbhfe_short_sales", "Minimum-fuel short sales and their exits", "Ch 7 · Stock trading method", "Short",
          NeedsData("stock universe with quarterly earnings, sales, P/S, P/E, RS/EPS ranks, debt, institutional ownership and Value Line/Zacks/Lowry ratings - not in the vault"),
          &[],
          &["F|Short-sale criteria 1-9 (earnings declines, runaway technicals down, EPS and RS rank < 50, yield <= 5%, debt, institutional ownership, worst ratings) (p.280-281)",
            "X|Exit shorts on earnings turnaround, P/E below growth, 10% above the 200 MA, half profits at -40% then trail, RS/EPS rank above 50, weekly double bottom (p.281)"],
          "", None),
        // ---- Ch 7 · runaway characteristics (definitions only)
        d("mbhfe_tbblbg_runaway", "TBBLBG runaway characteristics and the 5-in-21 rule", "Ch 7 · Identifying meteors and fixed stars", "Long/Short",
          NotTestable("market-selection definitions only: no entry order, stop or exit is attached; \"resistance\" is a judged level"),
          &[],
          &["F|\"A thrust pattern is simply a day in which the range (high-low) is two or more times the average range of the preceding 20 days; the volume is higher than the volume of the prior day; and the close is in the top 1/3 of the day's range.\" (p.250)",
            "F|Breaklap up: low above the prior close but below the prior high; breakaway gap: low above the prior high; each must break resistance / support (p.250-252)",
            "F|\"when you see a stock that has five laps, gaps, and/or thrusts in any 21-day period during the course of its move in a particular direction, you can count it as a runaway trend\" (p.252)"],
          "", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = |v| Some(("mbhfe_breadth", "Hedge Fund Edge breadth thrusts (3-month hold)", v));
    match id {
        "mbhfe_sp_40wk_rates" => Some(("mbhfe_liquidity", "Hedge Fund Edge liquidity model", "S&P 40-week trend + US rates")),
        "mbhfe_upvol77" => f("Up volume > 77% · NYSE"),
        "mbhfe_upvol77_nse" => f("Up volume > 77% · NSE"),
        "mbhfe_ad11" => f("11-day A/D > 1.9 · NYSE"),
        "mbhfe_ad11_nse" => f("11-day A/D > 1.9 · NSE"),
        "mbhfe_flag_breakout" | "mbhfe_ma200_reaction" | "mbhfe_short_sales" | "mbhfe_tbblbg_runaway" =>
            Some(("mbhfe_stocks", "Hedge Fund Edge stock selection (stock universe)", "not testable / needs data")),
        _ if id.starts_with("mbhfe_") => Some(("mbhfe_macro", "Hedge Fund Edge macro timing models", "needs data")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let hold = ParamDef { key: "hold", label: "Bars held (\"three months\")", def: 63.0, min: 21.0, max: 126.0, step: 1.0 };
    if id == "mbhfe_unemployment" { return Some(vec![ParamDef { key: "model", label: "[Options] 0 = Spreadsheet 2.14 (unemployment above 29 months ago, default); 1 = 2.15 (below)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 }]); }
    if id == "mbhfe_consumer_sentiment" { return Some(vec![ParamDef { key: "model", label: "[Options] 0 = Spreadsheet 4.5 (99.5 or less, default; a tie buys); 1 = 4.4 (above 99.5)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 }]); }
    if id == "mbhfe_capacity_util" { return Some(vec![ParamDef { key: "model", label: "[Options] 0 = Spreadsheet 2.10 (81.5% or less, default; a tie buys); 1 = 2.11 (above 88.5%)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 }]); }
    if id == "mbhfe_cpi_gdp" { return Some(vec![ParamDef { key: "model", label: "[Options] 0 = Spreadsheet 2.16 (both at or below 3.2% and 4%, default); 1 = 2.17 (both above)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 }]); }
    if id == "mbhfe_ind_production" { return Some(vec![ParamDef { key: "model", label: "[Options] 0 = Spreadsheet 2.12 (12-month change 5.6% or less, default); 1 = 2.13 (above 7.0%)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 }]); }
    if gauge(id).is_some() { return Some(vec![]); }
    match id {
        "mbhfe_crb_roc" => Some(vec![ParamDef { key: "model", label: "[Options] 0 = Spreadsheet 2.20 (ROC below -1%, default); 1 = 2.21 (between -1% and 5%); 2 = 2.22 (above 5%)", def: 0.0, min: 0.0, max: 2.0, step: 1.0 }]),
        "mbhfe_bond_bill_utility" => Some(vec![
            ParamDef { key: "fill", label: "[Options, not the default] 1 = fill at the next open after the week-end (looks one day ahead on the rates, R4 #372); 2 = fill at the week-end close as the printed table does (looks further ahead)", def: 0.0, min: 0.0, max: 2.0, step: 1.0 },
        ]),
        "mbhfe_sp_40wk_rates" => Some(vec![
            ParamDef { key: "spma", label: "S&P simple average (weeks)", def: 40.0, min: 5.0, max: 104.0, step: 1.0 },
            ParamDef { key: "tbma", label: "T-bill yield simple average (weeks)", def: 40.0, min: 5.0, max: 104.0, step: 1.0 },
            ParamDef { key: "bdma", label: "T-bond yield simple average (weeks)", def: 40.0, min: 5.0, max: 104.0, step: 1.0 },
            ParamDef { key: "lag", label: "1 = the H.15 print of day t is used only from the close of day t+1 (published the next business day; fill at the t+2 open; R4 #372, default); 0 = [labelled option, looks ahead] the week's last print is used at that same close (fill at the next open)", def: 1.0, min: 0.0, max: 1.0, step: 1.0 },
            ParamDef { key: "fill", label: "[Option, not the default] 1 = fill at the week's last close instead of the next open; it uses the week's last yield print, which FRED/H.15 publishes the next business day, so it looks one day ahead on the rates", def: 0.0, min: 0.0, max: 1.0, step: 1.0 },
        ]),
        "mbhfe_tbill_roc" | "mbhfe_tbond_roc" | "mbhfe_yield_curve" => Some(vec![
            ParamDef { key: "months", label: "Rate-of-change look-back (months; the book's 12)", def: 12.0, min: 3.0, max: 24.0, step: 1.0 },
            ParamDef { key: "thr", label: if id == "mbhfe_tbill_roc" { "ROC threshold % (book: 6.0)" } else if id == "mbhfe_tbond_roc" { "ROC threshold % (book: 9)" } else { "Ratio threshold (Spreadsheet 2.7: 1.0; 2.8: 1.15)" },
                def: match id { "mbhfe_tbill_roc" => 6.0, "mbhfe_tbond_roc" => 9.0, _ => 1.0 }, min: 0.0, max: 20.0, step: 0.05 },
            ParamDef { key: "invert", label: "[Printed twin] 1 = buy ABOVE the threshold (Spreadsheets 2.2 / 2.6 / 2.8)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 },
            ParamDef { key: "fill", label: "[Options, not the default] 1 = fill at the open after the month-end (looks one day ahead: the rate of day t is public only from the close of t+1, R4 #372); 2 = fill at the month-end close as the printed trade lists do (looks two days ahead)", def: 0.0, min: 0.0, max: 2.0, step: 1.0 },
        ]),
        "mbhfe_upvol77" | "mbhfe_upvol77_nse" => Some(vec![
            ParamDef { key: "ma", label: "Moving-average days", def: 5.0, min: 3.0, max: 20.0, step: 1.0 },
            ParamDef { key: "level", label: "Up volume % of total above", def: 77.0, min: 60.0, max: 90.0, step: 0.5 },
            hold,
            ParamDef { key: "unch", label: "Add unchanged volume to total (1 = yes; not the book's data) ", def: 0.0, min: 0.0, max: 1.0, step: 1.0 },
        ]),
        "mbhfe_ad11" | "mbhfe_ad11_nse" => Some(vec![
            ParamDef { key: "ma", label: "Moving-average days", def: 11.0, min: 5.0, max: 30.0, step: 1.0 },
            ParamDef { key: "level", label: "Advances / declines ratio above", def: 1.9, min: 1.2, max: 3.0, step: 0.05 },
            hold,
        ]),
        _ => None,
    }
}

/// Trailing n-bar simple average; NaN until n finite values are available (any NaN in the window = NaN).
fn avg(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 }).collect()
}

/// Long at the close of a bar where sig > level while flat; exit at the close `hold` bars later.
fn hold_after(x: &Ctx, sig: &[f64], level: f64, hold: usize, from: usize, to: usize) -> Vec<Trade> {
    let c = &x.c;
    let (mut out, mut i) = (vec![], from);
    while i <= to {
        if sig[i].is_finite() && sig[i] > level && i < to {
            let e = i + hold;
            let (ex, open) = if e <= to { (e, false) } else { (to, true) };
            out.push(Trade { dir: 1.0, legs: vec![Leg { i, px: c[i], w: 1.0 }], exit_i: ex, exit_px: c[ex],
                reason: if open { "open".into() } else { format!("{hold} bars after entry (three months)") },
                entry_kind: "close", signal_i: ex, open, exits: vec![] });
            i = ex + 1;
        } else {
            i += 1;
        }
    }
    out
}

/// Boucher Spreadsheet 8.1 (p.300), decided at each week's last close: 30-year yield below its 10-week average and
/// (T-bill yield below its 38-week average or Dow Jones Utility Average above its 10-week average).
fn bbu_targets(x: &Ctx, y: &[f64], t: &[f64], u: &[f64]) -> Vec<i8> {
    let n = x.r.len();
    let week = |i: usize| (crate::books::ftm::days(&x.r[i].date) + 3).div_euclid(7);
    let (mut ys, mut ts, mut us, mut start, mut state) = (vec![], vec![], vec![], 0, 0i8);
    let above = |v: &[f64], k: usize| if v.len() < k { f64::NAN } else { v[v.len() - 1] - v[v.len() - k..].iter().sum::<f64>() / k as f64 };
    (0..n).map(|i| {
        if i + 1 < n && week(i + 1) != week(i) {
            for (to, from) in [(&mut ys, y), (&mut ts, t), (&mut us, u)] { to.push((start..=i).rev().map(|j| from[j]).find(|v: &f64| v.is_finite()).unwrap_or(f64::NAN)); }
            start = i + 1;
            let (dy, dt, du) = (above(&ys, 10), above(&ts, 38), above(&us, 10));
            if dy.is_finite() && dt.is_finite() && du.is_finite() { state = (dy < 0. && (dt < 0. || du > 0.)) as i8; }
        }
        state
    }).collect()
}

/// R4 #637: Boucher's economic gauges share one shape: a released monthly value, a buy level and a sell level, on the S&P.
type Level = fn(f64) -> bool;
fn gauge(id: &str) -> Option<(&'static str, Level, Level)> {
    match id {
        "mbhfe_cpi_fast_slow" => Some(("BOU_CPI_FASTSLOW", |v| v < 0., |v| v >= 0.)),
        "mbhfe_consumer_sentiment" => Some(("BOU_UMCSENT", |v| v <= 99.5, |v| v > 99.5)),
        "mbhfe_capacity_util" => Some(("BOU_CUMFN", |v| v <= 81.5, |v| v > 81.5)),
        "mbhfe_ind_production" => Some(("BOU_INDPRO12", |v| v <= 5.6, |v| v > 5.6)),
        "mbhfe_unemployment" => Some(("BOU_UNEMP29", |v| v > 0., |v| v < 0.)),
        _ => None,
    }
}

/// At each month's last bar: percent change of the month's last value against the one 12 month-ends earlier; NaN elsewhere.
fn yearly_change(x: &Ctx, v: &[f64]) -> Vec<f64> {
    let (mut out, mut months, mut start) = (vec![f64::NAN; x.r.len()], vec![], 0);
    for i in 0..x.r.len().saturating_sub(1) {
        if x.r[i].date[..7] != x.r[i + 1].date[..7] {
            months.push((start..=i).rev().map(|j| v[j]).find(|q| q.is_finite()).unwrap_or(f64::NAN));
            start = i + 1;
            if months.len() > 12 { out[i] = (months[months.len() - 1] / months[months.len() - 13] - 1.0) * 100.0; }
        }
    }
    out
}

/// State at each month's last close (the value released by then), held until the next month-end; neither level (or no value) keeps it.
fn gauge_targets(x: &Ctx, v: &[f64], buy: Level, sell: Level) -> Vec<i8> {
    let mut state = 0i8;
    (0..x.r.len()).map(|i| {
        if i + 1 < x.r.len() && x.r[i].date[..7] != x.r[i + 1].date[..7] { if buy(v[i]) { state = 1 } else if sell(v[i]) { state = 0 } }
        state
    }).collect()
}

/// Lane H1b (19 Nov 2026, R4 #339/#343/#346): long (1) / flat (0) state per bar from the monthly rate rules (Boucher Ch.2,
/// Spreadsheets 2.1-2.2, 2.5-2.8), decided on each calendar month's last trading day and carried to the next one.
fn rate_targets(x: &Ctx, id: &str, k: usize, thr: f64, inv: bool) -> Option<Vec<i8>> {
    let tb = x.extra.get("DTB3");
    let (b30, b10) = (x.extra.get("DGS30"), x.extra.get("DGS10"));
    let n = x.c.len();
    let me: Vec<usize> = (0..n.saturating_sub(1)).filter(|&i| x.r[i].date[..7] != x.r[i + 1].date[..7]).collect();
    let last = |v: Option<&Vec<f64>>, m: usize| -> f64 {
        let Some(v) = v else { return f64::NAN };
        let a = if m == 0 { 0 } else { me[m - 1] + 1 };
        (a..=me[m]).rev().map(|i| v[i]).find(|q| q.is_finite()).unwrap_or(f64::NAN)
    };
    if match id { "mbhfe_tbill_roc" => tb.is_none(), "mbhfe_tbond_roc" => b30.is_none() && b10.is_none(), _ => tb.is_none() || (b30.is_none() && b10.is_none()) } { return None; }
    let (mut tgt, mut state) = (vec![0i8; n], 0i8);
    for m in 0..me.len() {
        let v = match id {
            "mbhfe_tbill_roc" if m >= k => { let (a, b) = (last(tb, m), last(tb, m - k)); if b > 0. { (a / b - 1.) * 100. } else { f64::NAN } }
            "mbhfe_tbond_roc" if m >= k => {
                let r = |s: Option<&Vec<f64>>| { let (a, b) = (last(s, m), last(s, m - k)); if a.is_finite() && b > 0. { (a / b - 1.) * 100. } else { f64::NAN } };
                let v = r(b30); if v.is_finite() { v } else { r(b10) }
            }
            "mbhfe_yield_curve" => { let (t, l) = (last(tb, m), last(b30, m)); let l = if l.is_finite() { l } else { last(b10, m) }; if t > 0. { l / t } else { f64::NAN } }
            _ => f64::NAN,
        };
        if v.is_finite() {
            let (hi, lo) = (v > thr, v < thr);
            if inv { if hi { state = 1 } else if lo { state = 0 } } else if lo { state = 1 } else if hi { state = 0 }
        }
        let end = if m + 1 < me.len() { me[m + 1] } else { n };
        for t in me[m]..end { tgt[t] = state; }
    }
    Some(tgt)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id == "mbhfe_cpi_gdp" {
        let (Some(cpi), Some(gdp)) = (x.series("CPIAUCNS_yoy_release"), x.series("BOU_GDPQ")) else { return Some(vec![]) };
        // +1: both at or below the thresholds, -1: both above, 0: one of each (keeps the position)
        let v: Vec<f64> = cpi.iter().zip(gdp).map(|(&c, &q)| if c.is_nan() || q.is_nan() { f64::NAN } else if c <= 3.2 && q <= 4. { 1. } else if c > 3.2 && q > 4. { -1. } else { 0. }).collect();
        let (buy, sell): (Level, Level) = if g("model") >= 0.5 { (|v| v < 0., |v| v > 0.) } else { (|v| v > 0., |v| v < 0.) };
        return Some(crate::books::rbtie::target_trades(x, &gauge_targets(x, &v, buy, sell), from, to, true, "gauge turned"));
    }
    if let Some((series, mut buy, mut sell)) = gauge(id) {
        // Spreadsheet 2.15 is 2.14 the other way round.
        if id == "mbhfe_consumer_sentiment" && g("model") >= 0.5 { std::mem::swap(&mut buy, &mut sell); }
        if id == "mbhfe_unemployment" && g("model") >= 0.5 { std::mem::swap(&mut buy, &mut sell); }
        if id == "mbhfe_capacity_util" && g("model") >= 0.5 { (buy, sell) = (|v| v > 88.5, |v| v < 88.5); }
        if id == "mbhfe_ind_production" && g("model") >= 0.5 { (buy, sell) = (|v| v > 7., |v| v < 7.); }
        let Some(v) = x.series(series) else { return Some(vec![]) };
        return Some(crate::books::rbtie::target_trades(x, &gauge_targets(x, v, buy, sell), from, to, true, "gauge turned"));
    }
    if id == "mbhfe_crb_roc" {
        let Some(crb) = x.series("CRB_INDEX") else { return Some(vec![]) };
        let (buy, sell): (Level, Level) = match g("model").round() as i32 {
            1 => (|v| v > -1. && v < 5., |v| v < -1. || v > 5.),
            2 => (|v| v > 5., |v| v < 5.),
            _ => (|v| v < -1., |v| v > -1.),
        };
        return Some(crate::books::rbtie::target_trades(x, &gauge_targets(x, &yearly_change(x, crb), buy, sell), from, to, true, "gauge turned"));
    }
    if id == "mbhfe_bond_bill_utility" {
        let (Some(y), Some(t), Some(u)) = (x.series("DGS30"), x.series("DTB3"), x.series("DJ_UTILITY")) else { return Some(vec![]) };
        let mut tgt = bbu_targets(x, y, t, u);
        let f = g("fill").round() as i32;
        if f == 0 { tgt.rotate_right(1); if let Some(v) = tgt.first_mut() { *v = 0; } }
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, f < 2, "bond conditions no longer met"));
    }
    if id == "mbhfe_sp_40wk_rates" { // lane U3 (Q29): same weekly state machine as nfgu_pal_model, other rule
        let u = |k: &str| g(k).round().max(1.) as usize;
        let Some(tgt) = crate::books::nfgu::weekly_rate_targets(x, u("spma"), u("tbma"), u("bdma"), g("lag") >= 0.5, |sp, sa, t, ta, b, ba| sp > sa && (t < ta || b < ba)) else { return Some(vec![]) };
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, g("fill") < 0.5, "criteria no longer met"));
    }
    if matches!(id, "mbhfe_tbill_roc" | "mbhfe_tbond_roc" | "mbhfe_yield_curve") { // lane H1b: monthly state of the Ch.2 rate rules
        let Some(tgt) = rate_targets(x, id, g("months").round().max(1.) as usize, g("thr"), g("invert") >= 0.5) else { return Some(vec![]) };
        // R4 #372: the rate of day t is public only from the close of t+1. Default fill = 0: the month-end state is usable at the close of the
        // next trading day and fills at the following open (t+2); fill 1 = open of t+1 (looks one day ahead); fill 2 = month-end close (printed lists; two days ahead).
        let f = g("fill").round() as i32;
        let tgt: Vec<i8> = if f == 0 { std::iter::once(0).chain(tgt.iter().cloned()).take(tgt.len()).collect() } else { tgt };
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, f < 2, "rate rule turned"));
    }
    let (ma, level, hold) = (g("ma").round().max(1.0) as usize, g("level"), g("hold").round().max(1.0) as usize);
    let nse = id.ends_with("_nse");
    let sig: Vec<f64> = if id.starts_with("mbhfe_upvol77") {
        let s = if nse { UPVOL_NSE } else { UPVOL_NYSE };
        let (Some(up), Some(dn)) = (x.series(s[0]), x.series(s[1])) else { return Some(vec![]) };
        let un: Vec<f64> = match (g("unch") >= 0.5, nse, x.series("NYSE_ADV_DEC.UnchVolume")) {
            (true, false, Some(u)) => u.to_vec(),
            _ => vec![0.0; up.len()],
        };
        let (au, ad, an) = (avg(up, ma), avg(dn, ma), avg(&un, ma));
        (0..up.len()).map(|i| 100.0 * au[i] / (au[i] + ad[i] + an[i])).collect()
    } else {
        let s = if nse { AD_NSE } else { AD_NYSE };
        let (Some(a), Some(d)) = (x.series(s[0]), x.series(s[1])) else { return Some(vec![]) };
        let (aa, dd) = (avg(a, ma), avg(d, ma));
        (0..a.len()).map(|i| aa[i] / dd[i]).collect()
    };
    Some(hold_after(x, &sig, level, hold, from, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn hold_63_and_no_overlap() {
        let r: Vec<Row> = (0..200).map(|i| { let c = 100.0 + i as f64; Row { ticker: "T".into(), date: format!("d{i:03}"), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let mut sig = vec![0.0; 200];
        for i in [10, 20, 80] { sig[i] = 80.0; }
        let t = hold_after(&x, &sig, 77.0, 63, 0, 199);
        // 10 -> exit 73 (signal 20 ignored while long), 80 -> exit 143
        let got: Vec<(usize, usize)> = t.iter().map(|t| (t.legs[0].i, t.exit_i)).collect();
        assert_eq!(got, vec![(10, 73), (80, 143)]);
        assert!((t[0].exit_px - 173.0).abs() < 1e-9);
        // average helper: 5-bar mean of 1..=5 = 3
        assert!((avg(&[1.0, 2.0, 3.0, 4.0, 5.0], 5)[4] - 3.0).abs() < 1e-12);
    }
    #[test]
    fn bond_bill_utility_needs_yield_and_one_of_the_two() {
        // one bar a week (Fridays): 40 flat weeks, then the yield falls; T-bill flat (not below), utility rising then falling
        let date = |i: usize| { let (mut y, mut m, mut d) = (2000, 1, 7 + 7 * i); loop { let len = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1]; if d <= len { break; } d -= len; m += 1; if m > 12 { m = 1; y += 1; } } format!("{y}-{m:02}-{d:02}") };
        let r: Vec<Row> = (0..44).map(|i| Row { ticker: "T".into(), date: date(i), open: 1.0, high: 1.0, low: 1.0, close: 1.0, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let (mut y, t, mut u) = (vec![5.0; 44], vec![3.0; 44], vec![100.0; 44]);
        y[40] = 4.0; y[41] = 3.9; y[42] = 3.8; u[40] = 110.0; u[41] = 90.0;
        let got = bbu_targets(&x, &y, &t, &u);
        assert_eq!(&got[38..], [0, 0, 1, 0, 0, 0]);
    }
    #[test]
    fn gauge_decides_at_month_end_and_holds_between_levels() {
        let day = |i: usize| format!("2000-{:02}-{:02}", i / 3 + 1, i % 3 + 1);
        let r: Vec<Row> = (0..15).map(|i| Row { ticker: "T".into(), date: day(i), open: 1.0, high: 1.0, low: 1.0, close: 1.0, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let mut v = vec![0.0; 15];
        v[1] = -1.0; // mid-month value: not a decision
        v[5] = -1.0; v[8] = 0.0; v[11] = 1.0; v[14] = -1.0; // v[8] a tie exits; last bar: month not known to be over
        let (_, buy, sell) = gauge("mbhfe_cpi_fast_slow").unwrap();
        assert_eq!(gauge_targets(&x, &v, buy, sell), [0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
    }
    #[test]
    fn crb_change_compares_with_the_same_month_a_year_earlier() {
        // one bar a month, 15 months: value 100, then 98 from month 12 on
        let r: Vec<Row> = (0..15).map(|i| Row { ticker: "T".into(), date: format!("{}-{:02}-28", 2000 + i / 12, i % 12 + 1), open: 1.0, high: 1.0, low: 1.0, close: 1.0, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let v: Vec<f64> = (0..15).map(|i| if i < 12 { 100.0 } else { 98.0 }).collect();
        let got = yearly_change(&x, &v);
        assert!(got[11].is_nan() && (got[12] + 2.0).abs() < 1e-9 && got[14].is_nan());
    }
    #[test]
    fn gauge_missing_month_keeps_tie_exits_and_late_start_waits() {
        let day = |i: usize| format!("2000-{:02}-{:02}", i / 3 + 1, i % 3 + 1);
        let r: Vec<Row> = (0..15).map(|i| Row { ticker: "T".into(), date: day(i), open: 1.0, high: 1.0, low: 1.0, close: 1.0, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let mut v = vec![-1.0; 15];
        v[5] = f64::NAN; v[8] = 0.0; // missing month keeps the position, a tie exits
        let (_, buy, sell) = gauge("mbhfe_cpi_fast_slow").unwrap();
        assert_eq!(gauge_targets(&x, &v, buy, sell), [0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1]);
        x.extra.insert("BOU_CPI_FASTSLOW".into(), v);
        // a run starting while the rule is already long does not enter until the next fresh buy (the decision of bar 11)
        let t = run("mbhfe_cpi_fast_slow", &x, 4, 14, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| t.legs[0].i).collect::<Vec<_>>(), vec![12]);
        // unemployment 2.15 is 2.14 swapped: the same values below zero buy it
        x.extra.insert("BOU_UNEMP29".into(), vec![-1.0; 15]);
        let n = |m: f64| run("mbhfe_unemployment", &x, 0, 14, &Params::from([("model".into(), m)])).unwrap().len();
        assert_eq!((n(0.), n(1.)), (0, 1));
        // CPI and GDP: long on both low, kept on one of each, out only when both are high
        for (c, q, model, trades) in [(3.2, 4.0, 0., 1), (3.3, 4.0, 0., 0), (3.3, 4.1, 1., 1), (3.2, 4.1, 1., 0)] {
            x.extra.insert("CPIAUCNS_yoy_release".into(), vec![c; 15]);
            x.extra.insert("BOU_GDPQ".into(), vec![q; 15]);
            assert_eq!(run("mbhfe_cpi_gdp", &x, 0, 14, &Params::from([("model".into(), model)])).unwrap().len(), trades, "{c} {q} {model}");
        }
        // the printed levels themselves: a tie buys only where heading and prose say "or less"
        for (id, series, model, value, trades) in [
            ("mbhfe_ind_production", "BOU_INDPRO12", 0., 5.6, 1), ("mbhfe_ind_production", "BOU_INDPRO12", 0., 5.61, 0),
            ("mbhfe_ind_production", "BOU_INDPRO12", 1., 7.0, 0), ("mbhfe_ind_production", "BOU_INDPRO12", 1., 7.01, 1),
            ("mbhfe_capacity_util", "BOU_CUMFN", 0., 81.5, 1), ("mbhfe_capacity_util", "BOU_CUMFN", 0., 81.51, 0),
            ("mbhfe_capacity_util", "BOU_CUMFN", 1., 88.5, 0), ("mbhfe_capacity_util", "BOU_CUMFN", 1., 88.51, 1),
            ("mbhfe_consumer_sentiment", "BOU_UMCSENT", 0., 99.5, 1), ("mbhfe_consumer_sentiment", "BOU_UMCSENT", 0., 99.51, 0),
            ("mbhfe_consumer_sentiment", "BOU_UMCSENT", 1., 99.5, 0), ("mbhfe_consumer_sentiment", "BOU_UMCSENT", 1., 99.51, 1),
        ] {
            x.extra.insert(series.into(), vec![value; 15]);
            assert_eq!(run(id, &x, 0, 14, &Params::from([("model".into(), model)])).unwrap().len(), trades, "{id} {model} {value}");
        }
    }
}

// Instrument admission: Boucher 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/boucher/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| (def.book=="mbhfe" && crate::books::mbhfe::reviewed(def.id)) || (def.book=="mbsot" && crate::books::mbsot::reviewed(def.id)),
    label: "Mark Boucher tested these timing models on the S&P 500 (breadth thrusts, Renshaw, Appel) and the Value Line Composite (Zweig 4%) with NYSE breadth; the _nse versions read NSE breadth for India. Runs on other indices, ETFs and single stocks are a declared application.",
    basis: "The Hedge Fund Edge (1999) Ch.4 p.136-139, System Spreadsheets 4.2 (up volume > 77%) and 4.3 (11-day A/D > 1.9); The Science of Trading workbook, Timing Models pp.19-22 (Zweig 4% weekly, Renshaw thrust, Appel Impulse, Appel McClellan, Appel Combo). Index/ETF/stock runs are a declared application.",
};

#[cfg(test)]
mod h1b_tests {
    use super::*;
    /// Lane H1b reference feed: `MB_DUMP=out MB_ID=mbhfe_tbill_roc MB_TICKER=SPX MB_CSV=us_data.csv MB_DIR=extra_data/us [MB_INV=1 MB_THR=1.15] cargo test --release mb_dump -- --ignored`
    #[test]
    #[ignore]
    fn mb_dump() {
        let (Ok(out), Ok(id), Ok(tk), Ok(csv), Ok(dir)) = (std::env::var("MB_DUMP"), std::env::var("MB_ID"), std::env::var("MB_TICKER"), std::env::var("MB_CSV"), std::env::var("MB_DIR")) else { return };
        let iso = |d: &str| format!("{}-{}-{}", &d[6..10], &d[3..5], &d[0..2]);
        let rows: Vec<crate::Row> = std::fs::read_to_string(csv).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect();
            if f[0] != tk { return None; }
            Some(crate::Row { ticker: tk.clone(), date: iso(f[1]), open: f[2].parse().ok()?, high: f[3].parse().ok()?, low: f[4].parse().ok()?, close: f[5].parse().ok()?, volume: None }) }).collect();
        let ld = |n: &str| -> std::collections::BTreeMap<String, f64> { std::fs::read_to_string(format!("{dir}/{n}.csv")).unwrap().lines().skip(1).filter_map(|l| { let f: Vec<&str> = l.split(',').collect(); Some((f[0].to_string(), f[1].parse().ok()?)) }).collect() };
        let mut x = Ctx::new(&rows, &rows, &[]);
        for n in ["DTB3", "DGS30", "DGS10"] { let m = ld(n); x.extra.insert(n.into(), rows.iter().map(|r| m.get(&r.date).copied().unwrap_or(f64::NAN)).collect()); }
        let mut p = Params::new();
        if let Ok(v) = std::env::var("MB_INV") { p.insert("invert".into(), v.parse().unwrap()); }
        if let Ok(v) = std::env::var("MB_THR") { p.insert("thr".into(), v.parse().unwrap()); }
        if let Ok(v) = std::env::var("MB_FILL") { p.insert("fill".into(), v.parse().unwrap()); }
        let t = run(&id, &x, 0, rows.len() - 1, &p).unwrap();
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\n", rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open); }
        std::fs::write(out, o).unwrap();
    }
}
