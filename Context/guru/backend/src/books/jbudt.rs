//! Jacob Bernstein, "The Ultimate Day Trader: How to Achieve Consistent Day Trading Profits in Stocks, Forex,
//! and Commodities" (Adams Media / Simon & Schuster ebook, 2009). Book id `jbudt`.
//! Source copy: Books/Jake Bernstein/The_Ultimate_Day_Trader__How_to.pdf (reflowable ebook, no printed page
//! numbers; references are chapter + figure). Transcription and checks: library/jbudt/.
//! Uses the MAC / Williams A/D / stop helpers of `jb624` (same author, same definitions).
use super::jb624::{bar_path, finish, getp, mac, mark_open, new_trade, williams_ad};
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbudt";

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: None }
    };
}

const MAC_RULES: [&str; 2] = [
    "F|\"The MAC uses two moving averages, one of the high for each price bar and one of the low. The input values of the moving averages are ten and eight periods respectively. The moving average (MA) is a simple, linear\" (ch.6)",
    "E|\"Two complete consecutive price bars above the MA high line is considered a buy pattern ... Two complete consecutive price bars below the 8 period MA of the low constitutes a sell pattern\" (ch.6, MAC Trading Method Applied)",
];

/// Daily rules admitted after the 2026-10-22 full reading (authors/bernstein/agents/jbudt) and an independent
/// chronological Python ledger check (authors/bernstein/g2-admission). The gap trades were held (no stop: one short
/// stayed open for decades); lane R2D (13 Nov 2026, R4 #297) admits them UNVERIFIED with the labelled stop reading
/// (p.stop). The rest are intraday, chart judgement or left to per-market optimisation (held with the reason on the card).
pub const REVIEWED_DAILY: &[&str] = &["jbudt_mac_ad57", "jbudt_tb16", "jbudt_tb16_mom", "jbudt_gap_fpo", "jbudt_gap_split"];
pub fn reviewed_daily(id: &str) -> bool { REVIEWED_DAILY.contains(&id) }
/// The MAC / Williams A/D rule trades on the close only; the others read the open (gap setup, FPO, stop gaps).
pub fn reads_open(id: &str) -> bool { reviewed_daily(id) && id != "jbudt_mac_ad57" }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{Live, NeedsData, NotTestable};
    vec![
        def!("jbudt_gap_fpo", "Gap trade · exit on the first profitable opening", "Ch.5 · Gap Day Trading", "Long/Short", Live,
            &["F|\"Buy Set-Up: A gap buy setup occurs when the opening price today is lower than the low price yesterday. Sell Set-Up: ... the opening price today is higher than the high price yesterday\" (ch.5, Gap Set-Ups)",
              "E|\"A gap buy Trigger occurs when the price, after an opening drop, rises above the low of the previous day\"; \"a gap sell Trigger when the market price opens above the high of the previous day and then falls below the high of the previous day\" (ch.5, Gap Triggers): stop order at yesterday's low (high)",
              "X|\"Another method for exit is to hold the trade overnight and to exit on the first profitable opening (FPO). An FPO is simply an opening that is profitable based on your entry price\" (ch.5, First Profitable Opening Follow-Through)",
              "X|Unstated in the book: the stop (\"Stops should be based on market behavior such as indicators, volatility, price ranges\", ch.5 Stop Loss Exit, PDF p.77; no level printed); vault reading: a price-range stop at the entry day's low (buys) / high (sells), working from the next day: filled at that level, or at the open when the market opens through it; p.stop = 0 = no stop (the literal text: a position can stay open for decades)",
              "X|Unstated in the book: the order inside a day when the stop is hit after the open and a new gap trigger trades the same day; vault reading: no new entry on that day (an exit at the open, by FPO or a gapped stop, still allows one)",
              "X|Adapted: 2 unstated details (R4 #297); published UNVERIFIED (the book prints no results for a held instrument)"],
            "The end-of-day exit version of the same trade is already in the vault (ss_study_oops_buy / ss_study_oops_sell with p.exit=0), so only the FPO exit is added here. Book examples are stocks and futures; run on the indices (instrument swap). SPX opens before about 1999 often equal the prior close, so few gaps there."),
        def!("jbudt_gap_split", "Gap trade · losers out at the close, winners half at the close and half on the FPO", "Ch.5 · Gap Day Trading", "Long/Short", Live,
            &["F|Gap buy / sell setup as jbudt_gap_fpo (ch.5, Gap Set-Ups)",
              "E|Stop order at yesterday's low (buy) / high (sell) after the gap opening (ch.5, Gap Triggers)",
              "X|\"you would exit all shares if the trade is not profitable at the end of the day (EOD). On the other hand, if the trade is profitable you could exit half the position at the end of the day and keep the remainder of the position for an FPO exit\" (ch.5, First Profitable Opening Follow-Through)",
              "X|Unstated in the book: the stop (\"Stops should be based on market behavior such as indicators, volatility, price ranges\", ch.5 Stop Loss Exit, PDF p.77; no level printed); vault reading: a price-range stop at the entry day's low (buys) / high (sells), working from the next day: filled at that level, or at the open when the market opens through it; p.stop = 0 = no stop (the literal text: a position can stay open for decades)",
              "X|Unstated in the book: the order inside a day when the stop is hit after the open and a new gap trigger trades the same day; vault reading: no new entry on that day (an exit at the open, by FPO or a gapped stop, still allows one)",
              "X|Adapted: 2 unstated details (R4 #297); published UNVERIFIED (the book prints no results for a held instrument)"],
            "Book example: 400 shares, half = 200. The half kept overnight has no printed stop; it leaves on the first opening beyond the entry price, or at the labelled stop reading (p.stop)."),
        def!("jbudt_mac_ad57", "MAC with Williams A/D 57 confirmation (daily)", "Ch.6 · Moving Average Channel", "Long/Short", Live,
            &[MAC_RULES[0], MAC_RULES[1],
              "F|\"Some readers may be familiar with my MAC application on daily charts. In such cases I prefer to use ... Williams Accumulation/ Distribution (AD) with its 57 period moving average\" (ch.6)",
              "E|\"When the channel boundary is exceeded and the confirmation signal is giving or has already given the same signal, the trade is triggered\" (ch.6, Fig. 6.4 text): enter on the close of a MAC trigger bar when A/D is on the same side of its 57-bar MA",
              "X|\"The resulting trade can be closed out at support or resistance (i.e., the opposite signal)\" (ch.6): exit on the close of the opposite MAC trigger; it reverses only if A/D confirms the new side"],
            "This book never defines Williams A/D: the vault uses the price-only cumulative version of the 6-2-4 report (jb624, p.43), and reads its 57-period average as simple [vault reading]. A trigger = a change of MAC trend (two complete bars outside the channel). Entry on the trigger close [book silent on the order]. The intraday version with 28-period momentum is listed separately (needs 30-minute bars)."),
        def!("jbudt_tb16", "Trend breakout · new 16-bar high/low, stop and reverse", "Ch.13 · Trend Breakout", "Long/Short", Live,
            &["E|\"Buy if price makes a new 16-period high. Sell if price makes a new 16-period low\" (ch.13)",
              "E|\"Note the higher high and the lowest low of the last sixteen price bars. Place a buy stop one tick above the highest high. Please a sell stop below the lowest low of the last sixteen price bars\" (ch.13)",
              "X|\"Trail a stop loss or reverse your position on an opposite signal\" (ch.13): reverse on the opposite stop"],
            "Daily bars: the book shows the method on daily charts (Fig. 13.5-13.8, incl. S&P 500 daily) and on intraday charts. Last sixteen bars = the 16 completed bars before today. One tick = the instrument's real tick (0.05 NSE, 0.01 US; user rule 21 Oct 2026), or p.tick. If both stops are hit on one bar, the order follows the bar path (open, nearer extreme, other extreme, close)."),
        def!("jbudt_tb16_mom", "Trend breakout with momentum 14 / MA 14 filter", "Ch.13 · Trend Breakout", "Long/Short", Live,
            &["E|New 16-bar high / low with stop orders one tick beyond (ch.13)",
              "F|\"The trend filter I suggest is a 14-period moving average of the 14-period momentum. When the 14-period momentum crosses above its 14-period moving average the trend is up and we can buy on new buy triggers ... below ... we can only take the sell signals\" (ch.13, Filtering)",
              "X|\"Reverse your position on a new signal or if the relationship between momentum and its moving average changes\" (ch.13, Description of Method): reverse on the close when the filter flips (p.flip=0 = [old vault reading] exit flat instead, p.164); the opposite stop is armed only once the filter agrees"],
            "Momentum = close - close 14 bars ago (ch.9 definition); simple 14-bar MA of it. The book shows this filter only on intraday charts (10-, 30- and 240-minute); daily bars are a declared time-frame transfer. The filter state is read at the previous close when the stop is placed. Partial exits after the fifth bar and end-of-day exits (intraday) are alternatives, not coded. [Unstated choices, honest count 5 (R4 #400/#408)] (1) momentum is close minus the close 14 bars ago with a simple MA (stated); (2) daily bars are a time-frame transfer (stated); (3) the filter state is read at the previous close (stated); (4) the position reverses on a filter flip, flat as an option (stated); (5) partial and end-of-day exits are not coded (stated)."),
        def!("jbudt_mac_mom30", "MAC with momentum 28 / MA 28 confirmation (30-minute bars, exit at the end of the day)", "Ch.6 · Moving Average Channel", "Long/Short", Live,
            &[MAC_RULES[0], MAC_RULES[1], "F|\"The trend is confirmed with the use of the 28 period Momentum indicator and its 28 period simple moving average\" (ch.6); \"When the Momentum indicator crosses its moving average, it gives a sell signal\" (Figure 6.4 text)",
              "E|\"When the channel boundary is exceeded and the confirmation signal is giving or has already given the same signal, the trade is triggered\" (ch.6, Fig. 6.4 text; PDF p.87)",
              "X|\"Exit at the end of the day and/ or on a profit target\" (ch.6, PDF p.87-88); the 'Follow-Through' options (opposite signal, trailing stop, 'a predetermined resistance point', PDF p.89) print no value",
              "A|Read (lead ruling 23 Nov 2026, lane I1; six labelled details): (1) trigger = the first 30-minute close at which the two-bar MAC pattern (the bar's low above the 10-bar simple MA of highs for two consecutive bars; short: the high below the 8-bar simple MA of lows) and the confirmation both hold, i.e. a bar at which they did not both hold on the bar before ('is giving or has already given'); entry at that bar's close, never on the day's last bar; (2) confirmation = Momentum(28) = close - the close 28 bars earlier, against its 28-bar simple moving average: above = bullish, below = bearish (the state, not only the cross, because the text allows the signal to have been given earlier); (3) exit = the close of the day's last 30-minute bar ONLY: the profit target has no printed value and is not modelled, and the opposite-signal / trailing-stop alternatives (PDF p.89) are not modelled either, a trigger inside a trade is ignored (one position at a time); (4) session-aligned 30-minute bars built from the vault's 1-minute file, one continuous series across days (the averages and Momentum carry overnight). 'Completely above/below' = strictly outside the channel (as jb624 / jbcdt MAC).",
              "A|Minute path: every order fills at a bar's close, so no order depends on the path inside a minute [convention]. The book's chart is the 30-minute S&P 500 futures (Figure 6.4-6.5) and it names the SPY as the stock equivalent: SPY and SPX are the book's market (SPX is the index, not the futures: a labelled substitute); session times: SPY and SPX bars run 09:30-16:00 US Eastern (13 thirty-minute bars a day); NIFTY 50 and NIFTYBANK bars start at the session's first minute in the vault's file (09:55 IST before 4 Jan 2010, 09:00 IST until 17 Oct 2010, 09:15 IST after) and end at 15:30 IST, the last bar shorter when the session is not a multiple of 30 minutes; NIFTY 50 and NIFTYBANK 30-minute bars are a declared Indian application (R4 #340, UNVERIFIED); cash-index shorts are hypothetical."],
            "Lead ruling 23 Nov 2026 (I1): the profit target is unstated, so the day-end exit alone is the card's labelled reading; the book prints no performance table for this method (Figures 6.4-6.5 are two chart examples). The daily versions are jbudt_mac_ad57 (live) and jbudt_mac_mom_daily (held: the daily momentum length is not given). No costs in the vault's run. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the trigger is the first bar where the two-bar pattern and the confirmation both hold (not both on the previous bar); (2) the entry is at that 30-minute bar's close, never on the last bar; (3) the confirmation is Momentum(28) above or below its 28-bar SMA as a state; (4) the exit is the close of the day's last 30-minute bar only (target and trailing not modelled); (5) one position at a time, a trigger inside a trade is ignored; (6) session-aligned 30-minute bars as one continuous series, strictly outside the channel, NIFTY bar start times."),
        def!("jbudt_mac_mom_daily", "MAC with 57-period MA of momentum (daily)", "Ch.6 · Moving Average Channel", "Long/Short", NotTestable("the momentum length for the daily version is not given (\"a 57 period simple moving average of the MOM\")"),
            &[MAC_RULES[0], MAC_RULES[1], "F|\"In such cases I prefer to use a 57 period simple moving average of the MOM\" (ch.6)"],
            "The Williams A/D alternative in the same sentence is fully specified: jbudt_mac_ad57."),
        def!("jbudt_dow", "Day of week pattern (Friday-Monday)", "Ch.7 · Day Trading by the Day", "Long/Short", NotTestable("rules not fully defined for any market but the S&P: the trigger offset and the stop size are left to per-market optimisation (\"you can determine the best number of points by running an optimization program\", Ch.7); the S&P values printed in the 6-2-4 report run as jb624_fri_mon"),
            &["F|\"If the closing price on the last trading day of the week is greater than the opening price, then the Set-Up is for a buy on Monday ... less than the opening price ... a sell\" (ch.7)",
              "E|\"For a Monday buy Set-Up, the Trigger is a buy stop rise of a given number of points on Monday above the high of Friday ... a sell stop price a given number of points below the low of Friday\" (ch.7)",
              "X|\"The Follow-Through consists of a stop loss and exit at the end of the day. Traders who are willing and able to carry positions overnight can do so\" (ch.7)"], ""),
        def!("jbudt_dow_stocks", "Day of week trades in GOOG and POT", "Ch.7 · Day Trading by the Day", "Long/Short", NeedsData("no new card (R4 #874, #575): this is the same rule as the live jb624_fri_mon by the same author (Friday close above open, buy Monday above Friday's high) with other amounts and another market. Data: GOOG class A (GOOGL) prices before the 2014 split are held unadjusted; POT is not held. The book's versions use fixed cent triggers and fixed dollar stops (Ch.7, Fig. 7.2-7.4)."),
            &["E|GOOG Friday-Monday: \"Long positions buy stop 32 cents above the Friday high with stop loss of $4,700. Short positions sell stop 40 cents below Friday low with $3,800 stop loss\", 300 shares, FPO exit (Fig. 7.2)",
              "E|POT Friday-Monday: \"Buy trade triggers at Friday high plus 48 cents with a $2,700 stop loss and sell trades trigger at Friday low minus 48 cents with a $2,200 stop loss\", 300 shares, FPO (Fig. 7.3)",
              "E|GOOG Wednesday-Thursday: \"using 45 cents as the buy and sell trigger with $4,800 stop loss on longs and $3,400 stops on shorts and FPO exit\" (Fig. 7.4)"],
            "Printed: GOOG Fri-Mon PF 1.5, 75% winners, payout ratio .50, return 357% (Fig. 7.2); POT PF 1.89, 83.1% (Fig. 7.3); GOOG Wed-Thu 68.4% (Fig. 7.4). Test periods are not printed."),
        def!("jbudt_volspike", "Volume spike trigger on NIFTY / BANKNIFTY futures (10-minute): buy a close above the spike bar's high, sell a close below its low; opposite side stops; out at the close", "Ch.8 · Volume Spikes", "Long/Short", Status::Live,
            &["F|\"we will define a VS as an increase of at least fourfold in volume over a period of a maximum of at least four price bars\" (ch.8)",
              "E|\"Isolate a volume spike on an intra-day chart. I prefer the ten-minute chart ... Note the price bar high and low for the period of the spike. Buy on a bar close above the price high. Sell on a bar close below the price low\" (ch.8, src.txt PDF p.103-105)",
              "X|\"Use the opposite side of the trade for a stop loss. Exit by the end of the session\" (ch.8); the optional trailing part (item 7) and 'active markets only' (item 8) are not modelled",
              "A|Adapted (R4 #340, #346 (4)): 7 unstated details (honest count in the closing sentence of the notes), UNVERIFIED. The book trades stocks and futures with their own volume; the vault's NIFTY 50 / NIFTYBANK cash minutes carry no volume, so the rule runs on the NIFTY / BANKNIFTY FUTURES 1-minute series with traded volume staged by lane DI (NIFTY_50.FUT1 2018-12-28 to 2026-11-12, NIFTYBANK.FUT1 2023-09-06 to 2026-08-05; nearest-expiry continuous, no back-adjustment; days with a blank volume are absent; the 15:30 auction minute is dropped; authors/data-1117/DI/VERIFY.md). Volume is futures volume in units. Readings: (1) a spike = a session-aligned 10-minute bar whose volume is at least p.mult (4) times the lowest volume of the previous p.win (4) bars of the same day (so the first possible spike is the 5th bar); (2) 'the price bar high and low for the period of the spike' = the spike bar's own high and low; (3) the latest spike's range is armed until it triggers, a newer spike replaces it, a spike arms one trade only (no re-entry after the stop), one position at a time, no entry on the day's last bar; (4) the protective stop is a stop order at the opposite extreme of the spike bar, working from the bar after entry, filled at its level or at the minute's open when the minute opens through it (one level, so no ambiguous minute, #240 0%); out at the last bar's close. Entries fill at the trigger bar's close.", FUTMIN],
            "[Unstated choices, honest count 7 (R4 #400/#408)] (1) a spike is a 10-minute bar volume at least 4 times the lowest volume of the previous 4 bars of the same day; (2) the range is the spike bar's own high and low; (3) the latest spike replaces an earlier one and a spike arms one trade only; (4) one position at a time, no entry on the day's last bar; (5) the stop is at the opposite extreme and works from the bar after entry; (6) the entry fills at the trigger bar's close and the exit is the last bar's close; (7) the 15:30 auction minute is dropped and days with blank volume are absent."),
        def!("jbudt_divergence", "Momentum / MACD divergence (A-B-C-D-E)", "Ch.9-11 · Divergence", "Long/Short", NotTestable("chart judgement: \"divergence is not a trading system. It is, rather, a trading methodology incorporating some subjectivity\" (ch.10)"),
            &["F|28-period momentum and the one-line MACD 9/18 (ch.9, ch.11)", "E|\"A buy signal is generated when ... a new closing Momentum high is created that is higher than the highest Momentum during the period of bullish convergence\" (ch.10); three-month window, at least six bars (ch.10)",
              "X|\"The first target, P1, was one half the range of the highest price high and lowest price low during the time frame from A to D inclusive\" (ch.11)"],
            "The 6-2-4 report gives a cookbook version of the same setup (jb624_pmf), also not testable."),
        def!("jbudt_pop", "Stochastic POP day trading method (9, 3-bar smoothing, 70/30, 5-minute bars)", "Ch.12 · Stochastic POP", "Long/Short", Live,
            &["F|\"Use a 9-period slow stochastic %K only with 3-bar smoothing. Use upper and lower boundaries of 30 percent and 70 percent\" (ch.12)",
              "E|\"When %K crosses above 70 percent on the close of any bar, then buy on close of that bar. When %K crosses below 30 percent on the close of any bar then sell short on the close of that bar\" (ch.12)",
              "X|\"Exit long when %K crosses back below 70 percent. Exit short when %K crosses back above 30 percent\"; \"Exit trades by the end of the day\" (ch.12)",
              "A|Read (lane K55, decision #230 (2)): the chapter fixes no bar size (Figures 12.5-12.8 use five-, ten-, fifteen- and thirty-minute bars), so the default is 5-minute bars, the first figure's and the author's stated preference for the same method in The Compleat Day Trader (\"I prefer either 5- or 10-minute data\", p.49); p.bar = 10, 15, 30 are the figures' other sizes. Session-aligned bars built from the vault's 1-minute file (intraday_ep::day_bars), one continuous series across days. Slow %K = 100 x the 3-bar sum of (close - 9-bar lowest low) / the 3-bar sum of (9-bar highest high - lowest low) (Lane's slowing, TradeStation's default, as jb624_pop); entries and exits at the close of the bar that crosses (a cross = beyond the level now and not beyond it on the bar before); one position at a time, no entry on the exit bar or on the day's last bar; out at the day's last close [Declared reading]. The trailing stop ('Or use a trailing stop loss once you have a profitable position') and the small-profit exits have no amount and are not modelled.",
              "A|Minute path: every order fills at a bar's close; the bars are built from the vault's 1-minute file [convention]. SPY, SPX, NIFTY 50 and NIFTYBANK: the book's figures are T-bond, mini-Dow and stock charts, so these runs are a declared application; cash-index shorts are hypothetical."],
            "The author: 'this is not a trading system but rather a trading method ... It requires some degree of judgment for exiting trades' (ch.12); the printed rules give a complete entry and exit, so it is coded with the readings labelled (decision #230). The daily-bar POP of the 6-2-4 report (14 / 5, 75/25) is live as jb624_pop. No costs in the vault's run. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the default bar is 5 minutes (the chapter fixes none); (2) slow %K uses Lane's slowing of 3-bar sums; (3) a cross is beyond the level now and not on the bar before; (4) one position at a time, no entry on the exit bar or on the last bar; (5) one continuous series across days; (6) out at the day's last close, trailing and small-profit exits not modelled."),
        def!("jbudt_news", "Trading the news (15-minute triggers)", "Ch.14 · News-Driven Market", "Long/Short", NotTestable("the setup is a news event judged by the trader, and the triggers use 15-minute bars"),
            &["E|\"After a sharply lower opening based on news, buy the stock if it ends any [fifteen-minute bar] above ...\" (ch.14)"], ""),
        def!("jbudt_stf_example", "STF example: momentum zero line + 30-minute trigger", "Ch.4 · STF Framework", "Long/Short", NotTestable("the author presents it as \"merely an example and not specifically recommended as a trading strategy\"; it also needs 30-minute bars"),
            &["E|\"When Momentum rises above zero, it sets the market up for a move to the upside ... The Trigger to confirm a day trade buy will be a thirty-minute ending price above the high of the last thirty-minute price bar\" (ch.4)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jbudt_gap_fpo" => ("jbudt_gap", "Gap day trading", "First profitable opening exit"),
        "jbudt_gap_split" => ("jbudt_gap", "Gap day trading", "EOD if losing, half EOD + half FPO if winning"),
        "jbudt_mac_ad57" => ("jbudt_mac", "Moving Average Channel (Ultimate Day Trader)", "Daily · Williams A/D 57"),
        "jbudt_mac_mom30" => ("jbudt_mac", "Moving Average Channel (Ultimate Day Trader)", "30-minute · MOM 28 (day-end exit)"),
        "jbudt_mac_mom_daily" => ("jbudt_mac", "Moving Average Channel (Ultimate Day Trader)", "Daily · MOM/MA 57 (not testable)"),
        "jbudt_tb16" => ("jbudt_tb", "Trend breakout (16-bar)", "Stop and reverse"),
        "jbudt_tb16_mom" => ("jbudt_tb", "Trend breakout (16-bar)", "Momentum 14 / MA 14 filter"),
        "jbudt_dow" => ("jbudt_dow", "Day of week pattern", "S&P (not testable here)"),
        "jbudt_dow_stocks" => ("jbudt_dow", "Day of week pattern", "GOOG / POT (needs data)"),
        "jbudt_volspike" => ("jbudt_volspike", "Volume spikes", "Needs intraday"),
        "jbudt_divergence" => ("jbudt_divergence", "Momentum divergence", "Not testable"),
        "jbudt_pop" => ("jbudt_pop", "Stochastic POP (day trading)", "9/3, 70/30 on 5-minute bars"),
        "jbudt_news" => ("jbudt_news", "News trading", "Not testable"),
        "jbudt_stf_example" => ("jbudt_stf", "STF example", "Not testable"),
        _ => return None,
    })
}

/// Lane M1 ids: NIFTY / BANKNIFTY futures minutes with volume (x.fut).
pub const FUT: &[&str] = &["jbudt_volspike"];
const FUTMIN: &str = "A|Minute path [convention, intraday_ep6]: the stop fills at its level, or at the minute's open when the minute opens through it.";

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jbudt_gap_fpo" | "jbudt_gap_split" => vec![p("stop", "Stop [unstated in the book, R4 #297 reading]: 1 = the entry day's low (buys) / high (sells) from the next day, 0 = no stop (literal)", 1., 0., 1., 1.)], // lane R2D
        "jbudt_pop" => vec![p("bar", "Bar size (minutes; 5 default; 10, 15, 30 the chapter's other figures)", 5., 5., 30., 5.), p("k", "Stochastic length (bars)", 9., 2., 50., 1.),
            p("smooth", "%K smoothing (bars)", 3., 1., 10., 1.), p("upper", "Buy above (%K)", 70., 50., 95., 5.), p("lower", "Sell below (%K)", 30., 5., 50., 5.)], // intraday EP block (K55)
        "jbudt_volspike" => vec![p("bar", "Bar size (minutes; 10 preferred, ch.8)", 10., 5., 30., 5.), p("mult", "Spike: volume at least this multiple (4)", 4., 2., 10., 0.5), p("win", "of the lowest of the previous bars (4)", 4., 1., 10., 1.)],
        "jbudt_mac_mom30" => vec![p("bar", "Bar size (minutes; 30 = Figures 6.4-6.5)", 30., 5., 60., 5.), p("mah", "MA of highs (bars)", 10., 2., 50., 1.), p("mal", "MA of lows (bars)", 8., 2., 50., 1.),
            p("bars", "Consecutive complete bars outside the channel", 2., 1., 4., 1.), p("mom", "Momentum length", 28., 5., 60., 1.), p("ma", "MA of momentum (bars)", 28., 5., 60., 1.)], // lane I1
        "jbudt_mac_ad57" => vec![p("mah", "MA of highs (bars)", 10., 5., 20., 1.), p("mal", "MA of lows (bars)", 8., 4., 20., 1.), p("bars", "Consecutive complete bars", 2., 1., 4., 1.), p("ad_ma", "MA of Williams A/D (bars)", 57., 20., 80., 1.)],
        "jbudt_tb16" => vec![p("n", "Breakout lookback (bars)", 16., 5., 50., 1.), p("tick", "One tick (-1 = the instrument's real tick: 0.05 on NSE indices and Indian stocks, 0.01 on US indices/ETFs/stocks)", -1., -1., 1., 0.01)],
        "jbudt_tb16_mom" => vec![p("n", "Breakout lookback (bars)", 16., 5., 50., 1.), p("tick", "One tick (-1 = the instrument's real tick: 0.05 on NSE indices and Indian stocks, 0.01 on US indices/ETFs/stocks)", -1., -1., 1., 0.01), p("mom", "Momentum length", 14., 5., 40., 1.), p("ma", "MA of momentum (bars)", 14., 5., 40., 1.),
            p("flip", "When momentum crosses its MA: 1 = reverse on the close (book, p.164), 0 = exit flat (earlier vault reading)", 1., 0., 1., 1.)],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("jbudt_") || params(id).is_none() || to >= x.c.len() || from > to {
        return None;
    }
    let g = |k: &str| getp(id, p, k);
    let u = |k: &str| g(k).round().max(1.0) as usize;
    if id == "jbudt_pop" { return Some(pop(x, from, to, u("bar") as u16, u("k"), u("smooth"), g("upper"), g("lower"))); } // intraday EP block (K55)
    if id == "jbudt_mac_mom30" { return Some(mac_mom30(x, from, to, u("bar") as u16, u("mah"), u("mal"), u("bars"), u("mom"), u("ma"))); } // lane I1
    if id == "jbudt_volspike" { return Some(volspike(x, from, to, u("bar") as u16, g("mult"), u("win"))); } // lane M1
    let mut out = Vec::new();
    let mut cur: Option<Trade> = None;
    match id {
        "jbudt_gap_fpo" | "jbudt_gap_split" => {
            let split = id == "jbudt_gap_split";
            let use_stop = g("stop").round() >= 1.0; // lane R2D (R4 #297): entry-day extreme stop from the next day
            let mut sl = f64::NAN;
            for i in from.max(1)..=to {
                let mut stopped_intraday = false;
                if let Some(t) = cur.as_mut().filter(|t| t.legs[0].i < i) {
                    let d = t.dir;
                    let hit = if (x.o[i] - t.legs[0].px) * d > 0.0 {
                        Some((x.o[i], "First profitable opening"))
                    } else if use_stop && (x.o[i] - sl) * d <= 0.0 {
                        Some((x.o[i], "Stop at the entry day's extreme (gapped open)"))
                    } else if use_stop && (if d > 0.0 { x.l[i] <= sl } else { x.h[i] >= sl }) {
                        stopped_intraday = true;
                        Some((sl, "Stop at the entry day's extreme"))
                    } else {
                        None
                    };
                    if let Some((xp, why)) = hit {
                        let mut t = cur.take().unwrap();
                        let px = if split { t.exits.push((i, xp, 0.5)); t.exits.iter().map(|e| e.1 * e.2).sum() } else { xp };
                        out.push(finish(t, i, px, i, why));
                    }
                }
                if cur.is_some() || i == to || stopped_intraday {
                    continue;
                }
                let d = if x.o[i] < x.l[i - 1] && x.h[i] >= x.l[i - 1] { 1.0 } else if x.o[i] > x.h[i - 1] && x.l[i] <= x.h[i - 1] { -1.0 } else { continue };
                let e = if d > 0.0 { x.l[i - 1] } else { x.h[i - 1] };
                let mut t = new_trade(d, i, e, "stop", i - 1);
                sl = if d > 0.0 { x.l[i] } else { x.h[i] };
                if split {
                    if (x.c[i] - e) * d > 0.0 {
                        t.exits.push((i, x.c[i], 0.5));
                    } else {
                        out.push(finish(t, i, x.c[i], i, "Not profitable at the end of the day"));
                        continue;
                    }
                }
                cur = Some(t);
            }
        }
        "jbudt_mac_ad57" => {
            let m = mac(x, u("mah"), u("mal"), u("bars"));
            let ad = williams_ad(x);
            let ma = sma(&ad, u("ad_ma"));
            for i in from..=to {
                let w = m.trig[i];
                if w == 0 {
                    continue;
                }
                if let Some(t) = cur.as_ref() {
                    if t.dir as i8 == w {
                        continue;
                    }
                    out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Opposite MAC signal"));
                }
                let conf = if ad[i] > ma[i] { 1 } else if ad[i] < ma[i] { -1 } else { 0 };
                if conf == w && i < to {
                    cur = Some(new_trade(w as f64, i, x.c[i], "close", i));
                }
            }
        }
        "jbudt_tb16" | "jbudt_tb16_mom" => {
            let (n, tick) = (u("n"), match g("tick") { t if t < 0.0 => x.market_tick(), t => t });
            let filt: Vec<i8> = if id == "jbudt_tb16_mom" {
                let k = u("mom");
                let mom: Vec<f64> = (0..x.c.len()).map(|i| if i >= k { x.c[i] - x.c[i - k] } else { f64::NAN }).collect();
                let ma = sma(&mom, u("ma"));
                let mut st = 0i8;
                (0..x.c.len()).map(|i| { if mom[i] > ma[i] { st = 1 } else if mom[i] < ma[i] { st = -1 } st }).collect()
            } else {
                vec![2; x.c.len()] // 2 = no filter
            };
            for i in from.max(n)..=to {
                let hh = x.h[i - n..i].iter().cloned().fold(f64::MIN, f64::max) + tick;
                let ll = x.l[i - n..i].iter().cloned().fold(f64::MAX, f64::min) - tick;
                let f = filt[i - 1];
                let (buy, sell) = (if f == 2 || f == 1 { hh } else { f64::INFINITY }, if f == 2 || f == -1 { ll } else { f64::NEG_INFINITY });
                // walk the bar path: open, nearer extreme, other extreme, close
                let path = bar_path(x, i);
                let mut side = cur.as_ref().map_or(0i8, |t| t.dir as i8);
                let mut fills: Vec<(i8, f64)> = Vec::new();
                for k in 0..4 {
                    let (a, b) = if k == 0 { (path[0], path[0]) } else { (path[k - 1], path[k]) };
                    if side < 1 && b >= buy && (k == 0 || a < buy) {
                        fills.push((1, if k == 0 { a } else { buy }));
                        side = 1;
                    } else if side > -1 && b <= sell && (k == 0 || a > sell) {
                        fills.push((-1, if k == 0 { a } else { sell }));
                        side = -1;
                    }
                }
                if i == to && cur.is_none() {
                    break;
                }
                for (d, px) in fills {
                    if let Some(t) = cur.take() {
                        out.push(finish(t, i, px, i, &format!("Opposite {n}-bar breakout (reverse)")));
                    }
                    if i < to {
                        cur = Some(new_trade(d as f64, i, px, "stop", i - 1));
                    }
                }
                if f != 2 {
                    if let Some(t) = cur.as_ref() {
                        if filt[i] as f64 == -t.dir {
                            let d = -t.dir;
                            out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Momentum / MA relationship changed"));
                            if g("flip") >= 0.5 && i < to {
                                cur = Some(new_trade(d, i, x.c[i], "close", i));
                            }
                        }
                    }
                }
            }
        }
        _ => return Some(vec![]),
    }
    mark_open(&mut out, cur, x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(d: &str, o: f64, h: f64, l: f64, c: f64) -> Row {
        Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None }
    }
    #[test]
    fn gap_fpo_hand_checked() {
        let r = vec![
            row("2009-01-05", 100., 102., 99., 101.),
            row("2009-01-06", 98., 100., 97., 99.5), // opens below 99, trades back to 99 -> long at 99
            row("2009-01-07", 98.5, 99.5, 98., 99.), // open 98.5 not profitable
            row("2009-01-08", 99.2, 100., 99., 99.8), // open 99.2 > 99 -> exit
        ];
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("jbudt_gap_fpo", &x, 0, 3, &Params::new()).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!((ts[0].legs[0].i, ts[0].legs[0].px, ts[0].exit_i, ts[0].exit_px), (1, 99., 3, 99.2));
    }
    #[test]
    fn gap_stop_reading_r2d() {
        // lane R2D (R4 #297): stop at the entry day's low from the next day; no new entry on an intraday stop day
        let r = vec![
            row("2009-01-05", 100., 102., 99., 101.),
            row("2009-01-06", 98., 100., 97., 99.5), // long at 99, stop 97
            row("2009-01-07", 98.5, 98.6, 96., 96.5), // open not profitable, low 96 <= 97 -> out at 97
            row("2009-01-08", 95., 97., 94.5, 96.), // gap below 96 traded back: long at 96 (stop 94.5)
            row("2009-01-09", 94., 95., 93., 94.5), // opens through the stop -> out at the open 94
        ];
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("jbudt_gap_fpo", &x, 0, 4, &Params::new()).unwrap();
        let got: Vec<_> = ts.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px)).collect();
        assert_eq!(got, vec![(1, 99., 2, 97.), (3, 96., 4, 94.)]);
        let mut p = Params::new();
        p.insert("stop".into(), 0.0);
        let lit = run("jbudt_gap_fpo", &x, 0, 4, &p).unwrap();
        assert!(lit.len() == 1 && lit[0].open); // literal: no stop, still open at the end
        assert!(reviewed_daily("jbudt_gap_fpo") && reviewed_daily("jbudt_gap_split"));
        assert!(!crate::books::ss::reviewed_daily("ss_study_fresh_adx_buy")); // R4 #303: Fresh ADX withheld
    }
}

// ---- intraday EP block (lane K55, 5 Nov 2026, decision #230 (2); authors/titles-1030/K55.tsv, check K55w/k55_ref.py)
/// Stochastic POP (ch.12) on n-minute bars (n1intra::series, one continuous series): Lane-slowed %K crossing above `up`
/// buys on that bar's close, below `lo` sells short; %K back across the level exits on the close; out at the day's last close.
fn pop(x: &Ctx, from: usize, to: usize, n: u16, len: usize, smooth: usize, up: f64, lo: f64) -> Vec<Trade> {
    let b = super::n1intra::series(x, from, to, n);
    let (mut num, mut den) = (vec![f64::NAN; b.len()], vec![f64::NAN; b.len()]);
    for k in len.max(1) - 1..b.len() {
        let w = &b[k + 1 - len..=k];
        let ll = w.iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
        num[k] = b[k].c - ll;
        den[k] = w.iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max) - ll;
    }
    let (sn, sd) = (sma(&num, smooth), sma(&den, smooth));
    // jb624::slow_k method 1 (same author, same definition): 50 on a zero range; a reading within float noise of a level is on it
    let kk: Vec<f64> = sn.iter().zip(&sd).map(|(a, d)| if d.is_nan() { f64::NAN } else if *d > 0.0 { 100.0 * a / d } else { 50.0 }).collect();
    let gt = |a: f64, b: f64| a - b > 1e-9 * b.abs();
    let (mut out, mut cur) = (vec![], None::<(f64, usize, f64, (u16, crate::intraday_ep::Fill))>);
    for k in 1..b.len() {
        let z = &b[k];
        if let Some((d, ei, ep, at)) = cur {
            let why = if z.last { "end of day" } else if d > 0.0 && gt(up, kk[k]) { "%K back below the upper level" } else if d < 0.0 && gt(kk[k], lo) { "%K back above the lower level" } else { "" };
            if !why.is_empty() { out.push(crate::intraday::filled(&x.r[ei].ticker, crate::intraday::day_trade(d, ei, ep, z.i, z.c, why, "close", false), at, z.at_close())); cur = None; }
            continue;
        }
        if z.last || !kk[k - 1].is_finite() { continue; }
        if gt(kk[k], up) && !gt(kk[k - 1], up) { cur = Some((1.0, z.i, z.c, z.at_close())); } else if gt(lo, kk[k]) && !gt(lo, kk[k - 1]) { cur = Some((-1.0, z.i, z.c, z.at_close())); }
    }
    out
}

// ---- lane M1 block (17 Nov 2026, R4 #340 / #346 (4)): NIFTY / BANKNIFTY futures minutes with volume
/// Volume spike (ch.8): see the card's reading. Returns trades at daily-row indices of `x`; needs `x.fut`.
// R4 #600: no fill minutes here: volspike fills on the futures series, MAE/MFE read the index minutes.
fn volspike(x: &Ctx, from: usize, to: usize, n: u16, mult: f64, win: usize) -> Vec<Trade> {
    use crate::intraday::{first_touch, Level, Touch};
    let Some(f) = x.fut else { return vec![] };
    let mut out = vec![];
    for i in from..=to {
        let r = &x.r[i];
        let Some((m, mv)) = f.fut_day(&r.date) else { continue };
        let (open, close) = (crate::intraday::session_open(&r.ticker, &r.date), crate::intraday_ep::session_close(&r.ticker));
        let b = crate::intraday_ep::nbars(&m, open, n, close);
        let vol: Vec<f64> = b.iter().map(|z| mv[z.a..z.b].iter().sum()).collect();
        let (mut armed, mut pos) = (None::<(f64, f64)>, None::<(f64, f64, f64, usize)>); // (high, low) | (dir, entry, stop, entry bar)
        for k in 0..b.len() {
            let z = &b[k];
            if let Some((d, ep, st, j)) = pos {
                let (em, xm) = (&m[b[j].a..b[j].b], &m[z.a..z.b]);
                match first_touch(&m[z.a..z.b], 0, &[Level { up: d < 0.0, px: st }]) {
                    Touch::Hit { px, .. } => { out.push(crate::intraday::emit_on(&r.ticker, crate::intraday::day_trade(d, i, ep, i, px, "stop at the opposite side of the spike bar", "close", false), em, true, xm, false)); pos = None; }
                    _ if k + 1 == b.len() => { out.push(crate::intraday::emit_on(&r.ticker, crate::intraday::day_trade(d, i, ep, i, z.c, "end of session", "close", false), em, true, xm, true)); pos = None; }
                    _ => continue,
                }
            } else if let Some((h, l)) = armed {
                if k + 1 < b.len() && (z.c > h || z.c < l) {
                    let d = if z.c > h { 1.0 } else { -1.0 };
                    pos = Some((d, z.c, if d > 0.0 { l } else { h }, k));
                    armed = None;
                    continue;
                }
            }
            if k >= win && vol[k] >= mult * vol[k - win..k].iter().copied().fold(f64::INFINITY, f64::min) { armed = Some((z.h, z.l)); }
        }
    }
    out
}
// ---- end lane M1 block
// ---- lane I1 block (23 Nov 2026, lead ruling): MAC with momentum confirmation on 30-minute bars
/// Ultimate Day Trader ch.6: two consecutive 30-minute bars completely outside the 10/8 simple MA channel with Momentum(`mom`)
/// on the same side of its `ma`-bar simple average; the trade is triggered on the close of the first bar at which both hold
/// (not both on the bar before); out at the close of the day's last bar. One position at a time, no entry on a day's last bar.
fn mac_mom30(x: &Ctx, from: usize, to: usize, n: u16, nh: usize, nl: usize, bars: usize, mom: usize, ma: usize) -> Vec<Trade> {
    let b = super::n1intra::series(x, from, to, n);
    let k = b.len();
    // plain window sums (as jbcdt::mac: no running sum, so no rounding drift near a tie)
    let avg = |v: &[f64], m: usize| -> Vec<f64> { (0..v.len()).map(|j| if j + 1 < m || v[j + 1 - m..=j].iter().any(|t| t.is_nan()) { f64::NAN } else { v[j + 1 - m..=j].iter().sum::<f64>() / m as f64 }).collect() };
    let mah = avg(&b.iter().map(|z| z.h).collect::<Vec<_>>(), nh);
    let mal = avg(&b.iter().map(|z| z.l).collect::<Vec<_>>(), nl);
    let mo: Vec<f64> = (0..k).map(|j| if j >= mom { b[j].c - b[j - mom].c } else { f64::NAN }).collect();
    let mm = avg(&mo, ma);
    let gt = |a: f64, c: f64| a - c > 1e-9 * c.abs();
    let (mut up, mut dn) = (0usize, 0usize);
    let (mut bull, mut bear) = (vec![false; k], vec![false; k]);
    for j in 0..k {
        up = if mah[j].is_finite() && gt(b[j].l, mah[j]) { up + 1 } else { 0 };
        dn = if mal[j].is_finite() && gt(mal[j], b[j].h) { dn + 1 } else { 0 };
        if mm[j].is_finite() {
            bull[j] = up >= bars && gt(mo[j], mm[j]);
            bear[j] = dn >= bars && gt(mm[j], mo[j]);
        }
    }
    let (mut out, mut cur) = (vec![], None::<(f64, usize, f64, (u16, crate::intraday_ep::Fill))>);
    for j in 0..k {
        let z = &b[j];
        if let Some((d, ei, ep, at)) = cur {
            if z.last { out.push(crate::intraday::filled(&x.r[ei].ticker, crate::intraday::day_trade(d, ei, ep, z.i, z.c, "end of day", "close", false), at, z.at_close())); cur = None; }
            continue;
        }
        if z.last || j == 0 { continue; }
        if bull[j] && !bull[j - 1] { cur = Some((1.0, z.i, z.c, z.at_close())); } else if bear[j] && !bear[j - 1] { cur = Some((-1.0, z.i, z.c, z.at_close())); }
    }
    out
}
// ---- end lane I1 block
// ---- end intraday EP block

#[cfg(test)]
mod i1_tests {
    use crate::connors::{Ctx, Params};
    fn minutes(days: &[(String, Vec<String>)]) -> &'static crate::intraday::Minutes {
        let dir = std::env::temp_dir().join(format!("i1mac{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in days {
            let start = body.len();
            for l in lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap()))
    }
    fn row(d: &str) -> crate::Row { crate::Row { ticker: "T".into(), date: d.into(), open: 1., high: 1., low: 1., close: 1., volume: None } }

    /// By hand: 5 US days x 13 thirty-minute bars (09:30-16:00), bar j closes at c_j = 100 + 0.1 j^2 with a 0.1 range. Momentum(28)
    /// first has a 28-bar average at bar 55 (28 + 27), where it is above that average (accelerating) and two bars are above the
    /// channel -> long at bar 55's close (day 5's 4th bar), out at day 5's last bar (j = 64). Mirror (falling) -> a short.
    #[test]
    fn trigger_on_the_first_bar_with_pattern_and_confirmation_then_day_end() {
        for dir in [1.0, -1.0] {
            let c = |j: usize| 100.0 + dir * 0.1 * (j * j) as f64;
            let dates: Vec<String> = (2..7).map(|d| format!("2020-01-0{d}")).collect();
            let days: Vec<(String, Vec<String>)> = dates.iter().enumerate().map(|(di, d)| (d.clone(), (570..960u16).map(|m| {
                let p = c(di * 13 + (m as usize - 570) / 30);
                format!("{:02}:{:02},{p},{},{},{p}", m / 60, m % 60, p + 0.1, p - 0.1)
            }).collect())).collect();
            let r: Vec<crate::Row> = dates.iter().map(|d| row(d)).collect();
            let mut x = Ctx::new(&r, &r, &[]);
            x.minutes = Some(minutes(&days));
            let t = super::run("jbudt_mac_mom30", &x, 0, 4, &Params::new()).unwrap();
            let v: Vec<(f64, usize, f64, usize, f64, String)> = t.iter().map(|z| (z.dir, z.legs[0].i, (z.legs[0].px * 1e6).round() / 1e6, z.exit_i, (z.exit_px * 1e6).round() / 1e6, z.reason.clone())).collect();
            assert_eq!(v, vec![(dir, 4, (c(55) * 1e6).round() / 1e6, 4, (c(64) * 1e6).round() / 1e6, "end of day".to_string())], "dir {dir}");
        }
    }

    /// Reference comparison (run by hand): VAULT_US, VAULT_IDX, VAULT_M1_DIR as the K55 dump; I1_OUT=<csv>
    /// cargo test --release i1_dump -- --ignored; then authors/india-1123/I1w/cmp.py <csv>.
    #[test]
    #[ignore]
    fn i1_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("I1_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_US", "SPX"), ("VAULT_IDX", "NIFTY 50"), ("VAULT_IDX", "NIFTYBANK")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for z in crate::connors::run("jbudt_mac_mom30", &x, from, rows.len() - 1, &Params::new()).unwrap() {
                for l in &z.legs { writeln!(f, "jbudt_mac_mom30,{t},{},{},{},{},{},{},{}", z.dir, rows[l.i].date, l.px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap(); }
            }
        }
    }
}
