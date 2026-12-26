//! Larry Williams, "Million Dollar Challenge" seminar manual (copyright 2006, pages stamped "2005 ... Page N"). Book id `lwmdc`.
//! Source (read in place; COPY PENDING): research drive "Trading Knowledge III/Larry Williams - Million Dollar Challenge Seminar
//! (adest.com.au)/Million.pdf" (185 pp, OCR text with garbled tables). Transcription and checks: library/lwmdc/.
//! Page refs = the manual's own "Page N" stamps.
//!
//! The S&P studies are Genesis/System Writer tests of S&P 500 futures ($250 per point in the printed report headers, as lwlts).
//! Dollar stops are converted at p.pt_usd; other instruments use the same point distance (instrument swap only).
//! The author's Genesis exit code in this manual reads "Exit Long: Stop Loss ... Exit on Entry Bar: False" and the bailout
//! "IF Next Bar Open > Entry Price THEN SELL Next Bar at Next Bar Open" (p.52-53, p.99), so the dollar stop is armed from the
//! day after entry (p.stop_day0 = 0) and the bailout is the first profitable opening after the entry day.
use crate::books::lwicw::{getter, holiday, sim, tdm, td_rel, Cfg, Hol, Ord};
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwmdc";

/// Larry Williams block: rules admitted after the 23 Oct 2026 reading and independent ledgers
/// (authors/lwilliams/admission/SOURCE-CONTRACT.md). SPX_POINTS = dollar stops kept as S&P points: actual SPX only.
pub const REVIEWED: &[&str] = &["lwmdc_down_smaller", "lwmdc_down_larger", "lwmdc_up_larger", "lwmdc_up_smaller", "lwmdc_up_sell_smaller", "lwmdc_up_sell_larger", "lwmdc_2down", "lwmdc_zone", "lwmdc_fdom_month", "lwmdc_thanksgiving", "lwmdc_od_up_oc", "lwmdc_od_down_oc", "lwmdc_nonod_up_oc", "lwmdc_nonod_down_oc", "lwmdc_od_oops_buy", "lwmdc_od_oops_sell", "lwmdc_od_high_buy", "lwmdc_od_prior_high_buy", "lwmdc_open_up_oc", "lwmdc_open_down_oc", "lwmdc_fdom_oc"];
pub const SPX_POINTS: &[&str] = &["lwmdc_down_smaller", "lwmdc_down_larger", "lwmdc_up_larger", "lwmdc_up_smaller", "lwmdc_up_sell_smaller", "lwmdc_up_sell_larger", "lwmdc_2down", "lwmdc_zone", "lwmdc_fdom_month", "lwmdc_thanksgiving"];

const BONDS: &str = "Not coded (lane L1, 20 Nov 2026; the old reason 'no bond data' was stale: &ZB and &SP are held). The card is a bundle of at least 6 separate systems of the Million Dollar Challenge manual (bond-opening and bond-trend S&P studies p.38-39, MDC 2004 S&P system p.75-77, JAWS of death S&P p.95, best month/TDOM with bonds, the trade no one wants p.98, the lazy day trader), not one rule. Real block, at least 8 unstated or unreadable details: (1) the MDC 2004 system and the trade-no-one-wants rules lost operators and parentheses in the OCR, use functions the manual does not define (BLASTOFF!, Projected High, Up Range / Down Range) and test Next Bar Close; (2) the bond-opening studies compare the day-session bond open (TQ) with an undefined 'Bonds' value and print no exit, and their printed results cover 1998-2004, after the Norgate &SP real-open window (ends 1995-07-31) and where the &ZB open breaks (about 2000); (3) the best-TDOM tables print no entry order or exit (p.63-66); (4) the printed result tables are garbled. Stops are S&P dollars ($3,500 / $3,750, $45 commission) and were not converted to points: no point value for the period is stated next to them in the text read (R4 #367 (2)). Count: 6 systems; none coded, none verified.";

macro_rules! sd {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr, $claim:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: $claim }
    };
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr) => {
        sd!($id, $name, $group, $dir, $status, $rules, $notes, None)
    };
}

const EXIT45: &str = "X|\"in all instances here I am using the S&P 500, a $4,500 stop and my bailout exit\" (p.27): $4,500 = 18 points, from the day after entry; bailout = first profitable opening";
const NEXT_OPEN: &str = "E|Read: enter on the next day's opening (p.31: \"selling the next open\"; p.35: \"if I simply buy on the opening\")";
const TR: &str = "F|\"by true range I mean whichever is greater using today's high and low or if the market has gapped from the prior close using that close as the true high/low\" (p.27)";
const RANGE_N: &str = "S&P futures (Genesis data, window not printed; the manual's other S&P studies run from 1982). p.n = number of consecutive closes (book tests 1-5 for down closes, 1-2 for up closes); verify_lwmdc.py runs every printed row.";
const ZONES: &str = "F|Opening zones (p.34): zone 4 open > high; zone 3 open above the close and below the high; zone 2 open above the low and below the close; zone 1 open below the low";
const DT: &str = "X|\"I will be using an exit on the close of entry ... no hold over night\" (p.72); no stop is stated";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{Live, NeedsData, NotTestable};
    vec![
        // ---- "What does work" range studies (p.27-31)
        sd!("lwmdc_down_smaller", "Buy after N down closes, last day's true range smaller", "Range studies", "Long", Live,
            &["F|\"a day that closes lower than the prior close and that day's true range is less than the prior true range\" (p.27); N consecutive down closes (p.28-29)", TR, NEXT_OPEN, EXIT45],
            RANGE_N, claim("681", "", "$36 ($28,043)", "", "S&P (window not printed)")),
        sd!("lwmdc_down_larger", "Buy after N down closes, last day's true range larger", "Range studies", "Long", Live,
            &["F|\"CLOSE LESS THAN PRIOR DAY ON LARGER RANGE\" (p.27); N consecutive down closes, the last on a larger true range (p.28-29)", TR, NEXT_OPEN, EXIT45],
            RANGE_N, claim("695", "", "$121 ($106,695)", "", "S&P (window not printed)")),
        sd!("lwmdc_up_larger", "Buy after N up closes, last day's true range larger", "Range studies", "Long", Live,
            &["F|\"CLOSE GREATER THAN PRIOR DAY ON LARGER RANGE\" (p.30); 2 up closes (p.30)", TR, NEXT_OPEN, EXIT45],
            RANGE_N, claim("745", "", "-$157 (-$116,600)", "", "S&P (window not printed)")),
        sd!("lwmdc_up_smaller", "Buy after N up closes, last day's true range smaller", "Range studies", "Long", Live,
            &["F|Up close on a smaller range (p.30; the printed heading repeats 'CLOSE LESS THAN', the text says \"The best buy comes on an up day with a smaller range\")", TR, NEXT_OPEN, EXIT45],
            RANGE_N, claim("893", "", "$206 ($183,853)", "", "S&P (window not printed)")),
        sd!("lwmdc_up_sell_smaller", "Sell after 2 up closes, last range smaller", "Range studies", "Short", Live,
            &["F|\"in test of 2 up closes with the last coming on a smaller range and then selling the next open, some $20,515 was lost\" (p.31)", TR, "E|Sell the next open", EXIT45],
            "p.31, no trade count printed.", claim("", "", "-$20,515 total", "", "S&P (window not printed)")),
        sd!("lwmdc_up_sell_larger", "Sell after 2 up closes, last range larger", "Range studies", "Short", Live,
            &["F|\"Selling if the range had been a larger range made $5,108\" (p.31)", TR, "E|Sell the next open", EXIT45],
            "p.31, no trade count printed.", claim("", "", "$5,108 total", "", "S&P (window not printed)")),
        sd!("lwmdc_2down", "Buy after 2 down closes (gap and inside-day filters)", "Range studies", "Long", Live,
            &["F|\"we will buy after 2 down closes. That's all we are looking for\" (p.32)",
              "F|p.gap: 1 = h.1 < l.2 (67 trades, -$77,625); 2 = h.1 < c.2 (161 trades, -$60,220); 3 = h.1 > l.2 (598 trades, $80,791, $145) (p.32)",
              "F|p.inside: 1 = today inside (68 trades, $12,028); 2 = yesterday inside (161 trades, $54,548) (p.33); inside = high and low within the prior TRUE high/low",
              NEXT_OPEN, EXIT45],
            "Defaults = the plain 2-down-close test (607 trades, $75,098, $124). S&P, window not printed.",
            claim("607", "", "$124 ($75,098)", "", "S&P (window not printed)")),
        sd!("lwmdc_zone", "Day pattern x opening zone, buy the open", "Opening zones", "Long", Live,
            &["F|p.pattern: 1 up range up close; 2 up range down close; 3 down range up close; 4 down range down close; 5 = 4 with close > prior low; 6 = 4 with close < prior low (naked close) (p.34-36). Up range = higher high and higher low; down range = lower high and lower low",
              ZONES, "E|\"does it matter where it opens if I simply buy on the opening?\" (p.34)", "X|\"Here are the results from the same testing as above\" (p.35): Read: the p.27 exit, $4,500 stop and bailout"],
            "Tables p.34-36 (24 pattern/zone cells; verify_lwmdc.py runs all). Default pattern 1, zone 2 (578 trades, $123). The exact equality cases (open = high/close/low) belong to no zone. SPX opens before ~1993 equal the prior close, so use SPY or post-1993 SPX.",
            claim("578", "", "$123 ($71,190)", "", "S&P (window not printed)")),
        // ---- Outside days (p.72-74), day trades
        sd!("lwmdc_od_up_oc", "After an up-close outside day buy the open, exit the close", "Outside days", "Long", Live,
            &["F|Outside day: higher high and lower low than the prior day; up close = close above the prior close (p.72)", "E|\"bought the next day on the open\"", DT],
            "p.72: since 1982, 624 outside days; book results are after $50 commission.", claim("269", "", "-$195", "same day", "1982- (S&P)")),
        sd!("lwmdc_od_down_oc", "After a down-close outside day buy the open, exit the close", "Outside days", "Long", Live,
            &["F|Outside day with a down close (p.72)", "E|Buy the next open", DT], "p.72-73, after $50 commission.", claim("352", "", "-$72", "same day", "1982- (S&P)")),
        sd!("lwmdc_nonod_up_oc", "After an up day (not outside) buy the open, exit the close", "Outside days", "Long", Live,
            &["F|\"if you bought on the opening following all up days (that were not OD)\" (p.72)", "E|Buy the next open", DT], "p.72, after $50 commission.", claim("2,625", "", "$15", "same day", "1982- (S&P)")),
        sd!("lwmdc_nonod_down_oc", "After a down day (not outside) buy the open, exit the close", "Outside days", "Long", Live,
            &["F|\"Same scenario but with a down close\" (p.72)", "E|Buy the next open", DT], "p.72, after $50 commission.", claim("2,251", "", "-$62", "same day", "1982- (S&P)")),
        sd!("lwmdc_od_oops_buy", "Oops! buy at the low of a down-close outside day", "Outside days", "Long", Live,
            &["F|Down-close outside day; next day opens below its low (p.73)", "E|\"we will buy at the low of the OD if the market opens below the low the next day\" (stop)", DT],
            "p.73: \"loses a lot, $38,463 or $855 a trade\" (45 trades).", claim("45", "", "-$855 (-$38,463)", "same day", "1982- (S&P)")),
        sd!("lwmdc_od_oops_sell", "Sell the rally back to the low of a down-close outside day", "Outside days", "Short", Live,
            &["F|Down-close outside day; next day opens below its low (p.73)", "E|\"Instead of taking the OOPS! Buy if we sell should prices rally back to the OD low\" (p.73): sell at the OD low when the day trades back up to it", DT],
            "p.73: \"we make $34,413 on 45 trades with ... $765 per trade\".", claim("45", "", "$765 ($34,413)", "same day", "1982- (S&P)")),
        sd!("lwmdc_od_high_buy", "Down-close outside day, buy at its high", "Outside days", "Long", Live,
            &["F|\"an OD with a down close that opens less than the high of the OD\" (p.73)", "E|\"we then buy at the high of the OD\" (buy stop)", "X|\"keep in mind we buy on the stop and exit moc\" (p.73)"],
            "p.73: 63 trades, 65%, $332, drawdown $1,700.", claim("63", "65%", "$332", "same day", "1982- (S&P)")),
        sd!("lwmdc_od_prior_high_buy", "Down-close outside day, buy at the high of the day before it", "Outside days", "Long", Live,
            &["F|Down-close OD, next open below the OD high (p.73)", "E|\"we will buy at the high of the prior day\" = the day before the OD (buy stop)", "X|Exit on the close (moc)"],
            "p.73-74: 83 trades, $35,115, $423, over 67% winners.", claim("83", "67%", "$423 ($35,115)", "same day", "1982- (S&P)")),
        sd!("lwmdc_open_up_oc", "S&P opens above the prior close: buy the open, exit the close", "Opening direction", "Long", Live,
            &["F|\"829 times the S&P opened higher than the prior days close. Exit moc on these days would have lost $-88,330 or -107 a trade\" (p.70)", "E|Buy the open", DT],
            "p.70, \"the last 6 and 1/4 years\" (to 2004), after $50 per trade.", claim("829", "", "-$107 (-$88,330)", "same day", "1998-2004")),
        sd!("lwmdc_open_down_oc", "S&P opens below the prior close: buy the open, exit the close", "Opening direction", "Long", Live,
            &["F|\"When the S&P opened lower there were 770 trades losing $-28,275 or -37 a trade\" (p.70)", "E|Buy the open", DT],
            "p.70, after $50 per trade.", claim("770", "", "-$37 (-$28,275)", "same day", "1998-2004")),
        // ---- Month and holiday trades (p.64, 69, 176)
        sd!("lwmdc_fdom_oc", "Buy the open of the first trading day of every month, exit the close", "Trade day of month", "Long", Live,
            &["E|\"BUYING ON THE OPEN/EXIT ON THE CLOSE FIRST DAY OF EVERY MONTH\" (p.64)", "X|Exit on the close of the same day"],
            "p.64 summary: 270 trades, $97,138, $360 average, 12 trades a year (S&P, so about 1982-2004).", claim("270", "", "$360 ($97,138)", "same day", "about 1982-2004")),
        sd!("lwmdc_fdom_month", "Buy the first trading day of a given month, bailout", "Trade day of month", "Long", Live,
            &["E|\"buying on the open of the First Trading Day of the Month ... The best of the best are shown using a $3,500 stop and first profitable open for the exit\" (p.69)",
              "F|p.month: the table lists January (16 trades, 87%, $905), March (17, 94%, $547), June (15, 86%, $765), July (17, 100%, $652), August (17, 94%, $594), December (17, 100%, $961)",
              "X|$3,500 stop = 14 points from the day after entry; bailout"],
            "p.69; default January (the table's first row). Not the same as lwlts_month_day1 ($1,500 stop, all months).",
            claim("16", "87%", "$905 (January)", "", "about 1982-1998")),
        sd!("lwmdc_thanksgiving", "S&P Thanksgiving trade", "Holidays", "Long", Live,
            &["E|\"The best rule is to buy on the opening of the day before the holiday\" (p.176)",
              "X|\"we will use the same rules as used in the MDC system for trading this market\": \"BAIL OUT AND 3,500 STOP\" (p.75): bailout and a $3,500 stop (14 points) from the day after entry"],
            "p.176-177: 22 trades, $20,785, \"1987 was the only losing year\".", claim("22", "", "$945 ($20,785)", "", "about 1982-2004")),
        // ---- Needs data / not testable
        sd!("lwmdc_blast_off_wto", "Blast Off! indicator and Williams Trade Oscillator (\"Blue Line\") on tick bars", "Globex day trading", "Long/Short",
            NeedsData("Tick bars (400-900 ticks per bar, p.8) are not in the vault, and the WTO formula is withheld (\"The exact formula will not be given\", p.11)."),
            &["F|Blast Off! = MovingAvg(Abs(Close-Open),1) / MovingAvg(TrueHigh-TrueLow,1) * 100 (p.10)", "E|Index crosses zero: buy one tick above the bar's high / sell one tick below its low (p.10-11)", "X|Stop at the prior bar's high/low, then the 2-bar extreme (p.14); 10-tick targets 'up to you' (p.13)"], ""),
        sd!("lwmdc_bond_tdom20", "T-Bonds: buy after trading day 20 at the open + 30% of its range", "Bonds", "Long", Live,
            &["E|\"buying if TDOM is 20, at 30% of that days range added to the next days opening\" (Million Dollar Challenge p.46): a buy stop on the next day at its open + 0.3 x the TDOM 20 bar's range; TDOM by decision 186",
              "F|\"These results exclude March\" (p.46): no trade when TDOM 20 falls in March (excluding October too is an aside: not applied)",
              "X|\"Use a $1,500 stop and exit after two days in the trade\" (p.46): 1.5 points from the day after entry (the manual's code); unstated in the manual: whether 'exit after two days' is a time exit or the delayed bailout; vault reading: the first profitable opening from the 2nd bar after entry (the printout's winners average 4 bars, so not a fixed 2-day exit)"],
            "Printout p.46 (BONDS BEST TDOMS MONTH, DAY T-BONDS 10/17/88-09/30/99, $45 commission): 41 trades, 87%, $30,373.75, average $740.82. R4 #331: 6 of its &ZB trades fall in the 1999-12..2000-10 months whose Norgate opens sit at the previous close. Adapted: 1 unstated detail (R4 #297). Runs on the Norgate T-bond continuous contract only (lane F1D, R4 #293), gold = the Norgate gold contract as Data2 (own bars, carried to the bond dates; refused when gold is not loaded). Signals and points on the back-adjusted series, % per trade on the unadjusted entry fill price. The manual's Genesis code arms the dollar stop from the day after entry and its bailout is the first profitable opening (module header).",
            claim("41", "87%", "$740.82 (after $45)", "", "10/17/88-09/30/99")),
        sd!("lwmdc_bond_gold30", "T-Bonds: buy the open when gold's 30-day average falls (not Wednesday)", "Bonds", "Long", Live,
            &["F|\"buying any day but Wednesday if the 30-day average of gold was less than the previous 30-day average\" (Million Dollar Challenge p.47): gold's 30-bar average of closes (own bars) below its previous value on the signal day; the entry day is not a Wednesday", "E|\"buys on the open\" (p.47)", "X|Unstated in the manual: the exit; vault reading: the manual's bailout (first profitable opening, p.52-53); no stop is stated, so none is used"],
            "Text p.47: 1989 through 1999, 421 trades, 77% profitable, $105 average, $44,336, drawdown $14,568. Adapted: 1 unstated detail (R4 #297). Runs on the Norgate T-bond continuous contract only (lane F1D, R4 #293), gold = the Norgate gold contract as Data2 (own bars, carried to the bond dates; refused when gold is not loaded). Signals and points on the back-adjusted series, % per trade on the unadjusted entry fill price. The manual's Genesis code arms the dollar stop from the day after entry and its bailout is the first profitable opening (module header).",
            claim("421", "77%", "$105", "", "1989-1999")),
        sd!("lwmdc_bond_gold30_vb", "T-Bonds: gold 30-day average falling, down close, buy 20% above the open", "Bonds", "Long", Live,
            &["F|\"buying any day but Wednesday if the 30-day average of gold was less than the previous 30-day average\" (Million Dollar Challenge p.47): gold's 30-bar average of closes (own bars) below its previous value on the signal day; the entry day is not a Wednesday", "F|\"and today was a down close\" (p.47)", "E|\"required entry take place only if price rallies 20% of the previous days range above the next days opening\" (p.47): a buy stop", "X|Unstated in the manual: the exit; vault reading: the manual's bailout (first profitable opening, p.52-53); no stop is stated, so none is used"],
            "Text p.47: 80% accuracy, $165 average, $63,073 (about 382 trades). Adapted: 1 unstated detail (R4 #297). Runs on the Norgate T-bond continuous contract only (lane F1D, R4 #293), gold = the Norgate gold contract as Data2 (own bars, carried to the bond dates; refused when gold is not loaded). Signals and points on the back-adjusted series, % per trade on the unadjusted entry fill price. The manual's Genesis code arms the dollar stop from the day after entry and its bailout is the first profitable opening (module header).",
            claim("about 382 ($63,073 / $165)", "80%", "$165", "", "1989-1999")),
        sd!("lwmdc_bond_gold30_vb_nr", "T-Bonds: gold 30-day average falling, down close, small range, buy 20% above the open", "Bonds", "Long", Live,
            &["F|\"buying any day but Wednesday if the 30-day average of gold was less than the previous 30-day average\" (Million Dollar Challenge p.47): gold's 30-bar average of closes (own bars) below its previous value on the signal day; the entry day is not a Wednesday", "F|\"and today was a down close\" (p.47)", "F|\"a requirement that today's range be less than the average range of the last 5 days\" (p.47). Unstated in the manual: whether the 5 days include today; vault reading: they do", "E|A buy stop at the next open + 20% of today's range (p.47)", "X|Unstated in the manual: the exit; vault reading: the manual's bailout (first profitable opening, p.52-53); no stop is stated, so none is used"],
            "Text p.47: 183 trades, $245 average, $44,952, drawdown $7,627. Adapted: 2 unstated details (R4 #297). Runs on the Norgate T-bond continuous contract only (lane F1D, R4 #293), gold = the Norgate gold contract as Data2 (own bars, carried to the bond dates; refused when gold is not loaded). Signals and points on the back-adjusted series, % per trade on the unadjusted entry fill price. The manual's Genesis code arms the dollar stop from the day after entry and its bailout is the first profitable opening (module header).",
            claim("183", "", "$245", "", "1989-1999")),
        sd!("lwmdc_bond_rules", "Bond short-term rules (TDOM by month with Gold, JAWS of death, bond trailer, best first days, CRB filters, MDC bond system)", "Bonds", "Long/Short", NotTestable("Split (lane F1D, R4 #293): the complete T-bond rules are lwmdc_bond_tdom20 and lwmdc_bond_gold30 / _vb / _vb_nr on the Norgate T-bond contract. Not coded: the combined TDOM/month/gold system (p.46) leaves more than two details unstated (alternative lookbacks '6, 9 or 28' and '14, 16 or 22 days', an exit that must be decoded from the manual's Genesis bailout, no stop although its printout's largest loss is $1,420, and how the buy and sell sides interact; R4 #297 (5), verifier question filed); the CRB-filtered studies need the CRB index, which the vault does not hold (no CRB series in the Norgate set or extra data); the best-first-trading-day table prints no exit; the 'A NEW MDC BONDS' system lists the CRB index as a data stream, has an active rule on the COT commercials index ('mdc 2003-5 cot'; no bond COT series held), and its rule text lost operators in the OCR."),
            &["E|e.g. TDOM 8 or 17, June/July/October/November, Gold below 6, 9 or 28 days ago, buy the next open (p.46)"], "Printouts p.46-61."),
        sd!("lwmdc_sp_bond_rules", "S&P rules using bonds: bond opening/trend studies, JAWS of death S&P, MDC 2004 S&P system, best month/TDOM with bonds, trade no one wants, lazy day trader", "S&P · Bond relationships", "Long/Short", NeedsData(BONDS),
            &["F|e.g. \"IF Close < Close.1 And Close.1 < Close.2 And MovingAvg(Bonds,6) > MovingAvg(Bonds,6).3 ...\" (p.39)", "X|MDC 2004 S&P system: bailout and $3,500 stop (p.75)"],
            "The combined systems also contain rules whose OCR text lost operators (p.75-92), so they could not be coded exactly even with bond data."),
        sd!("lwmdc_30min_brk", "First 30-minute bar breakout: buy Mon/Wed, sell Tue", "Intraday", "Long/Short", Live,
            &["E|Mon and Wed: buy stop one tick above the high of the first 30-minute bar. Tue: sell stop one tick below its low (p.110)",
              "X|Target: longs the bar's high + 55% of its range; shorts the bar's low - 100% of its range (p.110)",
              "X|Stop: $3,750 an S&P contract, taken as 1.07% of the entry price (15 points at the 1999-2000 level); otherwise out at the session close"],
            "Million Dollar Challenge manual p.110; printed 27 Jan 1999 - 14 Mar 2000: Mon 37 trades 86% $12,060; Wed 51, 86%, $16,730; Tue shorts 58, 64%, $69,615. Adaptations: SPY 1-minute bars for the S&P future; one tick = $0.01; a bar with missing minutes is not used. Unstated, 3 counted: (1) the dollar stop taken as a percent of price; (2) out at the close when neither stop nor target is reached; (3) the entry order is good to the close. Far worse than printed on SPY 2000-2025: the trades lose overall, against 64-86% winners and large profits in the manual's 1999-2000 window. Our reading where the page is silent: a target touched in the entry minute is not counted (the order inside that minute is unknown); minutes outside the day's daily low..high are left out (R4 #361); on an NYSE early close the session ends at 13:00 New York."),
        sd!("lwmdc_3steps", "First three steps up (15-minute bars)", "Intraday", "Long", Live,
            &["F|The first three 15-minute bars of the day each close above their open",
              "E|Then buy stop at the higher high of the last two completed 15-minute bars, moved as each bar completes (p.111)",
              "X|Stop $3,500 a contract, taken as 1.0% of the entry price; otherwise market on close"],
            "Million Dollar Challenge manual p.111; printed by year: 1996 17 trades $7,047; 1997 27, $8,960; 1998 21, $16,005; 1999-2000 35, $9,600. Adaptations: SPY 1-minute bars; a bar with missing minutes is not used. Unstated, 2 counted: (1) the dollar stop taken as a percent of price; (2) the entry order is good to the close. Far weaker on SPY 2000-2025 than the manual's yearly profits. Our reading where the page is silent: minutes outside the day's daily low..high are left out (R4 #361); on an NYSE early close the session ends at 13:00 New York."),
        sd!("lwmdc_noon", "The noon balloon: buy after the 11:30 PST half-hour bar", "Intraday", "Long", Live,
            &["F|At 11:30 Pacific (14:30 New York): the 11:00 and 11:30 half-hour closes are each below the close before (not Thursdays), or the last three half-hour closes are all down, or all up (p.112-113)",
              "E|Buy stop at the high of the 11:30 bar, good to the close",
              "X|Stop $3,500 a contract, taken as 1.0% of the entry price; otherwise market on close"],
            "Million Dollar Challenge manual p.111-113; printed 1998-2000: two down closes 84 trades $30,195, three down 45 trades $19,300, three up $13,915 / $14,370 (almost $65,000 in all). Adaptations: SPY 1-minute bars; one tick = $0.01 where used; a bar with missing minutes is not used. Unstated, 4 counted: (1) the dollar stop taken as a percent of price; (2) the entry order is good to the close; (3) after three up closes the stop entry rather than the printed alternative 'next bar open' (p.up_entry = 1); (4) Thursdays: the text (three closes are traded) is followed, not the p.113 table's 'NO'. Far weaker on SPY 2000-2025 than the printed 1998-2000 results. Our reading where the page is silent: minutes outside the day's daily low..high are left out (R4 #361); on an NYSE early close the session ends at 13:00 New York."),
        sd!("lwmdc_intraday", "Intraday S&P: first trade of the day (4-minute bars), end-of-day trader, thirty something, triple trend", "Intraday", "Long/Short",
            NeedsData("The end-of-day trader and 'thirty something' need 15- / 30-minute T-bond bars, which the vault does not hold; the April-2004 15-minute system and the Lazy Day Trader (p.117-135) also use T-bond bars. Not data: the triple trend system prints no results (p.126-129); the 4-minute first trade prints results (p.109) but its rules page (printed p.108) is missing from the scan."), &[], ""),
        sd!("lwmdc_best_tdom_months", "Best S&P buy/sell TDOMs by month (BEST SP DAYTRADER)", "Trade day of month", "Long/Short",
            NotTestable("The tables (p.63-66) list a TDOM per month with results, but the entry order and the exit are not stated (the printout is 'BEST SP DAYTRADER')."), &[], ""),
        sd!("lwmdc_rnr", "R 'n R system (21-day RSI trend, 4-day %R, Oops! entries)", "Systems", "Long/Short",
            NotTestable("The dollar stop amount is not given and the exits are a list ('$ STOP LOSS---FIRST PROFITABLE OPENING, %R GOING TO OVERBOUGHT/SOLD, TRAIL A STOP...', p.102) without an order of use; the %R buy/sell zones are not given numerically."), &[], ""),
        sd!("lwmdc_other", "DAX studies, soybean/gold Oops!, Sequential, specialist trap, full moon, Fibonacci and round-number studies", "Other", "Long/Short",
            NotTestable("DAX futures and soybean/gold data are not in the vault; Sequential (p.161) has no exit; the specialist trap is chart judgement ('a strong down trend'); the full-moon pages (p.178-182) are unreadable OCR; Fibonacci and stop-placement pages are studies, not trading rules."), &[], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = |a, b, c| Some((a, b, c));
    match id {
        "lwmdc_30min_brk" => f("lwmdc_30min_brk", "First 30-minute bar breakout", "First 30-minute bar breakout"),
        "lwmdc_3steps" => f("lwmdc_3steps", "Three steps up", "Three steps up"),
        "lwmdc_noon" => f("lwmdc_noon", "Noon balloon", "Noon balloon"),
        "lwmdc_down_smaller" => f("lwmdc_range", "Range studies", "Down closes, smaller range"),
        "lwmdc_down_larger" => f("lwmdc_range", "Range studies", "Down closes, larger range"),
        "lwmdc_up_larger" => f("lwmdc_range", "Range studies", "Up closes, larger range"),
        "lwmdc_up_smaller" => f("lwmdc_range", "Range studies", "Up closes, smaller range"),
        "lwmdc_up_sell_smaller" => f("lwmdc_range", "Range studies", "Sell 2 up closes, smaller"),
        "lwmdc_up_sell_larger" => f("lwmdc_range", "Range studies", "Sell 2 up closes, larger"),
        "lwmdc_2down" => f("lwmdc_range", "Range studies", "2 down closes, gaps / inside days"),
        "lwmdc_zone" => f("lwmdc_zone", "Opening zones", "Pattern x zone"),
        "lwmdc_od_up_oc" | "lwmdc_od_down_oc" | "lwmdc_nonod_up_oc" | "lwmdc_nonod_down_oc" => f("lwmdc_od", "Outside days", "Open to close"),
        "lwmdc_od_oops_buy" | "lwmdc_od_oops_sell" => f("lwmdc_od", "Outside days", "Oops! at the OD low"),
        "lwmdc_od_high_buy" | "lwmdc_od_prior_high_buy" => f("lwmdc_od", "Outside days", "Buy stop above"),
        "lwmdc_open_up_oc" => f("lwmdc_open", "Opening direction", "Opens up"),
        "lwmdc_open_down_oc" => f("lwmdc_open", "Opening direction", "Opens down"),
        "lwmdc_fdom_oc" => f("lwmdc_fdom", "First trading day of the month", "Open to close"),
        "lwmdc_fdom_month" => f("lwmdc_fdom", "First trading day of the month", "Best months, bailout"),
        "lwmdc_best_tdom_months" => f("lwmdc_fdom", "First trading day of the month", "Best TDOMs (not testable)"),
        "lwmdc_thanksgiving" => f("lwmdc_holiday", "Holiday trades", "Thanksgiving"),
        "lwmdc_blast_off_wto" | "lwmdc_intraday" => f("lwmdc_intraday", "Day trading", "Needs intraday data"),
        "lwmdc_bond_tdom20" => f("lwmdc_bond_tdom20", "T-Bond TDOM 20 breakout", "Open + 30% of the TDOM 20 range"),
        "lwmdc_bond_gold30" => f("lwmdc_bond_gold30", "T-Bond buys with gold falling", "Buy the open"),
        "lwmdc_bond_gold30_vb" => f("lwmdc_bond_gold30", "T-Bond buys with gold falling", "Down close, 20% breakout"),
        "lwmdc_bond_gold30_vb_nr" => f("lwmdc_bond_gold30", "T-Bond buys with gold falling", "Down close, small range, 20% breakout"),
        "lwmdc_bond_rules" | "lwmdc_sp_bond_rules" => f("lwmdc_bonds", "Bond relationships", "Needs bond data"),
        "lwmdc_rnr" | "lwmdc_other" => f("lwmdc_other", "Other", "Not testable"),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let pt = || p("pt_usd", "Dollars per index point (book: S&P $250)", 250.0, 50.0, 2500.0, 50.0);
    let stop = |d: f64| p("stop_usd", "Dollar stop (book $)", d, 0.0, 9000.0, 250.0);
    let day0 = || p("stop_day0", "Stop armed on the entry day (1) or from the next day (0, the book's code)", 0.0, 0.0, 1.0, 1.0);
    let n = |d: f64| p("n", "Consecutive closes", d, 1.0, 6.0, 1.0);
    let zb = || p("pt_usd", "Dollars per point (T-bond contract: $1,000)", 1000.0, 100.0, 5000.0, 100.0);
    match id {
        "lwmdc_30min_brk" => return Some(vec![p("stop_pct", "Stop, percent of entry (book $3,750)", 1.07, 0.1, 10.0, 0.01),
            p("short_tgt", "Short target, percent of the first bar's range below its low (book 100, or 215)", 100.0, 25.0, 300.0, 5.0)]),
        "lwmdc_3steps" => return Some(vec![p("stop_pct", "Stop, percent of entry (book $3,500)", 1.0, 0.1, 10.0, 0.01)]),
        "lwmdc_noon" => return Some(vec![p("stop_pct", "Stop, percent of entry (book $3,500)", 1.0, 0.1, 10.0, 0.01),
            p("up_entry", "After three up closes: 0 buy stop at the bar's high, 1 next bar's open", 0.0, 0.0, 1.0, 1.0)]),
        "lwmdc_bond_tdom20" => return Some(vec![stop(1500.0), day0(), zb()]),
        "lwmdc_bond_gold30" | "lwmdc_bond_gold30_vb" | "lwmdc_bond_gold30_vb_nr" => return Some(vec![zb()]),
        _ => {}
    }
    Some(match id {
        "lwmdc_down_smaller" | "lwmdc_down_larger" | "lwmdc_up_larger" | "lwmdc_up_smaller" => vec![n(1.0), stop(4500.0), day0(), pt()],
        "lwmdc_up_sell_smaller" | "lwmdc_up_sell_larger" => vec![n(2.0), stop(4500.0), day0(), pt()],
        "lwmdc_2down" => vec![p("gap", "Gap filter: 0 none, 1 h.1<l.2, 2 h.1<c.2, 3 h.1>l.2", 0.0, 0.0, 3.0, 1.0),
            p("inside", "Inside-day filter: 0 none, 1 today inside, 2 yesterday inside", 0.0, 0.0, 2.0, 1.0), stop(4500.0), day0(), pt()],
        "lwmdc_zone" => vec![p("pattern", "1 UR up, 2 UR down, 3 DR up, 4 DR down, 5 DR down above prior low, 6 DR down naked", 1.0, 1.0, 6.0, 1.0),
            p("zone", "Opening zone 1-4", 2.0, 1.0, 4.0, 1.0), stop(4500.0), day0(), pt()],
        "lwmdc_od_up_oc" | "lwmdc_od_down_oc" | "lwmdc_nonod_up_oc" | "lwmdc_nonod_down_oc" | "lwmdc_od_oops_buy" | "lwmdc_od_oops_sell"
        | "lwmdc_od_high_buy" | "lwmdc_od_prior_high_buy" | "lwmdc_open_up_oc" | "lwmdc_open_down_oc" | "lwmdc_fdom_oc" => vec![],
        "lwmdc_fdom_month" => vec![p("month", "Month (1-12; the table lists 1, 3, 6, 7, 8, 12)", 1.0, 1.0, 12.0, 1.0), stop(3500.0), day0(), pt()],
        "lwmdc_thanksgiving" => vec![p("td_before", "Trading days before Thanksgiving (book 1 = the day before)", 1.0, 1.0, 10.0, 1.0), stop(3500.0), day0(), pt()],
        _ => return None,
    })
}

/// p.110-113 day trades on SPY / SPX 1-minute bars (New York time = book Pacific + 3h). One trade a day, out by the close.
/// In one minute the stop is taken before the target; a target in the entry minute is not counted. Bar stamps = bar end time.
fn intraday(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    use crate::intraday::{fill_px, touched, Level};
    let n = if id == "lwmdc_3steps" { 15 } else { 30 };
    let stop = g("stop_pct") / 100.0;
    let mut out = vec![];
    for i in from..=to {
        let Some((open, _, m, b)) = crate::intraday_ep::day_bars(x, i, n) else { continue };
        let wd = crate::books::lwlts::dow(&x.r[i].date);
        // bar k starts at open + k*n: the bars are addressed by clock time so a missing bar makes no trade
        // a bar with missing minutes is not used
        let full = |z: &crate::intraday_ep::BarN| z.b - z.a == n as usize;
        let at = |k: u16| b.iter().find(|z| z.s == open + k * n && full(z));
        // (direction, first minute the order works, entry level or None for the market, target)
        let order: Option<(f64, u16, Option<f64>, Option<f64>)> = match id {
            "lwmdc_30min_brk" => at(0).and_then(|f| match wd {
                1 | 3 => Some((1.0, f.e, Some(f.h + 0.01), Some(f.h + 0.55 * (f.h - f.l)))),
                2 => Some((-1.0, f.e, Some(f.l - 0.01), Some(f.l - g("short_tgt") / 100.0 * (f.h - f.l)))),
                _ => None,
            }),
            "lwmdc_3steps" => (0..3).all(|k| at(k).is_some_and(|z| z.c > z.o)).then(|| (1.0, open + 3 * n, None, None)),
            _ => match (at(6), at(7), at(8), at(9)) {
                (Some(a), Some(p), Some(q), Some(r)) => {
                    let two = q.c < p.c && r.c < q.c;
                    let three_dn = two && p.c < a.c;
                    let three_up = p.c > a.c && q.c > p.c && r.c > q.c;
                    if three_up && g("up_entry") >= 0.5 { Some((1.0, r.e, None, None)) }
                    else if three_dn || three_up || (two && wd != 4) { Some((1.0, r.e, Some(r.h), None)) }
                    else { None }
                }
                _ => None,
            },
        };
        let Some((dir, start, level, target)) = order else { continue };
        let mut pos: Option<f64> = None;
        let mut done: Option<(f64, &str, (u16, crate::intraday_ep::Fill))> = None;
        let mut e_at = None;
        for z in m.iter().filter(|z| z.m >= start) {
            let fresh = pos.is_none();
            if fresh {
                let lv = if id == "lwmdc_3steps" {
                    // higher high of the last two completed bars
                    let mut done_bars = b.iter().rev().filter(|k| k.e <= z.m);
                    match (done_bars.next(), done_bars.next()) { (Some(u), Some(v)) if full(u) && full(v) && u.s == v.s + n => Some(u.h.max(v.h)), _ => None }
                } else { level };
                let px = match lv {
                    Some(v) => { let l = Level { up: dir > 0.0, px: v }; if !touched(z, l) { continue } fill_px(z, l) }
                    None if id == "lwmdc_noon" => z.o,
                    None => continue,
                };
                pos = Some(px);
                e_at = Some((z.m, crate::intraday_ep::Fill::level(z, px)));
            }
            let px = pos.unwrap();
            let sl = Level { up: dir < 0.0, px: px * (1.0 - dir * stop) };
            if touched(z, sl) { let p = if fresh { sl.px } else { fill_px(z, sl) }; done = Some((p, "stop loss", (z.m, crate::intraday_ep::Fill::level(z, p)))); break; }
            if let Some(t) = target {
                let tl = Level { up: dir > 0.0, px: t };
                // a gap entry already past the target exits at the next minute
                if !fresh && touched(z, tl) { let p = fill_px(z, tl); done = Some((p, "profit target", (z.m, crate::intraday_ep::Fill::level(z, p)))); break; }
            }
        }
        if let (Some(px), Some(last)) = (pos, m.last()) {
            let (xp, why, x_at) = done.unwrap_or((last.c, "end of day", (last.m, crate::intraday_ep::Fill::Close)));
            out.push(crate::intraday::filled(&x.r[i].ticker, crate::intraday::day_trade(dir, i, px, i, xp, why, "stop", false), e_at.unwrap(), x_at));
        }
    }
    out
}

fn tr(x: &Ctx, j: usize) -> f64 { x.h[j].max(x.c[j - 1]) - x.l[j].min(x.c[j - 1]) }

/// Inside day per p.33: high and low within the prior TRUE high and TRUE low.
fn inside(x: &Ctx, j: usize) -> bool { x.h[j] <= x.h[j - 1].max(x.c[j - 2]) && x.l[j] >= x.l[j - 1].min(x.c[j - 2]) }

fn outside(x: &Ctx, j: usize) -> bool { x.h[j] > x.h[j - 1] && x.l[j] < x.l[j - 1] }

/// Day trade with an optional limit sell at `lv` (fills when the day trades up to it, at the open if it opens above).
fn sell_limit_day(x: &Ctx, from: usize, to: usize, lv: impl Fn(usize) -> Option<f64>) -> Vec<Trade> {
    let mut out = vec![];
    for i in from.max(1)..=to {
        if let Some(v) = lv(i) {
            if x.h[i] >= v {
                let px = x.o[i].max(v);
                out.push(Trade { dir: -1.0, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: x.c[i], reason: "time exit on the close".into(),
                    entry_kind: "limit", signal_i: i, open: false, exits: vec![] });
            }
        }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.r.len() { return None; }
    let g = getter(&schema, p);
    if matches!(id, "lwmdc_30min_brk" | "lwmdc_3steps" | "lwmdc_noon") { return Some(intraday(id, x, from, to, &g)); }
    let mut cfg = Cfg::new(g("stop_usd") / g("pt_usd"));
    cfg.day0 = g("stop_day0") == 1.0;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    if id.starts_with("lwmdc_bond_") && id != "lwmdc_bond_rules" {
        // lane F1D (R4 #293): the manual's T-bond rules, only on the Norgate T-bond contract (lwlts::simulate)
        if crate::futures::ctx_market(x).is_none() { return Some(vec![]); }
        let wd = |i: usize| crate::books::lwlts::dow(&x.r[i].date);
        let mut c2 = crate::books::lwlts::Cfg { stop: f64::NAN, stop_s: f64::NAN, stop_rng: f64::NAN, day0: false, target: f64::NAN,
            hold: None, bailout: true, bail_after: 0, reverse: false, order: false };
        use crate::books::lwlts::Ent;
        if id == "lwmdc_bond_tdom20" {
            c2.stop = g("stop_usd") / g("pt_usd"); c2.day0 = g("stop_day0") == 1.0; c2.bail_after = 2;
            let td = crate::books::lwlts::tdm(x);
            return Some(crate::books::lwlts::simulate(x, from, to, &c2, |i| {
                let s = i - 1;
                (td[s] == 20 && &x.r[s].date[5..7] != "03").then(|| Ent::Stop(o[i] + 0.3 * (h[s] - l[s]))).map_or((None, None), |e| (Some(e), None))
            }));
        }
        let Some(rows) = crate::futures::rows("&GC") else { return Some(vec![]) }; // readiness refuses this case (data2_issue)
        let gc = crate::second::align("&GC", x.r, rows);
        let gdn = gc.own(|r| { let m = crate::connors::sma(&r.iter().map(|b| b.close).collect::<Vec<_>>(), 30);
            (0..r.len()).map(|k| (k >= 30 && m[k] < m[k - 1]) as u8 as f64).collect() });
        let (vb, nr) = (id != "lwmdc_bond_gold30", id == "lwmdc_bond_gold30_vb_nr");
        return Some(crate::books::lwlts::simulate(x, from, to, &c2, |i| {
            if i < 6 { return (None, None); }
            let s = i - 1;
            let mut ok = gdn[s] == 1.0 && wd(i) != 3;
            if vb { ok = ok && c[s] < c[s - 1]; }
            if nr { ok = ok && (h[s] - l[s]) < (s - 4..=s).map(|k| h[k] - l[k]).sum::<f64>() / 5.0; }
            if !ok { return (None, None); }
            (Some(if vb { Ent::Stop(o[i] + 0.2 * (h[s] - l[s])) } else { Ent::Open }), None)
        }));
    }
    let none = || vec![];
    let day = |sig: &dyn Fn(usize) -> Vec<(f64, Ord)>| {
        let mut d = Cfg::new(f64::NAN);
        d.hold = Some(0);
        sim(x, from, to, &d, sig)
    };
    let t = match id {
        "lwmdc_down_smaller" | "lwmdc_down_larger" | "lwmdc_up_larger" | "lwmdc_up_smaller" | "lwmdc_up_sell_smaller" | "lwmdc_up_sell_larger" => {
            let n = g("n").max(1.0) as usize;
            let up = id.starts_with("lwmdc_up");
            let larger = id.ends_with("larger");
            let dir = if id.contains("sell") { -1.0 } else { 1.0 };
            cfg.bail = Some(0);
            sim(x, from, to, &cfg, |i| {
                if i < n + 3 { return none(); }
                let s = i - 1;
                let closes = (0..n).all(|k| if up { c[s - k] > c[s - k - 1] } else { c[s - k] < c[s - k - 1] });
                let rng = if larger { tr(x, s) > tr(x, s - 1) } else { tr(x, s) < tr(x, s - 1) };
                if closes && rng { vec![(dir, Ord::Open)] } else { none() }
            })
        }
        "lwmdc_2down" => {
            let (gap, ins) = (g("gap") as i32, g("inside") as i32);
            cfg.bail = Some(0);
            sim(x, from, to, &cfg, |i| {
                if i < 5 { return none(); }
                let s = i - 1;
                let ok = c[s] < c[s - 1] && c[s - 1] < c[s - 2]
                    && match gap { 1 => h[s - 1] < l[s - 2], 2 => h[s - 1] < c[s - 2], 3 => h[s - 1] > l[s - 2], _ => true }
                    && match ins { 1 => inside(x, s), 2 => inside(x, s - 1), _ => true };
                if ok { vec![(1.0, Ord::Open)] } else { none() }
            })
        }
        "lwmdc_zone" => {
            let (pat, zone) = (g("pattern") as i32, g("zone") as i32);
            cfg.bail = Some(0);
            sim(x, from, to, &cfg, |i| {
                if i < 3 { return none(); }
                let s = i - 1;
                let ur = h[s] > h[s - 1] && l[s] > l[s - 1];
                let dr = h[s] < h[s - 1] && l[s] < l[s - 1];
                let upc = c[s] > c[s - 1];
                let dnc = c[s] < c[s - 1];
                let ok = match pat { 1 => ur && upc, 2 => ur && dnc, 3 => dr && upc, 4 => dr && dnc,
                    5 => dr && dnc && c[s] > l[s - 1], _ => dr && dnc && c[s] < l[s - 1] };
                let op = o[i];
                let z = if op > h[s] { 4 } else if op > c[s] && op < h[s] { 3 } else if op > l[s] && op < c[s] { 2 } else if op < l[s] { 1 } else { 0 };
                if ok && z == zone { vec![(1.0, Ord::Open)] } else { none() }
            })
        }
        "lwmdc_od_up_oc" | "lwmdc_od_down_oc" | "lwmdc_nonod_up_oc" | "lwmdc_nonod_down_oc" => {
            let want_od = id.starts_with("lwmdc_od");
            let upc = id.contains("_up_");
            day(&|i| {
                if i < 2 { return none(); }
                let s = i - 1;
                let cl = if upc { c[s] > c[s - 1] } else { c[s] < c[s - 1] };
                if outside(x, s) == want_od && cl { vec![(1.0, Ord::Open)] } else { none() }
            })
        }
        "lwmdc_od_oops_buy" => day(&|i| {
            if i < 2 { return none(); }
            let s = i - 1;
            if outside(x, s) && c[s] < c[s - 1] && o[i] < l[s] { vec![(1.0, Ord::Stop(l[s]))] } else { none() }
        }),
        "lwmdc_od_oops_sell" => sell_limit_day(x, from, to, |i| {
            if i < 2 { return None; }
            let s = i - 1;
            (outside(x, s) && c[s] < c[s - 1] && o[i] < l[s]).then_some(l[s])
        }),
        "lwmdc_od_high_buy" | "lwmdc_od_prior_high_buy" => {
            let prior = id.contains("prior");
            day(&|i| {
                if i < 3 { return none(); }
                let s = i - 1;
                if outside(x, s) && c[s] < c[s - 1] && o[i] < h[s] { vec![(1.0, Ord::Stop(if prior { h[s - 1] } else { h[s] }))] } else { none() }
            })
        }
        "lwmdc_open_up_oc" | "lwmdc_open_down_oc" => {
            let up = id.contains("_up_");
            day(&|i| if i >= 1 && (if up { o[i] > c[i - 1] } else { o[i] < c[i - 1] }) { vec![(1.0, Ord::Open)] } else { none() })
        }
        "lwmdc_fdom_oc" => {
            let td = tdm(x);
            day(&|i| if i >= 1 && td[i] == 1 { vec![(1.0, Ord::Open)] } else { none() })
        }
        "lwmdc_fdom_month" => {
            let td = tdm(x);
            let m = g("month") as u32;
            cfg.bail = Some(0);
            sim(x, from, to, &cfg, |i| {
                let mm: u32 = x.r[i].date[5..7].parse().unwrap_or(0);
                if i >= 1 && td[i] == 1 && mm == m { vec![(1.0, Ord::Open)] } else { none() }
            })
        }
        "lwmdc_thanksgiving" => {
            let k = g("td_before").max(1.0) as i32;
            cfg.bail = Some(0);
            let y0: i32 = x.r[0].date[..4].parse().ok()?;
            let y1: i32 = x.r[x.r.len() - 1].date[..4].parse().ok()?;
            let mut hit = vec![false; x.r.len()];
            for y in y0..=y1 {
                if let Some(j) = td_rel(x, &holiday(Hol::Thanksgiving, y), k) { hit[j] = true; }
            }
            sim(x, from, to, &cfg, |i| if hit[i] && i >= 1 { vec![(1.0, Ord::Open)] } else { none() })
        }
        _ => return None,
    };
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, o: f64, h: f64, l: f64, c: f64) -> Row {
        Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None }
    }
    #[test]
    fn od_prior_high_day_trade() {
        // day 2 is a down-close outside day; day 3 opens below its high and rallies through the high of day 1
        let r = vec![bar("2001-01-02", 100., 101., 99., 100.), bar("2001-01-03", 100., 102., 99., 101.),
            bar("2001-01-04", 101., 103., 98., 99.), bar("2001-01-05", 99.5, 104., 99., 103.5)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("lwmdc_od_prior_high_buy", &x, 1, 3, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_px), (3, 102.0, 103.5));
        let t = run("lwmdc_od_high_buy", &x, 1, 3, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_px), (103.0, 103.5));
    }
}
