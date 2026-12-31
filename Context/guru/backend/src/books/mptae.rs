//! Martin J. Pring, "Technical Analysis Explained" (2nd ed., McGraw-Hill 1985; scan, 214 pdf pages; the Spanish
//! "Analisis Tecnico Explicado" is a 1989 translation of the same edition). Book id `mptae`.
//! Reading: claude-continuation-20261020/authors/pring/agents/mptae/. Live: the price-only rules with complete entries
//! and exits; Coppock's buy indicator has no exit and runs with the user's standard exits (labelled).
use crate::connors::{atr, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::mpts::sma;

pub const BOOK: &str = "mptae";

/// Admitted after the 2026-10-23 reading and independent ledgers (authors/pring/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["mptae_ma40w", "mptae_1030w", "mptae_russell", "mptae_tw9m", "mptae_peak_trough", "mptae_island", "mptae_roc9m20", "mptae_roc_ma", "mptae_smooth_mom", "mptae_vol_break", "mptae_vol_record", "mptae_dow_line", "mptae_spk_joint", "mptae_spk_10d", "mptae_roc18m50", "mptae_two_crows", "mptae_three_methods", "mptae_tasuki", "mptae_kst_rel", "mptae_kst_12m", "mptae_kst_trend", "mptae_kst_dip", "mptae_discount_low", "mptae_yield_ema", "mptae_yield_pt", "mptae_secular_dev", "mptae_udvol_line", "mptae_udvol_kst", "mptae_arms150", "mptae_nnh_line", "mptae_staples", "mptae_govt_baa", "mptae_ctry_diff", "mptae_break_gap"]; // off (R4 #1176): comm_nnh (the page shows the DJP note), comm_diff (no instrument can run it, R4 #643); mptae_coppock: held, lead decision 197 (COPPOCK_HELD)
const COPPOCK_HELD: &str = "the book gives the buy only (\"takes on significance only when it falls below the 0 reference line and then rises\", p.116) and no exit; under the user's 30 Oct rule (lead decisions 55, 81, which override 42 here) a rule with no exit is held and the vault does not add its own standard exits; the Middleton hold-N-months exit is another source (S&C V.12:11) (lead decision 197)";
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const LONG: &str = "Long or cash by default: the book speaks of bull and bear signals, never of short selling; p.short = 1 reverses into shorts [option]. Weekly bar = last trading day of each Monday-based week; monthly = last trading day of the month (the last data bar never counts as a month end). Simple averages unless stated. Fill at the signal bar's close [Not from the book: no fill is stated]. Equal values give no new signal [declared]. The book's market is the DJIA (and a trade-weighted currency index for mptae_tw9m); US and Indian indices, ETFs and stocks are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long", status: Live, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None };
    let nt = |id, name, group, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long", status: NotTestable(why), needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes: "Read in full (authors/pring/agents/mptae).", claim: None };
    vec![
        d("mptae_ma40w", "40-week moving-average crossover (primary trend)", "Ch.7 · Moving Averages (p.89-92, 156-157)",
          &["E|\"A change from a rising to a declining market is signaled when the index moves below its moving average. The reverse set of conditions will confirm the termination of a declining trend.\" (p.91)",
            "F|\"For primary trends, experiments with 20-, 30-, and 40-week moving averages from 1897 to 1967 have shown the 40-week period to be the most helpful\" (p.92); weekly closes (\"plotting the moving average on the final week\", p.91)",
            "X|Sell when the weekly close moves below the 40-week average. p.n: 10, 13 or 30 weeks are the book's intermediate spans (p.92, 158)"],
          LONG),
        d("mptae_1030w", "10- and 30-week averages with the slope condition", "Ch.7 · Moving Averages (p.95-97)",
          &["F|\"Two averages which have been found reliable in determining primary market moves are the 10- and 30-week moving averages, when used together ... the weekly closing price ... is used\" (p.95-97)",
            "X|\"Signals are given when the 10-week average moves below the 30-week average and when the 30-week average itself is declining\" (p.97)",
            "E|\"It is not assumed to be reversed until both averages are rising simultaneously, with the 10-week higher than the 30-week moving average\" (p.97)"],
          "Rising / declining = higher / lower than the previous week's value [declared]. Otherwise as the other ids: long or cash, p.short = 1 reverses; fill at the signal week's close [Not from the book]; declared application on US and Indian indices, ETFs and stocks."),
        d("mptae_russell", "Russell 13/50-week moving-average major signals", "Ch.12 · Moving Averages and Primary Trends (p.158)",
          &["E|\"Major signals are given when the 13-week average crosses above (or below) the 50-week average.\" (Chart 12.4, p.158, a system devised by Richard Russell)",
            "X|Sell when the 13-week average crosses below the 50-week average; the 4/13-week 'alerts' are warnings, not trades"],
          LONG),
        d("mptae_tw9m", "Index vs its 9-month average confirmed by the 12-month ROC vs its 9-month average", "Ch.27 · Currencies (p.354-355)",
          &["E|\"Buy signals are given whenever the trade-weighted index crosses above its 9-month moving average and this is confirmed by a crossover of the 12-month ROC index above its 9-month moving average.\" (p.354)",
            "X|\"Such signals remain in force until both crossovers occur in a negative way. A sell signal is not triggered if the trade-weighted index alone crosses below its moving average\" (p.354)"],
          LONG),
        d("mptae_peak_trough", "Peak-and-trough progression reversal (5% swings)", "Ch.3 · Dow Theory / peak-and-trough (p.22-29)",
          &["E|A rising series of peaks and troughs stays in force until it is broken: buy when a higher trough is followed by a close above the last rally peak (p.22-29)",
            "X|Sell when a lower rally peak is followed by a close below the prior trough"],
          "[R4 #1058, 3 choices] swing = a 5% reversal of the closes (the book's zigzag example; p.pct); closes, not highs and lows; long or cash (p.short = 1 reverses). Starts flat and bearish, so the first buy signal is taken. Fill at the signal close."),
        d("mptae_island", "One-bar island reversal", "Ch.9 · Price patterns (p.217-218)",
          &["F|After a strong move, one bar left alone by a gap on each side (p.217-218)",
            "E|Island bottom: gap down into the bar, gap up out of it; buy at the close of the gap-up bar. Island top mirrors it",
            "X|[Our choice] out on an island top, or on a close below the island bar's low",
            "F|[Option bars = 1-7, default 1] Lafferty, Single Stock Futures p.124: the island is usually 1 to 3 days, \"but it is possible to have an island made up by as many as 7 days\"; entry stays at the close of the second-gap day (our choice)"],
          "[R4 #1058, 3 choices] strong move = the close before the island moved at least p.move % (5) in p.look sessions (20); entry at the close of the second gap bar; exit on the opposite island or a close beyond the island bar. Long only by default (p.short = 1 adds the short side)."),
        d("mptae_roc9m20", "S&P 9-month rate of change: buy back above -20%, sell back below +20%", "Ch.21 · Market indicators (p.451-453)",
          &["E|Buy when the 9-month ROC recrosses above -20% (or touches it and turns up) (p.451-453)",
            "X|Sell when it recrosses below +20%"],
          "[R4 #1058, 2 choices] month-end closes; long or cash (p.short = 1 reverses). The book applies it to the S&P Composite; other instruments are a declared application."),
        d("mptae_roc18m50", "DAX 18-month rate of change: sell when it falls back below +50%", "Ch.33 · Country selection (p.720)",
          &["E|[Our choice] buy when the 18-month ROC crosses back above zero",
            "X|\"downside penetrations of the +50 percent level offer reasonably consistent signals\" of a primary-trend sell (p.720, German DAX, 18-month ROC): sell"],
          "[R4 #1058, 1 choice] re-entry on the next upward cross of zero (p.720 gives the sell only); flat until the first such cross. Month-end closes; long or cash. The book shows it on the DAX; other instruments are a declared application."),
        StrategyDef { dir: "Short", ..d("mptae_two_crows", "Upside gap two crows", "Ch.16 · Candlesticks (p.357)",
          &["F|A long white line, a black line gapping up, then a black line whose body engulfs the second and closes below it (Figure 16.22)",
            "E|Bearish: [Our choice] short at the third day's close after a rise",
            "X|[Our choice] cover on a close above the highest high of the three days"],
          "[R4 #1058, 4 choices] long = body at least the average body of the previous 10 sessions (p.long); rise = the close before the pattern above the close 10 sessions earlier (p.trend); entry at the third close; exit above the pattern high. Short only.") },
        StrategyDef { needs_volume: true, ..d("mptae_three_methods", "Rising or falling three methods", "Ch.16 · Candlesticks (p.363-365)",
          &["F|A strong white line, three or four declining small black lines bounded by it, on contracting volume (p.364)",
            "E|A strong white line to a new closing high, on higher volume: buy that close. Falling three methods is the opposite, with no volume condition on the last day (p.365)",
            "X|[Our choice] out on a close below the low of the first line (short: above its high)"],
          "[R4 #1058, 4 choices] strong = body at least the average body of the previous 10 sessions (p.long); small = body at most half the first body (p.small), inside the first line's high-low range; volume: the small days average less than the first day, and the last day more than the small days; exit beyond the first line. Long only by default (p.short = 1 adds falling three methods).") },
        StrategyDef { needs_volume: true, ..d("mptae_break_gap", "Breakaway gap: heavy volume, a closing attempt, then a new high", "Ch.9 · Gaps (p.188-191)",
          &["E|\"it should be preceded by at least an intermediate decline\"; \"the gap day should be accompanied by exceptionally heavy volume\" (p.190)",
            "E|\"an attempt to close the gap should be made within 2 to 4 days, and the price should take out the high of the day of the gap\" (p.190): buy stop at the gap day's high after the attempt",
            "X|[Our choice] sell after a close below the high of the day before the gap (the gap is filled)"],
          "[R4 #1064, 4 choices] intermediate decline = the close before the gap at least p.decline % (10) under the highest close of the previous p.look sessions (63); exceptionally heavy = p.mult (2) times the average volume of the previous 50 sessions; an attempt = a low under the gap day's low on day 2, 3 or 4 after it, by at least p.depth % of the gap (0 = any); exit as above. The book sets no life for the order: it stands until a newer such gap replaces it or a position is open; p.lapse = 1 cancels it after the 4th day. Long only.") },
        d("mptae_tasuki", "Tasuki gap continuation", "Ch.16 · Candlesticks (p.365-367)",
          &["F|After an advance, a white line gaps up (window); a black line opens in its body, closes below it and does not close the gap (Figure 16.34)",
            "E|\"usually followed by higher prices\" (p.367): [Our choice] buy at the black line's close. The downside gap is the exact opposite",
            "X|\"if the gap is filled, the formation ... loses its bullish portent\" (p.367): sell at the close of the day the range fills the gap"],
          "[R4 #1058, 3 choices] advance = the close before the gap above the close 10 sessions earlier (p.trend); small white line = body at most the average body of the previous 10 sessions (p.body); entry at the pattern close. No profit exit, the book prints none. Long only by default (p.short = 1 adds the downside gap)."),
        StrategyDef { needs_series: &["SPX_CLOSE"], ..d("mptae_kst_rel", "Relative long-term KST below zero crossing its 26-week EMA", "Ch.19 · Relative strength (p.416)",
          &["F|Long-term KST of the relative-strength line: weekly ROC/EMA 39/26, 52/26, 78/26, 104/39, weights 1-4 (Table 15.2)",
            "E|Select a security when its long-term relative KST is below zero and starting to cross above its 26-week EMA (p.416)",
            "X|[Our choice] sell when it crosses back below the 26-week EMA"],
          "[R4 #1058, 2 choices] benchmark = S&P 500 (relative line = close / S&P close); exit on the cross back below. Weekly closes; long only. US instruments only (no S&P series on other markets); needs about 170 weeks before the first signal.") },
        d("mptae_kst_12m", "Bear market only when KST and price are both below their averages", "Ch.33 · World equities (p.711)",
          &["F|Monthly long-term KST: ROC/SMA 9/6, 12/6, 18/6, 24/9, weights 1-4 (Table 15.2)",
            "X|Bearish when the KST is below its 9-month MA and the price is below its 12-month MA (p.711): sell",
            "E|[Our choice] buy when that state ends"],
          "[R4 #1058, 2 choices] re-entry as soon as either line is recovered; instrument (the book: MSCI World). Month-end closes; long or cash (p.short = 1 reverses). Needs about 33 months."),
        d("mptae_kst_trend", "Trade only with a rising KST and price above its 12-month average", "Ch.34 · The best signals go with the trend (p.724)",
          &["E|\"When the KST is rising and the price is above its 12-month MA, a bull market environment is indicated\": buy. When the KST has peaked and the price is below it, only the short side",
            "X|Liquidate at a negative crossover of the price and its 12-month MA"],
          "[R4 #1058, 3 choices] rising / peaked = this month's KST above / below last month's; the printed MACD 18/20/9 substitute is not coded; long only by default (p.short = 1 adds shorts, covered on the price back above the average). Month-end closes; monthly long-term KST 9/6, 12/6, 18/6, 24/9."),
        d("mptae_kst_dip", "Short-term KST upturn at or below zero in a long-term uptrend", "Ch.32 · Short-term analysis (p.690-692)",
          &["F|Daily long-term KST = the monthly formula times 21 sessions (p.690); short-term KST: ROC/SMA 10/10, 15/10, 20/10, 30/15 (Table 15.2)",
            "E|With the long-term KST above its MA, buy a short-term KST upturn that develops at or below zero (p.690-691)",
            "X|[Our choice] sell when the long-term KST falls below its MA"],
          "[R4 #1058, 3 choices] long-term signal line = 189 sessions (9 months); upturn = the first higher day; exit on the long-term cross. Long only; needs about 850 sessions."),
        StrategyDef { needs_series: &["BOU_DISCOUNT"], ..d("mptae_discount_low", "Buy a confirmed discount rate low", "Ch.31 · Interest rates and stocks (p.667-669)",
          &["F|A discount rate low follows a series of declining steps and \"either remains unchanged at this low level for at least 15 months or is followed by two or more hikes in 2 different months\" (p.667)",
            "E|Buy when the low is confirmed (p.667)", "X|[Our choice] sell at the third hike after the low"],
          "[R4 #1058, 2 choices] series of declines = at least two cuts (p.cuts); exit at the third rise of the rate. US discount rate from 1948 by release date; only changes inside the instrument's price history are seen. Long only.") },
        StrategyDef { needs_series: &["DGS30"], ..d("mptae_yield_ema", "Bond yield 9-month against 96-month EMA", "Ch.23 · Secular bond yield reversals (p.492-493)",
          &["F|\"compare a 9-month exponential moving average (EMA) with that of a 96-month series\" on bond yields (p.492)",
            "E|Yield average crosses below: the secular trend of yields is down, buy bonds", "X|Crosses above: sell"],
          "[R4 #1058, 2 choices] instrument = the bond future or bond fund run; long or cash (p.short = 1 shorts on rising yields). 30-year Treasury yield, month-end; first signal possible 1985. On SPY the defaults give one long trade only (2000-2022).") },
        StrategyDef { needs_series: &["DGS30"], ..d("mptae_yield_pt", "Bond yield peak-and-trough progression, 12.5% swings", "Ch.23 · Secular bond yield reversals (p.494-495)",
          &["F|Waves are moves in excess of 12.5 per cent (p.495)",
            "E|Rising peaks and troughs in the yield replaced by falling ones: buy bonds", "X|Falling replaced by rising: sell"],
          "[R4 #1058, 3 choices] a pivot counts from the month-end that reverses 12.5 % from it (p.pct), not from business cycles; instrument = the bond future or bond fund run; long or cash (p.short = 1 shorts). 30-year yield, month-end. Very few signals: one long trade on SPY at the defaults (1997-2022).") },
        StrategyDef { needs_series: &["CPIAUCNS_yoy_release"], ..d("mptae_secular_dev", "Secular 3-year against 12-year price average, after inflation", "Ch.23 · Secular price trends (p.499-501)",
          &["F|A 3-year moving average divided by a 12-year one, on inflation-adjusted stock prices, annual data (p.499)",
            "E|Buy when the oscillator turns up from -10% or below (p.501)", "X|Sell when it crosses below +40% (p.501)"],
          "[R4 #1061, 2 choices] year = the last close of the calendar year; the close is deflated by chaining the latest released US year-on-year CPI at each year-end. CPI from 1949 and 12 year-ends are needed, so the first possible signal is about 1961, or 12 years after the instrument starts if later. Very few trades: one long trade on SPY (2011-2023) and on the vault S&P 500 series (2011-2023). US stocks and indices only. Long only.") },
        StrategyDef { needs_series: &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"], ..d("mptae_udvol_line", "Upside/downside volume line against its moving average", "Ch.26 · Upside/downside volume (p.562-564)",
          &["F|Cumulative line of NYSE upside volume minus downside volume, with a 200-day or 100-day moving average (p.562)",
            "E|Buy when the line crosses above its average (p.562)", "X|Sell when it crosses below"],
          "[R4 #1058, 2 choices] 200-day simple average (p.ma; 100 is the book's other chart); long or cash (p.short = 1 reverses). p.both = 1 asks the instrument's close to be on the same side of its own average, the book's joint signal (p.562-564). Market-wide NYSE volume 1965 to February 2020; the card stops there.") },
        StrategyDef { needs_series: &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"], ..d("mptae_udvol_kst", "Upside-volume KST crossing downside-volume KST", "Ch.26 · Upside/downside volume (p.565-566)",
          &["F|A daily Know Sure Thing of upside volume and one of downside volume (p.565; spans Table 15.2)",
            "E|Buy when the upside-volume KST crosses above the downside-volume KST (p.566)", "X|Sell when it crosses below"],
          "[R4 #1058, 2 choices] short-term daily KST (ROC 10/15/20/30, simple averages 10/10/10/15); the price confirmation the book asks for has no printed rule and is not applied. Long or cash (p.short = 1 reverses). Market-wide NYSE volume 1965 to February 2020; the card stops there.") },
        StrategyDef { needs_series: &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"], ..d("mptae_arms150", "Ten-day Arms index above 150", "Ch.26 · The Arms Index (p.566-572)",
          &["F|Arms index = (advancing / declining issues) / (advancing / declining volume), taken over 10 days (p.566-567)",
            "E|Buy when the 10-day reading rises above 150, a major low (p.567, p.572)", "X|[Our choice] sell 60 sessions later"],
          "[R4 #1058, 3 choices] 10-day = simple average of the daily index (p.open = 1 takes the ratio of the 10-day totals, far rarer); buy on the day it crosses 1.50, though the book says the low may come 10 to 20 days later; exit after p.hold sessions (the book gives no sale). Market-wide NYSE data 1965 to February 2020. Long only.") },
        StrategyDef { needs_series: &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"], ..d("mptae_nnh_line", "Cumulative net new high line against its 100-day average", "Ch.27 · New highs and lows (p.589-591)",
          &["F|Add each day's NYSE new highs less new lows into a running total (p.589-590)",
            "E|Buy when the total crosses above its 100-day moving average (p.590)", "X|Sell when it crosses below"],
          "[R4 #1058, 2 choices] simple average; long or cash (p.short = 1 reverses). p.weekly8 = 1 is the book's other method: out while the 8-day average of net new highs is below zero (the book says weekly figures; we hold daily counts). NYSE counts to September 2020; the card stops there.") },
        StrategyDef { needs_series: &["XLP.C"], ..d("mptae_staples", "Stand aside while consumer staples momentum leads and the S&P is weak", "Ch.28 · Confidence: consumer staples (p.609-611)",
          &["F|Daily Know Sure Thing of XLP relative to SPY against the daily Know Sure Thing of SPY; a 50-day average advanced 10 days (p.609-610)",
            "E|[Our choice] own the S&P except in the flagged state (p.610)", "X|Sell when the staples relative KST is above the S&P KST and the S&P is below its advanced 50-day average (p.610)"],
          "[R4 #1058, 1 choice] out of the market (cash) in the flagged state, long otherwise. Short-term daily KST (ROC 10/15/20/30, simple averages 10/10/10/15). SPY and the S&P 500 only.") },
        StrategyDef { needs_series: &["BAA_M", "DGS10"], ..d("mptae_govt_baa", "Government against BAA yield ratio: momentum reversals", "Ch.28 · Confidence: government and BAA bonds (p.614-616)",
          &["F|12-month rate of change of the government bond yield divided by the Moody's BAA yield (p.614)",
            "E|Buy when the rate of change turns up from below -15 (p.615)", "X|Sell when it turns down from above +15"],
          "[R4 #1058, 3 choices] 10-year Treasury yield (the book's 20-year series is not held); reversal = the first month the rate of change moves back; long or cash (p.short = 1 reverses). Monthly averages, each used one month later, from 1962. US stocks and indices only.") },
        StrategyDef { needs_series: &["MPTAE_COMM_NNH"], ..d("mptae_comm_nnh", "Commodity net new high line against its 100-day average", "Ch.27 · Breadth: commodities (p.592)",
          &["F|Running total of commodities at a 165-day closing high less those at a 165-day low (p.592)",
            "E|Buy commodities when the line is above its 100-day average", "X|Sell when it is below"],
          "[R4 #1058, 2 choices] own basket (not the book's): the commodity futures held, counted once at least 10 have 165 days, data to 2020; traded on the CRB index and the commodity futures only. Long or cash (p.short = 1 reverses). The book calls it an imperfect guide to the primary trend.") },
        StrategyDef { needs_series: &["MPTAE_COMM_M24"], ..d("mptae_comm_diff", "Commodity diffusion: share above the 24-month average", "Ch.27 · Breadth: commodities (p.594-595)",
          &["F|Percentage of commodities above their 24-month average, smoothed by a 9-month average, and a 9-month average of that (p.594)",
            "E|Buy when the smoothed line turns up from an extreme and crosses its average", "X|Sell when it turns down from the other extreme and crosses it"],
          "[R4 #1058, 4 choices] the commodity futures held, not the book's CRB spot basket (at least 10, data to 2020); extremes below 30 and above 70; reversal = the cross of the average; traded on the CRB index and the commodity futures. The book advises waiting for the price to confirm.") },
        StrategyDef { needs_series: &["MPTAE_CTRY_M24"], ..d("mptae_ctry_diff", "World diffusion: country indexes above their 24-month average", "Ch.33 · International markets (p.714-715)",
          &["F|Percentage of country indexes above their 24-month average, and its 9-month average (p.714)",
            "E|Buy when it reverses from below the equilibrium and crosses above its average", "X|Sell when it crosses below its average from the overbought zone"],
          "[R4 #1058, 3 choices] the country ETFs held (US dollars, from 1996) in place of local-currency indexes from 1969; the book's zero line read as 50%; overbought zone 75%. Traded on SPY, the S&P 500, ACWI, EFA and the country ETFs.") },
        d("mptae_roc_ma", "Rate of change crossing its moving average", "Ch.8 · Rate of Change (p.288)",
          &["E|Buy when the rate of change crosses above its moving average (p.288)", "X|Sell when it crosses below"],
          "[R4 #1058, 3 choices] 12-session ROC, 10-session simple average (p.roc, p.ma); the book's short-against-long average of ROC is the other printed form, not coded. Daily closes; long or cash (p.short = 1 reverses)."),
        d("mptae_smooth_mom", "Smoothed momentum: trade its turns", "Ch.8 · Smoothed momentum (p.289)",
          &["F|Momentum smoothed by a moving average of 20 to 30 days (p.289)", "E|Buy when the smoothed line turns up", "X|Sell when it turns down"],
          "[R4 #1058, 3 choices] oscillator = 10-session ROC (p.roc), simple 25-session average (p.ma, printed 20-30). Daily closes; long or cash (p.short = 1 reverses)."),
        StrategyDef { needs_series: &["DJ_INDUSTRIAL", "DJ_TRANSPORT"], ..d("mptae_dow_line", "Dow line: both averages close out of a narrow range", "Ch.3 · Dow Theory, lines (p.45)",
          &["F|A line is \"two to three weeks or longer, during which period, the price variation of both averages moves within a range of approximately 5 percent (of their mean average)\" (Rhea, p.45)",
            "E|\"An advance above the limits of the 'line' indicates accumulation and predicts higher prices\" (p.45): buy when both averages close above their lines",
            "X|[Our choice] sell when both averages close below their lines (\"and vice versa\", p.45)"],
          "[R4 #1058, 4 choices] closes, not highs and lows; line = the previous 15 sessions (p.n, three weeks), highest minus lowest close within 5 % (p.pct) of their mean; both averages must break on the same day; out on the opposite break. The Dow Jones Industrial and Transportation closes (held to 2020-09-04) give the signal; the instrument run is traded at the signal close. Long only by default (p.short = 1 reverses).") },
        d("mptae_spk_joint", "Special K primary turn: price and Special K cross their averages together", "Ch.15 · Special K (p.339-342)",
          &["F|Special K = the sum of twelve smoothed rates of change (Table 15.3, p.339): ROC/SMA 10/10, 15/10, 20/10, 30/15 (weights 1-4), 50/50, 65/65, 75/75, 100/100 (1-4), 195/130, 265/130, 390/130, 530/195 (1-4)",
            "E|\"joint moving-average crossovers between the price and SPK that develop within a short time of each other\": \"The MA for the price has a 200-day span, and the one for the SPK has a 100-day span smoothed by an additional 100-day MA\" (p.340)",
            "X|Sell on the joint crossover downwards"],
          "[R4 #1058, 2 choices] short time = 20 sessions (p.near), the other line still on the same side; long or cash (p.short = 1 reverses). The book's trendline and peak-and-trough readings are not coded. Needs about 930 sessions before the first signal."),
        d("mptae_spk_10d", "Special K short-term buy: cross above its 10-day average in a primary bull market", "Ch.15 · Special K (p.346-347)",
          &["F|Primary bull market while the Special K is above its 100-day average smoothed by a 100-day average (p.346)",
            "E|\"when the SPK crosses above its 10-day MA and when the primary bull/bear model is bullish\" (p.346): buy that close",
            "X|[Our choice] sell when the Special K is back below its 10-day average"],
          "[R4 #1058, 3 choices] exit on the cross back below the 10-day average; simple averages; long only. The book calls it an alert to be filtered by other indicators, not a mechanical system (p.347)."),
        StrategyDef { dir: "Short", needs_volume: true, ..d("mptae_vol_break", "Downside breakout on heavy volume", "Ch.4 · Volume (p.121)",
          &["E|A break below support on heavy volume confirms the sell signal (p.121): short at the close that crosses below the moving average on heavy volume", "X|[Our choice] cover when the close is back above the average"],
          "[R4 #1058, 4 choices] support = the 50-session simple average (p.ma, one of the printed levels); heavy = volume at least 1.5 times (p.mult) the average of the previous 50 sessions; cover on a close back above the average. Short only.") },
        StrategyDef { needs_volume: true, ..d("mptae_vol_record", "Record volume coming off a major low", "Ch.4 · Volume (p.122)",
          &["E|Record volume as prices come off a major low marks a bottom (p.122): buy that close", "X|[Our choice] sell on a close below that low"],
          "[R4 #1058, 4 choices] record = the highest volume of the last 250 sessions (p.look); coming off a major low = an up close within 20 sessions (p.near) of the 250-session closing low; entry at that close; out on a close below that low. No profit exit, the book prints none. Long only.") },
        StrategyDef { status: NotTestable(COPPOCK_HELD), ..d("mptae_coppock", "Coppock long-term momentum buy (10-month weighted average of 11- and 14-month ROC) with standard exits", "Ch.8 · Rate of Change (p.116-117)",
          &["F|\"the smoothing is a 10-month weighted average of 11- and 14-month rates of change of DJIA monthly closing prices\" (p.116)",
            "E|\"this index has been found useful for market bottoms rather than tops, so the momentum curve takes on significance only when it falls below the 0 reference line and then rises\" (p.116): buy at the month-end close when the curve turns up from below zero",
            "X|[Not from the book] the book gives no exit; the user's standard exits: p.exit 0 = close after p.hold daily bars (10 default; 3 / 5), 1 = trailing stop 2 x ATR(5) behind the best price since entry, 2 = first up close"],
          "Option exit 3 (Elliott Middleton, 'The Coppock Curve', S&C V.12:11, 1994, PDF p.1-3): the same curve and turn-up buy, held for N months ('this allocation should be maintained for about two years'; he measured returns 6, 12, 18 and 24 months after each buy) and sold at that month-end close; his test used monthly average S&P 500 data (1960-1993), so with this exit the curve is computed on each month's average daily close by default (month-end closes are the option); a buy while holding does not add or extend [declared]; he notes it fails on the Japanese market. Curve = linearly weighted 10-month average of (11-month ROC + 14-month ROC), ROC = 100 (close / close n months ago - 1) [the sum has the same zero line and turns as the average]. Turn up = this month higher than last month after last month was lower than the month before, last month below zero [declared]. Month-end entries at the close; exits on daily bars. ATR trail: from the bar after entry, stop = best of the entry close and the highs since, minus 2 x Wilder ATR(5) of the previous bar; filled at the stop or a lower open. Long only. Declared application on US and Indian indices, ETFs and stocks (the book: DJIA).") },
        nt("mptae_ema14m", "DJIA 14-month EMA with the 14-month EMA of the 12-month ROC", "Ch.12 (p.159-160)",
           "the text says a price crossover of the EMA confirmed by a change in direction of the smoothed ROC (p.159), the chart caption says a reversal of the EMA itself confirmed by the ROC average (p.160), and neither says what a mixed state means",
           &["E|\"a 14-month exponential moving average for the DJIA and a 14-month exponential moving average for a 12-month rate-of-change index\" (p.159)"]),
        nt("mptae_gm4m", "General Motors 4-month rule", "Ch.12 (p.164-167)",
           "reads General Motors shares to time the whole market; the vault's GM history starts with the new company (2010) and the book does not say whether peaks are closes or intraday highs",
           &["E|\"if in a bull market General Motors fails to make a new high within 4 calendar months ... of its previous peak, the bullish trend of the market has reversed\" (p.167)"]),
        nt("mptae_data_rules", "Fed Funds 10-week MA + 13-week ROC, Members' Short Index 85/65, Dow theory, breadth, sentiment", "Ch.3-27",
           "Fed Funds rate, NYSE member short sales, up/down volume and sentiment surveys are not in the vault; Dow theory, patterns, trendlines and cycles are judgement. The pound system (p.361-363) is the Triple Indicator (mpts_triple) and Gartley's advanced average (p.92-95) is mpmm_gartley_25a3",
           &["E|See notes"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mptae_ma40w" => ("mptae_ma", "Pring TA Explained MA rules", "40-week MA"),
        "mptae_1030w" => ("mptae_ma", "Pring TA Explained MA rules", "10/30 weeks with slope"),
        "mptae_russell" => ("mptae_ma", "Pring TA Explained MA rules", "Russell 13/50 weeks"),
        "mptae_tw9m" => ("mptae_ma", "Pring TA Explained MA rules", "9-month MA + ROC confirmation"),
        "mptae_peak_trough" => ("mptae_px", "Pring TA Explained price patterns", "Peak-and-trough reversal"),
        "mptae_island" => ("mptae_px", "Pring TA Explained price patterns", "One-bar island"),
        "mptae_roc9m20" => ("mptae_mom", "Pring TA Explained momentum", "9-month ROC +/-20%"),
        "mptae_roc18m50" => ("mptae_mom", "Pring TA Explained momentum", "18-month ROC sell at +50%"),
        "mptae_roc_ma" => ("mptae_mom", "Pring TA Explained momentum", "ROC crossing its average"),
        "mptae_smooth_mom" => ("mptae_mom", "Pring TA Explained momentum", "Smoothed momentum turns"),
        "mptae_vol_break" => ("mptae_vol", "Pring TA Explained volume", "Heavy-volume breakdown"),
        "mptae_dow_line" => ("mptae_px", "Pring TA Explained price patterns", "Dow line breakout"),
        "mptae_spk_joint" => ("mptae_mom", "Pring TA Explained momentum", "Special K joint crossover"),
        "mptae_spk_10d" => ("mptae_mom", "Pring TA Explained momentum", "Special K 10-day cross"),
        "mptae_vol_record" => ("mptae_vol", "Pring TA Explained volume", "Record volume off a low"),
        "mptae_two_crows" => ("mptae_candle", "Pring TA Explained candlesticks", "Upside gap two crows"),
        "mptae_three_methods" => ("mptae_candle", "Pring TA Explained candlesticks", "Three methods"),
        "mptae_break_gap" => ("mptae_gap", "Pring TA Explained gaps", "Buying a breakaway gap"),
        "mptae_tasuki" => ("mptae_candle", "Pring TA Explained candlesticks", "Tasuki gap"),
        "mptae_kst_rel" => ("mptae_mom", "Pring TA Explained momentum", "Relative KST buy below zero"),
        "mptae_kst_12m" => ("mptae_mom", "Pring TA Explained momentum", "KST + 12-month MA out state"),
        "mptae_kst_trend" => ("mptae_mom", "Pring TA Explained momentum", "KST + 12-month MA trend filter"),
        "mptae_kst_dip" => ("mptae_mom", "Pring TA Explained momentum", "Short KST upturn in long uptrend"),
        "mptae_discount_low" => ("mptae_rate", "Pring TA Explained rates", "Discount rate low"),
        "mptae_yield_ema" => ("mptae_rate", "Pring TA Explained rates", "Yield 9/96-month EMA"),
        "mptae_yield_pt" => ("mptae_rate", "Pring TA Explained rates", "Yield peak-and-trough"),
        "mptae_udvol_line" => ("mptae_udvol", "Pring TA Explained up/down volume", "Line against average"),
        "mptae_udvol_kst" => ("mptae_udvol", "Pring TA Explained up/down volume", "KST crossover"),
        "mptae_arms150" => ("mptae_arms", "Pring TA Explained Arms index", "Above 150"),
        "mptae_nnh_line" => ("mptae_nnh", "Pring TA Explained new highs", "Cumulative line"),
        "mptae_staples" => ("mptae_conf", "Pring TA Explained confidence", "Staples momentum"),
        "mptae_govt_baa" => ("mptae_conf", "Pring TA Explained confidence", "Government / BAA momentum"),
        "mptae_comm_nnh" => ("mptae_breadth", "Pring TA Explained breadth", "Commodity net new highs"),
        "mptae_comm_diff" => ("mptae_breadth", "Pring TA Explained breadth", "Commodity diffusion"),
        "mptae_ctry_diff" => ("mptae_breadth", "Pring TA Explained breadth", "World country diffusion"),
        "mptae_secular_dev" => ("mptae_secular", "Pring TA Explained secular", "3/12-year deviation"),
        "mptae_coppock" => ("mptae_mom", "Pring TA Explained momentum", "Coppock buy, standard exits"),
        _ if id.starts_with("mptae_") => ("mptae_nt", "Pring TA Explained (not testable)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let short = p("short", "Also go short on sell signals (1)", 0., 0., 1., 1.);
    Some(match id {
        "mptae_ma40w" => vec![p("n", "MA (weeks)", 40., 2., 60., 1.), short, p("only_short", "Only the short side (1), e.g. on the dollar index = hold foreign currency", 0., 0., 1., 1.),
            p("band", "Signal only outside a band this % around the average (p.228: 3; p.226: a 3% filter)", 0., 0., 10., 0.5),
            p("slope", "1 = buy only while the average is flat or rising (p.449)", 0., 0., 1., 1.)],
        "mptae_1030w" => vec![p("fast", "Fast MA (weeks)", 10., 2., 26., 1.), p("slow", "Slow MA (weeks)", 30., 5., 60., 1.), short],
        "mptae_russell" => vec![p("fast", "Fast MA (weeks)", 13., 2., 26., 1.), p("slow", "Slow MA (weeks)", 50., 10., 80., 1.), short],
        "mptae_tw9m" => vec![p("ma", "MA (months)", 9., 2., 24., 1.), p("roc", "ROC (months)", 12., 3., 24., 1.), short],
        "mptae_peak_trough" => vec![p("pct", "Swing size, % reversal of the close", 5., 1., 20., 0.5), short],
        "mptae_island" => vec![p("move", "Prior move into the island, %", 5., 0., 40., 1.), p("look", "Sessions for the prior move", 20., 5., 60., 1.), short, p("bars", "Most sessions the island may last (Rotella pdf 317 shows three)", 1., 1., 10., 1.)],
        "mptae_roc9m20" => vec![p("roc", "ROC, months", 9., 3., 24., 1.), p("level", "Level, % (buy at minus, sell at plus)", 20., 5., 50., 1.), short],
        "mptae_roc18m50" => vec![p("roc", "ROC, months", 18., 3., 36., 1.), p("level", "Sell level, %", 50., 10., 150., 5.)],
        "mptae_roc_ma" => vec![p("roc", "ROC, sessions", 12., 2., 60., 1.), p("ma", "Average of the ROC, sessions", 10., 2., 60., 1.), short],
        "mptae_smooth_mom" => vec![p("roc", "ROC, sessions", 10., 2., 60., 1.), p("ma", "Smoothing average, sessions (printed 20-30)", 25., 5., 60., 1.), short],
        "mptae_vol_break" => vec![p("ma", "Support average, sessions", 50., 10., 200., 5.), p("mult", "Heavy volume, times the 50-session average", 1.5, 1., 4., 0.1)],
        "mptae_vol_record" => vec![p("look", "Record and major-low window, sessions", 250., 60., 1000., 10.), p("near", "Sessions since the low", 20., 1., 60., 1.)],
        "mptae_dow_line" => vec![p("n", "Line length, sessions (printed 2-3 weeks or longer)", 15., 10., 60., 1.), p("pct", "Line range, % of the mean close", 5., 2., 10., 0.5), short],
        "mptae_spk_joint" => vec![p("near", "Sessions between the two crossovers", 20., 1., 60., 1.), short],
        "mptae_spk_10d" => vec![p("ma", "Average of the Special K, sessions", 10., 2., 60., 1.)],
        "mptae_two_crows" => vec![p("long", "Long body, times the 10-session average body", 1., 0.5, 3., 0.1), p("trend", "Sessions of the prior rise", 10., 2., 60., 1.)],
        "mptae_three_methods" => vec![p("long", "Strong body, times the 10-session average body", 1., 0.5, 3., 0.1), p("small", "Small body, at most this share of the first body", 0.5, 0.1, 1., 0.1), short],
        "mptae_break_gap" => vec![p("decline", "Prior decline from the highest close, % (our choice)", 10., 3., 40., 1.), p("look", "Sessions the high is taken from", 63., 10., 252., 1.),
            p("mult", "Gap-day volume, times the 50-session average (our choice)", 2., 1., 6., 0.25), p("depth", "Closing attempt: least part of the gap filled, % (0 = any)", 0., 0., 100., 10.),
            p("lapse", "1 = the order lapses after the 4th day (not in the book)", 0., 0., 1., 1.), crate::connors::fill_param()],
        "mptae_tasuki" => vec![p("body", "Gap line body, at most times the 10-session average body", 1., 0.5, 3., 0.1), p("trend", "Sessions of the prior move", 10., 2., 60., 1.), short],
        "mptae_kst_rel" => vec![p("ema", "Signal EMA of the KST, weeks", 26., 5., 60., 1.)],
        "mptae_kst_12m" => vec![p("ma", "Price average, months", 12., 3., 24., 1.), short],
        "mptae_kst_trend" => vec![p("ma", "Price average, months", 12., 3., 24., 1.), short],
        "mptae_kst_dip" => vec![p("sig", "Long-term KST signal line, sessions", 189., 50., 300., 1.)],
        "mptae_discount_low" => vec![p("cuts", "Cuts that make a series of declines", 2., 1., 5., 1.), p("months", "Months unchanged that confirm the low", 15., 3., 36., 1.)],
        "mptae_yield_ema" => vec![p("fast", "Fast EMA, months", 9., 2., 24., 1.), p("slow", "Slow EMA, months", 96., 24., 120., 1.), short],
        "mptae_udvol_line" => vec![p("ma", "Average, days", 200., 20., 300., 10.), p("both", "Price must confirm (1)", 0., 0., 1., 1.), short],
        "mptae_udvol_kst" => vec![short],
        "mptae_arms150" => vec![p("level", "Level (book: 150)", 150., 110., 200., 5.), p("hold", "Sessions held", 60., 5., 250., 5.), p("open", "Ratio of 10-day totals (1)", 0., 0., 1., 1.)],
        "mptae_nnh_line" => vec![p("ma", "Average of the line, days", 100., 20., 200., 10.), p("weekly8", "8-day net new highs above zero instead (1)", 0., 0., 1., 1.), short],
        "mptae_staples" => vec![p("ma", "Average, days", 50., 20., 200., 5.), p("advance", "Days the average is advanced", 10., 0., 30., 1.)],
        "mptae_govt_baa" => vec![p("zone", "Extreme zone, % change", 15., 5., 40., 1.), short],
        "mptae_comm_nnh" => vec![p("ma", "Average, days", 100., 30., 200., 10.), short],
        "mptae_comm_diff" => vec![p("low", "Buy extreme, %", 30., 5., 50., 5.), p("high", "Sell extreme, %", 70., 50., 95., 5.), short],
        "mptae_ctry_diff" => vec![p("low", "Buy from below, %", 50., 5., 60., 5.), p("high", "Overbought zone, %", 75., 50., 95., 5.), short],
        "mptae_secular_dev" => vec![p("fast", "Short average, years", 3., 1., 5., 1.), p("slow", "Long average, years", 12., 8., 20., 1.), p("low", "Turn up from this deviation, %", -10., -40., 0., 1.), p("high", "Sell on a cross below this, %", 40., 10., 80., 1.)],
        "mptae_yield_pt" => vec![p("pct", "Swing size, % of the yield", 12.5, 5., 30., 0.5), short],
        "mptae_coppock" => vec![p("exit", "Exit: 0 = after hold bars, 1 = 2 x ATR(5) trail, 2 = first up close [0-2 not from the book]; 3 = Middleton: hold N months (S&C V.12:11, 1994)", 0., 0., 3., 1.),
                                p("hold", "[Not from the book] bars held (3 / 5 / 10)", 10., 3., 10., 1.),
                                p("months", "Exit 3: months held (Middleton 'about two years' = 24; he also measured 6 / 12 / 18)", 24., 1., 36., 1.),
                                p("avg", "Exit 3: curve on 1 = monthly average closes (Middleton's test, default), 0 = month-end closes", 1., 0., 1., 1.)],
        _ => return None,
    })
}

fn sign(a: f64, b: f64) -> Option<i8> {
    if !(a.is_finite() && b.is_finite()) { None } else if a > b { Some(1) } else if a < b { Some(-1) } else { None }
}

/// Values of f over the period-end closes, written back on those bars (NaN elsewhere).
fn on_ends(ends: &[bool], v: &[f64], f: impl Fn(&[f64]) -> Vec<f64>) -> Vec<f64> {
    let idx: Vec<usize> = (0..ends.len()).filter(|&i| ends[i]).collect();
    let r = f(&idx.iter().map(|&i| v[i]).collect::<Vec<_>>());
    let mut out = vec![f64::NAN; ends.len()];
    for (k, &i) in idx.iter().enumerate() { out[i] = r[k]; }
    out
}

fn wma(v: &[f64], n: usize) -> Vec<f64> {
    let den = (n * (n + 1)) as f64 / 2.;
    (0..v.len()).map(|i| if i + 1 < n { f64::NAN } else { (0..n).map(|k| (n - k) as f64 * v[i - k]).sum::<f64>() / den }).collect()
}

fn open(dir: f64, i: usize, px: f64) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

/// Trades on changes of the wanted side (history before `from` counts; entries allowed through `to`).
fn states(x: &Ctx, from: usize, to: usize, st: &[Option<i8>], long_only: bool, why: [&str; 2]) -> Vec<Trade> {
    let (mut out, mut cur, mut last) = (vec![], None::<Trade>, None::<i8>);
    for i in 0..=to {
        let s = st[i];
        let change = matches!((s, last), (Some(a), Some(b)) if a != b);
        if s.is_some() { last = s; }
        if i < from || !change { continue; }
        let sd = s.unwrap();
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = (if sd > 0 { why[0] } else { why[1] }).into(); out.push(t); }
        if sd > 0 || !long_only { cur = Some(open(sd as f64, i, x.c[i])); }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.) as usize;
    let long_only = g_short(&schema, p);
    let (c, n) = (&x.c, x.c.len());
    let wk = crate::books::mpts::period_ends(x, false);
    let mo = crate::books::mpts::period_ends(x, true);
    Some(match id {
        "mptae_ma40w" => {
            let m = on_ends(&wk, c, |v| sma(v, u("n")));
            let only = g("only_short") >= 0.5;
            let (band, slope) = (g("band") / 100., g("slope") >= 0.5);
            // a week's average against the week before's
            let prev = on_ends(&wk, c, |v| { let a = sma(v, u("n")); (0..a.len()).map(|i| if i == 0 { f64::NAN } else { a[i - 1] }).collect() });
            let st: Vec<Option<i8>> = (0..n).map(|i| {
                let s = if c[i] > m[i] * (1. + band) { Some(1) } else if c[i] < m[i] * (1. - band) { Some(-1) } else { None };
                if slope && s == Some(1) && !(m[i] >= prev[i]) { None } else { s }
            }).collect();
            let mut t = states(x, from, to, &st, long_only && !only, ["weekly close crossed above the average", "weekly close crossed below the average"]);
            if only { t.retain(|t| t.dir < 0.); }
            t
        }
        "mptae_russell" => {
            let (f, s) = (on_ends(&wk, c, |v| sma(v, u("fast"))), on_ends(&wk, c, |v| sma(v, u("slow"))));
            states(x, from, to, &(0..n).map(|i| sign(f[i], s[i])).collect::<Vec<_>>(), long_only, [&format!("{}-week average crossed above the {}-week", u("fast"), u("slow")), &format!("{}-week average crossed below the {}-week", u("fast"), u("slow"))])
        }
        "mptae_1030w" => {
            let (f, s) = (on_ends(&wk, c, |v| sma(v, u("fast"))), on_ends(&wk, c, |v| sma(v, u("slow"))));
            let idx: Vec<usize> = (0..n).filter(|&i| wk[i]).collect();
            let mut st = vec![None; n];
            for k in 1..idx.len() {
                let (i, j) = (idx[k], idx[k - 1]);
                if [f[i], s[i], f[j], s[j]].iter().all(|v| v.is_finite()) {
                    if f[i] > s[i] && f[i] > f[j] && s[i] > s[j] { st[i] = Some(1) } else if f[i] < s[i] && s[i] < s[j] { st[i] = Some(-1) }
                }
            }
            states(x, from, to, &st, long_only, [&format!("both averages rising, {}-week above", u("fast")), &format!("{}-week below a declining {}-week", u("fast"), u("slow"))])
        }
        "mptae_tw9m" => {
            let (mn, rn) = (u("ma"), u("roc"));
            let m = on_ends(&mo, c, |v| sma(v, mn));
            let r = on_ends(&mo, c, |v| (0..v.len()).map(|i| if i >= rn { v[i] / v[i - rn] } else { f64::NAN }).collect());
            let rm = on_ends(&mo, &r, |v| sma(v, mn));
            let st: Vec<Option<i8>> = (0..n).map(|i| match (sign(c[i], m[i]), sign(r[i], rm[i])) { (Some(a), Some(b)) if a == b => Some(a), _ => None }).collect();
            states(x, from, to, &st, long_only, [&format!("price and ROC above their {mn}-month averages"), &format!("price and ROC below their {mn}-month averages")])
        }
        "mptae_peak_trough" => states(x, from, to, &peak_trough(c, g("pct") / 100.), long_only, ["higher trough, then a close above the last peak", "lower peak, then a close below the prior trough"]),
        "mptae_island" => island(x, from, to, g("move") / 100., u("look"), !long_only, u("bars").max(1)),
        "mptae_roc9m20" => {
            let (rn, lv) = (u("roc"), g("level"));
            let r = on_ends(&mo, c, |v| (0..v.len()).map(|i| if i >= rn { 100. * (v[i] / v[i - rn] - 1.) } else { f64::NAN }).collect());
            let mut st = vec![None; n];
            if n > 0 { st[0] = Some(-1); }
            let mut prev = f64::NAN;
            for i in (0..n).filter(|&i| mo[i]) {
                if prev <= -lv && r[i] > -lv { st[i] = Some(1) } else if prev >= lv && r[i] < lv { st[i] = Some(-1) }
                prev = r[i];
            }
            states(x, from, to, &st, long_only, ["ROC back above the lower level", "ROC back below the upper level"])
        }
        "mptae_roc18m50" => {
            let (rn, lv) = (u("roc"), g("level"));
            let r = on_ends(&mo, c, |v| (0..v.len()).map(|i| if i >= rn { 100. * (v[i] / v[i - rn] - 1.) } else { f64::NAN }).collect());
            let mut st = vec![None; n];
            if n > 0 { st[0] = Some(-1); }
            let mut prev = f64::NAN;
            for i in (0..n).filter(|&i| mo[i]) {
                if prev <= 0. && r[i] > 0. { st[i] = Some(1) } else if prev >= lv && r[i] < lv { st[i] = Some(-1) }
                prev = r[i];
            }
            states(x, from, to, &st, true, ["ROC back above zero", "ROC back below the sell level"])
        }
        "mptae_roc_ma" | "mptae_smooth_mom" => {
            let rn = u("roc");
            let r: Vec<f64> = (0..n).map(|i| if i >= rn { 100. * (c[i] / c[i - rn] - 1.) } else { f64::NAN }).collect();
            let m = sma(&r, u("ma"));
            let st: Vec<Option<i8>> = (0..n).map(|i| if i == 0 { Some(-1) } else if id == "mptae_roc_ma" { sign(r[i], m[i]) } else { sign(m[i], m[i - 1]) }).collect();
            states(x, from, to, &st, long_only, if id == "mptae_roc_ma" { ["ROC above its average", "ROC below its average"] } else { ["smoothed momentum turned up", "smoothed momentum turned down"] })
        }
        "mptae_dow_line" => {
            let (a, b) = (x.series("DJ_INDUSTRIAL")?, x.series("DJ_TRANSPORT")?);
            if a.len() != n || b.len() != n { return None; }
            states(x, from, to, &dow_line(a, b, u("n"), g("pct") / 100.), long_only, ["both averages closed above their lines", "both averages closed below their lines"])
        }
        "mptae_spk_joint" => {
            let k = special_k(c);
            states(x, from, to, &joint(c, &sma(c, 200), &k, &sma(&sma(&k, 100), 100), u("near")), long_only, ["price and Special K crossed above their averages", "price and Special K crossed below their averages"])
        }
        "mptae_spk_10d" => {
            let k = special_k(c);
            let (slow, fast) = (sma(&sma(&k, 100), 100), sma(&k, u("ma")));
            one_at_a_time(x, from, to, 1., |i| (i > 0 && k[i] > fast[i] && k[i - 1] <= fast[i - 1] && k[i] > slow[i]).then_some(0.), |i, _| k[i] < fast[i], "Special K below its average")
        }
        "mptae_two_crows" => two_crows(x, from, to, g("long"), u("trend")),
        "mptae_three_methods" => three_methods(x, from, to, g("long"), g("small"), !long_only),
        "mptae_break_gap" => break_gap(x, from, to, g("decline") / 100., u("look"), g("mult"), g("depth") / 100., g("lapse") > 0.5, crate::connors::at_close(p)),
        "mptae_tasuki" => tasuki(x, from, to, g("body"), u("trend"), !long_only),
        "mptae_kst_rel" => {
            let b = x.series("SPX_CLOSE")?;
            if b.len() != n { return None; }
            let rel: Vec<f64> = (0..n).map(|i| c[i] / b[i]).collect();
            let (up, down) = kst_rel(&wk, &rel, u("ema"));
            one_at_a_time(x, from, to, 1., |i| up[i].then_some(0.), |i, _| down[i], "relative KST crossed below its EMA")
        }
        "mptae_kst_12m" | "mptae_kst_trend" => {
            let k = on_ends(&mo, c, |v| kst(v, &MONTHLY));
            let ks = on_ends(&mo, &k, |v| sma(v, 9));
            let m = on_ends(&mo, c, |v| sma(v, u("ma")));
            if id == "mptae_kst_12m" {
                let st: Vec<Option<i8>> = (0..n).map(|i| if i == 0 { Some(-1) } else if ks[i].is_finite() && m[i].is_finite() { Some(if k[i] < ks[i] && c[i] < m[i] { -1 } else { 1 }) } else { None }).collect();
                states(x, from, to, &st, long_only, ["KST or price recovered its average", "KST and price below their averages"])
            } else {
                let before = on_ends(&mo, &k, |v| (0..v.len()).map(|i| if i > 0 { v[i - 1] } else { f64::NAN }).collect());
                patterns(x, from, to, |i| {
                    if k[i] > before[i] && c[i] > m[i] { Some((1., 0.)) } else if !long_only && k[i] < before[i] && c[i] < m[i] { Some((-1., 0.)) } else { None }
                }, |i, d, _| d * (c[i] - m[i]) < 0., "price crossed its 12-month average")
            }
        }
        "mptae_kst_dip" => {
            let long = kst(c, &MONTHLY.map(|(r, s)| (21 * r, 21 * s)));
            let sig = sma(&long, u("sig"));
            let short = kst(c, &[(10, 10), (15, 10), (20, 10), (30, 15)]);
            one_at_a_time(x, from, to, 1., |i| (i > 1 && long[i] > sig[i] && short[i] <= 0. && short[i] > short[i - 1] && short[i - 1] <= short[i - 2]).then_some(0.),
                |i, _| long[i] < sig[i], "long-term KST below its average")
        }
        "mptae_discount_low" => discount_low(x, from, to, x.series("BOU_DISCOUNT")?, u("cuts"), u("months") as i32),
        "mptae_yield_ema" | "mptae_yield_pt" => {
            let mut last = f64::NAN;
            let y: Vec<f64> = x.series("DGS30")?.iter().map(|&v| { if v.is_finite() { last = v; } last }).collect();
            if y.len() != n { return None; }
            let st: Vec<Option<i8>> = if id == "mptae_yield_ema" {
                let ema = crate::books::mpmm::ema_pring;
                let (f, s) = (on_ends(&mo, &y, |v| ema(v, u("fast"))), on_ends(&mo, &y, |v| ema(v, u("slow"))));
                (0..n).map(|i| if i == 0 { Some(-1) } else { sign(s[i], f[i]) }).collect()
            } else {
                let idx: Vec<usize> = (0..n).filter(|&i| mo[i] && y[i].is_finite()).collect();
                let mut st = vec![None; n];
                for (k, v) in peak_trough(&idx.iter().map(|&i| y[i]).collect::<Vec<_>>(), g("pct") / 100.).into_iter().enumerate() {
                    st[idx[k]] = if k == 0 { Some(-1) } else { v.map(|s| -s) };
                }
                st
            };
            states(x, from, to, &st, long_only, ["yields turned down", "yields turned up"])
        }
        "mptae_secular_dev" => secular_dev(x, from, to, x.series("CPIAUCNS_yoy_release")?, u("fast"), u("slow"), g("low") / 100., g("high") / 100.),
        "mptae_udvol_line" | "mptae_udvol_kst" => {
            let (up, dn) = (x.series("NYSE_ADV_DEC.AdvVolume")?, x.series("NYSE_ADV_DEC.DecVolume")?);
            let idx: Vec<usize> = (0..n).filter(|&i| up[i].is_finite() && dn[i].is_finite()).collect();
            let end = *idx.last()?;
            let take = |v: &[f64]| idx.iter().map(|&i| v[i]).collect::<Vec<_>>();
            let (a, b) = if id == "mptae_udvol_line" {
                let mut total = 0.;
                let line: Vec<f64> = idx.iter().map(|&i| { total += up[i] - dn[i]; total }).collect();
                let m = sma(&line, u("ma"));
                (line, m)
            } else {
                const DAILY: [(usize, usize); 4] = [(10, 10), (15, 10), (20, 10), (30, 15)];
                (kst(&take(up), &DAILY), kst(&take(dn), &DAILY))
            };
            let price = if id == "mptae_udvol_line" && g("both") >= 0.5 { Some(sma(c, u("ma"))) } else { None };
            let mut st = vec![None; n];
            for (k, &i) in idx.iter().enumerate() {
                st[i] = sign(a[k], b[k]).filter(|&s| price.as_ref().map_or(true, |m| sign(c[i], m[i]) == Some(s)));
            }
            if from > end { return Some(vec![]); }
            states(x, from, to.min(end), &st, long_only, ["upside volume weakened", "upside volume strengthened"])
        }
        "mptae_arms150" => {
            let v = [x.series("NYSE_ADV_DEC.Advances")?, x.series("NYSE_ADV_DEC.Declines")?, x.series("NYSE_ADV_DEC.AdvVolume")?, x.series("NYSE_ADV_DEC.DecVolume")?];
            let idx: Vec<usize> = (0..n).filter(|&i| v.iter().all(|s| s[i].is_finite() && s[i] > 0.)).collect();
            let (open, level, hold) = (g("open") >= 0.5, g("level") / 100., u("hold"));
            let mut buy = vec![false; n];
            let mut prev = f64::NAN;
            for w in idx.windows(10) {
                let t = |k: usize| w.iter().map(|&i| v[k][i]).sum::<f64>();
                let a = if open { (t(0) / t(1)) / (t(2) / t(3)) } else { w.iter().map(|&i| (v[0][i] / v[1][i]) / (v[2][i] / v[3][i])).sum::<f64>() / 10. };
                buy[w[9]] = prev <= level && a > level;
                prev = a;
            }
            one_at_a_time(x, from, to, 1., |i| buy[i].then_some(i as f64), |i, at| i as f64 - at >= hold as f64, "held the set number of sessions")
        }
        "mptae_nnh_line" => {
            let (hi, lo) = (x.series("NYSE_NEW_HIGHS")?, x.series("NYSE_NEW_LOWS")?);
            let idx: Vec<usize> = (0..n).filter(|&i| hi[i].is_finite() && lo[i].is_finite()).collect();
            let end = *idx.last()?;
            let net: Vec<f64> = idx.iter().map(|&i| hi[i] - lo[i]).collect();
            let (a, b) = if g("weekly8") >= 0.5 { (sma(&net, 8), vec![0.; net.len()]) } else {
                let mut total = 0.;
                let line: Vec<f64> = net.iter().map(|v| { total += v; total }).collect();
                let m = sma(&line, u("ma"));
                (line, m)
            };
            let mut st = vec![None; n];
            for (k, &i) in idx.iter().enumerate() { st[i] = sign(a[k], b[k]); }
            if from > end { return Some(vec![]); }
            states(x, from, to.min(end), &st, long_only, ["net new highs weakened", "net new highs strengthened"])
        }
        "mptae_staples" => {
            let xlp = x.series("XLP.C")?;
            let idx: Vec<usize> = (0..n).filter(|&i| xlp[i].is_finite()).collect();
            const DAILY: [(usize, usize); 4] = [(10, 10), (15, 10), (20, 10), (30, 15)];
            let spy: Vec<f64> = idx.iter().map(|&i| c[i]).collect();
            let rel = kst(&idx.iter().map(|&i| xlp[i] / c[i]).collect::<Vec<_>>(), &DAILY);
            let (own, m, adv) = (kst(&spy, &DAILY), sma(&spy, u("ma")), g("advance").round() as usize);
            let mut st = vec![None; n];
            for (k, &i) in idx.iter().enumerate() {
                if k < adv || !(rel[k].is_finite() && own[k].is_finite() && m[k - adv].is_finite()) { continue; }
                st[i] = Some(if rel[k] > own[k] && spy[k] < m[k - adv] { -1 } else { 1 });
            }
            // states() waits for a change, so the first reading outside the flagged state is taken as one
            if let Some(i) = st.iter().position(|s| s.is_some()) { if i > 0 { st[i - 1] = Some(-1); } }
            states(x, from, to, &st, true, ["staples momentum led a weak market", "flagged state ended"])
        }
        "mptae_govt_baa" => {
            let st = govt_baa(x, crate::books::full_series("DGS10")?, crate::books::full_series("BAA_M")?, g("zone"));
            states(x, from, to, &st, long_only, ["confidence turned down from an extreme", "confidence turned up from an extreme"])
        }
        "mptae_comm_nnh" => {
            if !commodity(&x.r[0].ticker) { return None; }
            let line = crate::books::full_series("MPTAE_COMM_NNH")?;
            let v: Vec<f64> = line.values().copied().collect();
            let m = sma(&v, u("ma"));
            let by: std::collections::BTreeMap<&String, i8> = line.keys().enumerate().filter_map(|(k, d)| sign(v[k], m[k]).map(|s| (d, s))).collect();
            // the breadth ends in 2020: no reading more than a week old
            let st: Vec<_> = (0..n).map(|i| by.range::<String, _>(..=&x.r[i].date).next_back().filter(|(d, _)| days(&x.r[i].date) - days(d) <= 7).map(|r| *r.1)).collect();
            states(x, from, to, &st, long_only, ["net new high line below its average", "net new high line above its average"])
        }
        "mptae_comm_diff" | "mptae_ctry_diff" => {
            let world = id == "mptae_ctry_diff";
            let t = x.r[0].ticker.as_str();
            if world { if !(matches!(t, "SPY" | "SPX" | "ACWI" | "EFA") || COUNTRY.contains(&t)) { return None; } } else if !commodity(t) { return None; }
            let st = diffusion(x, crate::books::full_series(if world { "MPTAE_CTRY_M24" } else { "MPTAE_COMM_M24" })?, if world { 1 } else { 9 }, g("low"), g("high"));
            states(x, from, to, &st, long_only, ["diffusion turned down from an extreme", "diffusion turned up from an extreme"])
        }
        "mptae_vol_break" => vol_break(x, from, to, u("ma"), g("mult")),
        "mptae_vol_record" => vol_record(x, from, to, u("look"), u("near")),
        "mptae_coppock" => coppock(x, from, to, &mo, g("exit").round() as i64, u("hold"), u("months"), g("avg") >= 0.5),
        _ => return None,
    })
}

/// p.22-29: swings are confirmed by a `pct` reversal of the closes; +1 = higher trough then a close above the last peak, -1 = the mirror.
fn peak_trough(c: &[f64], pct: f64) -> Vec<Option<i8>> {
    let mut st = vec![None; c.len()];
    if c.is_empty() { return st; }
    st[0] = Some(-1); // flat until the first buy
    let (mut peaks, mut lows) = (Vec::<f64>::new(), Vec::<f64>::new());
    let (mut hi, mut lo, mut leg) = (c[0], c[0], 0i8);
    for i in 1..c.len() {
        hi = hi.max(c[i]);
        lo = lo.min(c[i]);
        if leg >= 0 && c[i] <= hi * (1. - pct) { peaks.push(hi); leg = -1; lo = c[i]; }
        else if leg <= 0 && c[i] >= lo * (1. + pct) { lows.push(lo); leg = 1; hi = c[i]; }
        let (np, nl) = (peaks.len(), lows.len());
        if nl >= 2 && np >= 1 && lows[nl - 1] > lows[nl - 2] && c[i] > peaks[np - 1] { st[i] = Some(1) }
        else if np >= 2 && nl >= 1 && peaks[np - 1] < peaks[np - 2] && c[i] < lows[nl - 1] { st[i] = Some(-1) }
    }
    st
}

/// p.45: +1 = both averages close above a line (the previous `len` closes within `pct` of their mean), -1 = both below.
fn dow_line(a: &[f64], b: &[f64], len: usize, pct: f64) -> Vec<Option<i8>> {
    let side = |c: &[f64], i: usize| -> i8 {
        let w = &c[i - len..i];
        if !c[i].is_finite() || !w.iter().all(|v| v.is_finite()) { return 0; }
        let (hi, lo) = w.iter().fold((f64::MIN, f64::MAX), |(h, l), &v| (h.max(v), l.min(v)));
        if hi - lo > pct * w.iter().sum::<f64>() / len as f64 { 0 } else if c[i] > hi { 1 } else if c[i] < lo { -1 } else { 0 }
    };
    let mut st = vec![None; a.len()];
    if a.is_empty() { return st; }
    st[0] = Some(-1); // flat until the first buy
    for i in len..a.len() {
        let s = side(a, i);
        if s != 0 && s == side(b, i) { st[i] = Some(s); }
    }
    st
}

/// Table 15.3 (p.339).
fn special_k(c: &[f64]) -> Vec<f64> {
    const T: [(usize, usize, f64); 12] = [(10, 10, 1.), (15, 10, 2.), (20, 10, 3.), (30, 15, 4.), (50, 50, 1.), (65, 65, 2.), (75, 75, 3.), (100, 100, 4.), (195, 130, 1.), (265, 130, 2.), (390, 130, 3.), (530, 195, 4.)];
    let mut out = vec![0.; c.len()];
    for (r, s, w) in T {
        let roc: Vec<f64> = (0..c.len()).map(|i| if i >= r { 100. * (c[i] / c[i - r] - 1.) } else { f64::NAN }).collect();
        for (o, v) in out.iter_mut().zip(sma(&roc, s)) { *o += w * v; }
    }
    out
}

/// p.340: +1 when price and Special K are both above their lines and both crossed up within `near` sessions, -1 the mirror.
fn joint(c: &[f64], cm: &[f64], k: &[f64], km: &[f64], near: usize) -> Vec<Option<i8>> {
    let mut st = vec![None; c.len()];
    if c.is_empty() { return st; }
    st[0] = Some(-1); // flat until the first buy
    let (mut price, mut spk) = ((0i8, 0usize), (0i8, 0usize)); // side of the latest crossover and its bar
    for i in 1..c.len() {
        for (a, b, last) in [(c, cm, &mut price), (k, km, &mut spk)] {
            if a[i] > b[i] && a[i - 1] <= b[i - 1] { *last = (1, i) } else if a[i] < b[i] && a[i - 1] >= b[i - 1] { *last = (-1, i) }
        }
        if price.0 != 0 && price.0 == spk.0 && price.1.abs_diff(spk.1) <= near { st[i] = Some(price.0) }
    }
    st
}

/// p.217-218: one bar with a gap on each side, after a move of at least `mv` over `look` sessions.
fn island(x: &Ctx, from: usize, to: usize, mv: f64, look: usize, shorts: bool, bars: usize) -> Vec<Trade> {
    let (mut out, mut cur, mut edge) = (vec![], None::<Trade>, 0.0);
    for i in from.max(look + 2)..=to {
        // the island is the 1..=bars sessions before i: gap into it, gap out of it on i (shortest first)
        let (mut bottom, mut top, mut low, mut high) = (false, false, f64::NAN, f64::NAN);
        for n in 1..=bars {
            if i < look + 1 + n { break; }
            let s = i - n;
            let (lo, hi) = (s..i).fold((f64::MAX, f64::MIN), |a, j| (a.0.min(x.l[j]), a.1.max(x.h[j])));
            let moved = x.c[s - 1] / x.c[s - 1 - look] - 1.;
            let b = hi < x.l[s - 1] && x.l[i] > hi && moved <= -mv;
            let t = lo > x.h[s - 1] && x.h[i] < lo && moved >= mv;
            if b || t { (bottom, top, low, high) = (b, t, lo, hi); break; }
        }
        if let Some(t) = cur.as_ref() {
            let out_now = if t.dir > 0. { top || x.c[i] < edge } else { bottom || x.c[i] > edge };
            if out_now {
                let mut t = cur.take().unwrap(); t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "opposite island or close beyond the island".into(); out.push(t);
            }
        }
        if cur.is_none() && (bottom || (top && shorts)) {
            edge = if bottom { low } else { high };
            cur = Some(open(if bottom { 1. } else { -1. }, i, x.c[i]));
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

/// One position at a time: `entry(i)` opens at the close and returns the exit level kept with it; `exit(i, level)` closes it.
fn one_at_a_time(x: &Ctx, from: usize, to: usize, dir: f64, entry: impl Fn(usize) -> Option<f64>, exit: impl Fn(usize, f64) -> bool, why: &str) -> Vec<Trade> {
    let (mut out, mut cur, mut keep) = (vec![], None::<Trade>, 0.0);
    for i in from..=to {
        if cur.is_some() {
            if exit(i, keep) { let mut t = cur.take().unwrap(); t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = why.into(); out.push(t); }
        } else if let Some(level) = entry(i) { keep = level; cur = Some(open(dir, i, x.c[i])); }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

/// p.667: buy when a discount rate low is confirmed, sell at the third rise after it.
fn discount_low(x: &Ctx, from: usize, to: usize, rate: &[f64], cuts: usize, months: i32) -> Vec<Trade> {
    let month = |i: usize| { let d = &x.r[i].date; d[0..4].parse::<i32>().unwrap() * 12 + d[5..7].parse::<i32>().unwrap() };
    let (mut buy, mut sell) = (vec![false; rate.len()], vec![false; rate.len()]);
    // series = cuts since the last confirmed low; hikes = months of the rises since the last cut; rises = since the low
    let (mut prev, mut series, mut cut_at, mut hikes, mut rises) = (f64::NAN, 0, 0, Vec::new(), None::<usize>);
    for i in 0..=to {
        let v = rate[i];
        if !v.is_finite() { continue; }
        let (down, up) = (v < prev, v > prev);
        prev = v;
        if up { if let Some(k) = rises.as_mut() { *k += 1; sell[i] = *k >= 3; } }
        if down { series += 1; cut_at = i; hikes.clear(); continue; }
        if series < cuts { continue; }
        if up && !hikes.contains(&month(i)) { hikes.push(month(i)); }
        // unchanged: the same day of the month, `months` later
        let held = hikes.is_empty() && (month(i) - month(cut_at), &x.r[i].date[8..]) >= (months, &x.r[cut_at].date[8..]);
        if held || hikes.len() >= 2 { buy[i] = true; series = 0; rises = Some(hikes.len()); hikes.clear(); }
    }
    one_at_a_time(x, from, to, 1., |i| buy[i].then_some(0.), |i, _| sell[i], "third rise of the discount rate")
}

/// p.499-501: deviation of the short from the long average of year-end real prices.
fn secular_dev(x: &Ctx, from: usize, to: usize, yoy: &[f64], short: usize, long: usize, low: f64, high: f64) -> Vec<Trade> {
    let (mut buy, mut sell) = (vec![false; x.r.len()], vec![false; x.r.len()]);
    let (mut index, mut real, mut prev) = (1., Vec::new(), f64::NAN);
    for i in 0..=to {
        if i + 1 >= x.r.len() || x.r[i].date[..4] == x.r[i + 1].date[..4] || !yoy[i].is_finite() { continue; }
        index *= 1. + yoy[i] / 100.;
        real.push(x.c[i] / index);
        if real.len() < long.max(short) { continue; }
        let avg = |k: usize| real[real.len() - k..].iter().sum::<f64>() / k as f64;
        let d = avg(short) / avg(long) - 1.;
        (buy[i], sell[i], prev) = (prev <= low && d > prev, prev >= high && d < high, d);
    }
    one_at_a_time(x, from, to, 1., |i| buy[i].then_some(0.), |i, _| sell[i], "deviation crossed below the upper level")
}

/// p.614-616: at each month-end bar, the 12-month change of (monthly government yield / BAA) as of the month before.
fn govt_baa(x: &Ctx, gov: &std::collections::BTreeMap<String, f64>, baa: &std::collections::BTreeMap<String, f64>, zone: f64) -> Vec<Option<i8>> {
    let mut sums: std::collections::BTreeMap<&str, (f64, f64)> = Default::default();
    for (d, v) in gov.iter().filter(|x| x.1.is_finite()) { let e = sums.entry(&d[..7]).or_default(); e.0 += v; e.1 += 1.; }
    let index = |m: &str| m[..4].parse::<i32>().unwrap() * 12 + m[5..7].parse::<i32>().unwrap() - 1;
    let ratio: std::collections::BTreeMap<i32, f64> = baa.iter().filter_map(|(d, v)| sums.get(&d[..7]).map(|s| (index(d), s.0 / s.1 / v))).collect();
    let roc = |m: i32| Some(100. * (ratio.get(&m)? / ratio.get(&(m - 12))? - 1.));
    let n = x.r.len();
    let mut st = vec![None; n];
    for i in 0..n {
        if i + 1 < n && x.r[i].date[..7] == x.r[i + 1].date[..7] { continue; }
        let m = index(&x.r[i].date) - 1;
        let (Some(a), Some(b)) = (roc(m - 1), roc(m)) else { continue };
        st[i] = if a < -zone && b > a { Some(1) } else if a > zone && b < a { Some(-1) } else { None };
    }
    // flat until the first signal, which counts as a change
    if let Some(i) = st.iter().position(|s| s.is_some()) { if i > 0 { st[i - 1] = st[i].map(|s| -s); } }
    st
}

const COUNTRY: &[&str] = &["EWA", "EWC", "EWD", "EWG", "EWH", "EWI", "EWJ", "EWK", "EWL", "EWM", "EWN", "EWO", "EWP", "EWQ", "EWS", "EWT", "EWU", "EWW", "EWY", "EWZ"];
const NOT_COMMODITY: &[&str] = &["&6J", "&6A", "&6B", "&6C", "&6S", "&6E", "&SP", "&ES", "&NQ", "&NKD", "&ZB", "&ZF", "&ZN", "&ZT", "&GE", "&DX", "&YYT", "&YXT", "&YAP", "&FESX", "&FSMI", "&FGBL", "&CGB", "&SXF", "&FCE", "&FDAX", "&LFT", "&LLG"];
fn commodity_future(t: &str) -> bool { crate::futures::of_ticker(t).is_some_and(|m| !NOT_COMMODITY.contains(&m.sym)) }
fn commodity(t: &str) -> bool { t == crate::futures::CRB_TICKER || commodity_future(t) }
fn month_number(d: &str) -> i32 { d[..4].parse::<i32>().unwrap_or(0) * 12 + d[5..7].parse::<i32>().unwrap_or(1) - 1 }
fn days(d: &str) -> i32 { month_number(d) * 31 + d[8..10].parse::<i32>().unwrap_or(0) }

/// The breadth series of p.592-595 (commodity futures) and p.714-715 (country ETFs), built once from the price data;
/// a reading needs at least 10 members with the history.
pub fn breadth(data: &std::collections::BTreeMap<String, Vec<crate::Row>>) -> Vec<(&'static str, std::collections::BTreeMap<String, f64>)> {
    use std::collections::BTreeMap;
    let commodities: Vec<&Vec<crate::Row>> = data.iter().filter(|(t, _)| commodity_future(t)).map(|x| x.1).collect();
    let countries: Vec<&Vec<crate::Row>> = COUNTRY.iter().filter_map(|t| data.get(*t)).collect();
    let mut net: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for rows in &commodities {
        for i in 165..rows.len() {
            let before = rows[i - 165..i].iter().map(|r| r.close);
            let (hi, lo) = before.fold((f64::MIN, f64::MAX), |(h, l), c| (h.max(c), l.min(c)));
            let e = net.entry(rows[i].date.clone()).or_default();
            e.0 += (rows[i].close > hi) as i8 as f64 - (rows[i].close < lo) as i8 as f64;
            e.1 += 1;
        }
    }
    let mut total = 0.;
    let line = net.into_iter().filter(|(_, v)| v.1 >= 10).map(|(d, v)| { total += v.0; (d, total) }).collect();
    let share = |members: &[&Vec<crate::Row>]| {
        let mut by: BTreeMap<String, (String, f64, f64)> = BTreeMap::new(); // month -> last date, members above, members
        for rows in members {
            let ends: Vec<&crate::Row> = (0..rows.len()).filter(|&i| i + 1 == rows.len() || rows[i].date[..7] != rows[i + 1].date[..7]).map(|i| &rows[i]).collect();
            for w in ends.windows(24) {
                let last = w[23];
                let e = by.entry(last.date[..7].to_string()).or_default();
                if last.date > e.0 { e.0 = last.date.clone(); }
                e.1 += (last.close > w.iter().map(|r| r.close).sum::<f64>() / 24.) as u8 as f64;
                e.2 += 1.;
            }
        }
        by.into_values().filter(|v| v.2 >= 10.).map(|v| (v.0, 100. * v.1 / v.2)).collect::<BTreeMap<_, _>>()
    };
    vec![("MPTAE_COMM_NNH", line), ("MPTAE_COMM_M24", share(&commodities)), ("MPTAE_CTRY_M24", share(&countries))]
}

/// p.594 / p.714: the share (smoothed over `smooth` months) against its 9-month average, at each month-end bar. Buy on a
/// cross above after a reading below `low` since the last cross down; sell on a cross below after a reading above `high`.
fn diffusion(x: &Ctx, share: &std::collections::BTreeMap<String, f64>, smooth: usize, low: f64, high: f64) -> Vec<Option<i8>> {
    let raw: Vec<f64> = share.values().copied().collect();
    let line = if smooth > 1 { sma(&raw, smooth) } else { raw };
    let start = smooth - 1;
    let tail = sma(&line[start.min(line.len())..], 9);
    let (mut min, mut max) = (f64::MAX, f64::MIN);
    let mut signal = std::collections::BTreeMap::new();
    let mut before = None;
    for (k, date) in share.keys().enumerate().skip(start) {
        let (v, m) = (line[k], tail[k - start]);
        min = min.min(v);
        max = max.max(v);
        // a level share equals its average exactly; rounding noise must not make it a cross
        let Some(side) = sign((v * 1e6).round(), (m * 1e6).round()) else { continue };
        if before.is_some_and(|b| b != side) {
            if side > 0 { if min < low { signal.insert(month_number(date), 1i8); } max = v; }
            else { if max > high { signal.insert(month_number(date), -1i8); } min = v; }
        }
        before = Some(side);
    }
    let n = x.r.len();
    let mut st = vec![None; n];
    for i in 0..n {
        if i + 1 < n && x.r[i].date[..7] == x.r[i + 1].date[..7] { continue; }
        st[i] = signal.get(&month_number(&x.r[i].date)).copied();
    }
    // flat until the first signal, which counts as a change
    if let Some(i) = st.iter().position(|s| s.is_some()) { if i > 0 { st[i - 1] = st[i].map(|s| -s); } }
    st
}

/// Monthly long-term KST (ROC months, SMA months), Table 15.2.
pub(crate) const MONTHLY: [(usize, usize); 4] = [(9, 6), (12, 6), (18, 6), (24, 9)];

/// Four smoothed rates of change weighted 1-4.
pub(crate) fn kst(v: &[f64], parts: &[(usize, usize); 4]) -> Vec<f64> {
    let mut out = vec![0.; v.len()];
    for (w, &(r, s)) in parts.iter().enumerate() {
        let roc: Vec<f64> = (0..v.len()).map(|i| if i >= r { 100. * (v[i] / v[i - r] - 1.) } else { f64::NAN }).collect();
        for (o, x) in out.iter_mut().zip(sma(&roc, s)) { *o += (w + 1) as f64 * x; }
    }
    out
}

/// (open, close) of bar i.
fn oc(x: &Ctx, i: usize) -> (f64, f64) { (x.o[i], x.c[i]) }
/// Signed body: positive = white.
fn body(x: &Ctx, i: usize) -> f64 { let (o, c) = oc(x, i); c - o }
/// Average body of the 10 sessions before bar i.
fn avg_body(x: &Ctx, i: usize) -> f64 { if i < 10 { f64::NAN } else { (i - 10..i).map(|k| body(x, k).abs()).sum::<f64>() / 10. } }

/// One pattern position at a time: `entry(i)` gives (direction, level) at the close; `exit(i, direction, level)` closes it.
fn patterns(x: &Ctx, from: usize, to: usize, entry: impl Fn(usize) -> Option<(f64, f64)>, exit: impl Fn(usize, f64, f64) -> bool, why: &str) -> Vec<Trade> {
    let (mut out, mut cur, mut keep) = (vec![], None::<Trade>, 0.0);
    for i in from..=to {
        if let Some(d) = cur.as_ref().map(|t| t.dir) {
            if exit(i, d, keep) { let mut t = cur.take().unwrap(); t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = why.into(); out.push(t); }
        } else if let Some((d, level)) = entry(i) { keep = level; cur = Some(open(d, i, x.c[i])); }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

/// p.357, Figure 16.22.
fn two_crows(x: &Ctx, from: usize, to: usize, long: f64, trend: usize) -> Vec<Trade> {
    patterns(x, from, to, |i| {
        if i < 3 + trend.max(10) { return None; }
        let (a, b) = (i - 2, i - 1);
        let ((ob, cb), (oi, ci)) = (oc(x, b), oc(x, i));
        let hit = x.c[a - 1] > x.c[a - 1 - trend] && body(x, a) > 0. && body(x, a) >= long * avg_body(x, a)
            && cb < ob && cb > x.c[a] && ci < oi && oi >= ob && ci < cb;
        hit.then(|| (-1., x.h[a].max(x.h[b]).max(x.h[i])))
    }, |i, _, high| x.c[i] > high, "close above the pattern high")
}

/// p.363-365, Figures 16.31-16.32: s = +1 rising, -1 falling.
fn three_methods(x: &Ctx, from: usize, to: usize, long: f64, small: f64, shorts: bool) -> Vec<Trade> {
    let v = volumes(x);
    patterns(x, from, to, |i| {
        [1.0, -1.0].into_iter().filter(|&s| s > 0. || shorts).find_map(|s| [3usize, 4].into_iter().find_map(|k| {
            if i < k + 11 { return None; }
            let a = i - k - 1;
            let strong = |j: usize| s * body(x, j) > 0. && s * body(x, j) >= long * avg_body(x, j);
            if !strong(a) || !strong(i) || s * (x.c[i] - x.c[a]) <= 0. { return None; }
            let pause = (a + 1..i).all(|j| {
                let (o, c) = oc(x, j);
                s * body(x, j) < 0. && body(x, j).abs() <= small * body(x, a).abs() && o.max(c) <= x.h[a] && o.min(c) >= x.l[a]
                    && (j == a + 1 || s * (c - x.c[j - 1]) < 0.)
            });
            let calm = v[a + 1..i].iter().sum::<f64>() / k as f64;
            (pause && calm < v[a] && (s < 0. || v[i] > calm)).then(|| (s, if s > 0. { x.l[a] } else { x.h[a] }))
        }))
    }, |i, s, level| s * (x.c[i] - level) < 0., "close beyond the first line")
}

/// p.365-367, Figures 16.34-16.35: s = +1 upside gap, -1 downside gap; the level is the far side of the gap.
fn tasuki(x: &Ctx, from: usize, to: usize, size: f64, trend: usize, shorts: bool) -> Vec<Trade> {
    patterns(x, from, to, |i| {
        if i < 3 + trend.max(10) { return None; }
        let (a, b) = (i - 2, i - 1);
        [1.0, -1.0].into_iter().filter(|&s| s > 0. || shorts).find_map(|s| {
            let ((ob, cb), (oi, ci)) = (oc(x, b), oc(x, i));
            let gap = if s > 0. { x.l[b] > x.h[a] && x.l[i] > x.h[a] } else { x.h[b] < x.l[a] && x.h[i] < x.l[a] };
            let hit = gap && s * (x.c[a] - x.c[a - trend]) > 0. && s * (cb - ob) > 0. && s * (cb - ob) <= size * avg_body(x, b)
                && s * (ci - oi) < 0. && oi >= ob.min(cb) && oi <= ob.max(cb) && s * (ci - ob) < 0.;
            hit.then(|| (s, if s > 0. { x.h[a] } else { x.l[a] }))
        })
    }, |i, s, edge| if s > 0. { x.l[i] <= edge } else { x.h[i] >= edge }, "the gap was filled")
}

/// p.416 with Table 15.2: weekly long-term KST of the relative line; (buy bars, sell bars).
fn kst_rel(wk: &[bool], rel: &[f64], sig: usize) -> (Vec<bool>, Vec<bool>) {
    let ema = crate::books::mpmm::ema_pring;
    let idx: Vec<usize> = (0..wk.len()).filter(|&i| wk[i]).collect();
    let w: Vec<f64> = idx.iter().map(|&i| rel[i]).collect();
    let mut k = vec![0.; w.len()];
    for (r, s, m) in [(39usize, 26usize, 1.0), (52, 26, 2.), (78, 26, 3.), (104, 39, 4.)] {
        let roc: Vec<f64> = (0..w.len()).map(|i| if i >= r { 100. * (w[i] / w[i - r] - 1.) } else { f64::NAN }).collect();
        for (o, v) in k.iter_mut().zip(ema(&roc, s)) { *o += m * v; }
    }
    let e = ema(&k, sig);
    let (mut up, mut down) = (vec![false; wk.len()], vec![false; wk.len()]);
    for j in 1..w.len() {
        up[idx[j]] = k[j] < 0. && k[j] > e[j] && k[j - 1] <= e[j - 1];
        down[idx[j]] = k[j] < e[j] && k[j - 1] >= e[j - 1];
    }
    (up, down)
}

/// p.188-191: a gap up on heavy volume after a decline, a fill attempt on day 2-4, then a buy stop at the gap day's high.
#[allow(clippy::too_many_arguments)]
fn break_gap(x: &Ctx, from: usize, to: usize, decline: f64, look: usize, mult: f64, depth: f64, lapse: bool, at_close: bool) -> Vec<Trade> {
    let v = volumes(x);
    let av = sma(&v, 50);
    let (mut out, mut cur, mut floor, mut free) = (vec![], None::<Trade>, 0.0, 0);
    let (mut gap, mut tried) = (None::<usize>, None::<usize>); // newest qualifying gap, its closing attempt
    for i in 1..=to {
        if cur.is_some() {
            let fill = (x.c[i] < floor).then(|| if at_close { Some((i, x.c[i])) } else { crate::connors::next_real(x, i, to).map(|k| (k, x.o[k])) }).flatten();
            if let Some((k, px)) = fill {
                let mut t = cur.take().unwrap();
                t.exit_i = k; t.exit_px = px; t.signal_i = i; t.reason = "the gap was filled".into(); out.push(t);
                free = k + 1;
            }
        } else if let (Some(g), Some(a)) = (gap, tried) {
            if i > a && i >= free && x.h[i] > x.h[g] && (!lapse || i - g <= 4) {
                // an order that filled before the window is spent, it does not fire again inside it
                if i >= from {
                    let mut t = open(1., i, x.o[i].max(x.h[g]));
                    t.entry_kind = "stop"; t.signal_i = a;
                    (cur, floor) = (Some(t), x.h[g - 1]);
                }
                (gap, tried) = (None, None);
            }
        }
        if let (Some(g), None) = (gap, tried) {
            let d = i - g;
            if (2..=4).contains(&d) && x.l[i] < x.l[g] - depth * (x.l[g] - x.h[g - 1]) { tried = Some(i); }
            else if d >= 4 { gap = None; } // no attempt in time
        }
        if i >= look && x.l[i] > x.h[i - 1] && v[i] >= mult * av[i - 1]
            && x.c[i - 1] <= x.c[i - look..i].iter().copied().fold(f64::MIN, f64::max) * (1. - decline) {
            (gap, tried) = (Some(i), None);
        }
        if cur.is_some() { (gap, tried) = (None, None); } // no order waits behind an open position
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

fn volumes(x: &Ctx) -> Vec<f64> { x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect() }

fn vol_break(x: &Ctx, from: usize, to: usize, n: usize, mult: f64) -> Vec<Trade> {
    let (m, v) = (sma(&x.c, n), volumes(x));
    let av = sma(&v, 50);
    one_at_a_time(x, from, to, -1.,
        |i| (i > 0 && x.c[i] < m[i] && x.c[i - 1] >= m[i - 1] && v[i] >= mult * av[i - 1]).then_some(0.),
        |i, _| x.c[i] > m[i], "close back above the average")
}

fn vol_record(x: &Ctx, from: usize, to: usize, look: usize, near: usize) -> Vec<Trade> {
    let v = volumes(x);
    one_at_a_time(x, from, to, 1., |i| {
        if i + 1 < look || x.c[i] <= x.c[i - 1] { return None; }
        let s = i + 1 - look;
        if !v[s..i].iter().all(|a| *a < v[i]) { return None; }
        let low = (s..=i).min_by(|&a, &b| x.c[a].total_cmp(&x.c[b]))?;
        (i - low <= near).then_some(x.c[low])
    }, |i, low| x.c[i] < low, "close below the low")
}

fn g_short(schema: &[ParamDef], p: &Params) -> bool {
    schema.iter().any(|d| d.key == "short") && p.get("short").copied().unwrap_or(0.) < 0.5
}

/// Coppock curve on month-end closes; buy at the month-end close of an upturn from below zero; standard exits.
pub fn coppock_curve(m: &[f64]) -> Vec<f64> {
    let roc = |k: usize| -> Vec<f64> { (0..m.len()).map(|i| if i >= k { 100. * (m[i] / m[i - k] - 1.) } else { f64::NAN }).collect() };
    let (a, b) = (roc(11), roc(14));
    wma(&(0..m.len()).map(|i| a[i] + b[i]).collect::<Vec<_>>(), 10)
}

/// Exit 3 is lane K9's Middleton option (to-code row 161, R4 decision 42; independent check authors/titles-1030/K9w/k9_ref.py):
/// with avg the curve uses each month's average daily close; entry still at the signal month's last close; out at the close of
/// the month-end `months` months later; signals while holding are ignored.
fn coppock(x: &Ctx, from: usize, to: usize, mo: &[bool], exit: i64, hold: usize, months: usize, avg: bool) -> Vec<Trade> {
    let idx: Vec<usize> = (0..x.c.len()).filter(|&i| mo[i]).collect();
    let mv: Vec<f64> = if exit == 3 && avg {
        idx.iter().enumerate().map(|(k, &e)| { let s = if k == 0 { 0 } else { idx[k - 1] + 1 }; x.c[s..=e].iter().sum::<f64>() / (e + 1 - s) as f64 }).collect()
    } else { idx.iter().map(|&i| x.c[i]).collect() };
    let cv = coppock_curve(&mv);
    let mut mnum = vec![0usize; x.c.len()];
    let mut k = 0;
    for i in 0..x.c.len() { mnum[i] = k; if mo[i] { k += 1; } }
    let mut buy = vec![false; x.c.len()];
    for k in 2..idx.len() {
        if [cv[k], cv[k - 1], cv[k - 2]].iter().all(|v| v.is_finite()) && cv[k - 1] < 0. && cv[k - 1] < cv[k - 2] && cv[k] > cv[k - 1] { buy[idx[k]] = true; }
    }
    let a = atr(x.r, 5);
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in from..=to {
        if let Some(t) = cur.as_ref() {
            let e = t.legs[0].i;
            let done = match exit {
                1 if i > e => {
                    let best = (e + 1..i).map(|k| x.h[k]).fold(t.legs[0].px, f64::max);
                    let stop = best - 2. * a[i - 1];
                    (stop.is_finite() && x.l[i] <= stop).then(|| (x.o[i].min(stop), "2 x ATR(5) trailing stop"))
                }
                2 if i > e => (x.c[i] > x.c[i - 1]).then(|| (x.c[i], "first up close")),
                0 if i >= e + hold => Some((x.c[i], "bars held")),
                3 if mo[i] && mnum[i] >= mnum[e] + months => Some((x.c[i], "Middleton: months held")),
                _ => None,
            };
            if let Some((px, why)) = done {
                let mut t = cur.take().unwrap(); t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(t);
                continue;
            }
        }
        if cur.is_none() && buy[i] { cur = Some(open(1., i, x.c[i])); }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Invented bars: a 15 % fall, a gap up on triple volume, a dip on day 2, a new high on day 3, then the gap filled.
    #[test]
    fn breakaway_gap_attempt_then_new_high() {
        let bar = |n: usize, o: f64, h: f64, l: f64, c: f64, v: f64| crate::Row { ticker: "T".into(), date: format!("2004-{:02}-{:02}", 1 + n / 28, 1 + n % 28), open: o, high: h, low: l, close: c, volume: Some(v) };
        let mut r: Vec<_> = (0..60).map(|n| bar(n, 100., 100., 100., 100., 10.)).collect();
        for (o, h, l, c, v) in [(85., 85., 85., 85., 10.), (90., 92., 88., 91., 30.), (91., 91.5, 89., 90., 10.), (90., 90., 86., 89., 10.), (89., 93., 89., 92.5, 10.), (92., 92., 84., 84., 10.), (84., 84., 83., 83., 10.)] {
            r.push(bar(r.len(), o, h, l, c, v));
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = break_gap(&x, 0, r.len() - 1, 0.10, 63.min(60), 2., 0., false, false);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (64, 92., 66, 84.));
        // window opens after the order filled: it is spent, not filled again on the first day
        assert!(break_gap(&x, 65, r.len() - 1, 0.10, 60, 2., 0., false, false).is_empty());
    }
    #[test]
    fn coppock_weights_and_zero_line() {
        let m: Vec<f64> = (0..40).map(|i| 100. + i as f64).collect();
        let cv = coppock_curve(&m);
        assert!(cv[22].is_nan() && cv[23].is_finite() && cv[23] > 0.);
        assert!((wma(&[1., 2., 3.], 3)[2] - 14. / 6.).abs() < 1e-12);
    }
    /// R4 #1058: fall, higher trough, close above the last peak = buy; lower peak, close below the trough = sell.
    #[test]
    fn peak_trough_buys_the_higher_trough_and_sells_the_lower_peak() {
        let c = [100., 90., 100., 92., 101., 110., 100., 106., 99.];
        let st = peak_trough(&c, 0.05);
        assert_eq!((st[4], st[8]), (Some(1), Some(-1)), "{st:?}");
    }
}
