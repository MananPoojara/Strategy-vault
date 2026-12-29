//! Martin J. Pring, "Trading Systems Explained: How to Build Reliable Technical Systems" (pring.com /
//! McGraw-Hill, 2003 printing; scan, 235 pdf pages). Book id `mpts`. Source and checks: library/mpts/.
//! Live: the MA crossover systems with complete entry AND exit rules (Ch.11-12, 15, 20), the MA + price
//! oscillator system (Ch.14) and the MA + CMO partial-profit system (Ch.13, neutral-trend version).
//! Intermarket systems (Ch.17-19) need commercial paper yields, CRB, gold and bond series -> NeedsData.
//! Fills: the signal bar's close (MetaStock System Tester, which the book used, p.1; "Close MONTHLY" tables).
//! Weekly / monthly systems read the week-end / month-end daily close (book: weekly / monthly closes).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

/// Simple average summed over each window in order (no running sum), so an equal close and average compare as equal
/// (the declared tie rule); NaN when the window holds a missing value.
pub fn sma(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if n == 0 || i + 1 < n { f64::NAN } else {
        let w = &v[i + 1 - n..=i];
        if w.iter().all(|x| x.is_finite()) { w.iter().sum::<f64>() / n as f64 } else { f64::NAN }
    }).collect()
}

pub const BOOK: &str = "mpts";

/// Admitted after the 2026-10-23 full reading and independent ledgers (authors/pring/admission/SOURCE-CONTRACT.md).
/// The RS systems (Ch.20) read the per-ticker benchmark STR_DATA2 the engine aligns from its price file (lane K51, EP4, decision #223); Ch.17-19 need data.
pub const REVIEWED: &[&str] = &["mpts_ma2d_long", "mpts_ma10m_ls", "mpts_ma10m_long", "mpts_ma_cmo", "mpts_posc_28_5", "mpts_posc_10_10",
    "mpts_triple", "mpts_ma10w", "mpts_roc13w", "mpts_roc6w", "mpts_rs_10_26", "mpts_rs_3_10", "mpts_crb_gold"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const FILL: &str = "Fill at the close of the signal bar [Not from the book: the book never states fills; it used the MetaStock System Tester, whose default is the signal close, and its tables read 'Close MONTHLY' / weekly closes]. A close equal to the average gives no signal [declared]. No commission or cash interest in the vault default (book: none, except where a table says 1% / 4%).";
const BONDS: &str = "the CRB Spot Raw Industrials index is not in the vault (the bond leg could use Norgate &ZB from 1977)";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, dir, status, needs_series: &'static [&'static str], rules, notes, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim,
    };
    let rs_note = "Book instruments: DJ All Banks index vs DJ Composite (10/26, 1983-1998, Charts 20-2..20-5); funds vs S&P Composite. Vault: RS line = ticker close / STR_DATA2 close, aligned by the engine from its own price file (EP4, decision #223; at most 5 bars carried): NIFTYBANK/NIFTYIT/NIFTYMIDCAP100/NIFTYMIDCAPSELECT vs NIFTY 50; NDX/DJI/MDY/IWM/QQQ/DIA/SMH and the XL sector ETFs vs SPX; US stocks vs SPX, NSE stocks vs NIFTY 50 [labelled benchmark swap]. NIFTY 50, SPX and the other ETFs have no parent index -> data gap; SPY tracks SPX, so it would be compared with itself (decision #225) -> data gap. Weekly bars = last trading day of each week. Long only (Appendix p.200: 'This one only trades from the long side'); the book's 4% cash interest variant (Charts 20-5 ff.) is not modelled.";
    vec![
        // ---- Ch.11 The (Almost) Perfect System
        d("mpts_ma2d_long", "2-day MA crossover, long only (Nikkei example)", "Ch.11 · The (Almost) Perfect System", "Long", Live, &[],
          &["E|\"Chart 11-1 shows the Nikkei and the buy and sell signals that resulted from a 2-day MA crossover with no margin\" (p.97): buy on the close when the close crosses above its 2-day simple MA",
            "X|Sell on the close when the close crosses below the 2-day MA; \"222 signals ... were triggered just based on going long\" (p.97)"],
          FILL, crate::connors::claim("222", "80 / 142 (36%)", "net +55.2% (avg win 2.30x loss)", "-", "Nikkei 1994-1998 (Table 11-1)")),
        // ---- Ch.12 Optimizing for the U.S. equity market
        d("mpts_ma10m_ls", "10-month MA crossover, long and short (S&P Composite 1900-1998)", "Ch.12 · Optimizing for the U.S. Equity Market", "Long/Short", Live, &[],
          &["E|\"buy signals were generated as the S&P Composite crossed above its 2-month MA, and sell signals when it crossed below it. Short signals were generated when the Index slipped below its average and covered when it rallied back above it again. Thus, there was always a position, either long or short\" (p.107)",
            "F|\"the result is shown in Chart 12-3, of a 10-month average crossover\" (p.110): monthly closes vs a 10-month simple MA (Tables 12-4/12-5 'S&P Composite Close MONTHLY')",
            "X|Reverse on the opposite crossover (always in the market)"],
          "Monthly bar = last trading day of the month; MA = simple average of the last n month-end closes. Book data 1900-1998 (pre-1926 Cowles); vault SPX from 1983, DJI from 1970, NIFTY 50 from 1990s. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.",
          crate::connors::claim("124", "57 / 67 (46%)", "net +764,252% ($1 -> $7,643)", "-", "S&P Composite 1900-1998, no costs (Table 12-4)")),
        d("mpts_ma10m_long", "10-month MA crossover, long only", "Ch.12 · Optimizing for the U.S. Equity Market", "Long", Live, &["DJ_INDUSTRIAL"],
          &["E|\"OPTIMIZE FOR JUST LONG POSITIONS ... only taking long positions and investing the cash during periods when the price is below the moving average\" (p.113): buy on the month-end close above the 10-month MA",
            "X|Sell when the month-end close crosses below the 10-month MA",
            "F|Book variant assumed 1% round-trip commission and 4% annual interest on cash (Tables 12-6/12-7); the vault default has no costs/interest (set the global cost to compare)"],
          "Monthly bars as mpts_ma10m_ls. Long-only variant of the same crossover. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.",
          crate::connors::claim("62", "33 / 29 (53%)", "net +379,169% (1% comm, 4% cash)", "avg win 20.15 months, loss 4.10", "S&P Composite 1900-1998 (Tables 12-6/12-7)")),
        // ---- Ch.13 MA + oscillator (neutral trend)
        d("mpts_ma_cmo", "25-day MA (advanced 5 days) crossover with 20-day CMO partial profits", "Ch.13 · Combining a Moving Average and an Oscillator", "Long/Short", Live, &[],
          &["F|\"Chart 13-3 just features the 20-day CMO together with a 25-day simple moving average advanced by 5 days\" (p.120)",
            "E|Buy when the price crosses above the (advanced) MA; \"As the final long position was liquidated, at point C, a short position was initiated\" (p.121): short on the cross below",
            "X|Partial profit: \"Partial profits would have been taken in August (B) because that is when the CMO crosses back below its overbought zone\" (p.120), +50 zone (p.121); \"I use the re-crossing of the overbought zones as my signaling point\" (p.120); size: \"to cover half the position\" (p.123). Shorts: CMO crosses back above -50",
            "X|Rest of the position: closed (and reversed) on the opposite MA crossover (p.121-122)"],
          "Neutral-trend version only (Chart 13-3, International Paper). The bull/bear versions (Charts 13-4/13-5) trade only with a 'confirmed' primary trend, which is judgement -> not coded. CMO = Chande Momentum Oscillator 100*(sum up - sum down)/(sum up + sum down) of the last 20 close changes [Not from the book: the book points to pring.com for the formula, p.120]. Half the position at the CMO signal comes from the bear-market example ('to cover half the position', p.123); the neutral section says only 'partial profits' [declared]. 'Advanced by 5 days' = the MA plotted 5 bars forward, i.e. today's line = SMA25 of 5 bars ago. One partial exit per trade. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.",
          None),
        // ---- Ch.14 MA + price oscillator
        d("mpts_posc_28_5", "28-day MA crossover with +/-5% price-oscillator profit taking (S&P)", "Ch.14 · Testing a Moving Average and an Oscillator", "Long/Short", Live, &[],
          &["F|\"A price oscillator is calculated by dividing a short-term moving average by a longer term one. In this case, I used a one period moving average; that is, the close as the shorter average\" (p.125); percentage method: +2.5% = \"the price being 2 1/2 percent above ... the 10-day moving average\" (p.125)",
            "E|\"Buy when the price crosses above a moving average\" (p.125); \"the price crosses below the average and this initiates a short signal\" (p.125)",
            "X|\"Then sell either when it crosses below the average, or the price oscillator reaches a designated overbought level\" (p.125); shorts covered at the oversold level or the MA crossover (\"covered ... fairly close to the actual low as the oscillator touches its oversold zone\", p.127)",
            "F|S&P Composite: \"the system using the 28/5/-5 combination ... turning $1 into $1.84\" (p.141, Chart 14-18, 1979-1998)"],
          "'Reaches' = close/SMA - 1 at or beyond the level on a bar's close; after an oscillator exit the system waits for the next MA crossover (Chart 14-2 D-E). Entry and an oscillator exit are not taken on the same bar (oscillator checked from the bar after entry). Other book combos as params: 28/4/-4 (S&P best), 28/2/-2 (T-bonds), 42/6/-6, 20/10/-10. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.",
          crate::connors::claim("-", "-", "$1 -> $1.84", "-", "S&P Composite 1979-1998 (Chart 14-18)")),
        d("mpts_posc_10_10", "10-day MA crossover with +/-10% price-oscillator profit taking (NASDAQ / Russell 2000)", "Ch.14 · Testing a Moving Average and an Oscillator", "Long/Short", Live, &[],
          &["F|Same rules as mpts_posc_28_5 with a 10-day MA and +10% / -10% levels: \"The best combination was a 10/10/-10\" (Russell 2000, p.139); NASDAQ: \"One of the best combinations was 10/10/-10\" (p.142)",
            "E|Buy on the close crossing above the 10-day SMA; short on the cross below (p.125)",
            "X|Exit longs at the cross below or when close/SMA10 - 1 >= +10%; cover shorts at the cross above or at <= -10% (p.125)"],
          "Book: NASDAQ Composite 1980-1998 (vault NDX from 1990 is a different index); Russell 2000 1987-1998 (vault IWM ETF from 2000). Same oscillator conventions as mpts_posc_28_5. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.",
          crate::connors::claim("556 (NASDAQ) / 333 (Russell)", "228/328 (41%) / 145/188 (44%)", "+30,000% / +2,687%", "NASDAQ win/loss 3.19", "NASDAQ 1980-98 (p.142) / Russell 2000 1987-98 (Table 14-5); Table 14-6 (135 trades, 46/89, ratio 8.33) is another run with commissions")),
        // ---- Ch.15 Triple indicator system
        d("mpts_triple", "Triple Indicator System (10-week MA, 6- and 13-week ROC)", "Ch.15 · The Triple Indicator System", "Long/Short", Live, &[],
          &["F|\"These are 10-week simple MAs, a 6-week ROC and a 13-week ROC\" (p.145)",
            "E|\"Buy when the price is above the 10-week MA and both ROCs are above zero\" (p.145)",
            "X|\"Sell when all three go negative, that is, the ROCs cross below zero and the price crosses its moving average. Signals cannot be generated unless all three agree\" (p.145); traded \"from both the long and short side\" (p.146, Chart 15-9 'long and short'): reverse to short when all three are negative, back to long when all three are positive"],
          "Weekly bars = last trading day of each week. ROC above zero = close > close n weeks ago. Position held until the opposite three-way agreement (p.148: 'all three indicators were never in agreement' -> no signal). The 300-week MA of the equity line (p.150) is an optional abandonment filter ('could'), not coded. Book markets: British pound, Nikkei, S&P Composite (Chart 15-9, 1977-1998: equity ~$1 -> ~$2), gold, AAA yield, DM. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.",
          crate::connors::claim("-", "-", "$1 -> about $2 (chart)", "-", "S&P Composite 1977-1998 (Chart 15-9)")),
        d("mpts_ma10w", "10-week MA crossover (Triple Indicator component 1)", "Ch.15 · The Triple Indicator System", "Long/Short", Live, &[],
          &["E|\"starting off with a simple 10-week MA crossover ... Buy signals are once again indicated by the upward pointing arrows and short positions by the downward pointing ones\" (p.145-146): long on the weekly close crossing above the 10-week SMA",
            "X|Reverse to short on the cross below (\"from both the long and short side\", p.146)"],
          "British pound mid-1974 to 1976: 13 signals, +19 cents on $1 (Chart 15-1). Weekly bars as mpts_triple. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.", None),
        d("mpts_roc13w", "13-week ROC zero crossover (Triple Indicator component 2)", "Ch.15 · The Triple Indicator System", "Long/Short", Live, &[],
          &["E|\"Buy and sell signals are triggered when the 13-week ROC crosses above and below its zero reference line\" (p.146)", "X|Reverse on the opposite zero crossing"],
          "British pound 1974-76: +23 cents, six signals (Chart 15-2) Long and short [declared reading: the book says only 'buy and sell signals' for the ROC steps; the MA step and the full system trade both sides, p.146-148]. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.", None),
        d("mpts_roc6w", "6-week ROC zero crossover (Triple Indicator component 3)", "Ch.15 · The Triple Indicator System", "Long/Short", Live, &[],
          &["E|\"A 6-week ROC was chosen ... The result, as shown in Chart 15-3, was an improved 35 cents\" (p.146): signals on the 6-week ROC zero crossings", "X|Reverse on the opposite zero crossing"],
          "British pound 1974-76: +35 cents (Chart 15-3) Long and short [declared reading: the book says only 'buy and sell signals' for the ROC steps; the MA step and the full system trade both sides, p.146-148]. Fill: the signal bar's close (MetaStock default); no costs or cash interest by default.", None),
        // ---- Ch.17-19 intermarket
        d("mpts_sp_cp_yield", "S&P Composite vs 3-month commercial paper yield (12/12)", "Ch.17 · Equities Versus Short-Term Interest Rates", "Long", Live, &["BOU_CP3M", "BOU_DISCOUNT"],
          &["E|\"When the S&P rallies above its 12-month MA (A), it indicates the market is responding to the positive interest rate environment. In this case, the crossover comes in August 1982. At that time, both trends are bullish and so is the system.\" (p.164): long at the month-end close when the S&P is above its 12-month average and the commercial paper yield is below its own (the inverted yield is above its average)",
            "X|\"It remains positive until either series moves back below its average\" (p.164): to cash at the month-end close"],
          "UNVERIFIED. Three unstated choices: (1) the rate series and its maturity, which the book does not name (below); (2) both averages are simple 12-month averages of month-end values; (3) the inverted yield is read as above its average when the yield is below its own. As in every such card: the yield is the monthly average of the previous month, the latest one published at a month-end close, and cash earns nothing. Rate series used: NBER New York commercial paper rate to March 1971, Federal Reserve 3-month commercial paper to 1996, 3-month nonfinancial commercial paper from 1997 (FRED M13002US35620M156NNBR, CP3M, CPN3M); today's copies, joined series. To March 1971 this is 4-6 month paper, not 3-month. Transcription check only, because every file available carries Federal Reserve figures: annual averages 1929-1970 against the Economic Report of the President 2001, table B-73 (commercial paper, 6 months), differ by 0.02 points on average and 0.25 at most (1940); from April 1971 every month equals the Federal Reserve Board's H.15 file (309 months of 3-month prime paper to 1996, 350 of 3-month nonfinancial paper from 1997); at the joins 4.19 (March 1971) and 4.57 (April 1971) equal H.15's 6-month and 3-month figures, and 5.51 (December 1996) and 5.30 (January 1997) equal its prime and nonfinancial 3-month figures. No independent compiler of the rate was compared. Check against the book (Table 17-1, p.167, \"since 1960\"): 25 trades, 17 won and 8 lost; ours on the Norgate S&P 500 from January 1960 to December 2002: 24 trades, 16 won and 8 lost. The p.164 example has the signals in August 1982 (buy), June 1983 (out) and September 1984 (buy); ours are August 1982, August 1983 and November 1984 (the one-month publication lag is part of the difference). The table's profit figure has no stated unit and is not compared. The book's 2/33 variant (p.168) is not run: the book itself says its sell signal cannot be generated while both series are already below their 33-month averages (p.169), and it does not say what to do then.",
          crate::connors::claim("17", "-", "-", "-", "12/12: 25 trades, 17 wins / 8 losses since 1960 (p.167, Table 17-1)")),
        d("mpts_crb_gold", "CRB Composite vs spot gold (8/24 monthly, 26/45/65 weekly)", "Ch.18 · CRB Versus Gold", "Long/Short", Live, &["DJ_INDUSTRIAL", "DOW_GOLD_RATIO"],
          &["E|\"The rules for this system are buy when both gold is above its 24-month average and the CRB is above its 8-month MA\" (p.174); \"both series are calculated as 4-week moving averages for the last Friday of the month as opposed to a month-end close\" (p.172-174)",
            "X|\"and sell when either falls below its respective MA.\" (p.174)",
            "E|[Option] \"Short positions are initiated when both series are below their averages and covered when one of them goes positive.\" (p.177)",
            "F|[Option] Weekly version, 26-week smoothing with 45-week (CRB) and 65-week (gold) averages (p.178-179, Table 18-2)"],
          "Index series, not a tradable fund: the book reports its test on the CRB Composite itself (R4 #643). Declared adaptations: the held series is today's Refinitiv/CoreCommodity CRB index from 1994 (not the CRB Composite of the 1990s printing; nothing before 1994 is spliced on), so the 24-month average allows the first signal only at the end of December 1995 (first trade 1995-12-29); spot gold is derived as the Dow Jones Industrial Average divided by Norgate's Dow/Gold ratio (two decimals). Unstated in the book, our choices: (1) simple moving averages; (2) a week's value is its last close and a month is complete with its last Friday's week; (3) the weekly version is read as 45- and 65-week averages of a 26-week average, like the monthly one; (4) a value equal to its average keeps the position. Fills are at the close of the week that gives the signal. No commission by default (the book allowed .01% a round trip).",
          crate::connors::claim("17", "12 / 5", "+316.35%", "-", "CRB Composite monthly 8/24, long only, a 25-year test (p.172; Table 18-1; the text on p.175 says 307%)")),
        d("mpts_bonds_crb", "Bonds vs commodities (9-month bond MA / 12-month CRB RM MA)", "Ch.19 · Bonds Versus Commodities", "Long/Short", NeedsData(BONDS), &[],
          &["E|\"The system is bullish when the trend of bond prices is up and commodities are down ... a 9-month MA crossover for bonds and a 12-month moving average for commodities. Sell signals are triggered when either series goes negative. Short signals develop when both are negative and covered when either goes positive\" (p.182-184)"],
          "Table 19-1: 9/12 59 trades 30/29 (1940s-1998).", None),
        // ---- Ch.20 relative strength
        d("mpts_rs_10_26", "RS system: 10/26-week MA crossover of price and RS line", "Ch.20 · Systems Using Relative Strength", "Long", Live, &["STR_DATA2"],
          &["F|\"A relative strength line is calculated by dividing a stock or an industry group by a market average such as the S&P Composite\" (p.188)",
            "E|\"Buy signals are generated when the 10-week moving average of the Banks Index crosses above the 26-week simple MA. This is confirmed by a similar signal by the RS line\" (p.190)",
            "X|\"Sell signals are triggered when either of the 26-week averages is recrossed by their 10-week counterparts\" (p.190)"],
          rs_note, None),
        d("mpts_rs_3_10", "More sensitive RS system: 3/10-week MA crossover", "Ch.20 · Systems Using Relative Strength", "Long", Live, &["STR_DATA2"],
          &["E|\"Buy signals are generated when the 3-week moving average of the price and RS crosses above their respective 10-week MAs\" (p.194)",
            "X|\"sell signals occur when either cross below their 10-week MA\" (p.194)"],
          rs_note, None),
        // ---- not testable
        d("mpts_not_testable", "Ch.6-10, 16 illustrations, Ch.13 trend versions, equity-curve filter", "Part I / Ch.13 / Ch.16", "Long/Short",
          NotTestable("Ch.6 stops (no system); Ch.7-10 single-stock / fund MA examples (Merrill Lynch 13-day long/cash, Hang Seng 13-week short only, Heinz 25-day long only, Barrick 7-day long only, McDonald's 40-day, CRB 54-day, 21-day RSI 50-cross on GM) are parameter illustrations of the same MA crossover method (mpts_ma*), not separate systems; DJIA 45-week MA crossover (p.59, Chart 7-6) gives no direction or result numbers; Ch.13 bull/bear versions need a 'confirmed' primary trend (judgement); 300-week equity-line MA (p.150) and leverage (Ch.16) are money-management suggestions, not entry/exit rules"), &[],
          &["E|See notes"], "Listed so the pipeline knows these pages were read.", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mpts_ma2d_long" => ("mpts_ma", "Pring MA crossover", "2-day, long only"),
        "mpts_ma10m_ls" => ("mpts_ma", "Pring MA crossover", "10-month, long/short"),
        "mpts_ma10m_long" => ("mpts_ma", "Pring MA crossover", "10-month, long only"),
        "mpts_ma_cmo" => ("mpts_osc", "Pring MA + oscillator", "25-day MA + CMO 20"),
        "mpts_posc_28_5" => ("mpts_osc", "Pring MA + oscillator", "28/5/-5 price oscillator"),
        "mpts_posc_10_10" => ("mpts_osc", "Pring MA + oscillator", "10/10/-10 price oscillator"),
        "mpts_triple" => ("mpts_triple", "Pring Triple Indicator", "MA10w + ROC6w + ROC13w"),
        "mpts_ma10w" => ("mpts_triple", "Pring Triple Indicator", "10-week MA only"),
        "mpts_roc13w" => ("mpts_triple", "Pring Triple Indicator", "13-week ROC only"),
        "mpts_roc6w" => ("mpts_triple", "Pring Triple Indicator", "6-week ROC only"),
        "mpts_sp_cp_yield" => ("mpts_inter", "Pring intermarket", "S&P vs CP yield (12/12)"),
        "mpts_crb_gold" => ("mpts_inter", "Pring intermarket", "CRB vs gold (8/24)"),
        "mpts_bonds_crb" => ("mpts_inter", "Pring intermarket", "Bonds vs commodities · data missing"),
        "mpts_rs_10_26" => ("mpts_rs", "Pring relative strength", "10/26 weeks"),
        "mpts_rs_3_10" => ("mpts_rs", "Pring relative strength", "3/10 weeks"),
        "mpts_not_testable" => ("mpts_nt", "Pring illustrations (not testable)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "mpts_sp_cp_yield" => vec![p("yield_only", "1 = the yield condition alone (p.676)", 0., 0., 1., 1.), p("kst", "1 = the yield trend by its long-term KST and 18-month EMA (p.677)", 0., 0., 1., 1.),
                                  p("disc", "1 = the discount rate instead of the commercial paper yield (p.678-679)", 0., 0., 1., 1.)],
        "mpts_crb_gold" => vec![p("weekly", "1 = weekly version 26/45/65 (p.179); 0 = monthly 8/24", 0., 0., 1., 1.), p("short", "[Option] 1 = also sell short when both are below (p.177)", 0., 0., 1., 1.)],
        "mpts_ma2d_long" => vec![p("n", "MA length (days)", 2., 2., 65., 1.)],
        "mpts_ma10m_ls" => vec![p("n", "MA length (months; 156 on a commodity index, p.503)", 10., 2., 156., 1.)],
        "mpts_ma10m_long" => vec![p("n", "MA length (months)", 10., 2., 36., 1.), p("both", "1 = sell only when the DJIA is below its average too (p.758)", 0., 0., 1., 1.)],
        "mpts_ma_cmo" => vec![p("ma", "MA length (days)", 25., 5., 60., 1.), p("adv", "MA advanced by (days)", 5., 0., 10., 1.),
                               p("cmo", "CMO length (days)", 20., 5., 40., 1.), p("ob", "CMO overbought (oversold = -)", 50., 20., 80., 5.),
                               p("part", "Fraction taken at the CMO signal", 0.5, 0.0, 1.0, 0.25)],
        "mpts_posc_28_5" => vec![p("n", "MA length (days)", 28., 2., 65., 1.), p("ob", "Overbought % above MA", 5., 1., 20., 1.), p("os", "Oversold % (negative)", -5., -20., -1., 1.)],
        "mpts_posc_10_10" => vec![p("n", "MA length (days)", 10., 2., 65., 1.), p("ob", "Overbought % above MA", 10., 1., 20., 1.), p("os", "Oversold % (negative)", -10., -20., -1., 1.),
                                  p("plain", "1 = no oscillator exit: the plain crossover (p.749)", 0., 0., 1., 1.)],
        "mpts_triple" => vec![p("ma", "MA length (weeks)", 10., 4., 40., 1.), p("roc_s", "Short ROC (weeks)", 6., 2., 26., 1.), p("roc_l", "Long ROC (weeks)", 13., 4., 52., 1.),
                              p("curve", "Stand aside while the system's equity line is below its average of this many weeks (0 = off; p.745: 300)", 0., 0., 300., 10.)],
        "mpts_ma10w" => vec![p("n", "MA length (weeks)", 10., 2., 52., 1.)],
        "mpts_roc13w" => vec![p("n", "ROC length (weeks; 52 = the 12-month ROC, p.286)", 13., 2., 52., 1.), p("confirm", "Act only with price on the same side of its average of this many weeks (0 = off; length ours)", 0., 0., 52., 1.)],
        "mpts_roc6w" => vec![p("n", "ROC length (weeks)", 6., 2., 52., 1.)],
        "mpts_rs_10_26" => vec![p("fast", "Fast MA (weeks)", 10., 2., 26., 1.), p("slow", "Slow MA (weeks)", 26., 5., 52., 1.)],
        "mpts_rs_3_10" => vec![p("fast", "Fast MA (weeks)", 3., 2., 26., 1.), p("slow", "Slow MA (weeks)", 10., 5., 52., 1.)],
        _ => return None,
    })
}

// ---------------------------------------------------------------- calendar

fn day_number(date: &str) -> i64 {
    let (y, m, d): (i64, i64, i64) = (date[0..4].parse().unwrap(), date[5..7].parse().unwrap(), date[8..10].parse().unwrap());
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + (yoe * 365 + yoe / 4 - yoe / 100 + doy) - 719_468
}

/// Period-end bars: the next bar is in another week (Monday-based) / month. The last bar of the data is
/// a week end only if it is a Friday, never a month end (the period may be incomplete).
pub fn period_ends(x: &Ctx, monthly: bool) -> Vec<bool> {
    let n = x.r.len();
    (0..n).map(|i| match x.r.get(i + 1) {
        Some(nx) if monthly => nx.date[..7] != x.r[i].date[..7],
        Some(nx) => (day_number(&nx.date) + 3).div_euclid(7) != (day_number(&x.r[i].date) + 3).div_euclid(7),
        None => !monthly && (day_number(&x.r[i].date) + 3).rem_euclid(7) == 4,
    }).collect()
}

/// Indicator on the period-end closes, written back on period-end bars (NaN elsewhere).
fn on_periods(ends: &[bool], v: &[f64], f: impl Fn(&[f64]) -> Vec<f64>) -> Vec<f64> {
    let idx: Vec<usize> = (0..ends.len()).filter(|&i| ends[i]).collect();
    let pv: Vec<f64> = idx.iter().map(|&i| v[i]).collect();
    let r = f(&pv);
    let mut out = vec![f64::NAN; ends.len()];
    for (k, &i) in idx.iter().enumerate() { out[i] = r[k]; }
    out
}

fn roc_pos(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i >= n { v[i] / v[i - n] - 1.0 } else { f64::NAN }).collect()
}

fn sign(a: f64, b: f64) -> Option<i8> {
    if !(a.is_finite() && b.is_finite()) { None } else if a > b { Some(1) } else if a < b { Some(-1) } else { None }
}

/// Chande Momentum Oscillator over the last n close changes.
pub fn cmo(c: &[f64], n: usize) -> Vec<f64> {
    (0..c.len()).map(|i| {
        if i < n { return f64::NAN; }
        let (mut up, mut dn) = (0.0, 0.0);
        for k in i + 1 - n..=i { let d = c[k] - c[k - 1]; if d > 0. { up += d } else { dn -= d } }
        if up + dn > 0. { 100. * (up - dn) / (up + dn) } else { 0. }
    }).collect()
}

// ---------------------------------------------------------------- simulator

fn open_trade(dir: f64, i: usize, px: f64) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

fn close_trade(mut t: Trade, i: usize, px: f64, why: &str) -> Trade {
    if !t.exits.is_empty() {
        let done: f64 = t.exits.iter().map(|e| e.2).sum();
        t.exits.push((i, px, 1. - done));
        t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum();
    } else { t.exit_px = px; }
    t.exit_i = i; t.signal_i = i; t.reason = why.into();
    t
}

/// State machine, all fills at the signal bar's close.
/// `state[i]`: Some(+1/-1) = the rule's desired side on bar i, None = no information (hold).
/// A signal is a CHANGE of the desired side versus the last known one (history before `from` counts,
/// trading starts at `from`). Long-only: -1 means flat. `osc` = optional profit-taking oscillator
/// (value, overbought, oversold): a long is closed when osc >= ob, a short when osc <= os.
fn run_states(x: &Ctx, from: usize, to: usize, state: &[Option<i8>], long_only: bool, osc: Option<(&[f64], f64, f64)>, why: [&str; 2]) -> Vec<Trade> { run_states_ex(x, from, to, state, long_only, osc, why, false) }
/// `take_state`: Pring's Triple Indicator is a state rule (p.145: buy WHEN the price is above the 10-week MA and both ROCs are above zero): while flat, a bar on which all three agree opens the position even if no earlier bar of the run changed state (R4 #405).
fn run_states_ex(x: &Ctx, from: usize, to: usize, state: &[Option<i8>], long_only: bool, osc: Option<(&[f64], f64, f64)>, why: [&str; 2], take_state: bool) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    let mut last: Option<i8> = None;
    for i in 0..=to {
        let s = state[i];
        let mut signal = match (s, last) { (Some(a), Some(b)) if a != b => Some(a), _ => None };
        if s.is_some() { last = s; }
        if i < from { continue; }
        if take_state && signal.is_none() && cur.is_none() && out.is_empty() { signal = s; }
        let c = x.c[i];
        if let Some(sd) = signal {
            if let Some(t) = cur.take() { out.push(close_trade(t, i, c, why[1])); }
            if sd > 0 || !long_only { cur = Some(open_trade(sd as f64, i, c)); }
            continue;
        }
        if let (Some(t), Some((o, ob, os))) = (cur.as_ref(), osc) {
            let hit = if t.dir > 0. { o[i] >= ob } else { o[i] <= os };
            if hit && i > t.legs[0].i {
                let t = cur.take().unwrap();
                let long = t.dir > 0.;
                out.push(close_trade(t, i, c, if long { "oscillator reached overbought" } else { "oscillator reached oversold" }));
            }
        }
    }
    if let Some(mut t) = cur { t = close_trade(t, to, x.c[to], "open"); t.open = true; out.push(t); }
    let _ = why[0];
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.) as usize;
    let n = x.c.len();
    let cross = |ma: &[f64]| -> Vec<Option<i8>> { (0..n).map(|i| sign(x.c[i], ma[i])).collect() };
    let why = ["", "opposite signal"];
    Some(match id {
        "mpts_ma2d_long" => run_states(x, from, to, &cross(&sma(&x.c, u("n"))), true, None, why),
        "mpts_posc_28_5" | "mpts_posc_10_10" => {
            let ma = sma(&x.c, u("n"));
            let o: Vec<f64> = (0..n).map(|i| 100. * (x.c[i] / ma[i] - 1.)).collect();
            let plain = schema.iter().any(|d| d.key == "plain") && g("plain") >= 0.5;
            run_states(x, from, to, &cross(&ma), false, (!plain).then_some((&o[..], g("ob"), g("os"))), why)
        }
        "mpts_ma10m_ls" | "mpts_ma10m_long" | "mpts_ma10w" => {
            let monthly = id != "mpts_ma10w";
            let ends = period_ends(x, monthly);
            let ma = on_periods(&ends, &x.c, |v| sma(v, u("n")));
            let mut st = cross(&ma);
            if id == "mpts_ma10m_long" && g("both") >= 0.5 {
                let Some(dj) = x.series("DJ_INDUSTRIAL") else { return Some(vec![]) };
                let dm = on_periods(&ends, dj, |v| sma(v, u("n")));
                for i in 0..n { if st[i] == Some(-1) && sign(dj[i], dm[i]) != Some(-1) { st[i] = None; } }
            }
            run_states(x, from, to, &st, id == "mpts_ma10m_long", None, why)
        }
        "mpts_roc13w" | "mpts_roc6w" => {
            let ends = period_ends(x, false);
            let r = on_periods(&ends, &x.c, |v| roc_pos(v, u("n")));
            let mut st: Vec<Option<i8>> = r.iter().map(|&v| sign(v, 0.)).collect();
            let k = if id == "mpts_roc13w" { g("confirm").round().max(0.) as usize } else { 0 };
            if k > 0 {
                let pm = on_periods(&ends, &x.c, |v| sma(v, k));
                for i in 0..n { if st[i] != sign(x.c[i], pm[i]) { st[i] = None; } }
            }
            run_states(x, from, to, &st, false, None, why)
        }
        "mpts_triple" => {
            let ends = period_ends(x, false);
            let ma = on_periods(&ends, &x.c, |v| sma(v, u("ma")));
            let rs = on_periods(&ends, &x.c, |v| roc_pos(v, u("roc_s")));
            let rl = on_periods(&ends, &x.c, |v| roc_pos(v, u("roc_l")));
            let st: Vec<Option<i8>> = (0..n).map(|i| {
                let (a, b, c) = (sign(x.c[i], ma[i]), sign(rs[i], 0.), sign(rl[i], 0.));
                match (a, b, c) { (Some(a), Some(b), Some(c)) if a == b && b == c => Some(a), _ => None }
            }).collect();
            let curve = g("curve").round().max(0.) as usize;
            if curve == 0 { return Some(run_states_ex(x, from, to, &st, false, None, ["", "all three indicators reversed"], true)); }
            // the line of the unpaused system, so it can cross back above its average (our choice)
            let (mut pos, mut eq) = (0i8, vec![1.0; n]);
            let held: Vec<i8> = (0..n).map(|i| {
                if i > 0 { eq[i] = eq[i - 1] * (1. + pos as f64 * (x.c[i] / x.c[i - 1] - 1.)); }
                if let Some(s) = st[i] { pos = s; }
                pos
            }).collect();
            let em = on_periods(&ends, &eq, |v| sma(v, curve));
            let tgt: Vec<i8> = (0..n).map(|i| if sign(eq[i], em[i]) == Some(-1) { 0 } else { held[i] }).collect();
            crate::books::rbtie::target_trades(x, &tgt, from, to, false, "reversed or the equity line fell below its average")
        }
        "mpts_rs_10_26" | "mpts_rs_3_10" => {
            let Some(b) = x.series("STR_DATA2") else { return Some(vec![]) };
            let ends = period_ends(x, false);
            let ends: Vec<bool> = (0..n).map(|i| ends[i] && b[i].is_finite() && b[i] > 0.).collect();
            let rsl: Vec<f64> = (0..n).map(|i| x.c[i] / b[i]).collect();
            let (f, s) = (u("fast"), u("slow"));
            let (pf, ps) = (on_periods(&ends, &x.c, |v| sma(v, f)), on_periods(&ends, &x.c, |v| sma(v, s)));
            let (rf, rsl2) = (on_periods(&ends, &rsl, |v| sma(v, f)), on_periods(&ends, &rsl, |v| sma(v, s)));
            let st: Vec<Option<i8>> = (0..n).map(|i| match (sign(pf[i], ps[i]), sign(rf[i], rsl2[i])) {
                (Some(1), Some(1)) => Some(1),
                (Some(-1), _) | (_, Some(-1)) => Some(-1),
                _ => None,
            }).collect();
            run_states(x, from, to, &st, true, None, ["", &format!("a {f}-week (fast) average recrossed its slow average")])
        }
        "mpts_crb_gold" => {
            let (Some(dj), Some(ratio)) = (x.series("DJ_INDUSTRIAL"), x.series("DOW_GOLD_RATIO")) else { return Some(vec![]) };
            let gold: Vec<f64> = dj.iter().zip(ratio).map(|(d, r)| if *r > 0. { d / r } else { f64::NAN }).collect();
            let tgt = crb_gold_targets(x, &gold, g("weekly") > 0.5, g("short") > 0.5);
            crate::books::rbtie::target_trades(x, &tgt, from, to, false, "a series fell below its average")
        }
        "mpts_sp_cp_yield" => {
            let Some(cp) = x.series(if g("disc") >= 0.5 { "BOU_DISCOUNT" } else { "BOU_CP3M" }) else { return Some(vec![]) };
            let ends = period_ends(x, true);
            let tgt = sp_cp_targets(&ends, &x.c, cp, g("yield_only") >= 0.5, g("kst") >= 0.5);
            crate::books::rbtie::target_trades(x, &tgt, from, to, false, "a series moved back below its 12-month average")
        }
        "mpts_ma_cmo" => ma_cmo(x, from, to, u("ma"), g("adv").round().max(0.) as usize, u("cmo"), g("ob"), g("part").clamp(0., 1.)),
        _ => return None,
    })
}

/// Ch.17 (p.164), judged at month ends: long once the S&P is above and the yield below its 12-month average; out when
/// either crosses to the wrong side of it (equality changes nothing). `cp` is the value known on each bar.
fn sp_cp_targets(ends: &[bool], c: &[f64], cp: &[f64], yield_only: bool, by_kst: bool) -> Vec<i8> {
    let (ma, mr) = (on_periods(ends, c, |v| sma(v, 12)), on_periods(ends, cp, |v| sma(v, 12)));
    // p.677: the yield is falling (rising) when its KST and itself are both below (above) signal and 18-month EMA
    let k = on_periods(ends, cp, |v| crate::books::mptae::kst(v, &crate::books::mptae::MONTHLY));
    let ks = on_periods(ends, &k, |v| sma(v, 9));
    let e = on_periods(ends, cp, |v| crate::books::apta::ema(v, 18));
    let mut state = 0i8;
    (0..c.len()).map(|i| {
        if ends[i] {
            let (down, up) = if by_kst { (k[i] < ks[i] && cp[i] < e[i], k[i] > ks[i] && cp[i] > e[i]) } else { (cp[i] < mr[i], cp[i] > mr[i]) };
            if (yield_only || c[i] > ma[i]) && down { state = 1 } else if (!yield_only && c[i] < ma[i]) || up { state = 0 }
        }
        state
    }).collect()
}

/// Ch.18: the CRB (the context's close) and gold, each smoothed over 4 weekly closes and compared with its 8 / 24
/// month-end values (weekly version: 26 weeks against 45 / 65 weekly values). Long while both are above; with
/// `short`, short while both are below; else flat.
fn crb_gold_targets(x: &Ctx, gold: &[f64], weekly: bool, short: bool) -> Vec<i8> {
    let n = x.r.len();
    let days = crate::books::ftm::days;
    let week = |i: usize| (days(&x.r[i].date) + 3).div_euclid(7);
    // the bar's week holds the last Friday of its month
    let month_done = |i: usize| {
        let d = &x.r[i].date;
        let (y, m, dom): (i32, usize, i64) = (d[0..4].parse().unwrap(), d[5..7].parse().unwrap(), d[8..10].parse().unwrap());
        let len = [31, if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1];
        let friday = dom + 4 - (days(d) + 3).rem_euclid(7);
        friday <= len && friday + 7 > len
    };
    let (s, nc, ng) = if weekly { (26, 45, 65) } else { (4, 8, 24) };
    let mean = |v: &[f64], k: usize| if v.len() < k { f64::NAN } else { v[v.len() - k..].iter().sum::<f64>() / k as f64 };
    let (mut wc, mut wg, mut pc, mut pg, mut start, mut state) = (vec![], vec![], vec![], vec![], 0, 0i8);
    (0..n).map(|i| {
        if i + 1 < n && week(i + 1) != week(i) {
            for (to, from) in [(&mut wc, &x.c[..]), (&mut wg, gold)] { to.push((start..=i).rev().map(|j| from[j]).find(|v: &f64| v.is_finite()).unwrap_or(f64::NAN)); }
            start = i + 1;
            if weekly || month_done(i) {
                let (c, g) = (mean(&wc, s), mean(&wg, s));
                pc.push(c);
                pg.push(g);
                let (dc, dg) = (c - mean(&pc, nc), g - mean(&pg, ng));
                if dc.is_finite() && dg.is_finite() && dc != 0. && dg != 0. {
                    state = if dc > 0. && dg > 0. { 1 } else if short && dc < 0. && dg < 0. { -1 } else { 0 };
                }
            }
        }
        state
    }).collect()
}

/// Ch.13 neutral-trend system: reversal on crosses of the advanced SMA, one partial exit on the CMO re-cross.
fn ma_cmo(x: &Ctx, from: usize, to: usize, man: usize, adv: usize, cn: usize, ob: f64, part: f64) -> Vec<Trade> {
    let n = x.c.len();
    let base = sma(&x.c, man);
    let ma: Vec<f64> = (0..n).map(|i| if i >= adv { base[i - adv] } else { f64::NAN }).collect();
    let cm = cmo(&x.c, cn);
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    let mut last: Option<i8> = None;
    for i in 0..=to {
        let s = sign(x.c[i], ma[i]);
        let signal = match (s, last) { (Some(a), Some(b)) if a != b => Some(a), _ => None };
        if s.is_some() { last = s; }
        if i < from { continue; }
        let c = x.c[i];
        if let Some(sd) = signal {
            if let Some(t) = cur.take() { out.push(close_trade(t, i, c, "opposite MA crossover")); }
            cur = Some(open_trade(sd as f64, i, c));
            continue;
        }
        if let Some(t) = cur.as_mut() {
            if t.exits.is_empty() && part > 0. && i > t.legs[0].i && i > 0 {
                let hit = if t.dir > 0. { cm[i - 1] >= ob && cm[i] < ob } else { cm[i - 1] <= -ob && cm[i] > -ob };
                if hit {
                    if part >= 1. { let t = cur.take().unwrap(); out.push(close_trade(t, i, c, "CMO re-crossed its zone (full)")); }
                    else { t.exits.push((i, c, part)); }
                }
            }
        }
    }
    if let Some(mut t) = cur { t = close_trade(t, to, x.c[to], "open"); t.open = true; out.push(t); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cmo_by_hand() {
        let c = [10., 11., 10.5, 12., 12.];
        let v = cmo(&c, 3); // changes +1, -0.5, +1.5 -> (2.5-0.5)/(3)=66.67 ; next: -0.5,+1.5,0 -> (1.5-.5)/2=50
        assert!(v[2].is_nan());
        assert!((v[3] - 200. / 3.).abs() < 1e-9 && (v[4] - 50.).abs() < 1e-9);
    }
    #[test]
    fn sp_cp_states() { // enter on both sides right; hold on equality; either side wrong exits
        let c: Vec<f64> = (0..12).map(|i| 100. + i as f64).chain([111., 90., 120.]).collect();
        let cp: Vec<f64> = (0..12).map(|i| 9. - 0.1 * i as f64).chain([7., 7., 9.]).collect();
        let t = sp_cp_targets(&vec![true; 15], &c, &cp, false, false);
        assert_eq!(&t[10..], &[0, 1, 1, 0, 0]);
        assert_eq!(sp_cp_targets(&vec![true; 15], &c, &cp, true, false)[13], 1); // yield alone ignores the price
    }
    #[test]
    fn sign_rules() {
        assert_eq!(sign(2., 1.), Some(1));
        assert_eq!(sign(1., 1.), None);
        assert_eq!(sign(f64::NAN, 1.), None);
    }
}

#[cfg(test)]
mod triple_dump {
    use super::*;
    /// by hand: VAULT_IDX=<idx_data.csv> MPTS_OUT=<tsv> cargo test --release mpts_triple_dump -- --ignored   (trades of mpts_triple on the three India indices, full history and from 2010)
    #[test]
    #[ignore]
    fn mpts_triple_dump() {
        use std::io::Write;
        let (Ok(idx), Ok(out)) = (std::env::var("VAULT_IDX"), std::env::var("MPTS_OUT")) else { return };
        let data = crate::load_csv(&idx).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        for t in ["NIFTY 50", "NIFTYBANK", "NIFTYMIDCAP100"] {
            let rows = &data[t];
            let x = Ctx::new(rows, rows, &[]);
            for (label, from) in [("full", 0usize), ("2010", rows.partition_point(|r| r.date.as_str() < "2010-01-01"))] {
                for z in run("mpts_triple", &x, from, rows.len() - 1, &Params::new()).unwrap() {
                    writeln!(f, "{t}\t{label}\t{}\t{}\t{}\t{}\t{}\t{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open).unwrap();
                }
            }
        }
    }

    #[test]
    fn crb_gold_changes_only_when_a_month_is_complete_and_shorts_only_when_both_are_below() {
        use crate::Row;
        // one bar each Friday from 2000-01-07; CRB rises throughout, then falls; gold rises, then falls 20 weeks earlier
        let date = |i: usize| { let (mut y, mut m, mut d) = (2000, 1, 7 + 7 * i); loop { let len = [31, if y % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1]; if d <= len { break; } d -= len; m += 1; if m > 12 { m = 1; y += 1; } } format!("{y}-{m:02}-{d:02}") };
        let r: Vec<Row> = (0..240).map(|i| { let c = if i < 180 { 100.0 + i as f64 } else { 280.0 - 3.0 * (i - 180) as f64 }; Row { ticker: "T".into(), date: date(i), open: c, high: c, low: c, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let gold: Vec<f64> = (0..240).map(|i| if i < 160 { 300.0 + i as f64 } else { 460.0 - 3.0 * (i - 160) as f64 }).collect();
        let long = crb_gold_targets(&x, &gold, false, false);
        let both = crb_gold_targets(&x, &gold, false, true);
        assert!(long.iter().all(|&s| s >= 0));
        assert_eq!((long[150], long[238]), (1, 0));
        assert_eq!((both[150], both[238]), (1, -1));
        assert!((160..238).any(|i| both[i] == 0)); // one below and one above: flat, not short
        for i in 1..240 { if both[i] != both[i - 1] { assert_ne!(r[i].date[5..7], r[i + 1].date[5..7], "{}", r[i].date); } }
    }
}
