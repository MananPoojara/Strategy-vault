//! Thomas Bulkowski, "Chart Patterns: After the Buy" (Wiley 2016; catalogue row D010800; book id `cpab`), ch.1 Big M (PDF pp.20-24, 26, 30, 40): audit report
//! audit-reads/reports/D010800.md. Daily bars of US stocks. Lane K5 (19 Dec 2026, TA category). Four counted choices (R4 #1152): unverified.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cpab";
const ID: &str = "cpab_big_m";

const CT: &str = "cpab_countertrend";
const CTN: &str = "cpab_countertrend_count";
const CT_NOTE: &str = "[1 counted choice (R4 #1142): which stocks; UNVERIFIED] Printed (PDF pp.395-396): wait for the S&P 500 to drop at least 1% close to close, find a stock that closes higher, buy it at the next open (or wait a week and buy if it is still above that close), sell it one year later. No stop. [Ours] one year = 252 sessions, sold at the close; a week = 5 sessions, bought at the open after that check; one position per stock at a time. US stocks held to 2020-09-11 (survivorship).";
const CTN_NOTE: &str = "[2 counted choices (R4 #1142): which stocks; entry timing; UNVERIFIED] Printed (PDF pp.396-397): after the S&P 500 closes down at least 1% and the stock closes up, count the days of the month before on which the index fell and the stock rose; at least two, buy and hold for a year. No stop. [Ours] a month = 21 sessions before the signal day; one year = 252 sessions, sold at the close; bought at the next open; one position per stock at a time. US stocks held to 2020-09-11 (survivorship).";

const NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.20-24, 30, 40, 543): a big M is a steep rise from the launch price to a first peak and two peaks near the same price with a valley between them; the move from the launch price to the valley is at least the drop from the first peak to the valley. Peaks are minor highs at least about a week apart. Short at the open the day after a close below the valley (p.30 step 7, the book also allows an order a penny below the valley), stop a penny above the top, cover at the launch price (the measure rule). Choices: (1) the two peaks within 5 percent (the book gives about 1 percent on average and allows variation); (2) the launch price is the lowest low of the 60 bars before the first peak; (3) the steep rise and the M shape are not objective and are not coded, only the printed height test; (4) the cover order sits at the launch price, the book places it a little above. An open already past the stop or the launch price closes the new trade at that open. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";

const BW: &str = "cpab_big_w";
const BWE: &str = "cpab_big_w_early";
const BWE_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF p.61): draw a down-sloping line from the launch price so that it touches the peak between the two bottoms, and buy when price touches it, before the pattern is confirmed. The order rests at the line from the bar after the second bottom is known (five bars), and fills at the open if the open is already above the line. Choices: (1) the two bottoms within 5 percent; (2) the launch price is the highest high of the 60 bars before the first bottom; (3) the exit is the one of the confirmed big W (stop a penny below the lower bottom, sell at the launch price, pp.50, 53), the page of this entry prints none; (4) the steep fall and the W shape are not coded, only the height test. A bar that reaches both the line and the stop counts the stop. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const W: usize = 5; // bars each side of a minor high: about a week (PDF p.543)
const BACK: usize = 60;
const TOL: f64 = 0.05;
const PENNY: f64 = 0.01;
const BBU: &str = "cpab_broad_bottom_up";
const BBU_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.74, 78-79, 93): a broadening bottom follows a downtrend (trend start = the 20 percent swing, p.528), has higher highs and lower lows between two diverging trendlines and at least five touches, three on one line and two on the other; a close outside a line is the breakout. Touches are minor highs and lows at least about a week apart, taken alternately. Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) the target is the full height, not half. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. Volume is not coded (the book gives it as a tendency). US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BBD: &str = "cpab_broad_bottom_down";
const BBD_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.74, 79-80): a broadening bottom follows a downtrend (trend start = the 20 percent swing, p.528), has higher highs and lower lows between two diverging trendlines and at least five touches, three on one line and two on the other; a close outside a line is the breakout. Touches are minor highs and lows at least about a week apart, taken alternately. Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) no target is printed: cover at the close 252 sessions after the entry. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. Volume is not coded (the book gives it as a tendency). US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BBB: &str = "cpab_broad_bottom_busted";
const BBB_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.73-77): a broadening bottom follows a downtrend (trend start = the 20 percent swing, p.528), has higher highs and lower lows between two diverging trendlines and at least five touches, three on one line and two on the other; a close outside a line is the breakout. Touches are minor highs and lows at least about a week apart, taken alternately. Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) no target is printed: sell at the close 252 sessions after the entry. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. Volume is not coded (the book gives it as a tendency). US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BTB: &str = "cpab_broad_top_busted_down";
const BTB_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.105-108): a broadening top follows an uptrend (trend start = the 20 percent swing, p.528) into two diverging trendlines with at least five touches. Touches are minor highs and lows at least about a week apart, taken alternately. The breakout is read at the trendline: PDF p.105 prints \"above the top or below the bottom of the chart pattern\", p.107 reads \"price had closed above the top trendline\". Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) no target is printed: sell at the close 252 sessions after the entry. The better results with an inbound trend under three months are not coded. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BTU: &str = "cpab_broad_top_up";
const BTU_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.109-111): a broadening top follows an uptrend (trend start = the 20 percent swing, p.528) into two diverging trendlines with at least five touches. Touches are minor highs and lows at least about a week apart, taken alternately. The breakout is read at the trendline: PDF p.105 prints \"above the top or below the bottom of the chart pattern\", p.107 reads \"price had closed above the top trendline\". Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) no overhead resistance is read as: the pattern top is the highest high in the held history; (4) no target is printed: sell at the close 252 sessions after the entry. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BTS: &str = "cpab_broad_top_busted_up";
const BTS_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.114-116): a broadening top follows an uptrend (trend start = the 20 percent swing, p.528) into two diverging trendlines with at least five touches. Touches are minor highs and lows at least about a week apart, taken alternately. The breakout is read at the trendline: PDF p.105 prints \"above the top or below the bottom of the chart pattern\", p.107 reads \"price had closed above the top trendline\". Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) underlying support is not objective: cover at the close 252 sessions after the entry; (4) the test of whether the gain is worth the risk is not coded. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BTD: &str = "cpab_broad_top_down";
const BTD_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.116-117): a broadening top follows an uptrend (trend start = the 20 percent swing, p.528) into two diverging trendlines with at least five touches. Touches are minor highs and lows at least about a week apart, taken alternately. The breakout is read at the trendline: PDF p.105 prints \"above the top or below the bottom of the chart pattern\", p.107 reads \"price had closed above the top trendline\". Choices: (1) each line runs through the first and last touch of its side; (2) the middle touch of the three-touch side lies within 2 percent of its line; (3) support is not objective: cover at the close 252 sessions after the entry; (4) the test of whether the gain is worth the risk is not coded. A found pattern waits for its breakout until a later one replaces it. A breakout inside the five bars that confirm the last touch is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const DBH: &str = "cpab_double_bottom_high";
const DBH_NOTE: &str = "[2 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.139-142): the two bottoms within 10 percent and the rise between them at least 10 percent are the printed figures. Choices: (1) p.142 computes 100 x (all-time high - breakout price) / breakout price and says 'If step 3 gives significantly higher numbers than those two, then consider looking elsewhere' (median 20 percent, average 31 percent); read as at most 31 percent (a setting allows 20), the breakout price being the middle peak and the all-time high the highest earlier price held; (2) no target is printed: sell at the close 252 sessions after the entry. Bottoms and peaks are minor lows and highs at least about a week apart, consecutive; the trend into the first is read by the 20 percent swing (p.528). A breakout inside the five bars that confirm the second is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const DBB: &str = "cpab_busted_double_bottom";
const DBR: &str = "cpab_double_bottom_resistance";
const DBR_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152, R4 #1239); UNVERIFIED] Printed (PDF pp.144-145): a double bottom (two bottoms within 10 percent, rise between them at least 10 percent) after a fall of less than six months; sell with a limit order under overhead resistance; stop a penny below the lower bottom and trail it up. Choices: (1) resistance is the lowest minor high above the breakout price between the trend start and the first bottom (no such high, no trade); (2) the least gain worth trading is a setting, default 0; (3) the stop moves up to a penny below each newer minor low. The limit is 3 cents under resistance, the printed example (19.97 for 20). Entry is the printed alternative, the next open after a close above the middle peak; an open at or above the limit is skipped. A day that reaches both stop and limit counts as the stop. No time exit. Bottoms and peaks are minor lows and highs at least about a week apart; the trend is read by the 20 percent swing (p.528). A breakout inside the five bars that confirm the second bottom is skipped. Table 5.3 (p.145) prints averages for this setup without the sell limit, so they are no comparison for this card. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const DBB_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.146-147): the two bottoms within 10 percent and the rise between them at least 10 percent. Choices: (1) no support level is coded; (2) the test of whether the gain is worth the risk is not coded; (3) no target is printed: cover at the close 252 sessions after the entry. Bottoms and peaks are minor lows and highs at least about a week apart, consecutive; the trend into the first is read by the 20 percent swing (p.528). A breakout inside the five bars that confirm the second is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const DTB: &str = "cpab_busted_double_top";
const DTB_NOTE: &str = "[2 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.166-169): Choices: (1) the two peaks within 5 percent (the book gives no limit, only a tiny average difference); (2) no target is printed: sell at the close 252 sessions after the entry. The book does not require a minimum drop between the peaks, so none is coded. Bottoms and peaks are minor lows and highs at least about a week apart, consecutive; the trend into the first is read by the 20 percent swing (p.528). A breakout inside the five bars that confirm the second is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const HSBA: &str = "cpab_hs_bottom_high";
const HSBA_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.224-227, 241-242): the rules above. Three consecutive minor lows (highs for a top), each at least about a week apart, the middle one beyond both. Choices for the shape: (1) the two shoulders within 5 percent in price; (2) neither side from the head more than twice the other in sessions; (3) the head at least 2 percent beyond the further-reaching shoulder. Also: (4) near the all-time high means it is within 26 percent above the breakout close (the average the book quotes, PDF p.227). A breakout inside the five bars that confirm the right shoulder is skipped. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const HSBY: &str = "cpab_hs_bottom_trend";
const HSBY_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.230-231, 241-242): the rules above. Three consecutive minor lows (highs for a top), each at least about a week apart, the middle one beyond both. Choices for the shape: (1) the two shoulders within 5 percent in price; (2) neither side from the head more than twice the other in sessions; (3) the head at least 2 percent beyond the further-reaching shoulder. Also: the year-earlier test is printed, with 1 percent counted as flat; the measure-rule target is the first of the printed exits. A breakout inside the five bars that confirm the right shoulder is skipped. The book gives the trend into the left shoulder only as usual (tables 9.1 and 10.1), so it is not a condition. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const HSBB: &str = "cpab_busted_hs_bottom";
const HSBB_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.233-234): the rules above. Three consecutive minor lows (highs for a top), each at least about a week apart, the middle one beyond both. Choices for the shape: (1) the two shoulders within 5 percent in price; (2) neither side from the head more than twice the other in sessions; (3) the head at least 2 percent beyond the further-reaching shoulder. Also: (4) no target is printed: cover at the close 252 sessions after the entry. A breakout inside the five bars that confirm the right shoulder is skipped. The book gives the trend into the left shoulder only as usual (tables 9.1 and 10.1), so it is not a condition. The 10 percent limit of a bust is measured with highs, although the busted-pattern text of p.249 (tops) says closing 10% or more. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const HSTB: &str = "cpab_busted_hs_top";
const HSTB_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.251-253): the rules above. Three consecutive minor lows (highs for a top), each at least about a week apart, the middle one beyond both. Choices for the shape: (1) the two shoulders within 5 percent in price; (2) neither side from the head more than twice the other in sessions; (3) the head at least 2 percent beyond the further-reaching shoulder. Also: (4) no target is printed: sell at the close 252 sessions after the entry. A breakout inside the five bars that confirm the right shoulder is skipped. The book gives the trend into the left shoulder only as usual (tables 9.1 and 10.1), so it is not a condition. The 10 percent limit of a bust is measured with lows, although p.249 says 'closing 10% or more' (the setup on p.252 only says price must drop by no more than 10%). US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const HST: &str = "cpab_hs_top";
const HST_NOTE: &str = "[3 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.250-257, 264-265): the rules above. Three consecutive minor lows (highs for a top), each at least about a week apart, the middle one beyond both. Choices for the shape: (1) the two shoulders within 5 percent in price; (2) neither side from the head more than twice the other in sessions; (3) the head at least 2 percent beyond the further-reaching shoulder. Also: the full-height measure rule is printed; its armpit-average form is used. A breakout inside the five bars that confirm the right shoulder is skipped. The book gives the trend into the left shoulder only as usual (tables 9.1 and 10.1), so it is not a condition. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BBM: &str = "cpab_busted_big_m";
const BBM_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.25-26): a big M that confirms (close below the valley), drops less than 10 percent below the valley and then closes above the taller peak has busted; buy at the open the next day, stop a penny below the bottom of the pattern. Choices: (1) the two peaks within 5 percent; (2) the launch price is the lowest low of the 60 bars before the first peak; (3) the steep rise and M shape are not coded, only the height test; (4) no exit is printed: sell at the close 252 sessions after the entry. The bottom of the pattern is read as the valley between the peaks (not the low reached after the breakout). A later confirmed big M replaces the one being watched. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";
const BW_NOTE: &str = "[4 counted unstated choices (#339/#400, #1152); UNVERIFIED] Printed (PDF pp.47-48, 50, 53, 63): a big W is a steep fall from the launch price to two bottoms near the same price; buy at the open the day after a close above the peak between them (p.50 step 7, the book also allows an order a penny above the peak), stop a penny below the lower bottom, sell at the launch price (p.53 step 5). Bottoms are minor lows at least about a week apart. Choices: (1) the two bottoms within 5 percent (the book gives under 2 percent on average and allows variation); (2) the launch price is the highest high of the 60 bars before the first bottom; (3) the steep fall and the W shape are not objective and are not coded, only the height test (launch price above the middle peak by at least the peak's height above the higher bottom; the book says often twice); (4) the stop stays where it was placed (p.53 also suggests trailing it, with no rule). The trend filters of steps 2-5 are not coded. An open already past the stop or the launch price closes the new trade at that open. US stocks only; the held stocks are survivors (#239). The book's own figures are not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    let ct = |id, name, rules: &'static [&'static str], notes| StrategyDef { id, name, group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["SPX_CLOSE"], book: BOOK, rules, notes, claim: None };
    vec![ct(CT, "Bulkowski countertrend stock: buy a stock that rose while the S&P 500 fell 1% or more, hold a year", &[
            "F|\"Wait for the S&P 500 Index to drop at least 1%, close-to-close\" and \"Find a stock that closes higher on the same day\" (PDF p.395)",
            "E|\"Buy the stock at the open the next day. Alternatively, wait a week.\" (PDF p.395)",
            "X|\"Sell it one year later.\" No stop (PDF pp.395-396)"], CT_NOTE),
        ct(CTN, "Bulkowski countertrend count: the same, only after two or more up-on-down-index days in the month before", &[
            "F|\"Wait for the S&P 500 Index to close down at least 1%\", find a stock that closes up, and \"count the number of bullish countertrend moves (the index drops, but the stock rises)\" in the prior month (PDF p.397)",
            "E|\"at least two bullish countertrend moves in the month leading to a 1% or greater drop in the index\" (PDF p.397)",
            "X|\"Buy and hold the stock for a year.\" No stop (PDF p.397)"], CTN_NOTE),
        StrategyDef { id: ID, name: "Bulkowski big M: short after the close below the valley, stop a penny above the pattern, cover at the launch price", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Both peaks should top out near the same price\" (about 1% apart on average); the rise from the launch price to the valley is at least as big as the drop from the first peak to the valley (Table 1.1, Figure 1.6; PDF pp.22-24)",
            "E|\"The stock must confirm the big M by closing below the price of the valley between the two peaks\"; \"Short at the open ... the day after a breakout\" (PDF pp.20, 30)",
            "X|\"Place a stop-loss order a penny above the top of the big M\"; the measure rule uses \"the launch price as a target\" and the cover order sits above it (PDF pp.30, 40)"],
        notes: NOTE, claim: None },
        StrategyDef { id: BW, name: "Bulkowski big W: buy after the close above the middle peak, stop a penny below the pattern, sell at the launch price", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Two valleys bottom out near the same price\" (less than 2% apart on average); the fall from the launch price to the first bottom is \"extensive\" (Table 2.1; PDF p.47)",
            "E|\"The stock must confirm the big W by closing above the price of the peak between the two valleys\"; \"buy at the open the next day\" (PDF p.50)",
            "X|\"Place a stop-loss order a penny below the bottom of the big W\"; \"the stock will rise to the launch price before the trend reverses. Close out your position then\" (PDF pp.50, 53)"],
        notes: BW_NOTE, claim: None },
        StrategyDef { id: HSBA, name: "Bulkowski head-and-shoulders bottom near the all-time high", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A head-and-shoulders bottom that reverses a downtrend of at most six months from an all-time high (PDF pp.226-227)", "E|A close above the neckline, or above the right armpit if the neckline rises; buy at the next open (PDF p.225)", "X|Stop a penny below the head; target by the measure rule (PDF pp.235, 241-242)"],
        notes: HSBA_NOTE, claim: None },
        StrategyDef { id: HSBY, name: "Bulkowski head-and-shoulders bottom after a flat or falling year", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A head-and-shoulders bottom where the price a year before the left shoulder was not below it (PDF p.231)", "E|A close above the neckline, or above the right armpit if the neckline rises; buy at the next open (PDF p.231)", "X|Stop a penny below the head; target by the measure rule (PDF pp.231, 241-242)"],
        notes: HSBY_NOTE, claim: None },
        StrategyDef { id: HSBB, name: "Bulkowski busted head-and-shoulders bottom: short when the breakout fails", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A head-and-shoulders bottom that breaks out and rises no more than 10% (PDF p.234)", "E|A close below the head; short at the next open (PDF p.234)", "X|Stop a penny above the top of the pattern (PDF p.234)"],
        notes: HSBB_NOTE, claim: None },
        StrategyDef { id: HSTB, name: "Bulkowski busted head-and-shoulders top: buy when the breakdown fails", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A head-and-shoulders top that breaks down and drops no more than 10% (PDF pp.251-253)", "E|A close above the head; buy at the next open (PDF p.253)", "X|Stop a penny below the bottom of the pattern (PDF p.253)"],
        notes: HSTB_NOTE, claim: None },
        StrategyDef { id: HST, name: "Bulkowski head-and-shoulders top: short the breakdown", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A head-and-shoulders top (PDF pp.250-251)", "E|A close below the neckline, or below the right armpit if the neckline falls; short at the next open (PDF pp.251, 257)", "X|Stop a penny above the head; target by the measure rule (PDF pp.256, 264-265)"],
        notes: HST_NOTE, claim: None },
        StrategyDef { id: DBH, name: "Bulkowski double bottom near the all-time high: buy the close above the middle peak", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|Two bottoms within 10% after a downtrend, about a 10% rise between them, near the all-time high (PDF pp.139-142)", "E|A close above the middle peak; buy at the next open (PDF p.142)", "X|Stop a penny below the lower bottom; no target is printed (PDF p.142)"],
        notes: DBH_NOTE, claim: None },
        StrategyDef { id: DBR, name: "Bulkowski double bottom under overhead resistance: buy the breakout, sell just below resistance", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|Two bottoms within 10% with about a 10% rise between them, after a fall of less than six months, with resistance overhead (PDF pp.144-145)", "E|A close above the middle peak; buy at the next open (PDF p.144)", "X|Limit sell just under resistance; stop a penny below the lower bottom, trailed under newer minor lows (PDF pp.144-145)"],
        notes: DBR_NOTE, claim: None },
        StrategyDef { id: DBB, name: "Bulkowski busted double bottom: short when the breakout fails and closes below the bottoms", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A confirmed double bottom that rises no more than 10% above its top (PDF p.147)", "E|A close below the lowest valley; short at the next open (PDF p.147)", "X|Stop a penny above the top of the pattern (PDF p.147)"],
        notes: DBB_NOTE, claim: None },
        StrategyDef { id: DTB, name: "Bulkowski busted double top: buy when a failed breakdown closes above the higher peak", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A confirmed double top after an uptrend that drops less than 10% below its bottom (PDF p.169)", "E|A close above the top of the pattern; buy at the next open (PDF p.169)", "X|Stop a penny below the bottom of the pattern (PDF p.169)"],
        notes: DTB_NOTE, claim: None },
        StrategyDef { id: BTB, name: "Bulkowski busted broadening top: buy when a failed breakdown closes above the pattern", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|An uptrend into diverging trendlines, five touches: three on one line and two on the other (PDF p.105)", "E|A downward breakout that drops 10% or less, then a close above the top; buy at the open the next day (PDF pp.106-108)", "X|Stop below the bottom of the pattern; no target is printed (PDF pp.106-108)"],
        notes: BTB_NOTE, claim: None },
        StrategyDef { id: BTU, name: "Bulkowski broadening top: buy the upward breakout to new highs", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|The inbound trend is less than six months long and there is no overhead resistance (PDF p.110)", "E|Buy at the open the day after price closes above the top (PDF p.110)", "X|Stop below the bottom of the pattern; no target is printed (PDF p.110)"],
        notes: BTU_NOTE, claim: None },
        StrategyDef { id: BTS, name: "Bulkowski busted broadening top: short when a failed breakout closes below the pattern", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|An uptrend into a broadening top that breaks out upward (PDF pp.114-115)", "E|Price rises less than 10% and closes below the bottom of the pattern; sell short at the next open (PDF p.115)", "X|Stop a penny above the top; the book looks for underlying support as the target (PDF p.115)"],
        notes: BTS_NOTE, claim: None },
        StrategyDef { id: BTD, name: "Bulkowski broadening top: short the downward breakout", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A broadening top whose inbound trend is less than six months long (PDF p.116)", "E|A close below the bottom trendline; sell short at the next open (PDF pp.116-117)", "X|Stop a penny above the top; the book looks for support as the target (PDF p.117)"],
        notes: BTD_NOTE, claim: None },
        StrategyDef { id: BBU, name: "Bulkowski broadening bottom: buy the upward breakout, target the pattern height", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A downtrend into diverging trendlines, \"at least five trendline touches\" (PDF p.74)", "E|\"A close outside either of the trendlines represents a breakout\": above the top one, buy at the open the next day (PDF pp.74, 78)", "X|Stop a penny below the bottom of the pattern; measure rule, the pattern height above the breakout (PDF pp.78-79, 93)"],
        notes: BBU_NOTE, claim: None },
        StrategyDef { id: BBD, name: "Bulkowski broadening bottom: short the downward breakout", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A downtrend into diverging trendlines, \"at least five trendline touches\" (PDF p.74)", "E|A close below the bottom trendline is the breakout; short at the open the next day (PDF pp.74, 79-80)", "X|Stop a penny above the top of the pattern; no target is printed (PDF pp.79-80)"],
        notes: BBD_NOTE, claim: None },
        StrategyDef { id: BBB, name: "Bulkowski busted broadening bottom: buy when a failed breakdown closes above the pattern", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|A broadening bottom that breaks out downward and \"drops less than 10% after the breakout\" (PDF p.73)", "E|It \"closes above the top of the chart pattern\"; buy at the open the next day (PDF pp.73, 76-77)", "X|Stop a penny below the bottom of the pattern; no target is printed (PDF pp.76-77)"],
        notes: BBB_NOTE, claim: None },
        StrategyDef { id: BBM, name: "Bulkowski busted big M: buy after a failed breakdown closes above the taller peak", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A big M confirmed by a close below the valley, where \"price drops less than 10% below the valley before reversing\" (PDF p.26)",
            "E|\"Price rises and closes above the taller of the two peaks of the big M\"; \"Buy at the open the next day\" (PDF p.26)",
            "X|\"Place a stop-loss order a penny below the bottom of the chart pattern or at a location of your choice\"; no target is printed (PDF p.26)"],
        notes: BBM_NOTE, claim: None },
        StrategyDef { id: BWE, name: "Bulkowski big W early entry: buy at the trendline from the launch price, before the breakout", group: "Bulkowski · Chart Patterns: After the Buy", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Two valleys bottom out near the same price\" (Table 2.1; PDF p.47)",
            "E|\"Draw a down-sloping trendline starting from the launch price\" through the peak between the two bottoms; \"Buy when price either closes above this line or touches it\" (PDF p.61)",
            "X|The big W's own exit: \"a stop-loss order a penny below the bottom of the big W\", sell at the launch price (PDF pp.50, 53)"],
        notes: BWE_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("cpab_big_m", "Bulkowski big M short", "peaks within 5 percent, launch price 60 bars back, cover at the launch price")),
        BW => Some(("cpab_big_w", "Bulkowski big W", "bottoms within 5 percent, launch price 60 bars back, sell at the launch price")),
        BWE => Some(("cpab_big_w", "Bulkowski big W", "early entry at the trendline from the launch price")),
        BBM => Some(("cpab_big_m", "Bulkowski big M", "busted: buy the close above the taller peak, hold 252 sessions")),
        BBU => Some(("cpab_broad_bottom", "Bulkowski broadening bottom", "upward breakout")),
        BBD => Some(("cpab_broad_bottom", "Bulkowski broadening bottom", "downward breakout short")),
        BBB => Some(("cpab_broad_bottom", "Bulkowski broadening bottom", "busted downward breakout")),
        BTB => Some(("cpab_broad_top", "Bulkowski broadening top", "busted downward breakout")),
        BTU => Some(("cpab_broad_top", "Bulkowski broadening top", "upward breakout")),
        BTS => Some(("cpab_broad_top", "Bulkowski broadening top", "busted upward breakout short")),
        BTD => Some(("cpab_broad_top", "Bulkowski broadening top", "downward breakout short")),
        DBH => Some(("cpab_double_bottom", "Bulkowski double bottom", "near the all-time high")),
        DBR => Some(("cpab_double_bottom", "Bulkowski double bottom", "sell below overhead resistance")),
        DBB => Some(("cpab_double_bottom", "Bulkowski double bottom", "busted, short")),
        DTB => Some(("cpab_double_top", "Bulkowski double top", "busted, buy")),
        HSBA => Some(("cpab_hs_bottom", "Bulkowski head-and-shoulders bottom", "near the all-time high")),
        HSBY => Some(("cpab_hs_bottom", "Bulkowski head-and-shoulders bottom", "after a flat or falling year")),
        HSBB => Some(("cpab_hs_bottom", "Bulkowski head-and-shoulders bottom", "busted, short")),
        HSTB => Some(("cpab_hs_top", "Bulkowski head-and-shoulders top", "busted, buy")),
        HST => Some(("cpab_hs_top", "Bulkowski head-and-shoulders top", "short")),
        CT => Some(("cpab_countertrend", "Bulkowski countertrend stock", "buy at the next open, hold 252 sessions")),
        CTN => Some(("cpab_countertrend", "Bulkowski countertrend stock", "two or more countertrend days in the month before")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let both = |min_def| vec![
        p("drop", "S&P 500 fall that starts the setup, % close to close", 1., 0.5, 5., 0.25),
        p("min", "Earlier up-on-down-index days needed in the month before", min_def, 0., 8., 1.),
        p("month", "Sessions counted as the month before", 21., 15., 25., 1.),
        p("wait", "Entry: 0 = next open, 1 = after a week if still above the signal close", 0., 0., 1., 1.),
        p("hold", "Sessions held", 252., 63., 504., 21.),
    ];
    if id == DBH { return Some(vec![p("far", "All-time high at most this far above the breakout price, % (PDF p.142: median 20, average 31)", 31., 20., 31., 11.)]); }
    if [BBU, BBD, BTU, BTD].contains(&id) { return Some(vec![p("target", "Target: 0 = as above, 1 = pattern height added to the highest high, short: taken from the lowest low (Bulkowski, Encyclopedia of Chart Patterns, D012490 PDF pp.35-51, 87-101)", 0., 0., 1., 1.)]); }
    if id == HSBA || id == HSBY { return Some(vec![p("target", "Profit target, % above the entry: 0 = measure rule; 10 = Bulkowski, Visual Guide (D010799 PDF p.215)", 0., 0., 10., 10.)]); }
    match id { CT => Some(both(0.)), CTN => Some(both(2.)), DBR => Some(vec![p("gain", "Least gain from the breakout price to resistance worth trading, %", 0., 0., 50., 1.)]), _ => None }
}

/// Buy a stock that closed up on a day the index fell `drop` percent; sell at the close `hold` bars after the entry.
fn countertrend(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let Some(ix) = x.series("SPX_CLOSE") else { return Some(Vec::new()) }; // no index series: no signal
    let d = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| d.iter().find(|v| v.key == k).map_or(0., |v| v.def));
    let (drop, min, month, wait, hold) = (g("drop") / 100., g("min").round() as usize, g("month").round() as usize, g("wait") >= 0.5, g("hold").round() as usize);
    let c = &x.c;
    let against = |k: usize| ix[k] < ix[k - 1] && c[k] > c[k - 1];
    let mk = |e: usize, a: usize, t: usize, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    let mut out = Vec::new();
    let mut free = from; // first bar on which a new signal may be taken
    for a in from.max(month + 1)..to {
        if a < free || !(ix[a] / ix[a - 1] - 1. <= -drop && c[a] > c[a - 1]) || (a - month..a).filter(|&k| k > 0 && against(k)).count() < min { continue; }
        let e = if wait { if a + 6 > to || c[a + 5] <= c[a] { continue; } a + 6 } else { a + 1 };
        let t = e + hold;
        if t > to { out.push(mk(e, a, to, "open", true)); break; }
        out.push(mk(e, a, t, "one year", false));
        free = t;
    }
    Some(out)
}

/// A minor high at bar m: above the w bars before it, not below the w bars after it.
fn peak_at(h: &[f64], m: usize, w: usize) -> bool { (m - w..m).all(|k| h[k] < h[m]) && (m + 1..=m + w).all(|k| h[k] <= h[m]) }

/// Big M test on peaks a and m at bar t: Some((valley, top, launch)) when the first close below the valley is this one.
fn m_break(h: &[f64], l: &[f64], c: &[f64], a: usize, m: usize, t: usize) -> Option<(f64, f64, f64)> {
    let (ha, hb) = (h[a], h[m]);
    let valley = (a + 1..m).map(|k| l[k]).fold(f64::MAX, f64::min);
    let top = ha.max(hb);
    let launch = (a - BACK..a).map(|k| l[k]).fold(f64::MAX, f64::min);
    let fresh = (m + 1..t).all(|k| c[k] >= valley && c[k] <= top);
    (m - a >= 2 && (ha - hb).abs() / ha.abs().min(hb.abs()) <= TOL && valley - launch >= ha.min(hb) - valley && fresh && c[t] < valley).then_some((valley, top, launch))
}

/// The big M that breaks down, falls less than 10% under the valley and then closes above its taller peak.
fn busted_big_m(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (w, hold) = (W, 252usize);
    let mk = |e: usize, a: usize, t: usize, px: f64, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    let mut peaks: Vec<usize> = Vec::new();
    let mut watch: Option<(f64, f64)> = None; // valley, top of the broken M
    let mut order: Option<(usize, f64)> = None; // busting bar, stop
    let mut pos: Option<(usize, f64, usize)> = None; // entry bar, stop, signal bar
    let mut out = Vec::new();
    for t in from..=to {
        if let Some((a, stop)) = order.take() { pos = Some((t, stop, a)); }
        if let Some((e, stop, a)) = pos {
            if x.l[t] <= stop { out.push(mk(e, a, t, x.o[t].min(stop), "stop", false)); pos = None; }
            else if t == e + hold { out.push(mk(e, a, t, x.c[t], "one year", false)); pos = None; }
        }
        if t >= from + 2 * w && peak_at(&x.h, t - w, w) { peaks.push(t - w); }
        if let Some((valley, top)) = watch {
            if x.l[t] <= valley * 0.9 { watch = None; }
            else if x.c[t] > top { watch = None; if pos.is_none() && t < to { order = Some((t, valley - PENNY)); } }
        }
        if t > from && peaks.len() >= 2 {
            let (a, m) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
            if t > m + w && a > BACK { if let Some((valley, top, _)) = m_break(&x.h, &x.l, &x.c, a, m, t) { watch = (x.l[t] > valley * 0.9).then_some((valley, top)); } }
        }
    }
    if let Some((e, _, a)) = pos { out.push(mk(e, a, to, x.c[to], "open", true)); }
    out
}

/// The trend into bar `s`, going back to the first 20% swing (PDF p.528): (rising, bar where it started).
fn trend(x: &Ctx, s: usize) -> Option<(bool, usize)> {
    let (mut hi, mut lo) = ((x.h[s], s), (x.l[s], s));
    for k in (0..s).rev() {
        if x.h[k] > hi.0 { hi = (x.h[k], k); }
        if x.l[k] < lo.0 { lo = (x.l[k], k); }
        // the trend leads INTO bar s, so s itself is never its start (PDF p.544)
        if x.h[k] >= lo.0 * 1.2 && lo.1 > k && lo.1 < s { return Some((true, lo.1)); }
        if x.l[k] <= hi.0 * 0.8 && hi.1 > k && hi.1 < s { return Some((false, hi.1)); }
    }
    None
}

/// A line through two (bar, price) touches.
type Line = ((usize, f64), (usize, f64));
fn at(l: Line, k: usize) -> f64 { l.0 .1 + (l.1 .1 - l.0 .1) * (k as f64 - l.0 .0 as f64) / (l.1 .0 - l.0 .0) as f64 }

/// Five alternating touches making a megaphone: (top line, bottom line, highest high, lowest low, first bar).
fn broadening(x: &Ctx, pts: &[(usize, bool, f64)]) -> Option<(Line, Line, f64, f64, usize)> {
    let p = pts.get(pts.len().checked_sub(5)?..)?;
    let side = |high: bool| p.iter().filter(|q| q.1 == high).map(|q| (q.0, q.2)).collect::<Vec<_>>();
    let (hs, ls) = (side(true), side(false));
    if !hs.windows(2).all(|w| w[1].1 > w[0].1) || !ls.windows(2).all(|w| w[1].1 < w[0].1) { return None; }
    let (top, bot) = ((hs[0], *hs.last()?), (ls[0], *ls.last()?));
    let (three, line) = if hs.len() == 3 { (&hs, top) } else { (&ls, bot) };
    if (three[1].1 / at(line, three[1].0) - 1.).abs() > 0.02 { return None; }
    Some((top, bot, hs.last()?.1, ls.last()?.1, p[0].0))
}

fn broad(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    // #1173 rows 2308/2314, default off: the encyclopedia's height target on the breakout cards
    let height = p.get("target").copied().unwrap_or(0.) == 1. && [BBU, BBD, BTU, BTD].contains(&id);
    let dir = if id == BBD || id == BTS || id == BTD { -1. } else { 1. };
    let top_card = [BTB, BTU, BTS, BTD].contains(&id);
    let mk = |e: usize, a: usize, t: usize, px: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    let mut pts: Vec<(usize, bool, f64)> = Vec::new();
    let mut shape: Option<(Line, Line, f64, f64, usize)> = None;
    let mut watch: Option<(f64, f64, f64)> = None; // busted: breakout price, pattern top, pattern bottom
    let mut order: Option<(usize, f64, f64)> = None; // signal bar, stop, target
    let mut pos: Option<(usize, f64, f64, usize)> = None; // entry bar, stop, target, signal bar
    let mut out = Vec::new();
    // the inbound trend is under six months old where the pattern starts
    let recent = |first: usize| trend(x, first).map_or(false, |d| first - d.1 < 126);
    for t in from..=to {
        if let Some((a, stop, tgt)) = order.take() { pos = Some((t, stop, tgt, a)); }
        if let Some((e, stop, tgt, a)) = pos {
            let (o, h, l) = (dir * x.o[t], if dir > 0. { x.h[t] } else { -x.l[t] }, if dir > 0. { x.l[t] } else { -x.h[t] });
            let hit = if o <= dir * stop { Some((x.o[t], "stop")) } else if o >= dir * tgt { Some((x.o[t], "target")) } else if l <= dir * stop { Some((stop, "stop")) }
                else if h >= dir * tgt { Some((tgt, "target")) } else if id != BBU && t == e + 252 { Some((x.c[t], "one year")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, a, t, px, why, false)); pos = None; }
        }
        if let Some((brk, top, bot)) = watch {
            // a move of 10% beyond the breakout is no bust; the bust is the close back through the far side
            let (gone, busted, stop, tgt) = if id == BTS { (x.h[t] >= brk * 1.1, x.c[t] < bot, top + PENNY, 0.) } else { (x.l[t] <= brk * 0.9, x.c[t] > top, bot - PENNY, f64::MAX) };
            if gone { watch = None; }
            else if busted { watch = None; if pos.is_none() && t < to { order = Some((t, stop, tgt)); } }
        }
        if let Some((top, bot, hi, lo, first)) = shape {
            let (up, down) = (x.c[t] > at(top, t), x.c[t] < at(bot, t));
            if up || down { shape = None; }
            if up && id == BBU && pos.is_none() && t < to { order = Some((t, lo - PENNY, if height { hi + (hi - lo) } else { at(top, t) + hi - lo })); }
            if ((down && id == BBD) || (down && id == BTD && recent(first))) && pos.is_none() && t < to { order = Some((t, hi + PENNY, if height { lo - (hi - lo) } else { 0. })); }
            if up && id == BTU && pos.is_none() && t < to && recent(first) && (0..first).all(|k| x.h[k] <= hi) { order = Some((t, lo - PENNY, if height { hi + (hi - lo) } else { f64::MAX })); }
            if down && (id == BBB || id == BTB) { watch = (x.l[t] > at(bot, t) * 0.9).then(|| (at(bot, t), hi, lo)); }
            if up && id == BTS { watch = (x.h[t] < at(top, t) * 1.1).then(|| (at(top, t), hi, lo)); }
        }
        if t >= from + 2 * W {
            let m = t - W;
            let mut new = false;
            for high in [true, false] {
                let found = if high { peak_at(&x.h, m, W) } else { (m - W..m).all(|k| x.l[k] > x.l[m]) && (m + 1..=t).all(|k| x.l[k] >= x.l[m]) };
                if !found { continue; }
                let price = if high { x.h[m] } else { x.l[m] };
                match pts.last_mut() {
                    Some(q) if q.1 == high => if (high && price > q.2) || (!high && price < q.2) { *q = (m, high, price); new = true; },
                    _ => { pts.push((m, high, price)); new = true; }
                }
            }
            // known only now: a close already outside the lines inside the confirming bars drops the pattern
            if new { if let Some(found) = broadening(x, &pts).filter(|&(_, _, _, _, first)| trend(x, first).map_or(false, |d| d.0 == top_card)).filter(|&(top, bot, _, _, _)| (m + 1..=t).all(|k| x.c[k] <= at(top, k) && x.c[k] >= at(bot, k))) { shape = Some(found); } }
        }
    }
    if let Some((e, _, _, a)) = pos { out.push(mk(e, a, to, x.c[to], "open", true)); }
    out
}

/// Double bottoms; the double top card is the same steps on negated prices.
fn double(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let far = p.get("far").copied().unwrap_or(31.);
    let s: f64 = if id == DTB { -1. } else { 1. };
    let dir = if id == DBH || id == DBR { 1. } else { -s };
    let gain = p.get("gain").copied().unwrap_or(0.);
    // resistance card only: limit price of the order and position, second bottom of the pattern
    let (mut limit, mut base) = (f64::MAX, 0usize);
    let (h, l): (Vec<f64>, Vec<f64>) = if s > 0. { (x.h.clone(), x.l.clone()) } else { (x.l.iter().map(|v| -v).collect(), x.h.iter().map(|v| -v).collect()) };
    let (tol, rise) = if id == DTB { (0.05, 0.) } else { (0.10, 0.10) };
    let mk = |e: usize, a: usize, t: usize, px: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    let mut lows: Vec<usize> = Vec::new();
    let mut watch: Option<(f64, f64)> = None; // middle peak, lower bottom (in the flipped prices)
    let mut order: Option<(usize, f64)> = None; // signal bar, stop (real price)
    let mut pos: Option<(usize, f64, usize)> = None;
    let mut out = Vec::new();
    for t in from..=to {
        if let Some((a, stop)) = order.take() { if x.o[t] < limit { pos = Some((t, stop, a)); } }
        if let Some((e, stop, a)) = pos {
            let hit = if dir * x.o[t] <= dir * stop { Some((x.o[t], "stop")) } else if id == DBR && x.o[t] >= limit { Some((x.o[t], "target")) } // open at or past the limit first (R4 #910)
                else if (dir > 0. && x.l[t] <= stop) || (dir < 0. && x.h[t] >= stop) { Some((stop, "stop")) }
                else if id == DBR { (x.h[t] >= limit).then_some((limit, "target")) }
                else if t == e + 252 { Some((x.c[t], "one year")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, a, t, px, why, false)); pos = None; }
        }
        let c = s * x.c[t];
        if let Some((peak, low)) = watch {
            if h[t] >= peak + 0.1 * peak.abs() { watch = None; }
            else if c < low { watch = None; if pos.is_none() && t < to { order = Some((t, s * (peak + PENNY))); } }
        }
        if t >= from + 2 * W {
            let m = t - W;
            if (m - W..m).all(|k| l[k] > l[m]) && (m + 1..=t).all(|k| l[k] >= l[m]) {
                lows.push(m);
                // the trail: effective from the next bar
                if id == DBR && m > base { if let Some(q) = pos.as_mut() { q.1 = q.1.max(x.l[m] - PENNY); } }
            }
        }
        if t > from && lows.len() >= 2 {
            let (a, m) = (lows[lows.len() - 2], lows[lows.len() - 1]);
            if t > m + W && m - a >= 2 && c > (a + 1..m).map(|k| h[k]).fold(f64::MIN, f64::max) {
                let peak = (a + 1..m).map(|k| h[k]).fold(f64::MIN, f64::max);
                let low = l[a].min(l[m]);
                let fresh = (m + 1..t).all(|k| s * x.c[k] >= low && s * x.c[k] <= peak);
                if fresh && (l[a] - l[m]).abs() / l[a].abs().min(l[m].abs()) <= tol && (peak - low) / low.abs() >= rise
                    && trend(x, a).map_or(false, |d| d.0 == (s < 0.)) {
                    if id == DBR {
                        let st = trend(x, a).map_or(a, |d| d.1);
                        let res = (st.max(W)..a).filter(|&k| peak_at(&x.h, k, W) && x.h[k] > peak).map(|k| x.h[k]).fold(f64::MAX, f64::min);
                        if pos.is_none() && t < to && a - st < 126 && res < f64::MAX && (res / peak - 1.) * 100. >= gain { order = Some((t, low - PENNY)); limit = res - 0.03; base = m; }
                    }
                    // the breakout bar itself may already have run 10% and left nothing to bust
                    else if id != DBH { watch = (h[t] < peak + 0.1 * peak.abs()).then_some((peak, low)); }
                    else if pos.is_none() && t < to && 100. * ((0..a).map(|k| x.h[k]).fold(0., f64::max) - peak) / peak <= far { order = Some((t, low - PENNY)); }
                }
            }
        }
    }
    if let Some((e, _, a)) = pos { out.push(mk(e, a, to, x.c[to], "open", true)); }
    out
}

/// Head-and-shoulders bottoms; the top cards are the same steps on negated prices.
fn hs(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let pct = p.get("target").copied().unwrap_or(0.) / 100.; // HSBA and HSBY only; 0 = measure rule
    let s: f64 = if id == HST || id == HSTB { -1. } else { 1. };
    let busted = id == HSBB || id == HSTB;
    let dir = if busted { -s } else { s };
    let (h, l): (Vec<f64>, Vec<f64>) = if s > 0. { (x.h.clone(), x.l.clone()) } else { (x.l.iter().map(|v| -v).collect(), x.h.iter().map(|v| -v).collect()) };
    let mk = |e: usize, a: usize, t: usize, px: f64, why: &str, open: bool| Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: a, open, exits: vec![] };
    let mut lows: Vec<usize> = Vec::new();
    // head low, left shoulder bar, armpit bar and price on each side (flipped prices)
    let mut shape: Option<(f64, usize, (usize, f64), (usize, f64))> = None;
    let mut watch: Option<(f64, f64, f64)> = None; // breakout price, head, pattern top
    let mut order: Option<(usize, f64, Option<f64>)> = None; // signal bar, stop, target (real prices)
    let mut pos: Option<(usize, f64, Option<f64>, usize)> = None;
    let mut out = Vec::new();
    for t in from..=to {
        if let Some((a, stop, tgt)) = order.take() { pos = Some((t, stop, if pct > 0. { Some(x.o[t] * (1. + pct)) } else { tgt }, a)); }
        if let Some((e, stop, tgt, a)) = pos {
            let beyond = |p: f64| if dir > 0. { x.h[t] >= p } else { x.l[t] <= p };
            let hit = if dir * x.o[t] <= dir * stop { Some((x.o[t], "stop")) } else if tgt.map_or(false, |g| dir * x.o[t] >= dir * g) { Some((x.o[t], "target")) } // open past the target first (R4 #910)
                else if (dir > 0. && x.l[t] <= stop) || (dir < 0. && x.h[t] >= stop) { Some((stop, "stop")) }
                else if let Some(g) = tgt.filter(|g| beyond(*g)) { Some((g, "target")) }
                else if busted && t == e + 252 { Some((x.c[t], "one year")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, a, t, px, why, false)); pos = None; }
        }
        let c = s * x.c[t];
        if let Some((brk, head, top)) = watch {
            if h[t] >= brk + 0.1 * brk.abs() { watch = None; }
            else if c < head { watch = None; if pos.is_none() && t < to { order = Some((t, s * (top + PENNY), None)); } }
        }
        if t >= from + 2 * W {
            let m = t - W;
            if (m - W..m).all(|k| l[k] > l[m]) && (m + 1..=t).all(|k| l[k] >= l[m]) {
                lows.push(m);
                if lows.len() >= 3 {
                    let (a, hd, b) = (lows[lows.len() - 3], lows[lows.len() - 2], m);
                    let (d1, d2) = (hd - a, b - hd);
                    let low = l[a].min(l[b]);
                    if d1 >= 2 && d2 >= 2 && d1.max(d2) <= 2 * d1.min(d2) && (l[a] - l[b]).abs() <= 0.05 * low.abs() && low - l[hd] >= 0.02 * l[hd].abs() {
                        let arm = |i: usize, j: usize| (i + 1..j).map(|k| (k, h[k])).fold((i, f64::MIN), |p, q| if q.1 > p.1 { q } else { p });
                        let sh = (l[hd], a, arm(a, hd), arm(hd, b));
                        let level = |k: usize| { let ((i, p), (j, q)) = (sh.2, sh.3); if q < p { p + (q - p) * (k - i) as f64 / (j - i) as f64 } else { q } };
                        shape = (b + 1..=t).all(|k| s * x.c[k] >= l[hd] && s * x.c[k] <= level(k)).then_some(sh);
                        continue;
                    }
                }
            }
        }
        let Some((head, a, (i, p), (j, q))) = shape else { continue };
        let level = if q < p { p + (q - p) * (t - i) as f64 / (j - i) as f64 } else { q };
        if c < head { shape = None; }
        else if c > level {
            shape = None;
            if busted { watch = (h[t] < level + 0.1 * level.abs()).then_some((level, head, p.max(q))); continue; }
            let ok = match id {
                HSBY => a >= 252 && x.c[a - 252] >= x.l[a] * 0.99,
                HSBA => matches!(trend(x, a), Some((false, st)) if a - st <= 126 && x.h[st] >= (0..a).map(|k| x.h[k]).fold(0., f64::max) && x.h[st] <= 1.26 * x.c[t]),
                _ => true,
            };
            if ok && pos.is_none() && t < to { order = Some((t, s * (head - PENNY), Some(s * (q + (p + q) / 2. - head)))); }
        }
    }
    if let Some((e, _, _, a)) = pos { out.push(mk(e, a, to, x.c[to], "open", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id == CT || id == CTN) && from < to && to < x.r.len() { return countertrend(id, x, from, to, p); }
    if [BBU, BBD, BBB, BTB, BTU, BTS, BTD].contains(&id) && from < to && to < x.r.len() { return Some(broad(id, x, from, to, p)); }
    if [DBH, DBR, DBB, DTB].contains(&id) && from < to && to < x.r.len() { return Some(double(id, x, from, to, p)); }
    if [HSBA, HSBY, HSBB, HSTB, HST].contains(&id) && from < to && to < x.r.len() { return Some(hs(id, x, from, to, p)); }
    if id == BBM && from < to && to < x.r.len() { return Some(busted_big_m(x, from, to)); }
    if (id != ID && id != BW && id != BWE) || from >= to || to >= x.r.len() { return None; }
    // the big W is the big M upside down: the same steps on negated prices
    let s: f64 = if id == ID { 1. } else { -1. };
    let flip = |v: &[f64]| v.iter().map(|p| s * p).collect::<Vec<f64>>();
    let (xo, xc) = (flip(&x.o), flip(&x.c));
    let (xh, xl) = if s > 0. { (flip(&x.h), flip(&x.l)) } else { (flip(&x.l), flip(&x.h)) };
    let (w, back, tol, penny) = (W, BACK, TOL, PENNY);
    let mut peaks: Vec<usize> = Vec::new();
    let mut order: Option<(usize, f64, f64)> = None; // confirming bar, stop price, launch price
    let mut pos: Option<(usize, f64, f64, f64, usize)> = None; // entry bar, fill, stop, target, signal bar
    let mut out: Vec<Trade> = Vec::new();
    let mk = |e: usize, epx: f64, a: usize, t: usize, tpx: f64, why: &str, open: bool| Trade { dir: -s, legs: vec![Leg { i: e, px: s * epx, w: 1.0 }], exit_i: t, exit_px: s * tpx, reason: why.into(), entry_kind: if epx == xo[e] { "open" } else { "stop" }, signal_i: a, open, exits: vec![] };
    for t in from..=to {
        // yesterday's confirming close: short at this open, the orders work from the same bar
        if let Some((a, stop, launch)) = order.take() { pos = Some((t, xo[t], stop, launch, a)); }
        // early entry: an order resting on the line from the launch price through the middle peak
        if id == BWE && pos.is_none() && peaks.len() >= 2 {
            let (a, m) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
            if t > m + w && a > back && m - a >= 2 {
                let (ha, hb) = (xh[a], xh[m]);
                let valley = (a + 1..m).map(|k| xl[k]).fold(f64::MAX, f64::min);
                let peak_bar = (a + 1..m).find(|&k| xl[k] == valley).unwrap_or(a + 1);
                let top = ha.max(hb);
                let launch = (a - back..a).map(|k| xl[k]).fold(f64::MAX, f64::min);
                let start = (a - back..a).rev().find(|&k| xl[k] == launch).unwrap_or(a - 1);
                let line = |k: usize| launch + (valley - launch) * (k - start) as f64 / (peak_bar - start) as f64;
                let untouched = (m + 1..t).all(|k| xc[k] >= valley && xc[k] <= top && xl[k] > line(k));
                if (ha - hb).abs() / ha.abs().min(hb.abs()) <= tol && valley - launch >= ha.min(hb) - valley && untouched && line(t) < top && xl[t] <= line(t) {
                    pos = Some((t, xo[t].min(line(t)), top + penny, launch, t - 1));
                }
            }
        }
        if let Some((e, fill, stop, tgt, a)) = pos {
            let inside = t == e && fill != xo[t]; // filled inside this bar: its open is before the entry
            let hit = if !inside && xo[t] >= stop { Some((xo[t], "stop")) } else if !inside && xo[t] <= tgt { Some((xo[t], "target")) } else if xh[t] >= stop { Some((stop, "stop")) }
                else if xl[t] <= tgt { Some((tgt, "target")) } else { None };
            if let Some((px, why)) = hit { out.push(mk(e, fill, a, t, px, why, false)); pos = None; }
        }
        // a peak w bars back becomes known now
        if t >= from + 2 * w {
            if peak_at(&xh, t - w, w) { peaks.push(t - w); }
        }
        // the confirming close is looked for on every bar after the second peak is known (a close below the valley inside the five confirming bars skips the pattern: no look-ahead)
        if id != BWE && pos.is_none() && order.is_none() && t > from && peaks.len() >= 2 {
            let (a, m) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
            if t > m + w && a > back {
                if let Some((_, top, launch)) = m_break(&xh, &xl, &xc, a, m, t) { order = Some((t, top + penny, launch)); }
            }
        }
    }
    if let Some((e, fill, _, _, a)) = pos { out.push(mk(e, fill, a, to, xc[to], "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_big_m_confirms_on_the_close_below_the_valley_and_covers_at_the_launch_price() {
        // launch 10 (bar 0..60 flat), rise to 30 (peak, bar 70), valley 24, second peak 30.2, then a close below 24 and a fall through 10
        let mut c: Vec<f64> = vec![10.; 61];
        for i in 1..=10 { c.push(10. + 2. * i as f64); }                         // bars 61..70 up to 30
        for i in 1..=8 { c.push(30. - 0.75 * i as f64); }                         // bars 71..78 down to 24
        for i in 1..=8 { c.push(24. + 0.775 * i as f64); }                        // bars 79..86 back to 30.2
        for _ in 1..=6 { c.push(30.); }                                          // bars 87..92 hold under the second peak
        for i in 1..=10 { c.push(30. - 2.5 * i as f64); }                         // bars 93..102 down through 24 and below 10
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.reason.clone())).collect::<Vec<_>>());
        assert!(t[0].dir < 0. && t[0].reason == "target" && t[0].legs[0].px < 24.0);
    }

    #[test]
    fn a_big_w_confirms_on_the_close_above_the_peak_and_sells_at_the_launch_price() {
        let mut c: Vec<f64> = vec![50.; 61];
        for i in 1..=10 { c.push(50. - 2. * i as f64); }                          // down to 30
        for _ in 1..=30 { c.push(30.); }                                          // a wide first bottom keeps the early-entry line shallow
        for i in 1..=8 { c.push(30. + 0.75 * i as f64); }                         // middle peak 36
        for i in 1..=8 { c.push(36. - 0.775 * i as f64); }                        // second bottom 29.8
        for _ in 1..=6 { c.push(30.); }
        for i in 1..=10 { c.push(30. + 2.5 * i as f64); }                         // up through 36 and above 50
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BW, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].dir > 0. && t[0].reason == "target" && t[0].legs[0].px > 36.0 && t[0].exit_px > 50.0);
        // the early entry fills on the line, below the middle peak
        let e = run(BWE, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(e.len() == 1 && e[0].dir > 0. && e[0].legs[0].px < t[0].legs[0].px && e[0].reason == "target");
        // the entry day opens under the stop and rises to the line: the exit may not take that open, which is before the entry
        let mut gap = r.clone();
        let i = e[0].legs[0].i;
        (gap[i].open, gap[i].low) = (29., 28.9);
        let g = run(BWE, &Ctx::new(&gap, &gap, &[]), 0, gap.len() - 1, &Params::new()).unwrap();
        assert!(g[0].legs[0].i == i && g[0].exit_i == i && g[0].reason == "stop" && g[0].exit_px > 29.5, "{} {}", g[0].exit_px, g[0].reason);
    }

    #[test]
    fn a_busted_big_m_is_bought_after_the_close_above_the_taller_peak() {
        let mut c: Vec<f64> = vec![10.; 61];
        for i in 1..=10 { c.push(10. + 2. * i as f64); }
        for i in 1..=8 { c.push(30. - 0.75 * i as f64); }
        for i in 1..=8 { c.push(24. + 0.775 * i as f64); }
        for _ in 1..=6 { c.push(30.); }
        c.extend([27., 25., 23., 26., 29., 31., 32., 33.]);                       // breaks 24, stays above 21.5, closes above 30.3
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BBM, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].open && t[0].dir > 0. && t[0].legs[0].px == 32.0);
    }

    #[test]
    fn a_broadening_bottom_is_bought_on_the_close_above_its_top_line() {
        // down from 150, then highs 106, 109, 112 and lows 96, 92 spread apart, then a close above the top line
        let mut c: Vec<f64> = vec![100.; 3];
        for (end, n) in [(150., 10), (96., 12), (106., 8), (92., 8), (109., 8), (88., 8), (111.5, 8), (100., 8), (125., 6)] {
            let last = *c.last().unwrap();
            for i in 1..=n { c.push(last + (end - last) * i as f64 / n as f64); }
        }
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BBU, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].dir > 0. && t[0].legs[0].px > 111.5);
        assert!(run(BBD, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }

    #[test]
    fn a_broadening_top_after_a_rise_is_bought_and_is_not_a_bottom() {
        let mut c: Vec<f64> = vec![80.; 3];
        for (end, n) in [(50., 10), (96., 12), (106., 8), (92., 8), (109., 8), (88., 8), (111.5, 8), (100., 8), (125., 6)] {
            let last = *c.last().unwrap();
            for i in 1..=n { c.push(last + (end - last) * i as f64 / n as f64); }
        }
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(BTU, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].dir > 0. && t[0].legs[0].px > 111.5);
        assert!(run(BBU, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
        // the height target (off by default): highest high + height = 135.3, and the bar that reaches it opens at 136 (R4 #910)
        let mut r = r.clone();
        for i in 0..30 { let v = 126. + 2. * i as f64; r.push(Row { date: format!("2001-01-{:02}", 1 + i), open: v, high: v + 0.1, low: v - 0.1, close: v, ..r[0].clone() }); }
        let x = Ctx::new(&r, &r, &[]);
        let on: Params = [("target".to_string(), 1.)].into_iter().collect();
        let t = run(BTU, &x, 0, r.len() - 1, &on).unwrap();
        assert!(t[0].reason == "target" && (t[0].exit_px - 136.).abs() < 1e-6, "{}", t[0].exit_px);
        assert!(run(BTU, &x, 0, r.len() - 1, &Params::new()).unwrap()[0].open);
    }

    #[test]
    fn a_double_bottom_near_the_high_is_bought_and_its_failure_is_shorted() {
        // high 80, fall to 70, bottom, 12% rise, second bottom, break out a little, then fail below both
        let mut c: Vec<f64> = vec![60.; 3];
        for (end, n) in [(77., 10), (66., 10), (74., 8), (66.5, 8), (76., 10), (60., 8)] {
            let last = *c.last().unwrap();
            for i in 1..=n { c.push(last + (end - last) * i as f64 / n as f64); }
        }
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(DBH, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].dir > 0. && t[0].reason == "stop", "{}", t.len());
        let s = run(DBB, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(s.len() == 1 && s[0].dir < 0., "{}", s.len());
    }

    #[test]
    fn a_double_bottom_under_resistance_is_sold_at_the_limit() {
        // rise to 90, fall with a minor high at 82, two bottoms at 66, peak 74, breakout and rise through 82
        let mut c: Vec<f64> = vec![60.; 3];
        for (end, n) in [(90., 8), (75., 8), (82., 8), (66., 10), (74., 8), (66.5, 8), (76., 10), (86., 10)] {
            let last = *c.last().unwrap();
            for i in 1..=n { c.push(last + (end - last) * i as f64 / n as f64); }
        }
        let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(DBR, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() == 1 && t[0].reason == "target" && (t[0].exit_px - 82.07).abs() < 0.001, "{} {:?}", t.len(), t.first().map(|q| q.exit_px));
        let p: Params = [("gain".to_string(), 20.)].into_iter().collect();
        assert!(run(DBR, &x, 0, r.len() - 1, &p).unwrap().is_empty()); // resistance is only 11% above the breakout
        // a day that opens above the limit and then falls through the stop sells at the open
        let q = &t[0];
        let mut r2 = r.clone();
        let k = q.exit_i;
        (r2[k].open, r2[k].high, r2[k].low) = (83., 84., 60.);
        let y = Ctx::new(&r2, &r2, &[]);
        let u = run(DBR, &y, 0, r2.len() - 1, &Params::new()).unwrap();
        assert!(u[0].reason == "target" && u[0].exit_i == k && (u[0].exit_px - 83.).abs() < 0.001, "{:?} {}", u[0].exit_px, u[0].reason);
    }

    #[test]
    fn head_and_shoulders_breakouts_trade_and_bust() {
        let go_with = |legs: &[(f64, i32)], id: &str, p: &Params| {
            let mut c: Vec<f64> = vec![100.; 3];
            for (end, n) in legs { let last = *c.last().unwrap(); for i in 1..=*n { c.push(last + (end - last) * i as f64 / *n as f64); } }
            let r: Vec<Row> = c.iter().enumerate().map(|(i, v)| Row { ticker: "basket:us_sp500:XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: *v, high: *v + 0.1, low: *v - 0.1, close: *v, volume: None }).collect();
            let x = Ctx::new(&r, &r, &[]);
            run(id, &x, 0, r.len() - 1, p).unwrap()
        };
        let go = |legs: &[(f64, i32)], id: &str| go_with(legs, id, &Params::new());
        // shoulders 80, head 74, armpits 88 and 87, breakout then target
        let up = [(80., 10), (88., 8), (74., 8), (87., 8), (80.5, 8), (110., 40)]; // slow enough that the neckline is not crossed inside the 5 confirming bars
        let ten: Params = [("target".to_string(), 10.)].into_iter().collect();
        let t = go(&up, HST);
        assert!(t.is_empty());
        // a flat year first, so HSBY takes it: the 10% option sells nearer than the measure rule
        let year = [(100., 260), (80., 10), (88., 8), (74., 8), (87., 8), (80.5, 8), (110., 40)];
        let ten: Params = [("target".to_string(), 10.)].into_iter().collect();
        let (m, n) = (go(&year, HSBY), go_with(&year, HSBY, &ten));
        assert!((1.1..1.11).contains(&(n[0].exit_px / n[0].legs[0].px)) && m[0].exit_px > n[0].exit_px, "{} {}", m[0].exit_px, n[0].exit_px);
        let fail = [(80., 10), (88., 8), (74., 8), (87., 8), (80.5, 8), (89., 8), (60., 10)];
        let s = go(&fail, HSBB);
        assert!(s.len() == 1 && s[0].dir < 0., "{}", s.len());
        let mirror: Vec<(f64, i32)> = up.iter().map(|(v, n)| (200. - v, *n)).collect();
        let d = go(&mirror, HST);
        assert!(d.len() == 1 && d[0].dir < 0. && d[0].reason == "target", "{}", d.len());
    }

    #[test]
    fn countertrend_buys_the_next_open_and_sells_after_the_hold() {
        let n = 40;
        let r: Vec<Row> = (0..n).map(|i| { let v = 10. + i as f64 * 0.1; Row { ticker: "XYZ".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: v, high: v, low: v, close: v, volume: None } }).collect();
        let ix: Vec<f64> = (0..n).map(|i| if i >= 25 { 98. } else { 100. }).collect(); // one 2% fall on bar 25
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("SPX_CLOSE".into(), ix);
        let p: Params = [("hold".to_string(), 5.)].into_iter().collect();
        let t = run(CT, &x, 0, n - 1, &p).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].signal_i, t[0].legs[0].i, t[0].exit_i, t[0].open), (25, 26, 31, false));
        assert!(run(CTN, &x, 0, n - 1, &p).unwrap().is_empty()); // no earlier countertrend day
    }
}
