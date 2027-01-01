//! Joe Ross - the complete daily rules admitted after the full corpus reading (authors/ross, 2026-10-23).
//! `joe_ross.rs` keeps the 20 page-cited source references (all held); this module holds only runnable rules.
//! Readings: authors/ross/agents/<work>/methods.json; contract: authors/ross/admission/SOURCE-CONTRACT.md.
//!
//! Daily-bar conventions [Not from the book], shared by every rule here:
//!   * orders are worked during bar k from what was known at the close of bar k-1; one position at a time;
//!     a new trade needs a flat book at the close of the bar before (Ambush reversals excepted);
//!   * 1 tick = tick_pct % of the previous close (Street Smarts convention; -1 = auto: 0.01% on an index/ETF,
//!     the stock's real tick, 0.05 INR NSE / 0.01 USD US, on an actual stock); the book's tick counts are the defaults;
//!   * Ross enters only when prices trade through the entry ("we will not enter a trade if prices gap over our entry
//!     point", Law of Charts p.12): a stop entry with the open already beyond it is not filled and the setup is dropped;
//!   * exit stops fill at the stop, or at the open when the bar opens beyond it; targets likewise (limit);
//!     a bar reaching both the stop and the target is taken as a stop;
//!   * on the entry bar an exit counts only if the bar proves it came after the fill: after a stop entry the target by
//!     the bar's extreme and the stop by the close; after a limit entry the stop by the extreme and the target by the close.
use crate::connors::{atr, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

#[path = "jrtbtb.rs"]
mod jrtbtb;
#[path = "jrtnt3.rs"]
mod jrtnt3;

pub const ZULU: &str = "jr_zulu";
pub const AMBUSH: &str = "jr_ambush";
pub const TBTB: &str = "jr_tbtb";
pub const TNT1: &str = "jr_tnt1";
pub const TNT3: &str = "jr_tnt3";
pub const LOC: &str = "jr_loc";
pub const DTDE: &str = "jr_dtde";
pub const MANUAL: &str = "jr_manual";

/// Every id here is reviewed and admitted (index, ETF and stock, US and India, declared application).
pub const REVIEWED: &[&str] = &[
    "jr_zulu", "jr_ambush", "jr_ledge_tbtb", "jr_sne_l", "jr_sne_s", "jr_sne_vol_l", "jr_sne_vol_s", "jr_bb2_l", "jr_bb2_s",
    "jr_123_std_l", "jr_123_std_s", "jr_hook_std_l", "jr_hook_std_s", "jr_hook_2tt_l", "jr_hook_2tt_s", "jr_rrh_l", "jr_rrh_s", "jr_camel_std_l", "jr_camel_std_s",
    "jr_gimmee_std_l", "jr_gimmee_std_s", "jr_bb123_std_l", "jr_bb123_std_s", "jr_rhythm_std_l",
    "jr_gap_bar", "jr_weekly_rev", "jr_second_break",
    "jr_tbtb_double_cross", "jr_tbtb_second_side", "jr_tbtb_inner_envelope", "jr_tbtb_three_test",
    "jr_tbtb_trend", "jr_tbtb_envelope",
];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) || super::joe_ross_at4::REVIEWED.contains(&id) }
/// All of them read the open (gap tests, stops filled at a gapped open, day-4 open exit).
pub fn reads_open(id: &str) -> bool { reviewed(id) }

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $book:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: Status::Live, needs_volume: false,
            needs_vix: false, needs_series: &[], book: $book, rules: $rules, notes: $notes, claim: None }
    };
}

const STD_X: &str = "X|[Not from the book] the book gives no complete exit (cost covering, partial exits and trailing are the trader's choice), so the user's standard exits are used: p.exit 0 = close after p.hold bars (3 / 5 / 10), 1 = trailing stop 2 x Wilder ATR(5) of the previous bar behind the best price since entry, 2 = first up close (shorts: first down close); always together with the book's initial stop";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut defs = vec![
        // Held, not REVIEWED: the same rule as K4's jr_camel_std_l/_s, which stays (lead, 29 Dec).
        StrategyDef { status: Status::NotTestable("Held: same rule as the Camelback long/short cards (jr_camel_std), which replace it."),
            ..def!("jr_camelback", "Camelback: break of the local low's high above the 40-bar high average (mirror below), trailed stop", "Trend following · Camelback", "Long/Short", super::joe_ross_at4::AT4,
            &["F|SMA(40) of highs and SMA(40) of lows form the channel; the whole bar lies above it (long) or below it (short); EMA(15) of closes moves in the trade direction (Aktien-Trading IV, ch.23, pp.152-153).",
              "E|Buy one tick above the high of the bar that made the local low (short: one tick below the low of the local-high bar); no entry when the open gaps past the level (p.153).",
              "X|A trailing stop moved under the low of each following bar (above the high for a short), the example of p.154."],
            "[Declared adaptation + 4 counted unstated choices (R4 #1056); UNVERIFIED, chart examples only] Source: Joe Ross, Aktien-Trading Vol. IV, ch.23 (catalogue row D001042), PDF pp.152-156. Choices: (1) local low = a bar with a higher low on both sides, so it is known one bar later (mirror for a local high); (2) flat average = the EMA(15) is not rising (falling) from the bar before last to the last bar; (3) the exit is the trailed stop of p.154, not the three thirds of p.156 (cover costs, short objective, runner), which state no levels; (4) the order works until a newer local low, a bar back inside the channel, or a gap past it; none is placed when the confirming bar already traded through the level. The entry bar carries no stop: the first trailing stop is that bar's low (high), active from the next bar. Replaces the held source references jr_camelback_l / jr_camelback_s; same family. One unit, no costs.") },
        def!("jr_zulu", "ZULU gap reversal", "Course package · Zulu Trading Method (soybeans)", "Long/Short", ZULU,
            &["E|\"Buy one tick above the low of the last trading day using a Stop Order, but only when the market opens with a gap down (this is when the market opens below the low of the last trading day)\" (Zulu Method p.11)",
              "E|\"Sell one tick below the high of the last trading day using a Stop Order, but only when the market opens with a gap up\" (p.11)",
              "E|\"If you don't get a gap, do not place any order! Cancel your order if not filled by the close of the same day! Do NOT reverse your position! Enter a new trade only when you are flat!\" (p.12)",
              "X|Long: \"Place a sell limit order 32 ticks above your entry. Place a sell stop market order 16 ticks below your entry\"; short mirror (p.12-13). \"We do hold position overnight!\" - no time stop",
              "X|[Not from the book] the optional move of the stop to breakeven when the target is touched but not filled (p.13: \"experiment\") is not used"],
            "Book: CBOT soybeans (1 tick = 1/4 cent; 32 ticks = 8 cents). Default tick = 0.04% of price, the book's own soybean ratio (1/4 cent at 585 1/4 cents, pp.14-16), so the target / stop are about 1.28% / 0.64%; tick_pct -1 = 0.01% on an index/ETF or the real stock tick [labelled option]. Index, ETF and stock runs are a declared application. Decision #243 (lane K63, EP6 wave 5): the share of trades that depend on the order inside the day, resolved on real 1-minute bars where they exist (the rest by the module's reading: held bars the stop before the target; the entry bar the stop only when the close proves it, the target by the extreme): SPY minute window 2000-2025: 24.6% order-dependent, 24.4% resolved on minutes, 0.2% ambiguous; #177 tests FLAGGED (average trade +0.011% resolved vs +0.048% convention, compounded +7.8% vs +68.8%), so only the minute window is published, resolved (SPY 2000-2025); the earlier years and the tickers without minutes are withdrawn. Decision #246: #179 on the resolved version still fails (SPY 2014-2017 +0.003% vs SPX +0.140%, 2017-2020 -0.042% vs +0.011%), so the SPX result stays withdrawn and NIFTY 50/NIFTYBANK held (M3)."),
        def!("jr_ambush", "AMBUSH gap fade", "Course package · Ambush Trading Method (wheat, corn)", "Long/Short", AMBUSH,
            &["E|\"Buy at the high of the last trading day using a Limit Order, but only when the market opens with a gap up (this is when the market opens above the high of the last trading day)\" (Ambush p.9)",
              "E|\"Sell at the low of the last trading day using a Limit Order, but only when the market opens with a gap down\" (p.9); \"Cancel your order if not filled by the close of the same day!\" (p.10)",
              "E|\"Do reverse your position! If you are long and you get an entry signal to go short, reverse your position\" (p.10); no pyramiding",
              "X|Long: \"Place a sell limit order 30 ticks above your entry. Place a sell stop market order 40 ticks below your entry\"; short mirror (p.10)",
              "X|\"Time Stop: In case we do NOT get filled at the target or at the stop, we exit the trade after eight days using a MOC (Market On Close) order. We count the entry day as the first day.\" (p.11)",
              "X|[Not from the book] on a reversal day the old position closes at the new entry price (the reversal takes priority over its intraday stop/target unless the open already gapped through them)"],
            "Book: CBOT wheat and corn (1 tick = 1/4 cent; 30 ticks = 7.5 cents, 40 ticks = 10 cents). Default tick = 0.1% of price, the book's own grain ratio (1/4 cent at wheat 370 1/2 = 0.07%, corn 219 / 216 3/4 = 0.11%, pp.12-17, rounded mean), so the target / stop are about 3% / 4%; tick_pct -1 = 0.01% on an index/ETF or the real stock tick [labelled option]. Index, ETF and stock runs are a declared application. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the tick is 0.1% of price (the rounded mean of the book's grain ratios); (2) on a reversal day the old position closes at the new entry price [Not from the book]; (3) the order of the stop and the target inside one bar is a reading; (4) a limit entry on a gap-up open (the day opening beyond the limit) is filled by a stated reading; (5) tick_pct is a labelled option (-1 = 0.01% or the real tick)."),
        def!("jr_ledge_tbtb", "Ledge straddle (Trading by the Book)", "Trading by the Book · Part V", "Long/Short", TBTB,
            &["F|Rule 1: \"a correction or congestion that is at least three bars in length, but no more than 10 bars in length\" (TBTB p.238); \"Once there are more than ten bars in the ledge, I stop trying\" (p.240)",
              "F|Matching: two highs and two lows, each pair separated by at least one bar, \"off by 1-2 ticks, but no more\" (p.241); p.match_ticks = 2. [Declared reading] the ledge is the longest window of 3-10 bars ending on the latest bar whose highest high and lowest low are each matched (within p.match_ticks) by another bar at least two bars away",
              "F|Rule 10: \"I can go back only as far as the first leg of the previous market swing to find a matching high or low\" (p.239). [Declared swing convention] a bar is an up-leg bar if it makes a higher high without a lower low, a down-leg bar if it makes a lower low without a higher high, an outside bar takes the colour of its close (up if close > open, down if close < open), any other bar continues the current leg; a leg is a run of same-direction bars; the window may start no earlier than the first bar of the leg two legs before the current one",
              "E|Rules 3, 5, 6: \"I trade the potential breakout in either direction\"; buy stop above the ledge high, sell stop below the ledge low, \"1 tick above or below the breakout point\" in the direction of the current leg, \"at least 3 ticks\" against it (p.238); orders called in each day",
              "E|[Declared] stop-limit orders as in the S&P example (p.246): no fill when the open is already beyond the order; if both sides trade on one bar, the side nearer the open fills first and the other side then stops the trade",
              "X|\"Whichever way the breakout occurs, the other open order stop becomes my initial protective stop\" (Rule 5, p.238)",
              "X|Rule 7: \"As soon as two bars on the chart are out of the congestion, I move my stop to one tick ... below the second bar if the breakout is to the upside\" (p.238); [declared] out = closed beyond the ledge boundary, entry bar = bar 1",
              "X|\"Our profit objective is an amount equal to the height of the ledge\" measured from the ledge boundary (34800 - 455 = 34345, p.246)",
              "X|\"If our target objective is not hit on the third day, we place it as a regular market stop order the fourth day ... filled on or about the open\" (p.246): exit at the open of day 4 (entry day = day 1)",
              "E|[Option prior_leg = 1, off by default] only the order in the direction of the leg before the ledge is an entry (Law of Charts article PDF 6-7: trade the breakout in the direction of the prior trend); the other side is still the protective stop. [Declared] that leg = the swing direction on the bar before the ledge's first bar",
              "X|Not used [account-dependent or not numeric]: the doubled reversing stop (Rules 3 and 9) unless p.reverse = 1, \"move our stop as quickly as possible to breakeven\" (p.246)"],
            "Trading by the Book Part V, OCR pages 238-246; also German Futures-Trading PDF 249-257. Book: US futures, daily. Default tick = 0.015% of price, the book's S&P ratio (0.05 at 348.00, p.246); tick_pct -1 = 0.01% on an index/ETF or the real stock tick, p.match_pct = a wider match in % of price [labelled options, not from the book]. A different, book-literal ledge from the Law of Charts ledge (jr_ledge, held). Index, ETF and stock runs are a declared application. [3 counted unstated choices (recount 1 Jan 2027, R4 #1197; the former 9 included printed rules and engine conventions)] (1) the ledge is the longest window of 3-10 bars; (2) the swing convention for the legs; (3) out of the congestion means closed beyond its boundary. Also declared: the percent tick, a bar through both orders fills the side nearer the open and stops it. Published only on indices and ETFs where at most 5% of trades go through both orders on the entry bar."),
        def!("jr_sne_l", "Simple count: three higher highs · Long", "Electronic Trading TNT I · ch.27 Trend finding", "Long", TNT1,
            &["F|\"We must see three bars in a row of higher highs\" (TNT I p.231): three bars each with a higher high than the bar before",
              "E|\"WE WILL ATTEMPT TO BUY A BREAKOUT OF THE THIRD HIGH PROVIDED THE MARKET CORRECTS ONE OR MORE OF THE BARS BY MAKING A LOWER LOW ONCE THREE HIGHS ARE IN PLACE\" (p.231): after a bar with a lower low than its predecessor (the third-high bar itself may be that bar, p.231 chart), buy one tick above the third high",
              "E|p.correction 0 = the 1999 By the Minute recap (p.349: \"The method does not require that you wait for a correction bar\") [labelled option]",
              "E|[Declared] a fourth consecutive higher high becomes the new third high; three consecutive lower lows cancel the long setup; each setup trades once",
              "X|\"we must exit the trade as soon as we see that we have violated a low when prices are supposed to be moving up\" (p.232): sell stop one tick below the previous bar's low, from the bar after entry"],
            "TNT I examples are intraday stock charts; the book says the rules apply \"just as ... to the daily or weekly chart\" (p.230). Daily index/ETF/stock runs are a declared application; the day-trade close-out does not apply to daily bars. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the third high bar may itself be the correction bar; (2) a correction bar is required by default (p.correction = 1); (3) a fourth consecutive higher high becomes the new third high [declared]; (4) three lower lows cancel the setup [declared]; (5) each setup trades once; (6) one tick is the instrument's tick size."),
        def!("jr_sne_s", "Simple count: three lower lows · Short", "Electronic Trading TNT I · ch.27 Trend finding", "Short", TNT1,
            &["F|\"For down moves, the same rules will apply in reverse\" (TNT I p.231): three bars in a row of lower lows",
              "E|After a bar with a higher high than its predecessor (correction), sell one tick below the third low; p.correction 0 = By the Minute 1999 recap without the correction [labelled option]",
              "E|[Declared] a fourth consecutive lower low becomes the new third low; three consecutive higher highs cancel the short setup; each setup trades once",
              "X|Exit as soon as a bar violates the previous bar's high: buy stop one tick above it, from the bar after entry (p.232 in reverse)"],
            "Mirror of jr_sne_l. Daily index/ETF/stock runs are a declared application; cash-index shorts are hypothetical exposure. [Unstated choices, honest count 5 (R4 #400/#408)] (1) a correction bar is required by default; (2) a fourth lower low replaces the third low [declared]; (3) three higher highs cancel the setup [declared]; (4) each setup trades once; (5) one tick is the instrument's tick size."),
        def!("jr_sne_vol_l", "Successive new extremes with the volatility stop: three higher highs · Long", "Day-Trading (German edition) · Ch.17, 23, 27", "Long", DTDE,
            &["F|\"Ich muss drei Notierungsstaebe sehen, die in Folge hoehere Hochs gemacht haben\" (pdf p.141): three bars each with a higher high than the bar before",
              "E|\"werde ich versuchen, bei einem Ausbruch durch das dritte Hoch zu kaufen\" (p.141; p.159): buy one tick above the third high at once (default); correction=1 waits for a correction bar (the Ross hook fallback); no entry when the bar gaps through the level (pp.29, 42)",
              "X|Initial stop one average volatility (mean high-low of the 5 bars before entry) below the entry (pp.152, 163-164)",
              "X|\"Ich werde meine Kosten decken, sobald ich vier Ticks in dem Geschaeft habe\" (p.141) and pp.152-158: at +1 average volatility the stop goes to breakeven, then trails to lock in 50 percent of the maximum open profit"],
            "Same entry as jr_sne_l; the exit is the German book's volatility stop, breakeven and 50% trail. [Unstated choices, honest count 4 (R4 #400/#408)] (1) the average-volatility variant of the three printed initial stops, from the 5 bars before entry (the book text at p.152 may include the entry bar; p.157 says the last five bars); (2) breakeven and the 50% trail are applied once the maximum open profit reaches 1 average volatility, as stop = entry + 50% of the maximum open profit (this includes breakeven), checked from the next bar; (3) the doji stop and the 4-bar-correction exit are not coded (no size of doji or correction count in the order of the stop); (4) daily bars (the author sanctions any time frame, p.147), one tick = the instrument's tick, no entry before 5 bars of history. Daily index/ETF/stock runs are a declared application."),
        def!("jr_sne_vol_s", "Successive new extremes with the volatility stop: three lower lows · Short", "Day-Trading (German edition) · Ch.17, 23, 27", "Short", DTDE,
            &["F|\"drei aufeinanderfolgende Tiefs\" (pdf p.150): three bars each with a lower low than the bar before",
              "E|\"verkaufte ich beim Ausbruch durch das Tief des dritten Stabes\" (p.150): sell one tick below the third low at once (default; correction=1 waits for a correction bar), no entry on a gap through the level",
              "X|Initial stop one average volatility above the entry (pp.152, 163-164)",
              "X|At +1 average volatility the stop goes to breakeven, then trails to lock in 50 percent of the maximum open profit (pp.152-158)"],
            "Mirror of jr_sne_vol_l; the same four unstated choices."),
        def!("jr_gap_bar", "Gap second-bar reversal: a bar that gaps away and closes in the far half is traded back through", "Electronic Trading TNT III · Trading gaps", "Long/Short", TNT3,
            &["F|A bar opens above the previous bar's high and closes in the lower half of its range (mirror: opens below the low, closes in the upper half) (pdf 306-308).",
              "E|On the next bar sell one tick below that bar's low (buy above its high) on a stop; never on a gap opening (pdf 309).",
              "X|\"Once you go in, keep as tight a stop on them as you can afford\"; the trades are \"scalps\" (pdf 309)."],
            "[2 counted unstated choices (R4 #1272); UNVERIFIED, no printed trade list or statistic] (1) stop = one tick beyond the signal bar's other extreme (entry day: ordered on real 1-minute bars where held, else counted only if the day closes past it); (2) scalp = out on the close of the entry day. The page calls a trending market safer but does not require it: no trend filter."),
        def!("jr_weekly_rev", "Weekly reversal bar, entered and managed on daily bars", "Electronic Trading TNT III · Trading gaps", "Long/Short", TNT3,
            &["F|A weekly reversal bar: in an up move a week that closes below its open, in the lower half of its range (mirror in a down move) (pdf 310-311).",
              "E|In the next week sell one tick below that week's low (buy above its high) on a stop; a week that opens at or through that price is a gap and gives no trade (pdf 311-312).",
              "X|\"Once the trade shows any profit at all, you place a stop at no worse than breakeven\" (pdf 311); watched on daily bars (pdf 312)."],
            "[4 counted unstated choices (R4 #1272); UNVERIFIED, no printed trade list or statistic] (1) up move = the signal week closes above the close 4 weeks before; (2) the order works for the next week only; (3) first stop = one tick beyond the signal week's other extreme (entry day: read from the close); (4) scalp = out on the close of the last day of the entry week. The breakeven stop works from the day after entry, the trade-through itself having shown a profit."),
        def!("jr_tbtb_double_cross", "Offset average pierced and pierced back: trade the side of the second close", "Trading by the Book · Part II", "Long/Short", TBTB,
            &["F|\"I use the 3 day moving average offset 3 days when a market is moving steeply.\" (pdf 90)",
              "E|\"If a close penetrates the moving average it is a signal of imminent change. If it then turns around and re-penetrates in the opposite direction, then an extra strong signal is given to trade in the direction of the close.\" (pdf 90)",
              "X|No exit and no stop are printed for this entry; the chapter's own trade exit is a close through an offset moving average (pdf 89)."],
            "[4 counted unstated choices (R4 #1196); UNVERIFIED, no printed trade list or statistic] (1) steep = the 5 closes before the first penetration on the same side of the average; (2) the close back comes within 3 bars; (3) entry at the next open; (4) out at the next open after a close through this same average against the trade."),
        def!("jr_tbtb_second_side", "Second side breakout: skip the first break of a congestion, enter when price breaks the other side", "Trading by the Book · Part III", "Long/Short", TBTB,
            &["F|\"It doesn't matter how short or long the congestion is, as long as it can be seen to be moving sideways. Normally, this will take a minimum of 3-4 bars\" (pdf 148)",
              "E|\"avoid taking the first breakout of a congestion or range\"; after it has come back across, \"Sell it as it breaks the lows of that congestion\" (buy the break of its highs) (pdf 148)",
              "X|No exit and no stop are printed; none is added."],
            "[3 counted unstated choices (R4 #1196); UNVERIFIED, no printed trade list or statistic] (1) sideways = four closes inside the range of a measuring bar (the author's own congestion of jr_second_break), its high and low are the two sides, one tick beyond; (2) the second side stays armed until a new congestion forms; (3) out on the close 5 bars after entry. A bar through both sides gives no trade. The book itself says that on daily charts a position trader takes the first breakout and reverses (pdf 149): that form is the card jr_second_break."),
        def!("jr_tbtb_inner_envelope", "Inner envelope bounce: buy back inside the lower part of a young congestion (mirror at the top)", "Trading by the Book · Part V", "Long/Short", TBTB,
            &["F|\"The inner envelope is determined as .146 above the range low and as .146 below the range high.\" (pdf 249); used in a congestion of days 11 to 24 (pdf 247-248)",
              "E|\"if prices were to enter into the inner envelope (dashed line) and then come out again, a profitable trade could have been made\" (pdf 248): buy stop one tick above the lower inner line, for the next day; mirror at the upper line (pdf 249)",
              "X|\"a protective stop just below the low of the range\" (pdf 249)",
              "X|\"The initial objective for these trades is always 50% of the distance between the upper and lower extremes of the inner envelope\"; then the stop goes to the low of that bar and follows each new higher low (pdf 250)",
              "X|\"The final objective is to exit at such time as the opposite inner envelope is penetrated\" (pdf 250)"],
            "The author calls it \"a high risk trade, one I don't highly recommend\" (pdf 249). [4 counted unstated choices; UNVERIFIED, no printed trade list or statistic] (1) the range = high and low of its first 10 bars; (2) it ends on a close outside or after bar 24, and the next one is the last 10 bars; (3) the stop one tick beyond the range; (4) a new higher low = a low above the low of the bar before. Exits work from the day after entry, the stop before the objective. A bar in both inner envelopes gives no order."),
        def!("jr_tbtb_three_test", "Three test entry: weekly oscillator direction, daily %D turning out of the other zone, one-day breakout", "Trading by the Book · Part IV", "Long/Short", TBTB,
            &["F|Weekly: the 10 week average minus the 20 week average, smoothed by 10 (pdf 136-138), the week taken to date; \"A segment of the weekly oscillator is up or down when it moves .01 or more in value\" (pdf 157), read as any move",
              "F|Daily: %D, the 3 day mean of the 5 day %K; \"70% or above is overbought. 30% or lower is oversold.\" (pdf 152)",
              "E|\"If the weekly segment is pointing up, and the daily oscillator is in oversold territory and is pointing up, or is coming out of the oversold area, I place a buy stop order just above the previous day's high.\" (pdf 158); mirror to sell",
              "E|On a new weekly signal, enter when %D has already been at the other zone and is not at the zone in the trade direction (pdf 157)",
              "X|\"a protective sell stop 1 tick below yesterday's low\" (pdf 158); mirror",
              "X|\"I move my protective stop to breakeven as soon as possible\", then \"progressively to the number 3 (III) points\" (pdf 157). No other exit is used."],
            "[3 counted unstated choices (R4 #1196); UNVERIFIED, no printed trade list or statistic] (1) breakeven after the first close in profit; (2) a point 3 = a low below the lows on both sides of it (mirror); (3) \"already been\" oversold = the last of the two zones %D touched. The intraday breakout refinement, adding and the later stop variants are not used."),
        def!("jr_tbtb_trend", "Established trend entry: buy the 0.618 retracement or the 4 day average of the lows (mirror)", "Trading by the Book · Part III", "Long/Short", TBTB,
            &["F|\"higher highs and higher lows, following a breakout from a range, or following the breakout from a recognizable low\" with \"at least one recognizable retracement or congestion\" (pdf 118); mirror (pdf 119)",
              "E|\"The calculation in an uptrend is: FEP = High - (High - Low) x .618\" and \"I place a mental order at the .618 retracement\" (pdf 122)",
              "E|\"If prices do not retrace that far and start back in the direction of the trend, I then try to enter at a price that is between the FEP and the AEP\", the 4 day average of the lows moved one day forward (pdf 122)",
              "X|\"if prices retrace and close beyond the FEP, I scratch the trade\" (pdf 122): out at the next open",
              "X|The chapter prints no other exit; his own (pdf 89) is a close through a moving average offset forward, 7 days offset 5 in the bond example. No stop is printed, none is added."],
            "[3 counted unstated choices (R4 #1196); UNVERIFIED, no printed trade list or statistic] (1) a swing = a high or low with three bars on each side that do not pass it, the leg runs from the last one to the furthest price since; (2) price has turned when a bar after that extreme has a higher high than the bar before (mirror), and the order then sits at the average if it is between the two; (3) the exit average is the 7 by 5 of the bond example. One entry per leg."),
        def!("jr_tbtb_envelope", "Range envelope breakout: a close .236 of the range outside it", "Trading by the Book · Part I", "Long/Short", TBTB,
            &["F|A range of at least 21 bars \"characterized in this book by a minimum of two swings\" (pdf 15, 21); envelope = .236 of its initial height outside each end (pdf 22)",
              "E|A close at or beyond a line, bought or sold on that close (pdf 22); the other side of the same range reverses (pdf 35)",
              "X|\"My Objective Point (OP) for the trade will be equal to an expansion of the last A,B,C swing prior to the breakout\": B - A + C (pdf 31); 1.618 times the leg if the breakout already passed it",
              "X|Back inside the range on the first three attempts: \"I will immediately exit this trade\" and set a new range boundary (pdf 33)",
              "X|From the fourth attempt the stop is one tick beyond a .618 retracement of the range (pdf 34). The envelope's other line (pdf 22) is the catastrophic stop, which these two always reach first."],
            "[4 counted unstated choices (R4 #1196); UNVERIFIED, no printed trade list or statistic] (1) the first high and low are those of the first 21 bars whose closes cross the middle at least twice (the two swings); (2) A, B, C are the last swings with three bars on each side, and with no such swing ahead of price there is no objective; (3) the new boundary after a failed break is its furthest price, with the envelope still sized on the initial height; (4) back inside = the range end trades, from the day after entry, and the stop works before the objective. The two-bar momentum exit and the later trailing stops are not used. Setting: a resting stop order at the line (pdf 26) instead of the close."),
        def!("jr_second_break", "Breakout on the other side: take the first breakout of a congestion, reverse when it fails", "Electronic Trading TNT III · Reversing", "Long/Short", TNT3,
            &["F|Congestion: four closes inside the range of a measuring bar (pdf 99-100).",
              "E|On daily bars take the first breakout; a resting stop reverses the trade when prices break the other side (pdf 320-321). If already out, enter that breakout.",
              "X|No exit and no further stop are printed."],
            "[3 counted unstated choices (R4 #1272); UNVERIFIED, no printed trade list or statistic] (1) the congestion's range = the measuring bar's high and low, the four closes being the four bars after it; (2) after the reversal the stop is the side broken first (no second reversal); (3) out on the close 5 bars after the latest entry. A first-breakout day that opens at or beyond either side gives no trade. A day through both sides is filled on the side reached first (real 1-minute bars where held, else the extreme nearer the open) and reversed at the other. On a reversal day the stop is ordered the same way, else counted only if the day closes past it."),
        def!("jr_bb2_l", "Bollinger Bands Method #2 · Long", "Electronic Trading TNT III · Bollinger Bands", "Long", TNT3,
            &["F|\"In Method #2, we set the moving average for the Bollinger Bands to a value of 9 bars ... The standard deviation set at two remains\" (TNT III p.218); p.len 20 = German Band III (p.171) [labelled option]",
              "F|\"Once prices are clearly in the upper channel, they remain there until prices drop cleanly below the moving average ... It requires only one price bar to move entirely into the opposite channel\" (p.218): upper channel from a bar entirely above the average until a bar entirely below it",
              "E|\"Prices must touch or exceed the moving average, but they cannot move cleanly into the opposite channel. Once prices have touched the moving average, we enter on a violation of the extreme of the bar that touched the moving average\" (p.219-220): buy one tick above the high of the latest touching bar while still in the upper channel",
              "E|[Declared simplification] the \"ahead of a #2 point violation or a Rh\" context is not required (the worked trades enter on each touch-bar break)",
              "X|\"We remain in the trade until prices violate the extreme of the previous bar by moving against the direction of the trend\" (p.220): sell stop one tick below the previous bar's low, from the bar after entry",
              "X|\"... or we take profits on reversal bars at the bands\" (p.220): a bar reaching the upper band that closes below its open exits on the close (full exit [declared]; p.band_exit 0 switches it off)"],
            "TNT III example: 5-minute Microsoft. Daily index/ETF/stock runs are a declared application. Population standard deviation of the closes. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the 9-bar average; (2) the channel definition (a bar entirely above or below the average); (3) the touching bar; (4) the context is not required [declared simplification]; (5) the band-exit is a full exit [declared]; (6) one tick is the instrument's tick size."),
        def!("jr_bb2_s", "Bollinger Bands Method #2 · Short", "Electronic Trading TNT III · Bollinger Bands", "Short", TNT3,
            &["F|9-bar average, 2 standard deviations (TNT III p.218); p.len 20 = German Band III [labelled option]; lower channel from a bar entirely below the average until a bar entirely above it",
              "E|A bar in the lower channel touching the average without moving entirely above it; sell one tick below that bar's low (p.219-220, mirror)",
              "X|Buy stop one tick above the previous bar's high, from the bar after entry; a bar reaching the lower band that closes above its open exits on the close (p.220)"],
            "Mirror of jr_bb2_l. Cash-index shorts are hypothetical exposure. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the channel definition mirrors the long side; (2) the context is not required; (3) the band exit is a full exit; (4) population standard deviation; (5) one tick is the instrument's tick size."),
        def!("jr_123_std_l", "1-2-3 low breakout with standard exits · Long", "Law of Charts · 1-2-3 (standard exits)", "Long", LOC,
            &["F|Point 1 = \"the last bar to have made a new low in the most recent down-leg\" (Law of Charts p.4): [declared] the lowest low since the last breakout; any bar at or below it nullifies the formation and becomes the new point 1 (\"nullified when any price bar moves prices equal to or beyond the number 1 point\", p.5)",
              "F|Point 2 = highest high after point 1, confirmed by a \"full correction\": within up to three bars a bar with a lower high and a bar with a lower low than the bar before (any order); more than three bars = congestion (p.4)",
              "F|Point 3 = lowest low after point 2 (above point 1), confirmed within one or two bars by a bar with a higher high and a bar with a higher low than the bar before (p.5)",
              "F|\"On the daily chart, I prefer to see at least four bars making up the formation from 1-3\" (Trading by the Book p.97): point 1 to point 3 at least 4 bars; \"The number two point does not have to be a significant high or low\" (p.371)",
              "E|\"I will enter this market if prices reach one tick higher than the number 2 point\" (TBTB p.80), from the bar after point 3 is confirmed; no fill on a gap over the entry (LoC p.12); a bar reaching point 1 cancels the order",
              "X|\"My stop will be placed one tick lower than the number 3 point\" (TBTB p.80)",
              STD_X,
              "E|[Options, off by default: Lafferty, Single Stock Futures p.128-131] trendline=1: point 2 must break the prior trend line; stop_point1=1: stop beyond point 1 (\"ideally placed back just beyond the #1 point\", p.130); target_half=1: \"the 50 percent retracement level of that trend\" (p.130-131), replacing the standard exits. [4 trend-line choices] the prior trend starts at the highest high (short side mirrored: lowest low) of the trend_bars = 60 bars before point 1; the line joins it to the latest later swing point (one bar each side); a trade past the line breaks it, no close needed; the 50 % is measured from that start to point 1"],
            "Formation definitions: The Law of Charts (also TNT I-III, By the Minute). Stop and 4-bar minimum: Trading by the Book. The \"major or intermediate turning point / 50% retracement\" context (LoC p.12) is a judgement and is not applied. Daily index/ETF/stock runs are a declared application. [Unstated choices, honest count 7 (R4 #400/#408)] (1) a bar at or below point 1 nullifies the formation and becomes the new point 1 [declared]; (2) point 2 is confirmed by a lower-high bar and a lower-low bar in any order within 3 bars; (3) point 3 is confirmed within 1-2 bars; (4) one tick is the instrument's tick size; (5) the standard exits are [Not from the book]: hold 3 / 5 / 10 bars; (6) trailing stop 2 x Wilder ATR(5) of the previous bar; (7) first up close exit."),
        def!("jr_123_std_s", "1-2-3 high breakout with standard exits · Short", "Law of Charts · 1-2-3 (standard exits)", "Short", LOC,
            &["F|1-2-3 high (Law of Charts p.2-3): point 1 = highest high since the last breakout (a bar at or above it nullifies); point 2 = lowest low after it, confirmed within three bars by a higher high and a higher low bar; point 3 = highest high after point 2 (below point 1), confirmed within two bars by a lower high and a lower low bar; at least 4 bars from 1 to 3",
              "E|Sell one tick below point 2 from the bar after point 3 is confirmed; no fill on a gap through the entry; a bar reaching point 1 cancels the order",
              "X|Stop one tick above point 3 (TBTB p.80, mirror)",
              STD_X,
              "E|[Options, off by default: Lafferty, Single Stock Futures p.128-131] trendline=1: point 2 must break the prior trend line; stop_point1=1: stop beyond point 1 (\"ideally placed back just beyond the #1 point\", p.130); target_half=1: \"the 50 percent retracement level of that trend\" (p.130-131), replacing the standard exits. [4 trend-line choices] the prior trend starts at the highest high (short side mirrored: lowest low) of the trend_bars = 60 bars before point 1; the line joins it to the latest later swing point (one bar each side); a trade past the line breaks it, no close needed; the 50 % is measured from that start to point 1"],
            "Mirror of jr_123_std_l. Cash-index shorts are hypothetical exposure. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the confirmation of the high formation mirrors the low formation; (2) one tick is the instrument's tick size; (3) the standard exits are [Not from the book]; (4) hold 3 / 5 / 10 bars; (5) trailing stop 2 x Wilder ATR(5) of the previous bar; (6) first down close exit (shorts; first up close for longs)."),
        def!("jr_hook_std_l", "Ross Hook after a 1-2-3 breakout with standard exits · Long", "Law of Charts · Ross Hook (standard exits)", "Long", LOC,
            &["F|[Option cci = 1, off by default] the CCI(30) filter of Trading the Ross Hook p.174-177. CCI rule 2 left out: entering ahead of the hook by the Trader's Trick is not coded",
              "F|\"In an up-trending market, after the breakout of a 1-2-3 low, the first instance of the failure of a price bar to make a new high creates a Ross Hook. (A double high/double top also creates a Ross Hook)\" (Law of Charts p.7): the first bar after the breakout whose high is not above the previous high; hook point = that previous high",
              "F|[Declared] only the 1-2-3 origin is used (ledge and trading-range origins are not coded); the 1-2-3 is the jr_123_std_l formation",
              "E|\"Buy on a breakout of the point of the Ross Hook\" (p.13), one tick above it; no fill on a gap over it (p.17-18); \"if we were to get more than three correcting bars, we would have to assume that the trend is at least temporarily over\" (p.23): the order works for three bars after the hook bar",
              "X|\"Place a protective stop one tick below the lower of the last two days, including the day you enter the trade\" (Trading by the Book p.375), working from the bar after entry",
              "F|[Option cci = 1, off by default] Trading the Ross Hook pp.172-177: take the hook (long) only if its breakout gives a tradable CCI(30) reading: CCI has passed, or is projectable to pass, two of +100 / 0 / -100; beyond +100 the breakout must carry it to +150, then in steps of 25; a recrossed line has to be passed again, two recrossed visible lines reset the count. [Declared] the breakout price stands for the day's typical price; the printed divisor 1.5 x mean deviation is read as 0.015; the book's gap-aware program change (pp.170-171) is not used",
              STD_X],
            "Hook definition: The Law of Charts; stop: Trading by the Book newspaper version. Congestion-precedence and second-time-through rules of Trading the Ross Hook are not applied (that book's version stays held as jr_hook). Daily index/ETF/stock runs are a declared application. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the hook point is the previous high of the first bar that fails to make a new high; (2) only the 1-2-3 origin is used [declared]; (3) the order works for three bars after the hook bar; (4) one tick is the instrument's tick size; (5) the standard exits are [Not from the book]; (6) the hold 3 / 5 / 10, trailing 2 x ATR(5) and first up close variants."),
        def!("jr_hook_std_s", "Ross Hook after a 1-2-3 breakout with standard exits · Short", "Law of Charts · Ross Hook (standard exits)", "Short", LOC,
            &["F|[Option cci = 1, off by default] the CCI(30) filter of Trading the Ross Hook p.174-177. CCI rule 2 left out: entering ahead of the hook by the Trader's Trick is not coded",
              "F|\"after the breakout of a 1-2-3 high, the first instance of the failure of a price bar to make a new low creates a Ross Hook\" (Law of Charts p.7); hook point = the previous low",
              "E|Sell one tick below the hook point for three bars after the hook bar; no fill on a gap through it",
              "X|Stop one tick above the higher of the highs of the entry day and the day before (TBTB p.375, mirror), from the bar after entry",
              "F|[Option cci = 1, off by default] Trading the Ross Hook pp.172-177: take the hook (short (CCI mirrored)) only if its breakout gives a tradable CCI(30) reading: CCI has passed, or is projectable to pass, two of +100 / 0 / -100; beyond +100 the breakout must carry it to +150, then in steps of 25; a recrossed line has to be passed again, two recrossed visible lines reset the count. [Declared] the breakout price stands for the day's typical price; the printed divisor 1.5 x mean deviation is read as 0.015; the book's gap-aware program change (pp.170-171) is not used",
              STD_X],
            "Mirror of jr_hook_std_l. Cash-index shorts are hypothetical exposure. [Unstated choices, honest count 5 (R4 #400/#408)] (1) the hook definition mirrors the long hook; (2) the order works for three bars after the hook bar; (3) one tick is the instrument's tick size; (4) the standard exits are [Not from the book]; (5) the hold and trailing variants."),
        def!("jr_hook_2tt_l", "Ross Hook, second time through · Long", "Electronic Trading TNT III · Second time through", "Long", TNT3,
            &["F|A Ross Hook whose correction runs more than three bars: \"the point of the Hook itself must be taken out not once but twice\" (TNT III PDF p.252). The hook is the jr_hook_std_l hook (after a 1-2-3 breakout)",
              "E|The first breakout of the hook point is not traded; buy one tick above the original point the second time through, however long that takes (PDF pp.253-254); no fill on a gap over it",
              "X|[Not from this book] stop one tick beyond the last two days including the entry day (Trading by the Book p.375), working from the bar after entry",
              STD_X],
            "[UNVERIFIED, no book table. 2 counted choices for the entry rule (R4 #1272): (1) the stop: the page names natural support with no number, so the hook card's two-day stop; (2) second time = after the first break one whole bar must stay back inside the point before the order works again; a newer expired hook replaces the older one.] The hook definition and the standard exits are those of jr_hook_std_l, with its stated choices."),
        def!("jr_hook_2tt_s", "Ross Hook, second time through · Short", "Electronic Trading TNT III · Second time through", "Short", TNT3,
            &["F|A Ross Hook whose correction runs more than three bars: \"the point of the Hook itself must be taken out not once but twice\" (TNT III PDF p.252). The hook is the jr_hook_std_s hook (after a 1-2-3 breakout)",
              "E|The first breakout of the hook point is not traded; sell one tick below the original point the second time through, however long that takes (PDF pp.253-254); no fill on a gap over it",
              "X|[Not from this book] stop one tick beyond the last two days including the entry day (Trading by the Book p.375), working from the bar after entry",
              STD_X],
            "[UNVERIFIED, no book table. 2 counted choices for the entry rule (R4 #1272): (1) the stop: the page names natural support with no number, so the hook card's two-day stop; (2) second time = after the first break one whole bar must stay back inside the point before the order works again; a newer expired hook replaces the older one.] The hook definition and the standard exits are those of jr_hook_std_s, with its stated choices."),
        def!("jr_camel_std_l", "Camelback · Long", "Electronic Trading TNT IV · ch.23 Camelback", "Long", MANUAL,
            &["F|EMA(15) of closes; 40-bar simple averages of highs and of lows form the channel (Trading Manual ch.23 p.189-190). The signal bar must be entirely above the channel (p.192). The same rule is printed in Aktien-Trading IV PDF 152-156; this card pair is the one kept (R4 #1122)", "F|No trade when the 15-bar average is flat or has turned away from the trade (p.191). No number is printed for \"flat or near flat\" (Manual p.191; PDF 153). [Declared] rising = it rose over the last bar and by more than flat_pct % of price over the last 3 bars", "E|\"we go long on a violation of the high of the bar making the local low\" (p.191), one tick above it; no entry on a gap opening beyond it. [Declared] local low = a bar with a lower low than the bar before; neither book defines it (Manual p.191; Aktien-Trading IV PDF 153); the order stays until filled, moved by a later local low, or dropped when a bar is no longer entirely above the channel", "X|A trailing stop beneath the low of each bar (p.192), working from the bar after entry; no distance is printed (p.192; PDF 154), the one tick beyond comes from the chart commentary", "X|[Option thirds = 1, off by default] one third covers costs, one third takes a short-term objective, one third rides on the trail (p.197). The book names neither amount: [declared] cover_pct and target_pct, % from the entry price"],
            "Book: any time frame, shown on daily futures charts. Daily index/ETF/stock runs are a declared application. [Unstated choices, honest count 2 by default, 4 with thirds (R4 #1101)] (1) how flat is flat; (2) which bar is the local low; with thirds: (3) the cost-covering amount; (4) the objective."),
        def!("jr_camel_std_s", "Camelback · Short", "Electronic Trading TNT IV · ch.23 Camelback", "Short", MANUAL,
            &["F|EMA(15) of closes and the 40-bar averages of highs and lows (ch.23 p.189-190); the signal bar entirely below the channel. The same rule is printed in Aktien-Trading IV PDF 152-156 (R4 #1122)", "F|No trade when the 15-bar average is flat or has turned away (p.191). No number is printed for \"flat or near flat\" (Manual p.191; PDF 153). [Declared] falling = it fell over the last bar and by more than flat_pct % of price over the last 3 bars", "E|\"we sell short on a violation of the low of the bar making the local high\" (p.191), one tick below it; no entry on a gap. [Declared] local high = a bar with a higher high than the bar before; neither book defines it (Manual p.191; Aktien-Trading IV PDF 153)", "X|A trailing stop above the high of each bar (p.192, mirrored), working from the bar after entry; no distance is printed (p.192; PDF 154), the one tick beyond comes from the chart commentary", "X|[Option thirds = 1, off by default] one third covers costs, one third takes a short-term objective, one third rides on the trail (p.197). The book names neither amount: [declared] cover_pct and target_pct, % from the entry price"],
            "Book: any time frame, shown on daily futures charts. Daily index/ETF/stock runs are a declared application; cash-index shorts are hypothetical exposure. [Unstated choices, honest count 2 by default, 4 with thirds (R4 #1101)] (1) how flat is flat; (2) which bar is the local high; with thirds: (3) the cost-covering amount; (4) the objective."),
        def!("jr_bb123_std_l", "Bollinger 1-2-3 · Long", "Electronic Trading TNT IV · ch.30 1-2-3's and Bollinger Bands", "Long", MANUAL,
            &["F|Bollinger Bands: 20-bar average of closes, two standard deviations (Trading Manual ch.30 p.259). The pattern is the Law of Charts 1-2-3 low (App. A p.271-273), used as in jr_123_std_l",
              "F|\"In an up trending market, prices must touch or exceed the lower Bollinger Band, or ... the moving average line before a 1-2-3 formation becomes a legitimate formation\" (p.260): the point-1 bar reaches the band (band origin) or has contact with the average (average origin, p.264)",
              "F|[Declared] up trend = the 20-bar average is higher than p.trend_bars (20) bars earlier; p.trend_bars 0 switches the test off",
              "E|Band origin: buy one tick above point 2 (p.267: \"at the bands, the #2 point needs to be taken out\"). Average origin: the Trader's Trick (p.267; App. B p.301-303): one tick above the high of a correction bar below point 2, at most three bars without a higher high (left out, not coded: the printed room to cover costs and take a profit, p.302); p.avg_entry 1 = the break of point 2 instead. No entry on an open beyond the price (p.280)",
              "X|Stop one tick below point 3 (p.261)",
              "X|[Declared share] p.share (half) is sold at the average (band origin) or at the upper band (average origin), the previous bar's value, when it lies above the entry (p.267: \"some profits\")",
              "X|[Declared] after that the stop is at least the entry price and trails one tick below the latest swing low (\"natural support\", p.261)",
              "X|[Declared] a bar reaching the upper band moves the stop to one tick below that bar (p.267: \"we tighten stops\")"],
            "Trading Manual ch.30: \"any time interval\"; daily index/ETF/stock runs are a declared application. Cash-index exposure is hypothetical. [Unstated choices, honest count 4 (R4 #1101)] (1) the trend test; (2) the share taken; (3) natural support = the latest swing low; (4) how the stop is tightened at a band."),
        def!("jr_bb123_std_s", "Bollinger 1-2-3 · Short", "Electronic Trading TNT IV · ch.30 1-2-3's and Bollinger Bands", "Short", MANUAL,
            &["F|Bollinger Bands: 20-bar average of closes, two standard deviations (Trading Manual ch.30 p.259). The pattern is the Law of Charts 1-2-3 high (App. A p.271-273), used as in jr_123_std_s",
              "F|\"In a down trending market, prices must touch or exceed the upper Bollinger Band, or ... the moving average line before a 1-2-3 formation becomes a legitimate formation\" (p.260): the point-1 bar reaches the band (band origin) or has contact with the average (average origin, p.264)",
              "F|[Declared] down trend = the 20-bar average is lower than p.trend_bars (20) bars earlier; p.trend_bars 0 switches the test off",
              "E|Band origin: sell one tick below point 2 (p.267: \"at the bands, the #2 point needs to be taken out\"). Average origin: the Trader's Trick (p.267; App. B p.301-303): one tick below the low of a correction bar above point 2, at most three bars without a lower low (left out, not coded: the printed room to cover costs and take a profit, p.302); p.avg_entry 1 = the break of point 2 instead. No entry on an open beyond the price (p.280)",
              "X|Stop one tick above point 3 (p.261)",
              "X|[Declared share] p.share (half) is covered at the average (band origin) or at the lower band (average origin), the previous bar's value, when it lies below the entry (p.267: \"some profits\")",
              "X|[Declared] after that the stop is no worse than the entry price and trails one tick above the latest swing high (\"natural resistance\", p.261)",
              "X|[Declared] a bar reaching the lower band moves the stop to one tick above that bar (p.267: \"we tighten stops\")"],
            "Trading Manual ch.30: \"any time interval\"; daily index/ETF/stock runs are a declared application. Cash-index exposure is hypothetical. [Unstated choices, honest count 4 (R4 #1101)] (1) the trend test; (2) the share taken; (3) natural resistance = the latest swing high; (4) how the stop is tightened at a band."),
        def!("jr_rhythm_std_l", "Rhythm trading · Long", "Electronic Trading TNT IV · ch.13 Rhythm Trading", "Long", MANUAL,
            &["F|In sideways prices, start from a 1-2-3 low of 5-10 bars from point 1 to point 3 (Trading Manual ch.13 pp.105-106)",
              "F|Count the same number of bars again, then, from the first bar after that count, take the next low before a bar with a higher low and a higher high; the bars from point 1 to that low are the rhythm cycle (p.106-107). The printed \"16 beat\" counts both end bars, so the low is 15 steps after point 1",
              "E|\"Buy a breakout of the high of the bar that falls on the next expected rhythm cycle low\"; one bar early or late is allowed (p.107): a buy stop one tick above the high of the bar before, during the three bars that follow those",
              "F|[Declared] sideways = the 20-bar average moved no more than p.flat_sd (1) standard deviations over 20 bars",
              "F|[Declared] the first such 1-2-3 starts the rhythm; a window with no fill, or a trending average, loses it",
              "X|[Declared] the chapter prints no exit: stop one tick below the previous bar's low, from the bar after entry; no entry on a gap over the price"],
            "Trading Manual ch.13: any time frame with enough movement; daily index/ETF/stock runs are a declared application. Cash-index exposure is hypothetical. Buying only: the chapter prints no short side. [Unstated choices, honest count 4 (R4 #1101)] (1) the sideways test; (2) which low starts the rhythm; (3) when the rhythm is lost; (4) the exit."),
        def!("jr_gimmee_std_l", "Gimmee bar · Long", "Electronic Trading TNT IV · ch.14 Gimmees", "Long", MANUAL,
            &["F|Bollinger Bands: 20-bar average of closes, two standard deviations; the market must be overall sideways (Trading Manual ch.14 p.110-112). [Declared] sideways = the 20-bar average moved no more than flat_sd standard deviations over 20 bars",
              "E|The bar that touches the lower band, or the very next one, closing higher than it opens, is the Gimmee bar; buy one tick above its high (p.112-113). The order stands until a newer Gimmee bar replaces it (the book prints no lifetime; option one_bar); a later gap over the price fills at the open, unless it opens at or past the 20-bar average: then there is no room to the target (p.114), no trade, and the order is used up (at default settings on daily bars this skips SPY 7, QQQ 1, SPX from 2014 4 entries). The nearness test below is repeated each day and the order does not work while it fails. Left out, not coded: \"prices were falling\", point 1 of the printed list \"What makes it the Gimmee bar is\" (p.112-113); measuring it would be a fifth choice",
              "F|No trade if the Gimmee bar's high has touched or is very close to the middle band, if the bar is excessively long against the preceding bars, or if the next bar opens outside the Gimmee bar's range (p.114). [Declared] very close = within near_sd standard deviations; long = range over long_x times the mean range of the 10 bars before",
              "X|[Not from the book] the chapter prints no exit (p.115 is missing from our file): the trade closes when price reaches the 20-bar average, where p.114 says prices often stall",
              "X|[Option stop = 1, off by default, not from the book] also a protective stop one tick below the Gimmee bar's other extreme"],
            "Book: any time frame. Daily index/ETF/stock runs are a declared application. No protective stop is printed, so none by default. [Unstated choices, honest count 4 (R4 #1101)] (1) what is sideways; (2) how close is very close; (3) how long is excessively long; (4) the exit."),
        def!("jr_gimmee_std_s", "Gimmee bar · Short", "Electronic Trading TNT IV · ch.14 Gimmees", "Short", MANUAL,
            &["F|Bollinger Bands: 20-bar average of closes, two standard deviations; the market must be overall sideways (Trading Manual ch.14 p.110-112). [Declared] sideways = the 20-bar average moved no more than flat_sd standard deviations over 20 bars",
              "E|The bar that touches the upper band, or the very next one, closing lower than it opens, is the Gimmee bar; sell one tick below its low (p.112-113). The order stands until a newer Gimmee bar replaces it (the book prints no lifetime; option one_bar); a later gap over the price fills at the open, unless it opens at or past the 20-bar average: then there is no room to the target (p.114), no trade, and the order is used up (at default settings on daily bars this skips SPY 5, QQQ 1, SPX from 2014 2 entries). The nearness test below is repeated each day and the order does not work while it fails. Left out, not coded: \"prices were rising\", point 1 of the printed list \"What makes it the Gimmee bar is\" (p.112-113); measuring it would be a fifth choice",
              "F|No trade if the Gimmee bar's low has touched or is very close to the middle band, if the bar is excessively long against the preceding bars, or if the next bar opens outside the Gimmee bar's range (p.114). [Declared] very close = within near_sd standard deviations; long = range over long_x times the mean range of the 10 bars before",
              "X|[Not from the book] the chapter prints no exit (p.115 is missing from our file): the trade closes when price reaches the 20-bar average, where p.114 says prices often stall",
              "X|[Option stop = 1, off by default, not from the book] also a protective stop one tick above the Gimmee bar's other extreme"],
            "Book: any time frame. Daily index/ETF/stock runs are a declared application; cash-index shorts are hypothetical exposure. No protective stop is printed, so none by default. [Unstated choices, honest count 4 (R4 #1101)] (1) what is sideways; (2) how close is very close; (3) how long is excessively long; (4) the exit."),
        def!("jr_rrh_l", "Reverse Ross Hook with 3x3 DMAC · Long", "Electronic Trading TNT III · Trend reversal", "Long", TNT3,
            &["F|In a downtrend with a Ross Hook (the jr_hook_std hook): a correction forms the Reverse Ross Hook, then the low of the Ross Hook is approached on lower than previous volume and not taken out (TNT III PDF pp.100-101, 108)",
              "E|Buy one tick above the Reverse Ross Hook once the 3-bar average of closes displaced 3 bars has turned over before the point is taken out; no fill on a gap over it (PDF pp.103-104)",
              "X|[Not from this book] stop one tick beyond the high of the failed test, working from the entry day",
              STD_X],
            "[UNVERIFIED, no book table. 4 counted choices (R4 #1272): (1) Reverse Ross Hook = the extreme of the correction once a later bar fails to go further; (2) lower volume = average volume of the rally to the test below the average of as many bars ending at the Ross Hook bar; (3) stop beyond the failed test; (4) the standard exits.]"),
        def!("jr_rrh_s", "Reverse Ross Hook with 3x3 DMAC · Short", "Electronic Trading TNT III · Trend reversal", "Short", TNT3,
            &["F|In a uptrend with a Ross Hook (the jr_hook_std hook): a correction forms the Reverse Ross Hook, then the high of the Ross Hook is approached on lower than previous volume and not taken out (TNT III PDF pp.100-101, 108)",
              "E|Sell one tick below the Reverse Ross Hook once the 3-bar average of closes displaced 3 bars has turned over before the point is taken out; no fill on a gap over it (PDF pp.103-104)",
              "X|[Not from this book] stop one tick beyond the low of the failed test, working from the entry day",
              STD_X],
            "[UNVERIFIED, no book table. 4 counted choices (R4 #1272): (1) Reverse Ross Hook = the extreme of the correction once a later bar fails to go further; (2) lower volume = average volume of the rally to the test below the average of as many bars ending at the Ross Hook bar; (3) stop beyond the failed test; (4) the standard exits.]"),
    ];
    // the volume condition is printed: refused where there is no volume
    for c in defs.iter_mut().filter(|c| c.id.starts_with("jr_rrh")) { c.needs_volume = true; }
    defs
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jr_zulu" => ("jr_zulu", "ZULU gap reversal", "Long/Short"),
        "jr_ambush" => ("jr_ambush", "AMBUSH gap fade", "Long/Short"),
        "jr_tbtb_double_cross" => ("jr_tbtb_double_cross", "Offset average double penetration", "Long/Short"),
        "jr_tbtb_second_side" => ("jr_tbtb_second_side", "Second side breakout", "Long/Short"),
        "jr_tbtb_inner_envelope" => ("jr_tbtb_inner_envelope", "Inner envelope bounce", "Long/Short"),
        "jr_tbtb_three_test" => ("jr_tbtb_three_test", "Three test entry", "Long/Short"),
        "jr_tbtb_trend" => ("jr_tbtb_trend", "Established trend entry", "Long/Short"),
        "jr_tbtb_envelope" => ("jr_tbtb_envelope", "Range envelope breakout", "Long/Short"),
        "jr_ledge_tbtb" => ("jr_ledge_tbtb", "Ledge straddle (Trading by the Book)", "Long/Short"),
        "jr_sne_l" => ("jr_sne", "Simple count (successive new extremes)", "Long"),
        "jr_sne_s" => ("jr_sne", "Simple count (successive new extremes)", "Short"),
        "jr_sne_vol_l" => ("jr_snevol", "Successive new extremes, volatility stop", "Long"),
        "jr_sne_vol_s" => ("jr_snevol", "Successive new extremes, volatility stop", "Short"),
        "jr_bb2_l" => ("jr_bb2", "Bollinger Bands Method #2", "Long"),
        "jr_bb2_s" => ("jr_bb2", "Bollinger Bands Method #2", "Short"),
        // the same methods as the held source references jr_123 / jr_hook: counted once
        "jr_123_std_l" => ("jr_123", "1-2-3 reversal", "Long · standard exits"),
        "jr_123_std_s" => ("jr_123", "1-2-3 reversal", "Short · standard exits"),
        "jr_hook_std_l" => ("jr_hook", "Ross Hook breakout", "Long · standard exits"),
        "jr_hook_std_s" => ("jr_hook", "Ross Hook breakout", "Short · standard exits"),
        "jr_hook_2tt_l" => ("jr_hook_2tt", "Ross Hook, second time through", "Long · standard exits"),
        "jr_hook_2tt_s" => ("jr_hook_2tt", "Ross Hook, second time through", "Short · standard exits"),
        "jr_rrh_l" => ("jr_rrh", "Reverse Ross Hook with 3x3 DMAC", "Long · standard exits"),
        "jr_rrh_s" => ("jr_rrh", "Reverse Ross Hook with 3x3 DMAC", "Short · standard exits"),
        "jr_camelback" => ("jr_camelback", "Camelback", "Long/Short"),
        "jr_camel_std_l" => ("jr_camelback", "Camelback", "Long"),
        "jr_camel_std_s" => ("jr_camelback", "Camelback", "Short"),
        "jr_bb123_std_l" => ("jr_bb123", "Bollinger 1-2-3", "Long"),
        "jr_bb123_std_s" => ("jr_bb123", "Bollinger 1-2-3", "Short"),
        "jr_rhythm_std_l" => ("jr_rhythm", "Rhythm trading", "Long"),
        "jr_gimmee_std_l" => ("jr_gimmee", "Gimmee bars", "Long"),
        "jr_gimmee_std_s" => ("jr_gimmee", "Gimmee bars", "Short"),
        "jr_gap_bar" => ("jr_gap_bar", "Gap second-bar reversal", "Long/Short"),
        "jr_weekly_rev" => ("jr_weekly_rev", "Weekly reversal bar", "Long/Short"),
        "jr_second_break" => ("jr_second_break", "Breakout on the other side of congestion", "Long/Short"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let mut v = params_base(id)?;
    crate::intraday_ep6::add_param(id, &mut v); // EP6 (#243, lane K63)
    Some(v)
}

fn params_base(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let tick = || p("tick_pct", "1 tick = % of the previous close (-1 = auto: 0.01% on an index/ETF, the real tick on a stock) [declared convention]", -1.0, -1.0, 0.2, 0.01);
    // the book's own market: 1 tick / price in its worked example (lead decision 23 Oct); -1 = auto stays an option
    let book_tick = |def, src| p("tick_pct", src, def, -1.0, 0.2, 0.005);
    let std = || vec![p("exit", "[Not from the book] exit: 0 = close after hold bars, 1 = 2 x ATR(5) trailing stop, 2 = first up close (shorts: first down close)", 0.0, 0.0, 2.0, 1.0),
        p("hold", "[Not from the book] bars held for exit 0 (3 / 5 / 10)", 5.0, 3.0, 10.0, 1.0), tick()];
    Some(match id {
        "jr_tbtb_double_cross" => vec![],
        "jr_tbtb_trend" => vec![p("swing", "Bars on each side of a swing high or low (choice)", 3.0, 1.0, 10.0, 1.0)],
        "jr_tbtb_inner_envelope" => vec![tick()],
        "jr_tbtb_envelope" => vec![p("at_line", "Entry: 0 = on the close beyond the line, 1 = resting stop order at the line (p.26)", 0.0, 0.0, 1.0, 1.0), tick()],
        "jr_tbtb_three_test" => vec![tick()],
        "jr_tbtb_second_side" => vec![p("hold", "Bars held before the exit on the close (choice)", 5.0, 1.0, 20.0, 1.0), tick()],
        "jr_gap_bar" => vec![tick()],
        "jr_weekly_rev" => vec![p("look", "Weeks back for the trend: the signal week closes above (below) that close (choice)", 4.0, 2.0, 12.0, 1.0), tick()],
        "jr_second_break" => vec![p("hold", "Bars held before the exit on the close (choice)", 5.0, 1.0, 20.0, 1.0), tick()],
        "jr_zulu" => vec![p("target_ticks", "Profit target, ticks (book 32)", 32.0, 8.0, 64.0, 4.0), p("stop_ticks", "Protective stop, ticks (book 16)", 16.0, 4.0, 40.0, 2.0),
            book_tick(0.04, "1 tick = % of the previous close: 0.04 = the book's soybeans (1/4 cent at 585 1/4 and 589 1/4 cents, Zulu pp.14-16); -1 = auto (0.01% on an index/ETF, the real tick on a stock) [declared]")],
        "jr_ambush" => vec![p("target_ticks", "Profit target, ticks (book 30)", 30.0, 8.0, 64.0, 2.0), p("stop_ticks", "Protective stop, ticks (book 40)", 40.0, 8.0, 80.0, 4.0),
            p("days", "Time stop: exit on the close of this day, entry day = 1 (book 8)", 8.0, 2.0, 15.0, 1.0),
            book_tick(0.1, "1 tick = % of the previous close: 0.1 = the book's grains (1/4 cent at wheat 370 1/2: 0.07%, corn 219 and 216 3/4: 0.11%; Ambush pp.12-17, rounded mean); -1 = auto (0.01% on an index/ETF, the real tick on a stock) [declared]")],
        "jr_camelback" => vec![tick()],
        "jr_ledge_tbtb" => vec![p("match_ticks", "Matching highs/lows within ticks (book 1-2)", 2.0, 0.0, 3.0, 1.0), p("with_ticks", "Entry ticks beyond the ledge with the current leg (book 1)", 1.0, 1.0, 3.0, 1.0),
            p("against_ticks", "Entry ticks beyond the ledge against the current leg (book at least 3)", 3.0, 1.0, 5.0, 1.0),
            p("match_pct", "[Not from the book] wider match: highs/lows within this % of price instead of match_ticks (0 = off, book)", 0.0, 0.0, 0.5, 0.05),
            p("prior_leg", "Trade only in the direction of the leg before the ledge (Law of Charts article PDF 6-7); the other side stays the protective stop (option, off by default)", 0.0, 0.0, 1.0, 1.0),
            p("reverse", "Reverse once when stopped at the other side of the ledge (Rules 3 and 9, p.238-239; off by default)", 0.0, 0.0, 1.0, 1.0),
            book_tick(0.015, "1 tick = % of the previous close: 0.015 = the book's S&P 500 futures (0.05 point at 348.00, TBTB p.246: 34800 - 34795); -1 = auto (0.01% on an index/ETF, the real tick on a stock) [declared]")],
        "jr_sne_vol_l" | "jr_sne_vol_s" => vec![p("correction", "Wait for a correction bar before arming the break (0 = break of the third high at once, p.141 primary entry; 1 = hook fallback only)", 0.0, 0.0, 1.0, 1.0), p("avg_bars", "Average volatility bars before entry (book 5)", 5.0, 3.0, 10.0, 1.0), p("trail_pct", "Trail: % of the maximum open profit locked in (book 50)", 50.0, 25.0, 75.0, 5.0), tick()],
        "jr_sne_l" | "jr_sne_s" => vec![p("correction", "Wait for a correction bar (1 = TNT I p.231; 0 = By the Minute 1999 recap) ", 1.0, 0.0, 1.0, 1.0), tick()],
        "jr_bb2_l" | "jr_bb2_s" => vec![p("len", "Average and band length (9 = TNT III; 20 = German Band III)", 9.0, 5.0, 30.0, 1.0), p("sd", "Standard deviations", 2.0, 1.0, 3.0, 0.5),
            p("band_exit", "Exit on a reversal bar at the band (1 = book)", 1.0, 0.0, 1.0, 1.0), tick()],
        "jr_123_std_l" | "jr_123_std_s" => { let mut v = std(); v.extend([
            p("trendline", "Lafferty p.128-131: 1 = #2 must break the prior trend line", 0.0, 0.0, 1.0, 1.0),
            p("stop_point1", "Lafferty p.130: 1 = stop beyond point 1, not point 3", 0.0, 0.0, 1.0, 1.0),
            p("target_half", "Lafferty p.130-131: 1 = exit at a 50 % retracement of the prior trend (replaces the standard exits)", 0.0, 0.0, 1.0, 1.0),
            p("trend_bars", "Bars before point 1 searched for the start of the prior trend (choice)", 60.0, 5.0, 250.0, 5.0)]); v }
        "jr_hook_2tt_l" | "jr_hook_2tt_s" | "jr_rrh_l" | "jr_rrh_s" => std(),
        "jr_camel_std_l" | "jr_camel_std_s" => vec![
            p("flat_pct", "[Not from the book] the 15-bar average is flat unless it moved more than this % of price over 3 bars", 0.1, 0.0, 1.0, 0.05),
            p("thirds", "1 = exit a third at the cost-covering level, a third at the objective, trail the last third (p.197); 0 = trail all", 0.0, 0.0, 1.0, 1.0),
            p("cover_pct", "[Not from the book] thirds only: cost-covering level, % from the entry", 0.5, 0.1, 3.0, 0.1),
            p("target_pct", "[Not from the book] thirds only: short-term objective, % from the entry", 2.0, 0.5, 10.0, 0.5), tick()],
        "jr_bb123_std_l" | "jr_bb123_std_s" => vec![
            p("avg_entry", "Entry for a 1-2-3 from the average: 0 = Trader's Trick, 1 = break of point 2 (p.267)", 0.0, 0.0, 1.0, 1.0),
            p("trend_bars", "[Declared] trend: the 20-bar average against its value this many bars earlier (0 = no test)", 20.0, 0.0, 100.0, 1.0),
            p("share", "[Declared] share taken at the average / band (p.267: some profits)", 0.5, 0.1, 0.9, 0.1),
            p("tick_pct", "Tick (-1 = the instrument's)", -1.0, -1.0, 1.0, 0.01),
        ],
        "jr_rhythm_std_l" => vec![
            p("flat_sd", "[Declared] sideways: 20-bar average change over 20 bars, in standard deviations", 1.0, 0.25, 3.0, 0.25),
            p("tick_pct", "Tick (-1 = the instrument's)", -1.0, -1.0, 1.0, 0.01),
        ],
        "jr_gimmee_std_l" | "jr_gimmee_std_s" => vec![
            p("flat_sd", "[Not from the book] sideways: the 20-bar average moved no more than this many standard deviations over 20 bars", 1.0, 0.25, 3.0, 0.25),
            p("near_sd", "[Not from the book] no trade if the Gimmee bar comes within this many standard deviations of the middle band", 0.25, 0.0, 1.0, 0.05),
            p("long_x", "[Not from the book] no trade if the Gimmee bar is longer than this many times the mean range of the 10 bars before", 2.0, 1.0, 5.0, 0.25),
            p("stop", "[Not from the book] 1 = protective stop one tick beyond the Gimmee bar's other extreme (option, off by default)", 0.0, 0.0, 1.0, 1.0),
            p("one_bar", "1 = the order lasts one bar only (option, off by default; the book prints no lifetime)", 0.0, 0.0, 1.0, 1.0), tick()],
        "jr_hook_std_l" | "jr_hook_std_s" => {
            let mut v = std();
            v.push(p("cci", "CCI(30) hook filter of Trading the Ross Hook pp.172-177: 1 = take a hook only if its breakout price gives a tradable CCI reading; only crossings in the direction of the trade count. Left out: rule 2 of p.174, entering ahead of the hook by the Trader's Trick (option, off by default)", 0.0, 0.0, 1.0, 1.0));
            v
        }
        _ => return None,
    })
}

fn getp(id: &str, p: &Params, key: &str) -> f64 {
    p.get(key).copied().unwrap_or_else(|| params(id).and_then(|s| s.iter().find(|d| d.key == key).map(|d| d.def)).unwrap_or_else(|| panic!("{id} has no param {key}")))
}

#[derive(Clone, Copy)]
struct Pos { dir: f64, e: usize, px: f64, stop: f64, tgt: f64, kind: &'static str }

fn trade(p: &Pos, k: usize, px: f64, sig: usize, why: &str) -> Trade {
    Trade { dir: p.dir, legs: vec![Leg { i: p.e, px: p.px, w: 1.0 }], exit_i: k, exit_px: px, reason: why.into(), entry_kind: p.kind, signal_i: sig, open: false, exits: vec![] }
}
fn open_trade(p: &Pos, x: &Ctx, to: usize) -> Trade {
    Trade { open: true, ..trade(p, to, x.c[to], to, "open") }
}

/// Resting stop/target on a bar after the entry bar: gapped open first, then the stop, then the target.
fn bar_exit(x: &Ctx, k: usize, d: f64, stop: f64, tgt: f64) -> Option<(f64, &'static str)> {
    let (o, h, l) = (x.o[k], x.h[k], x.l[k]);
    let beyond = |a: f64, b: f64| if d > 0.0 { a <= b } else { a >= b }; // a at or past the stop side of b
    if stop.is_finite() && beyond(o, stop) { return Some((o, "stop")); }
    if tgt.is_finite() && beyond(tgt, o) { return Some((o, "target")); }
    if stop.is_finite() && beyond(if d > 0.0 { l } else { h }, stop) { return Some((stop, "stop")); }
    if tgt.is_finite() && beyond(tgt, if d > 0.0 { h } else { l }) { return Some((tgt, "target")); }
    None
}
/// Exits proven on the entry bar (see module conventions).
fn entry_bar_exit(x: &Ctx, k: usize, p: &Pos) -> Option<(f64, &'static str)> {
    let d = p.dir;
    let (ext_lo, ext_hi) = if d > 0.0 { (x.l[k], x.h[k]) } else { (x.h[k], x.l[k]) };
    let past = |a: f64, b: f64| if d > 0.0 { a <= b } else { a >= b };
    let (stop_by, tgt_by) = if p.kind == "stop" { (x.c[k], ext_hi) } else { (ext_lo, x.c[k]) };
    if p.stop.is_finite() && past(stop_by, p.stop) { return Some((p.stop, "stop")); }
    if p.tgt.is_finite() && past(p.tgt, tgt_by) { return Some((p.tgt, "target")); }
    None
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    // own list, not reviewed(): the jr4_ cards run in joe_ross_at4
    if !REVIEWED.contains(&id) || to >= x.c.len() || from > to {
        return None;
    }
    if id == "jr_tbtb_double_cross" { return Some(jrtbtb::double_cross(x, from, to)); } // no order level, so no tick setting
    let g = |k: &str| getp(id, p, k);
    if id == "jr_tbtb_trend" { return Some(jrtbtb::trend(x, from, to, g("swing").round().max(1.0) as usize)); } // limit orders, no tick
    let tp = g("tick_pct");
    let c = &x.c;
    // one tick for orders worked during bar k (k >= 1)
    let tick = |k: usize| match (tp < 0.0, x.stock_tick()) { (true, Some(t)) => t, (true, None) => c[k - 1] * 0.01 / 100.0, (false, _) => c[k - 1] * tp / 100.0 };
    let from = from.max(1);
    Some(match id {
        "jr_zulu" => {
            let Some((from, to)) = crate::intraday_ep6::window(id, x, from, to, p) else { return Some(vec![]) }; // EP6 #243 (c)
            zulu(x, from, to, g("target_ticks"), g("stop_ticks"), &tick, crate::intraday_ep6::on(id, p)) // EP6 (#243, lane K63)
        }
        "jr_camelback" => camelback(x, from, to, &tick),
        // a stock's cents go through x.dollars, so they read right on split-adjusted bars (R4 #1379)
        "jr_tbtb_second_side" => jrtbtb::second_side(x, from, to, &|k| if tp < 0.0 && x.stock_tick().is_some() { x.dollars(k - 1, tick(k)) } else { tick(k) }, g("hold").round().max(1.0) as usize),
        "jr_tbtb_envelope" => jrtbtb::envelope(x, from, to, &|k| if tp < 0.0 && x.stock_tick().is_some() { x.dollars(k - 1, tick(k)) } else { tick(k) }, g("at_line") >= 0.5, crate::intraday_ep6::on(id, p)),
        "jr_tbtb_inner_envelope" => jrtbtb::inner_envelope(x, from, to, &|k| if tp < 0.0 && x.stock_tick().is_some() { x.dollars(k - 1, tick(k)) } else { tick(k) }, crate::intraday_ep6::on(id, p)),
        "jr_tbtb_three_test" => jrtbtb::three_test(x, from, to, &|k| if tp < 0.0 && x.stock_tick().is_some() { x.dollars(k - 1, tick(k)) } else { tick(k) }, crate::intraday_ep6::on(id, p)),
        "jr_gap_bar" => jrtnt3::gap_bar(x, from, to, &tick, crate::intraday_ep6::on(id, p)),
        "jr_weekly_rev" => jrtnt3::weekly_reversal(x, from, to, &tick, g("look").round().max(1.0) as usize),
        "jr_second_break" => jrtnt3::second_break(x, from, to, &tick, g("hold").round().max(1.0) as usize, crate::intraday_ep6::on(id, p)),
        "jr_ambush" => ambush(x, from, to, g("target_ticks"), g("stop_ticks"), g("days").round().max(1.0) as usize, &tick),
        "jr_ledge_tbtb" => ledge(x, from, to, g("match_ticks"), g("match_pct"), g("with_ticks"), g("against_ticks"), g("prior_leg") >= 0.5, g("reverse") >= 0.5, &tick),
        "jr_sne_l" | "jr_sne_s" => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            let lv = sne_levels(x, to, d, g("correction") >= 0.5, &tick);
            violation_trades(x, from, to, d, &lv, &tick, None, &[])
        }
        "jr_sne_vol_l" | "jr_sne_vol_s" => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            let lv = sne_levels(x, to, d, g("correction") >= 0.5, &tick);
            vol_trades(x, from, to, d, &lv, &tick, g("avg_bars").round().max(2.0) as usize, g("trail_pct") / 100.0)
        }
        "jr_camel_std_l" | "jr_camel_std_s" => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            let lv = camel_levels(x, to, d, g("flat_pct"), &tick);
            let parts = [g("cover_pct"), g("target_pct")];
            violation_trades(x, from, to, d, &lv, &tick, None, if g("thirds") >= 0.5 { &parts } else { &[] })
        }
        "jr_bb123_std_l" | "jr_bb123_std_s" => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            bb123(x, from, to, d, g("avg_entry") >= 0.5, g("trend_bars").round().max(0.0) as usize, g("share"), &tick)
        }
        "jr_rhythm_std_l" => {
            let lv = rhythm_levels(x, to, g("flat_sd"), &tick);
            violation_trades(x, from, to, 1.0, &lv, &tick, None, &[])
        }
        "jr_gimmee_std_l" | "jr_gimmee_std_s" => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            gimmee(x, from, to, d, g("flat_sd"), g("near_sd"), g("long_x"), g("stop") >= 0.5, g("one_bar") >= 0.5, &tick)
        }
        "jr_bb2_l" | "jr_bb2_s" => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            let (lv, band) = bb2_levels(x, to, d, g("len").round().max(2.0) as usize, g("sd"), &tick);
            violation_trades(x, from, to, d, &lv, &tick, (g("band_exit") >= 0.5).then_some(&band[..]), &[])
        }
        _ => {
            let d = if id.ends_with("_l") { 1.0 } else { -1.0 };
            let (f123, hooks) = formations(x, to, d, &tick);
            let atr5 = atr(x.r, 5);
            let hook = id.starts_with("jr_hook");
            let mut lv = if hook { hooks } else { f123 };
            if id.starts_with("jr_hook_2tt") { lv = second_time(x, d, &lv, &tick); }
            if id.starts_with("jr_rrh") { lv = reverse_hook(x, -d, &formations(x, to, -d, &tick).1, &tick); }
            if id.starts_with("jr_hook_std") && g("cci") >= 0.5 { cci_filter(x, to, d, &mut lv, &tick); }
            let (mut tg, mut mode) = (Vec::new(), g("exit").round() as i64);
            if id.starts_with("jr_123") {
                if g("trendline") >= 0.5 || g("target_half") >= 0.5 { tg = trend_break(x, d, &mut lv, g("trend_bars").round().max(5.0) as usize, g("trendline") >= 0.5); }
                if g("stop_point1") >= 0.5 { for a in lv.iter_mut().flatten() { a.p3 = a.p1; } }
                if g("target_half") >= 0.5 { mode = -1; } else { tg.clear(); }
            }
            std_trades(x, from, to, d, &lv, hook, mode, g("hold").round().max(1.0) as usize, &atr5, &tick, &tg)
        }
    })
}

/// Lafferty, Single Stock Futures p.128-131 (R4 #1223): #2 breaks the trend line that ran before #1. The prior trend starts at the
/// highest high (mirror: lowest low) of the `n` bars before #1; the line joins it to the latest later swing high (above both
/// neighbours) before #1; broken when a high from #1 to the order bar passes it. Returns the per-bar 50 % retracement target.
fn trend_break(x: &Ctx, d: f64, lv: &mut [Option<Armed>], n: usize, need_break: bool) -> Vec<f64> {
    let lo = |i: usize| if d > 0.0 { x.l[i] } else { -x.h[i] };
    let hi = |i: usize| if d > 0.0 { x.h[i] } else { -x.l[i] };
    let mut tg = vec![f64::NAN; lv.len()];
    for k in 0..lv.len() {
        let Some(a) = lv[k] else { continue };
        let found = (0..k).rev().find(|&i| lo(i) == a.p1).and_then(|one| {
            let start = (one.saturating_sub(n)..one).fold(None, |b: Option<usize>, i| if b.is_none_or(|b| hi(i) >= hi(b)) { Some(i) } else { b })?;
            let second = (start + 1..one).rev().find(|&i| hi(i) > hi(i - 1) && hi(i) > hi(i + 1) && hi(i) < hi(start));
            let broke = second.is_some_and(|s| {
                let slope = (hi(s) - hi(start)) / (s - start) as f64;
                (one..k).any(|i| hi(i) > hi(start) + slope * (i - start) as f64)
            });
            (broke || !need_break).then(|| { let half = a.p1 + (hi(start) - a.p1) / 2.0; if d > 0.0 { half } else { -half } })
        });
        match found { Some(t) => tg[k] = t, None => lv[k] = None }
    }
    tg
}

/// Camelback (ch.23): orders for bar k come from the bars up to k-1; the stop trails the previous bars' extremes from the bar after entry.
fn camelback(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (top, bot) = (crate::connors::sma(h, 40), crate::connors::sma(l, 40));
    let mut ema = c.to_vec();
    for i in 1..ema.len() { ema[i] = ema[i - 1] + (c[i] - ema[i - 1]) * 2.0 / 16.0; }
    let mk = |d: f64, e: usize, px: f64, k: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: k, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e - 1, open, exits: vec![] };
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64)> = None; // direction, entry bar, price, stop
    let mut order: Option<(f64, f64)> = None; // direction, level
    for k in from.max(2)..=to {
        let t = tick(k);
        // the local extreme at k-2 is known at the close of k-1; a bar back inside the channel drops the order
        let s = k - 2;
        if s >= 1 {
            if l[s - 1] > l[s] && l[k - 1] > l[s] && l[s] > top[s] { order = (h[k - 1] < h[s] + t).then_some((1.0, h[s] + t)); }
            if h[s - 1] < h[s] && h[k - 1] < h[s] && h[s] < bot[s] { order = (l[k - 1] > l[s] - t).then_some((-1.0, l[s] - t)); }
        }
        if let Some((d, _)) = order { if (d > 0.0 && !(l[k - 1] > top[k - 1])) || (d < 0.0 && !(h[k - 1] < bot[k - 1])) { order = None; } }
        let flat_before = pos.is_none();
        if let Some((d, e, px, stop)) = pos {
            let stop = if d > 0.0 { stop.max(l[k - 1] - t) } else { stop.min(h[k - 1] + t) };
            pos = Some((d, e, px, stop));
            if (d > 0.0 && l[k] <= stop) || (d < 0.0 && h[k] >= stop) {
                out.push(mk(d, e, px, k, if d > 0.0 { o[k].min(stop) } else { o[k].max(stop) }, "trailed stop", false));
                pos = None;
            }
        }
        let Some((d, lvl)) = order else { continue };
        if d * (o[k] - lvl) > 0.0 { order = None; continue; } // gap past the level: no entry
        if (d > 0.0 && h[k] >= lvl) || (d < 0.0 && l[k] <= lvl) {
            order = None;
            if flat_before && d * (ema[k - 1] - ema[k - 2]) > 0.0 { pos = Some((d, k, lvl, if d > 0.0 { f64::MIN } else { f64::MAX })); }
        }
    }
    if let Some((d, e, px, _)) = pos { out.push(mk(d, e, px, to, c[to], "open", true)); }
    out
}

// ---------------------------------------------------------------- course packages

/// ZULU with EP6 (#243, lane K63): with `on`, a held bar with the stop and the target both inside the range is walked on the
/// real 1-minute path (intraday_ep6::stop_target), and an entry bar whose outcome differs between its two extreme orders is
/// walked on the minutes too (the stop entry where the minutes reach it, a gapped minute at its open; then the stop and the
/// target as reached), in place of the entry-bar proof rule; days without minutes keep the daily rules.
fn zulu(x: &Ctx, from: usize, to: usize, tt: f64, st: f64, tick: &dyn Fn(usize) -> f64, on: bool) -> Vec<Trade> {
    use crate::intraday_ep6::{bar_segs, mark, resolve_conv, stop_target, Day, Ev, Seg};
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (Vec::new(), None);
    let mut od = Day::Plain;
    for k in from..=to {
        if let Some(p) = &pos {
            let (r, day) = stop_target(x, k, p.dir, p.stop, p.tgt, on, ("stop", "target"), || bar_exit(x, k, p.dir, p.stop, p.tgt));
            od = od.worst(day);
            if let Some((px, why)) = r {
                let mut t = trade(p, k, px, k, why);
                mark(&mut t, od);
                out.push(t);
                pos = None;
            }
            continue; // a new trade needs a flat book at the previous close
        }
        let t = tick(k);
        let new = if o[k] < l[k - 1] && h[k] >= l[k - 1] + t {
            let px = l[k - 1] + t;
            Some(Pos { dir: 1.0, e: k, px, stop: px - st * t, tgt: px + tt * t, kind: "stop" })
        } else if o[k] > h[k - 1] && l[k] <= h[k - 1] - t {
            let px = h[k - 1] - t;
            Some(Pos { dir: -1.0, e: k, px, stop: px + st * t, tgt: px - tt * t, kind: "stop" })
        } else { None };
        if let Some(mut p) = new {
            // (entered at, exit)
            let mut z: (Option<f64>, Option<(f64, &'static str)>) = (None, None);
            let day = if on {
                let (d, lv) = (p.dir, p.px);
                // the 16 / 32 ticks are counted from the actual fill ("below / above your entry", p.12-13): a minute that
                // gaps through the entry level fills at its open and moves both levels with it
                let lv_of = |f: f64| (f - d * st * t, f + d * tt * t);
                let walk = |w: &mut (Option<f64>, Option<(f64, &'static str)>), sg: &[Seg]| -> Vec<Ev> {
                    let mut ev = vec![];
                    for g in sg {
                        if w.1.is_some() { break; }
                        let Some(f) = w.0 else {
                            if g.up() == (d > 0.0) && g.inside(lv) {
                                let px = g.fill(lv); w.0 = Some(px); ev.push(Ev { k: 0, px, up: d > 0.0 });
                                let tg = lv_of(px).1;
                                if !g.gap && (Seg { a: g.restart(lv), b: g.b, gap: false }).inside(tg) { w.1 = Some((tg, "target")); ev.push(Ev { k: 2, px: tg, up: d > 0.0 }); }
                            }
                            continue;
                        };
                        let (sp, tg) = lv_of(f);
                        if g.up() == (d > 0.0) { if g.inside(tg) { w.1 = Some((g.fill(tg), "target")); ev.push(Ev { k: 2, px: g.fill(tg), up: d > 0.0 }); } }
                        else if g.inside(sp) { w.1 = Some((g.fill(sp), "stop")); ev.push(Ev { k: 1, px: g.fill(sp), up: d < 0.0 }); }
                    }
                    ev
                };
                let pc = Pos { ..p };
                resolve_conv(x, k, true, &mut z, |w: &mut (Option<f64>, Option<(f64, &'static str)>)| { w.0 = Some(pc.px); w.1 = entry_bar_exit(x, k, &pc); },
                    |w: &mut (Option<f64>, Option<(f64, &'static str)>), hf: bool| walk(w, &bar_segs(o[k], h[k], l[k], x.c[k], hf)), walk)
            } else { z = (Some(p.px), entry_bar_exit(x, k, &p)); Day::Plain };
            let Some(fill) = z.0 else { continue }; // the minutes never reached the entry level: no trade
            if fill != p.px { (p.stop, p.tgt) = (fill - p.dir * st * t, fill + p.dir * tt * t); } // levels from the actual fill
            p.px = fill;
            od = day;
            if let Some((px, why)) = z.1 { let mut t = trade(&p, k, px, k, why); mark(&mut t, od); out.push(t); } else { pos = Some(p); }
        }
    }
    if let Some(p) = pos { let mut t = open_trade(&p, x, to); mark(&mut t, od); out.push(t); }
    out
}

fn ambush(x: &Ctx, from: usize, to: usize, tt: f64, st: f64, days: usize, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (Vec::new(), None);
    for k in from..=to {
        let t = tick(k);
        // today's signal: gap up -> buy limit at yesterday's high, gap down -> sell limit at yesterday's low, filled
        // when prices trade back to it during the day
        let sig = if o[k] > h[k - 1] && l[k] <= h[k - 1] { Some((1.0, h[k - 1])) } else if o[k] < l[k - 1] && h[k] >= l[k - 1] { Some((-1.0, l[k - 1])) } else { None };
        let enter = |d: f64, px: f64, out: &mut Vec<Trade>| -> Option<Pos> {
            let p = Pos { dir: d, e: k, px, stop: px - d * st * t, tgt: px + d * tt * t, kind: "limit" };
            if let Some((xp, why)) = entry_bar_exit(x, k, &p) { out.push(trade(&p, k, xp, k, why)); None } else { Some(p) }
        };
        if let Some(p) = pos.take() {
            let d = p.dir;
            let opp = sig.filter(|s| s.0 == -d);
            let gap = if (d > 0.0 && o[k] <= p.stop) || (d < 0.0 && o[k] >= p.stop) { Some("stop") }
                else if (d > 0.0 && o[k] >= p.tgt) || (d < 0.0 && o[k] <= p.tgt) { Some("target") } else { None };
            if let Some(why) = gap {
                out.push(trade(&p, k, o[k], k, why));
                // only the reversing (opposite) order was working today
                if let Some((nd, lv)) = opp { pos = enter(nd, lv, &mut out); }
            } else if let Some((nd, lv)) = opp {
                out.push(trade(&p, k, lv, k, "reversed"));
                pos = enter(nd, lv, &mut out);
            } else if let Some((px, why)) = bar_exit(x, k, d, p.stop, p.tgt) {
                out.push(trade(&p, k, px, k, why));
            } else if k + 1 - p.e >= days {
                out.push(trade(&p, k, c[k], k, "time stop (market on close)"));
            } else {
                pos = Some(p);
            }
            continue;
        }
        if let Some((d, lv)) = sig { pos = enter(d, lv, &mut out); }
    }
    if let Some(p) = pos { out.push(open_trade(&p, x, to)); }
    out
}

// ---------------------------------------------------------------- Trading by the Book ledge

/// Leg direction of every bar (declared swing convention): +1 up, -1 down, carried when undecided.
fn legs(x: &Ctx, to: usize) -> Vec<i8> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut v = vec![0i8; to + 1];
    for t in 1..=to {
        let (up, dn) = (h[t] > h[t - 1], l[t] < l[t - 1]);
        v[t] = match (up, dn) {
            (true, false) => 1,
            (false, true) => -1,
            (true, true) if c[t] > o[t] => 1,
            (true, true) if c[t] < o[t] => -1,
            _ => v[t - 1],
        };
    }
    v
}

/// The ledge ending at bar t: (high, low) of the longest qualifying 3-10 bar window, or None.
fn ledge_at(x: &Ctx, t: usize, earliest: usize, tol: f64) -> Option<(f64, f64, usize)> {
    let (h, l) = (&x.h, &x.l);
    for n in (3..=10usize).rev() {
        if n > t + 1 || t + 1 - n < earliest { continue; }
        let s = t + 1 - n;
        let hi = (s..=t).map(|i| h[i]).fold(f64::NEG_INFINITY, f64::max);
        let lo = (s..=t).map(|i| l[i]).fold(f64::INFINITY, f64::min);
        let pair = |near: &dyn Fn(usize) -> bool| (s..=t).any(|i| near(i) && (i + 2..=t).any(|j| near(j)));
        if pair(&|i| h[i] >= hi - tol) && pair(&|i| l[i] <= lo + tol) {
            return Some((hi, lo, s));
        }
    }
    None
}

fn ledge(x: &Ctx, from: usize, to: usize, mt: f64, mp: f64, wt: f64, at: f64, prior_leg: bool, reverse: bool, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let lg = legs(x, to);
    // first bar of the leg two legs before the current one, for every bar (Rule 10)
    let mut start2 = vec![0usize; to + 1];
    let mut starts: Vec<usize> = vec![0];
    for t in 1..=to {
        if lg[t] != lg[t - 1] { starts.push(t); }
        start2[t] = if starts.len() >= 3 { starts[starts.len() - 3] } else { 0 };
    }
    let (mut out, mut pos): (Vec<Trade>, Option<(Pos, f64, f64)>) = (Vec::new(), None); // (pos, ledge hi, ledge lo)
    let mut turned = false; // the open position is itself the reversal
    // Rule 9: stopped at the other side of the ledge, take that breakout, with the first entry as its stop
    let flip = |p: &Pos, hi: f64, lo: f64, px: f64, k: usize| {
        let d = -p.dir;
        (px == p.stop && (if p.dir > 0.0 { px < lo } else { px > hi }) || (px - p.stop) * p.dir < 0.0)
            .then(|| Pos { dir: d, e: k, px, stop: p.px, tgt: if d > 0.0 { hi + (hi - lo) } else { lo - (hi - lo) }, kind: "stop" })
    };
    for k in from..=to {
        if let Some((p, hi, lo)) = &mut pos {
            let day = k - p.e + 1;
            if day >= 4 {
                out.push(trade(p, k, o[k], k - 1, "day 4 open"));
                pos = None;
                continue;
            }
            if let Some((px, why)) = bar_exit(x, k, p.dir, p.stop, p.tgt) {
                out.push(trade(p, k, px, k, why));
                // a moved stop lies inside or beyond the ledge on the trade's side and is not reversed (p.246)
                let r = (reverse && !turned && why != "target").then(|| flip(p, *hi, *lo, px, k)).flatten();
                let (h_, l_) = (*hi, *lo);
                pos = None;
                if let Some(q) = r {
                    turned = true;
                    match entry_bar_exit(x, k, &q) { Some((v, w)) => out.push(trade(&q, k, v, k, w)), None => pos = Some((q, h_, l_)) }
                }
                continue;
            }
            // Rule 7: after two bars out of the ledge (closed beyond it), stop one tick beyond the second bar
            if day == 2 {
                let out2 = |i: usize| if p.dir > 0.0 { c[i] > *hi } else { c[i] < *lo };
                if out2(p.e) && out2(k) {
                    let s = if p.dir > 0.0 { l[k] - tick(k + 1) } else { h[k] + tick(k + 1) };
                    p.stop = if p.dir > 0.0 { p.stop.max(s) } else { p.stop.min(s) };
                }
            }
            continue;
        }
        turned = false;
        let t = k - 1;
        let tk = tick(k);
        let tol = if mp > 0.0 { c[t] * mp / 100.0 } else { mt * tk };
        let Some((hi, lo, first)) = ledge_at(x, t, start2[t], tol) else { continue };
        let (bo, so) = if lg[t] > 0 { (wt, at) } else if lg[t] < 0 { (at, wt) } else { (at, at) };
        let (buy, sell) = (hi + bo * tk, lo - so * tk);
        if o[k] >= buy || o[k] <= sell { continue; } // stop-limit: no fill through a gap, the ledge is gone
        let height = hi - lo;
        let mk = |d: f64| if d > 0.0 { Pos { dir: 1.0, e: k, px: buy, stop: sell, tgt: hi + height, kind: "stop" } } else { Pos { dir: -1.0, e: k, px: sell, stop: buy, tgt: lo - height, kind: "stop" } };
        let (mut bh, mut sh) = (h[k] >= buy, l[k] <= sell);
        let both = bh && sh;
        if prior_leg {
            // [declared] prior leg = the leg in force on the bar before the ledge's first bar; one entry order only
            let side = if first >= 1 { lg[first - 1] } else { 0 };
            let other_first = if side > 0 { sh && !(bh && buy - o[k] <= o[k] - sell) } else { bh && !(sh && o[k] - sell < buy - o[k]) };
            bh &= side > 0;
            sh &= side < 0;
            // the protective side traded before the entry: only the close proves a later stop (entry_bar_exit)
            if (bh || sh) && other_first {
                let p = mk(if bh { 1.0 } else { -1.0 });
                if let Some((px, why)) = entry_bar_exit(x, k, &p) { out.push(trade(&p, k, px, k, why)); } else { pos = Some((p, hi, lo)); }
                continue;
            }
            if both && (bh || sh) {
                // the entry side is nearer the open, so the stop side traded after the entry
                let p = mk(if bh { 1.0 } else { -1.0 });
                out.push(trade(&p, k, p.stop, k, "stop (both sides traded on the entry bar)"));
                if let Some(q) = reverse.then(|| flip(&p, hi, lo, p.stop, k)).flatten() {
                    turned = true;
                    match entry_bar_exit(x, k, &q) { Some((v, w)) => out.push(trade(&q, k, v, k, w)), None => pos = Some((q, hi, lo)) }
                }
                continue;
            }
        }
        let p = match (bh, sh) {
            (true, true) => {
                let d = if buy - o[k] <= o[k] - sell { 1.0 } else { -1.0 };
                let p = mk(d);
                out.push(trade(&p, k, p.stop, k, "stop (both sides traded on the entry bar)"));
                if let Some(q) = reverse.then(|| flip(&p, hi, lo, p.stop, k)).flatten() {
                    turned = true;
                    match entry_bar_exit(x, k, &q) { Some((v, w)) => out.push(trade(&q, k, v, k, w)), None => pos = Some((q, hi, lo)) }
                }
                continue;
            }
            (true, false) => mk(1.0),
            (false, true) => mk(-1.0),
            _ => continue,
        };
        if let Some((px, why)) = entry_bar_exit(x, k, &p) { out.push(trade(&p, k, px, k, why)); } else { pos = Some((p, hi, lo)); }
    }
    if let Some((p, _, _)) = pos { out.push(open_trade(&p, x, to)); }
    out
}

// ---------------------------------------------------------------- signal levels + violation exit

/// Entry levels per bar for the simple count: lv[k] = raw level (third high / third low) working during bar k.
/// The setup process does not depend on trades: a touch of level +/- 1 tick (or a gap through it) uses the setup up.
fn sne_levels(x: &Ctx, to: usize, d: f64, need_corr: bool, tick: &dyn Fn(usize) -> f64) -> Vec<f64> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let mut lv = vec![f64::NAN; to + 1];
    let (mut level, mut corrected) = (f64::NAN, false);
    let ext = |i: usize| if d > 0.0 { h[i] > h[i - 1] } else { l[i] < l[i - 1] }; // new extreme in the trade direction
    let opp = |i: usize| if d > 0.0 { l[i] < l[i - 1] } else { h[i] > h[i - 1] }; // correction / opposite extreme
    for k in 1..=to {
        if level.is_finite() && (corrected || !need_corr) {
            lv[k] = level;
            let e = level + d * tick(k);
            let gap = if d > 0.0 { o[k] >= e } else { o[k] <= e };
            let hit = if d > 0.0 { h[k] >= e } else { l[k] <= e };
            if gap || hit { level = f64::NAN; }
        }
        if k >= 3 && ext(k) && ext(k - 1) && ext(k - 2) {
            level = if d > 0.0 { h[k] } else { l[k] };
            corrected = opp(k);
        } else if level.is_finite() {
            if opp(k) { corrected = true; }
            if k >= 3 && opp(k) && opp(k - 1) && opp(k - 2) { level = f64::NAN; } // three opposite extremes cancel
        }
    }
    lv
}

/// Bollinger Method #2 levels: touch-bar extreme working during bar k, and the band for the reversal-bar exit.
fn bb2_levels(x: &Ctx, to: usize, d: f64, n: usize, k_sd: f64, tick: &dyn Fn(usize) -> f64) -> (Vec<f64>, Vec<f64>) {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut lv = vec![f64::NAN; to + 1];
    let mut band = vec![f64::NAN; to + 1];
    let mut ma = vec![f64::NAN; to + 1];
    for i in n - 1..=to {
        let w = &c[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt();
        ma[i] = m;
        band[i] = m + d * k_sd * sd;
    }
    let (mut state, mut level) = (0i8, f64::NAN);
    for k in 0..=to {
        if k >= 1 && level.is_finite() {
            lv[k] = level;
            let e = level + d * tick(k);
            let gap = if d > 0.0 { o[k] >= e } else { o[k] <= e };
            let hit = if d > 0.0 { h[k] >= e } else { l[k] <= e };
            if gap || hit { level = f64::NAN; }
        }
        if !ma[k].is_finite() { continue; }
        let side = if l[k] > ma[k] { 1 } else if h[k] < ma[k] { -1 } else { 0 };
        if side != 0 {
            if side as f64 != d { level = f64::NAN; } // cleanly into the opposite channel
            state = side;
        } else if state as f64 == d {
            level = if d > 0.0 { h[k] } else { l[k] }; // the latest bar touching the average
        }
    }
    (lv, band)
}

/// Entry at level +/- 1 tick from a flat book (no fill on a gap), exit on a violation of the previous bar's
/// extreme (one tick beyond it) from the bar after entry, or on a reversal bar at the band.
/// `parts`: scale-out levels in % from the entry, each takes one third (empty = whole position on the trail).
/// A bar reaching both the trailing stop and a level counts as stopped (module conventions).
#[allow(clippy::too_many_arguments)]
fn violation_trades(x: &Ctx, from: usize, to: usize, d: f64, lv: &[f64], tick: &dyn Fn(usize) -> f64, band: Option<&[f64]>, parts: &[f64]) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (Vec::new(), None);
    let mut taken: Vec<(usize, f64, f64)> = vec![];
    let take = |p: &Pos, k: usize, entry_bar: bool, taken: &mut Vec<(usize, f64, f64)>| {
        while let Some(&pct) = parts.get(taken.len()) {
            let tgt = p.px * (1.0 + d * pct / 100.0);
            let open_past = !entry_bar && (o[k] - tgt) * d >= 0.0;
            if !open_past && (if d > 0.0 { h[k] } else { l[k] } - tgt) * d < 0.0 { break; }
            taken.push((k, if open_past { o[k] } else { tgt }, 1.0 / 3.0));
        }
    };
    let close = |mut t: Trade, taken: &mut Vec<(usize, f64, f64)>| {
        if !taken.is_empty() {
            let rest = 1.0 - taken.iter().map(|e| e.2).sum::<f64>();
            t.exits = std::mem::take(taken);
            t.exits.push((t.exit_i, t.exit_px, rest));
            t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum();
        }
        t
    };
    for k in from..=to {
        if let Some(p) = &pos {
            let s = if d > 0.0 { l[k - 1] - tick(k) } else { h[k - 1] + tick(k) };
            if let Some((px, _)) = bar_exit(x, k, d, s, f64::NAN) {
                out.push(close(trade(p, k, px, k, if d > 0.0 { "lower low (violation)" } else { "higher high (violation)" }), &mut taken));
                pos = None;
                continue;
            }
            take(p, k, false, &mut taken);
            if let Some(b) = band {
                let rev = if d > 0.0 { h[k] >= b[k] && c[k] < o[k] } else { l[k] <= b[k] && c[k] > o[k] };
                if b[k].is_finite() && rev {
                    out.push(close(trade(p, k, c[k], k, "reversal bar at the band"), &mut taken));
                    pos = None;
                }
            }
            continue;
        }
        if !lv[k].is_finite() { continue; }
        let e = lv[k] + d * tick(k);
        let gap = if d > 0.0 { o[k] >= e } else { o[k] <= e };
        let hit = if d > 0.0 { h[k] >= e } else { l[k] <= e };
        if !gap && hit {
            let p = Pos { dir: d, e: k, px: e, stop: f64::NAN, tgt: f64::NAN, kind: "stop" };
            take(&p, k, true, &mut taken);
            pos = Some(p);
        }
    }
    if let Some(p) = pos { out.push(close(open_trade(&p, x, to), &mut taken)); }
    out
}

/// Camelback (Trading Manual ch.23 pp.189-192): the order above the high (below the low) of the latest local extreme
/// of bars entirely outside the 40-bar channel, working while the 15-bar EMA trends the trade's way.
fn camel_levels(x: &Ctx, to: usize, d: f64, flat_pct: f64, tick: &dyn Fn(usize) -> f64) -> Vec<f64> {
    const N: usize = 40;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut ema = vec![c[0]; to + 1];
    for k in 1..=to { ema[k] = ema[k - 1] + (c[k] - ema[k - 1]) * 2.0 / 16.0; }
    let mut out = vec![f64::NAN; to + 1];
    let mut armed: Option<f64> = None;
    for k in 1..=to {
        if let Some(level) = armed {
            if k >= 4 && (ema[k - 1] - ema[k - 2]) * d > 0.0 && (ema[k - 1] - ema[k - 4]) * d > c[k - 1] * flat_pct / 100.0 {
                out[k] = level;
            }
            let e = level + d * tick(k);
            if if d > 0.0 { o[k] >= e || h[k] >= e } else { o[k] <= e || l[k] <= e } { armed = None; }
        }
        if k + 1 < N { continue; }
        let side = if d > 0.0 { h } else { l };
        let band = side[k + 1 - N..=k].iter().sum::<f64>() / N as f64;
        let outside = if d > 0.0 { l[k] > band } else { h[k] < band };
        let local = if d > 0.0 { l[k] < l[k - 1] } else { h[k] > h[k - 1] };
        if !outside { armed = None; } else if local { armed = Some(if d > 0.0 { h[k] } else { l[k] }); }
    }
    out
}

/// Bollinger 1-2-3 (Trading Manual ch.30 pp.259-267). Prices are mirrored by `d`, so one path serves both sides.
#[allow(clippy::too_many_arguments)]
fn bb123(x: &Ctx, from: usize, to: usize, d: f64, avg_break: bool, trend_bars: usize, share: f64, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    const N: usize = 20;
    let (f, _) = formations(x, to, d, tick);
    let op = |i: usize| d * x.o[i];
    let cl = |i: usize| d * x.c[i];
    let hi = |i: usize| if d > 0.0 { x.h[i] } else { -x.l[i] };
    let lo = |i: usize| if d > 0.0 { x.l[i] } else { -x.h[i] };
    let (mut ma, mut sd) = (vec![f64::NAN; to + 1], vec![f64::NAN; to + 1]);
    for k in N - 1..=to {
        let w = &x.c[k + 1 - N..=k];
        let m = w.iter().sum::<f64>() / N as f64;
        ma[k] = d * m;
        sd[k] = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / N as f64).sqrt();
    }
    struct P { e: usize, px: f64, stop: f64, band: bool, taken: Option<(usize, f64)> }
    let close = |p: &P, k: usize, px: f64, why: &str, open: bool| {
        let exits = p.taken.map(|(i, t)| vec![(i, d * t, share), (k, d * px, 1.0 - share)]).unwrap_or_default();
        let exit_px = if exits.is_empty() { d * px } else { exits.iter().map(|e| e.1 * e.2).sum() };
        Trade { dir: d, legs: vec![Leg { i: p.e, px: d * p.px, w: 1.0 }], exit_i: k, exit_px, reason: why.into(), entry_kind: "stop", signal_i: k, open, exits }
    };
    let target = |p: &P, k: usize| if p.band { ma[k - 1] } else { ma[k - 1] + 2.0 * sd[k - 1] };
    let (mut out, mut pos): (Vec<Trade>, Option<P>) = (Vec::new(), None);
    for k in from.max(2 * N)..=to {
        if let Some(p) = &mut pos {
            if op(k) <= p.stop || lo(k) <= p.stop {
                out.push(close(p, k, op(k).min(p.stop), "stop", false));
                pos = None;
                continue;
            }
            let t = target(p, k);
            if p.taken.is_none() && t > p.px && hi(k) >= t { p.taken = Some((k, op(k).max(t))); }
        } else {
            let Some(a) = f[k] else { continue };
            let (level, p3, p1) = (a.level, a.p3, a.p1); // formations() already returns the mirrored scale
            if trend_bars > 0 && (k < 1 + trend_bars + N || ma[k - 1] <= ma[k - 1 - trend_bars]) { continue; }
            let Some(one) = (0..k).rev().find(|&i| lo(i) <= p1) else { continue };
            if one + 1 < N { continue; }
            let band = lo(one) <= ma[one] - 2.0 * sd[one];
            if !band && !(lo(one) <= ma[one] && hi(one) >= ma[one]) { continue; }
            let e = if band || avg_break {
                level + tick(k)
            } else {
                // Trader's Trick: the previous bar is a correction bar, at most the third in a row
                let t = k - 1;
                let n = (1..=t).rev().take(4).take_while(|&i| hi(i) <= hi(i - 1)).count();
                if n == 0 || n > 3 || hi(t) + tick(k) >= level { continue; }
                hi(t) + tick(k)
            };
            if op(k) >= e || hi(k) < e { continue; }
            let mut p = P { e: k, px: e, stop: p3 - tick(k), band, taken: None };
            if cl(k) <= p.stop {
                out.push(close(&p, k, p.stop, "stop", false));
                continue;
            }
            let t = target(&p, k);
            if t > p.px && hi(k) >= t { p.taken = Some((k, t)); }
            pos = Some(p);
        }
        // stops for the next bar
        let Some(p) = &mut pos else { continue };
        let tk = tick(k + 1);
        if hi(k) >= ma[k - 1] + 2.0 * sd[k - 1] { p.stop = p.stop.max(lo(k) - x.dollars(k, tk)); }
        if p.taken.is_some() {
            p.stop = p.stop.max(p.px);
            if let Some(i) = (p.e + 1..k).rev().find(|&i| lo(i) < lo(i - 1) && lo(i) < lo(i + 1)) { p.stop = p.stop.max(lo(i) - x.dollars(i, tk)); }
        }
    }
    if let Some(p) = pos { out.push(close(&p, to, cl(to), "open", true)); }
    out
}

/// The rhythm cycle low as known once bar k has closed (p.106-107): count as many bars again from point 3, then, from the first bar after
/// that count and after its top, the next low before a bar with a higher low and a higher high.
fn cycle_low(h: &[f64], l: &[f64], one: usize, three: usize, k: usize) -> Option<usize> {
    let end = three + (three - one + 1); // last bar of the second count
    if k <= end { return None; }
    let top = (three + 1..=end).fold(three + 1, |b, i| if h[i] > h[b] { i } else { b });
    let from = end.max(top) + 1;
    let i = (from..k).find(|&i| h[i + 1] > h[i] && l[i + 1] > l[i])?;
    Some((from..=i).fold(from, |b, j| if l[j] < l[b] { j } else { b }))
}

/// Rhythm trading (Trading Manual ch.13 pp.105-109): the order working during each bar. Price-only, independent of trades.
fn rhythm_levels(x: &Ctx, to: usize, flat_sd: f64, tick: &dyn Fn(usize) -> f64) -> Vec<f64> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let (f, _) = formations(x, to, 1.0, tick);
    let stat: Vec<(f64, f64)> = (0..=to).map(|k| {
        if k < 19 { return (f64::NAN, f64::NAN); }
        let w = &x.c[k - 19..=k];
        let m = w.iter().sum::<f64>() / 20.0;
        (m, (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 20.0).sqrt())
    }).collect();
    let sideways = |t: usize| t >= 39 && (stat[t].0 - stat[t - 20].0).abs() <= flat_sd * stat[t].1;
    let mut lv = vec![f64::NAN; to + 1];
    let mut start: Option<(usize, usize)> = None; // (point 1, point 3), waiting for the cycle low
    let mut beat: Option<(usize, usize)> = None; // (last rhythm low, cycle)
    for k in 1..=to {
        if let Some((low, cycle)) = beat {
            let exp = low + cycle;
            if !sideways(k - 1) || k > exp + 2 {
                beat = None;
            } else if k >= exp {
                lv[k] = h[k - 1];
                let e = h[k - 1] + tick(k);
                if o[k] >= e || h[k] >= e { beat = Some((k - 1, cycle)); }
            }
        }
        if let Some((one, three)) = start {
            if l[k] <= l[one] {
                start = None;
            } else if let Some(low) = cycle_low(h, l, one, three, k) {
                if sideways(k) { beat = Some((low, low - one)); }
                start = None;
            }
        }
        if start.is_none() && beat.is_none() {
            let Some(a) = f[k] else { continue };
            let found = (0..k).rev().find(|&i| l[i] <= a.p1).zip((0..k).rev().find(|&i| l[i] <= a.p3));
            if let Some((one, three)) = found {
                if three > one && (5..=10).contains(&(three - one + 1)) && sideways(k) { start = Some((one, three)); }
            }
        }
    }
    lv
}

/// Gimmee bar (Trading Manual ch.14 pp.110-114): a reversal bar at a Bollinger band in a sideways market, entered beyond
/// its extreme on the next bar, out at the 20-bar average.
#[allow(clippy::too_many_arguments)]
fn gimmee(x: &Ctx, from: usize, to: usize, d: f64, flat_sd: f64, near_sd: f64, long_x: f64, stop: bool, one_bar: bool, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    const N: usize = 20;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (mut ma, mut sd) = (vec![f64::NAN; to + 1], vec![f64::NAN; to + 1]);
    for k in N - 1..=to {
        let w = &c[k + 1 - N..=k];
        ma[k] = w.iter().sum::<f64>() / N as f64;
        sd[k] = (w.iter().map(|v| (v - ma[k]).powi(2)).sum::<f64>() / N as f64).sqrt();
    }
    // `near` is the side of a bar facing the band, `far` the side facing the average
    let near = |k: usize| if d > 0.0 { l[k] } else { h[k] };
    let far = |k: usize| if d > 0.0 { h[k] } else { l[k] };
    let touched = |k: usize| (near(k) - (ma[k] - d * 2.0 * sd[k])) * d <= 0.0;
    let gimmee_bar = |s: usize| {
        s >= 2 * N - 1
            && (touched(s) || touched(s - 1))
            && (c[s] - o[s]) * d > 0.0
            && (ma[s] - ma[s - N]).abs() <= flat_sd * sd[s]
            && (far(s) - (ma[s] - d * near_sd * sd[s])) * d < 0.0
            && h[s] - l[s] <= long_x * (s - 10..s).map(|i| h[i] - l[i]).sum::<f64>() / 10.0
    };
    // the order is price-only, like the level cards: a newer Gimmee bar replaces it and a touch uses it up, in a trade or not
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (Vec::new(), None);
    let mut order: Option<usize> = None; // the Gimmee bar
    for k in 1..=to {
        let was_in = pos.is_some();
        if let Some(p) = &pos {
            if let Some((px, why)) = bar_exit(x, k, d, p.stop, ma[k - 1]) {
                out.push(trade(p, k, px, k, why));
                pos = None;
            }
        }
        if gimmee_bar(k - 1) { order = Some(k - 1); } else if one_bar { order = None; }
        let Some(s) = order else { continue };
        // p.114: an opening outside the Gimmee bar's range on the very next bar cancels the order
        if k == s + 1 && (o[k] > h[s] || o[k] < l[s]) { order = None; continue; }
        // p.114 nearness, repeated with the average known the day before: meanwhile the order does not work
        if (far(s) - (ma[k - 1] - d * near_sd * sd[k - 1])) * d >= 0.0 { continue; }
        let level = far(s) + d * tick(k);
        if (far(k) - level) * d < 0.0 { continue; }
        order = None;
        if was_in || k < from { continue; }
        let e = if (o[k] - level) * d > 0.0 { o[k] } else { level };
        // p.114: a gap to or past the average leaves no room to the target; no trade
        if (ma[k - 1] - e) * d <= 0.0 { continue; }
        let st = if stop { near(s) - d * tick(k) } else { f64::NAN };
        let p = Pos { dir: d, e: k, px: e, stop: st, tgt: ma[k - 1], kind: "stop" };
        match entry_bar_exit(x, k, &p) {
            Some((px, why)) => out.push(trade(&p, k, px, k, why)),
            None => pos = Some(p),
        }
    }
    if let Some(p) = pos { out.push(open_trade(&p, x, to)); }
    out
}

/// jr_sne_vol: entry as violation_trades (level +/- 1 tick, no fill on a gap); from the bar after entry the stop starts one
/// average volatility (mean high-low of the `nb` bars before entry) from the entry; once the maximum open profit reaches
/// one average volatility the stop is entry + `trail` of the maximum open profit (breakeven included). Never loosened.
fn vol_trades(x: &Ctx, from: usize, to: usize, d: f64, lv: &[f64], tick: &dyn Fn(usize) -> f64, nb: usize, trail: f64) -> Vec<Trade> {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let (mut out, mut pos): (Vec<Trade>, Option<(Pos, f64, f64)>) = (Vec::new(), None); // (position, average volatility, max open profit)
    for k in from..=to {
        if let Some((p, av, mfe)) = pos.as_mut() {
            if let Some((px, _)) = bar_exit(x, k, d, p.stop, f64::NAN) {
                out.push(trade(p, k, px, k, "volatility stop"));
                pos = None;
            } else {
                *mfe = mfe.max(d * (if d > 0.0 { h[k] } else { l[k] } - p.px));
                if *mfe >= *av {
                    let s = p.px + d * trail * *mfe;
                    p.stop = if d > 0.0 { p.stop.max(s) } else { p.stop.min(s) };
                }
            }
            continue;
        }
        if !lv[k].is_finite() || k < nb { continue; }
        let e = lv[k] + d * tick(k);
        let gap = if d > 0.0 { o[k] >= e } else { o[k] <= e };
        let hit = if d > 0.0 { h[k] >= e } else { l[k] <= e };
        if !gap && hit {
            let av = (k - nb..k).map(|i| h[i] - l[i]).sum::<f64>() / nb as f64;
            pos = Some((Pos { dir: d, e: k, px: e, stop: e - d * av, tgt: f64::NAN, kind: "stop" }, av, 0.0));
        }
    }
    if let Some((p, _, _)) = pos { out.push(open_trade(&p, x, to)); }
    out
}

// ---------------------------------------------------------------- Law of Charts 1-2-3 and Ross Hook

/// An order working during one bar: raw level (entry = level +/- 1 tick), the stop reference (point 3; NaN for a
/// hook, whose stop is set on the entry bar) and the cancel level (point 1; NaN for a hook).
#[derive(Clone, Copy)]
pub struct Armed { pub level: f64, pub p3: f64, pub p1: f64 }

/// Scan the 1-2-3 formation and the first hook after each breakout in direction d (+1 = 1-2-3 low / buy).
/// Price-only state machine (independent of trades). Returns per-bar working orders (1-2-3, hook).
/// Mirrored scale: `lo` is the point-1/3 side, `hi` the point-2 (entry) side, so one code path serves both directions.
pub fn formations(x: &Ctx, to: usize, d: f64, tick: &dyn Fn(usize) -> f64) -> (Vec<Option<Armed>>, Vec<Option<Armed>>) { formations_life(x, to, d, tick, 3) }

/// `formations` with the number of bars a hook's order works; `usize::MAX` = until broken or replaced by a newer 1-2-3 breakout.
pub fn formations_life(x: &Ctx, to: usize, d: f64, tick: &dyn Fn(usize) -> f64, life: usize) -> (Vec<Option<Armed>>, Vec<Option<Armed>>) {
    let (o, h, l) = (&x.o, &x.h, &x.l);
    let lo = |i: usize| if d > 0.0 { l[i] } else { -h[i] };
    let hi = |i: usize| if d > 0.0 { h[i] } else { -l[i] };
    let op = |i: usize| if d > 0.0 { o[i] } else { -o[i] };
    let mut f = vec![None; to + 1];
    let mut hk = vec![None; to + 1];
    // p1, p2 (candidate), p2 confirmed, p3 (lowest low after p2), armed
    let (mut p1, mut p2, mut p3): (Option<usize>, usize, usize) = (None, 0, 0);
    let (mut p2ok, mut armed, mut lh, mut ll) = (false, false, false, false);
    // hook watch: (bar of the latest new extreme since the breakout, hook bar once formed)
    let mut watch: Option<(usize, Option<usize>)> = None;
    for k in 0..=to {
        // 1. orders working during bar k (state from the close of bar k-1)
        let mut breakout = false;
        if armed && k >= 1 {
            let a = p1.unwrap();
            f[k] = Some(Armed { level: hi(p2), p3: lo(p3), p1: lo(a) });
            let e = hi(p2) + tick(k);
            if op(k) >= e || hi(k) >= e { breakout = true; }
        }
        if let Some((_, Some(j))) = watch {
            if k - j > life {
                watch = None;
            } else if k > j {
                hk[k] = Some(Armed { level: hi(j - 1), p3: f64::NAN, p1: f64::NAN });
                let e = hi(j - 1) + tick(k);
                if op(k) >= e || hi(k) >= e { watch = None; }
            }
        }
        // 2. bar k updates the hook watch and the formation
        if let Some((m, None)) = watch {
            if k > m {
                watch = Some(if hi(k) <= hi(k - 1) { (m, Some(k)) } else { (k, None) });
            }
        }
        // point 2 exceeded before the order was working: the formation broke out without an entry
        if !breakout && p1.is_some() && p2ok && !armed && hi(k) > hi(p2) { breakout = true; }
        if breakout {
            watch = Some((k, None));
            p1 = None; p2ok = false; armed = false;
            continue;
        }
        let a = match p1 {
            Some(a) if lo(k) > lo(a) => a,
            _ => {
                // first bar, or a bar at/below point 1 (nullified): the new point 1, also the first point-2 candidate
                p1 = Some(k); p2 = k; p2ok = false; armed = false; lh = false; ll = false;
                continue;
            }
        };
        if !p2ok {
            if hi(k) > hi(p2) {
                p2 = k; lh = false; ll = false;
            } else if k <= p2 + 3 {
                if hi(k) < hi(k - 1) { lh = true; }
                if lo(k) < lo(k - 1) { ll = true; }
                if lh && ll {
                    p2ok = true;
                    p3 = p2 + 1;
                    for i in p2 + 1..=k { if lo(i) <= lo(p3) { p3 = i; } }
                }
            }
            if !p2ok { continue; }
        } else if lo(k) <= lo(p3) {
            p3 = k; armed = false;
        }
        // point 3: within two bars after it, a higher-high bar and a higher-low bar (bar to bar)
        if !armed && p3 >= a + 3 {
            let end = k.min(p3 + 2);
            let up = (p3 + 1..=end).any(|i| hi(i) > hi(i - 1));
            let hl = (p3 + 1..=end).any(|i| lo(i) > lo(i - 1));
            if up && hl { armed = true; }
        }
    }
    (f, hk)
}

/// TNT III PDF pp.252-254: from the hook orders (three bars), those that ran out unbroken wait for the second break of the point.
fn second_time(x: &Ctx, d: f64, hk: &[Option<Armed>], tick: &dyn Fn(usize) -> f64) -> Vec<Option<Armed>> {
    let hi = |i: usize| if d > 0.0 { x.h[i] } else { -x.l[i] };
    let mut out = vec![None; hk.len()];
    let mut wait: Option<(Armed, u8)> = None; // 0 = first break to come, 1 = broke once, 2 = back inside: order working
    let mut run = 0;
    for k in 0..hk.len() {
        if let Some((a, state)) = wait {
            let through = hi(k) >= a.level + tick(k);
            if state == 2 { out[k] = Some(a); }
            wait = match (state, through) { (0, true) => Some((a, 1)), (1, false) => Some((a, 2)), (2, true) => None, _ => wait };
        }
        run = match hk[k] { Some(a) if k > 0 && hk[k - 1].is_some_and(|p| p.level == a.level) => run + 1, Some(_) => 1, None => 0 };
        if let Some(a) = hk[k].filter(|a| run == 3 && hi(k) < a.level + tick(k)) { wait = Some((a, 0)); }
    }
    out
}

/// TNT III PDF pp.99-108. `u` = direction of the old trend (the trade is against it); levels come back mirrored for -u.
fn reverse_hook(x: &Ctx, u: f64, hooks: &[Option<Armed>], tick: &dyn Fn(usize) -> f64) -> Vec<Option<Armed>> {
    let hi = |i: usize| if u > 0.0 { x.h[i] } else { -x.l[i] };
    let lo = |i: usize| if u > 0.0 { x.l[i] } else { -x.h[i] };
    // 3x3 DMAC of bar k, known before it opens
    let dm = |k: usize| u * (x.c[k - 5] + x.c[k - 4] + x.c[k - 3]) / 3.0;
    let vol = |a: usize, b: usize| (a..=b).map(|i| x.r[i].volume.filter(|v| *v > 0.0)).sum::<Option<f64>>().map(|v| v / (b - a + 1) as f64);
    let mut out = vec![None; hooks.len()];
    // Ross Hook bar; correction extreme; whether a later bar failed to go further; test extreme bar; lower volume and not reached
    let mut st: Option<(usize, usize, bool, Option<usize>)> = None;
    for k in 1..hooks.len() {
        // a new hook order starts: the Ross Hook point is the bar before the first correction bar
        if hooks[k].is_some() && hooks[k - 1].is_none() && k >= 2 { st = Some((k - 2, k - 1, false, None)); }
        if let Some((m, r, ok, t)) = st {
            let mut done = false;
            if let Some(t) = t.filter(|&t| ok && k >= 6 && hi(k - 1) < hi(t) && dm(k) < dm(k - 1)) {
                let n = t - r;
                if m + 1 >= n && matches!((vol(r + 1, t), vol(m + 1 - n, m)), (Some(a), Some(b)) if a < b) {
                    out[k] = Some(Armed { level: -u * u * lo(r), p3: -u * u * hi(t), p1: f64::NAN });
                }
            }
            // the Ross Hook point taken out, or the Reverse Ross Hook taken out (with or without the signals): over
            if hi(k) > hi(m) { done = true; }
            if ok && lo(k) <= lo(r) - tick(k) { done = true; }
            st = if done { None } else if lo(k) < lo(r) { Some((m, k, false, None)) } else {
                let t = if k > r && hi(k) > hi(k - 1) && t.is_none_or(|t| hi(k) > hi(t)) { Some(k) } else { t };
                Some((m, r, ok || k > r, t))
            };
        }
    }
    out
}

// Trading the Ross Hook pp.172-177, rules 1 and 3-6, in the mirrored scale (CCI * d). Visible lines -100, 0, +100;
// invisible 150, 175, ... CCI(30) on typical prices; the printed divisor "1.5 x mean deviation" is read as 0.015.
fn cci_next(line: f64) -> f64 {
    if line < 0.0 { 0.0 } else if line < 100.0 { 100.0 } else if line < 150.0 { 150.0 } else { line + 25.0 }
}
fn cci_floor(v: f64) -> Option<f64> {
    if v >= 150.0 { Some(150.0 + 25.0 * ((v - 150.0) / 25.0).floor()) } else if v >= 100.0 { Some(100.0) } else if v >= 0.0 { Some(0.0) } else if v >= -100.0 { Some(-100.0) } else { None }
}
/// Highest line passed since the last reset, after a close moving from `prev` to `cur`.
fn cci_top(mut top: Option<f64>, prev: f64, cur: f64) -> Option<f64> {
    if let Some(t) = top {
        // rule 4: a recrossed invisible line has to be crossed again; rule 6: two recrossed visible lines reset
        let t2 = if t > 100.0 && cur < t { cci_floor(cur).map_or(100.0, |f| f.max(100.0)) } else { t };
        top = if cur < t.min(100.0) - 100.0 { None } else { Some(t2) };
    }
    if let Some(f) = cci_floor(cur) {
        if prev < f { top = Some(top.map_or(f, |t| t.max(f))); }
    }
    top
}
/// The reading the hook breakout has to reach. Nothing passed: two visible lines must be projectable (rule 1).
fn cci_need(top: Option<f64>, two: bool, cur: f64) -> f64 {
    match top {
        // rule 1 (p.174, p.176): -100 and 0 both passed is tradable, the reading only has to hold 0
        Some(t) if two && t == 0.0 => 0.0,
        Some(t) => cci_next(t),
        None if cur < -100.0 => 0.0,
        None if cur < 0.0 => 100.0,
        None => cci_next(cci_floor(cur).unwrap_or(0.0).max(100.0)),
    }
}
/// Drop the hook orders whose breakout would not give a tradable CCI reading ("projectable": the breakout price
/// stands for today's typical price).
fn cci_filter(x: &Ctx, to: usize, d: f64, lv: &mut [Option<Armed>], tick: &dyn Fn(usize) -> f64) {
    const N: usize = 30;
    let tp: Vec<f64> = (0..=to).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.0).collect();
    let cci = |w: &[f64]| crate::books::joe_ross_math::cci_from_typical_prices(w, 0.015).map(|v| v * d);
    let (mut top, mut prev): (Option<f64>, Option<f64>) = (None, None);
    let mut two = false; // -100 passed since the last reset
    for k in 1..=to {
        if lv[k].is_some() {
            let ok = k >= N && prev.is_some_and(|cur| {
                let e = lv[k].map_or(f64::NAN, |a| d * a.level + d * tick(k));
                let mut w = tp[k + 1 - N..k].to_vec();
                w.push(e);
                cci(&w).is_some_and(|v| v >= cci_need(top, two, cur))
            });
            if !ok { lv[k] = None; }
        }
        if k + 1 >= N {
            if let Some(cur) = cci(&tp[k + 1 - N..=k]) {
                let last = prev.unwrap_or(cur);
                top = cci_top(top, last, cur);
                two = top.is_some() && (two || (last < -100.0 && cur >= -100.0));
                prev = Some(cur);
            }
        }
    }
}

/// Entries from a flat book at the working level + 1 tick (no fill through a gap; a 1-2-3 order is cancelled by a
/// bar reaching point 1), with the book's initial stop and the user's standard exits.
#[allow(clippy::too_many_arguments)]
fn std_trades(x: &Ctx, from: usize, to: usize, d: f64, lv: &[Option<Armed>], hook: bool, mode: i64, hold: usize, atr5: &[f64], tick: &dyn Fn(usize) -> f64, tg: &[f64]) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let s = |v: f64| if d > 0.0 { v } else { -v }; // back from the mirrored scale
    let past = |a: f64, b: f64| if d > 0.0 { a <= b } else { a >= b }; // a at or beyond the stop b
    let (mut out, mut pos): (Vec<Trade>, Option<Pos>) = (Vec::new(), None);
    let (mut best, mut trail) = (f64::NAN, f64::NAN);
    for k in from..=to {
        if let Some(p) = &mut pos {
            if hook && k == p.e + 1 {
                p.stop = if d > 0.0 { l[p.e - 1].min(l[p.e]) - tick(k) } else { h[p.e - 1].max(h[p.e]) + tick(k) };
            }
            let mut stop = p.stop;
            let mut why = "initial stop";
            if mode == 1 {
                if k > p.e + 1 { best = if d > 0.0 { best.max(h[k - 1]) } else { best.min(l[k - 1]) }; }
                let lv = best - d * 2.0 * atr5[k - 1];
                if lv.is_finite() { trail = if trail.is_finite() { if d > 0.0 { trail.max(lv) } else { trail.min(lv) } } else { lv }; }
                if trail.is_finite() && (!stop.is_finite() || (if d > 0.0 { trail > stop } else { trail < stop })) { stop = trail; why = "2 x ATR(5) trailing stop"; }
            }
            if stop.is_finite() && past(o[k], stop) { out.push(trade(p, k, o[k], k, why)); pos = None; continue; }
            if stop.is_finite() && past(if d > 0.0 { l[k] } else { h[k] }, stop) { out.push(trade(p, k, stop, k, why)); pos = None; continue; }
            if p.tgt.is_finite() && d * (if d > 0.0 { h[k] } else { l[k] } - p.tgt) >= 0.0 {
                out.push(trade(p, k, if d * (o[k] - p.tgt) > 0.0 { o[k] } else { p.tgt }, k, "target"));
                pos = None; continue;
            }
            if mode == 0 && k >= p.e + hold { out.push(trade(p, k, c[k], k, &format!("{hold} bars held"))); pos = None; continue; }
            if mode == 2 && (if d > 0.0 { c[k] > c[k - 1] } else { c[k] < c[k - 1] }) {
                out.push(trade(p, k, c[k], k, if d > 0.0 { "first up close" } else { "first down close" }));
                pos = None;
            }
            continue;
        }
        let Some(a) = lv[k] else { continue };
        let e = s(a.level) + d * tick(k);
        if past(e, o[k]) { continue; } // the open is already at or beyond the entry: no fill (gap)
        if !(if d > 0.0 { h[k] >= e } else { l[k] <= e }) { continue; }
        if !hook && (if d > 0.0 { l[k] <= s(a.p1) } else { h[k] >= s(a.p1) }) { continue; } // point 1 reached: cancelled
        let stop = if hook { f64::NAN } else { s(a.p3) - d * tick(k) };
        let tgt = tg.get(k).copied().unwrap_or(f64::NAN);
        if tgt.is_finite() && d * (tgt - e) <= 0.0 { continue; } // the entry is already at or past the target
        let p = Pos { dir: d, e: k, px: e, stop, tgt, kind: "stop" };
        best = e;
        trail = f64::NAN;
        if stop.is_finite() && past(c[k], stop) { out.push(trade(&p, k, stop, k, "initial stop")); continue; }
        // a buy stop below the target: the bar's high past the target comes after the entry
        if tgt.is_finite() && d * (if d > 0.0 { h[k] } else { l[k] } - tgt) >= 0.0 { out.push(trade(&p, k, tgt, k, "target")); continue; }
        pos = Some(p);
    }
    if let Some(p) = pos { out.push(open_trade(&p, x, to)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "SPY".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    fn tp(t: f64) -> Params { Params::from([("tick_pct".to_string(), t)]) }

    #[test]
    fn second_time_through_skips_the_first_break() {
        // hook point 10: three bars without a break, then a break, a bar back inside, the break that is traded
        let h = [9.0, 10.0, 9.5, 9.6, 9.7, 10.5, 9.8, 10.4, 9.0];
        let r = rows(&h.map(|h| (h - 0.5, h, h - 1.0, h - 0.5)));
        let x = Ctx::new(&r, &r, &[]);
        let mut hk = vec![None; h.len()];
        for k in 2..5 { hk[k] = Some(Armed { level: 10.0, p3: f64::NAN, p1: f64::NAN }); }
        let out = second_time(&x, 1.0, &hk, &|_| 0.01);
        assert_eq!((0..h.len()).filter(|&k| out[k].is_some()).collect::<Vec<_>>(), vec![7]);
        let t = std_trades(&x, 0, h.len() - 1, 1.0, &out, true, 0, 3, &atr(&r, 5), &|_| 0.01, &[]);
        assert!(t.len() == 1 && t[0].legs[0].i == 7 && (t[0].legs[0].px - 10.01).abs() < 1e-9 && t[0].signal_i == t[0].exit_i);
    }

    #[test]
    fn reverse_hook_needs_turned_average_and_thin_test() {
        // hook point 20 (bar 5), RRh low 16 (bar 7), test to 18.5 (bar 9), violation on bar 12
        let h = [12.0, 14.0, 16.0, 18.0, 19.0, 20.0, 19.0, 17.5, 18.0, 18.5, 18.0, 17.0, 16.5];
        let l = [11.0, 12.0, 14.0, 16.0, 17.0, 18.0, 17.0, 16.0, 16.5, 16.6, 16.2, 16.1, 15.6];
        let run = |thin: f64| {
            let mut r = rows(&std::array::from_fn::<_, 13, _>(|i| (l[i] + 0.5, h[i], l[i], l[i] + 0.5)));
            for (i, b) in r.iter_mut().enumerate() { b.volume = Some(if i == 8 || i == 9 { thin } else { 1000.0 }); }
            let x = Ctx::new(&r, &r, &[]);
            let mut hk = vec![None; h.len()];
            for k in 7..10 { hk[k] = Some(Armed { level: 20.0, p3: f64::NAN, p1: f64::NAN }); }
            let lv = reverse_hook(&x, 1.0, &hk, &|_| 0.01);
            std_trades(&x, 0, h.len() - 1, -1.0, &lv, false, 0, 3, &atr(&r, 5), &|_| 0.01, &[])
        };
        let t = run(500.0);
        assert!(t.len() == 1 && t[0].legs[0].i == 12 && (t[0].legs[0].px - 15.99).abs() < 1e-9 && t[0].signal_i == t[0].exit_i, "{:?}", t.iter().map(|t| (t.legs[0].i, t.legs[0].px)).collect::<Vec<_>>());
        assert!(run(2000.0).is_empty());
    }

    #[test]
    fn second_time_and_reverse_hook_cards_run_through_run() {
        let r = rows(&[(9.0, 10.0, 8.0, 9.0); 20]);
        let x = Ctx::new(&r, &r, &[]);
        for id in ["jr_hook_2tt_l", "jr_hook_2tt_s", "jr_rrh_l", "jr_rrh_s"] { assert!(run(id, &x, 0, r.len() - 1, &Params::new()).is_some(), "{id}"); }
    }

    #[test]
    fn camelback_buys_the_break_of_the_local_low_and_trails_the_stop() {
        // 45 rising bars lift the channel and the EMA; bar 45 dips (local low), 47 breaks its high, 49 falls through the trailed low
        let mut v: Vec<(f64, f64, f64, f64)> = (0..45).map(|i| { let b = 100.0 + 3.0 * i as f64; (b, b + 1.0, b - 1.0, b + 0.5) }).collect();
        v.extend([(232.0, 233.0, 228.0, 232.0), (232.0, 232.5, 230.0, 232.0), (232.0, 236.0, 231.0, 235.0), (235.0, 238.0, 234.0, 237.0), (237.0, 237.5, 229.0, 230.0)]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let t = camelback(&x, 0, r.len() - 1, &|_| 0.0); // held card: run() refuses it
        let q = t.last().unwrap();
        assert_eq!((q.dir, q.legs[0].i, q.legs[0].px, q.exit_i, q.exit_px), (1.0, 47, 233.0, 49, 234.0));
    }

    #[test]
    fn run_leaves_jr4_cci_to_its_own_module() {
        let r = rows(&[(100.0, 101.0, 99.0, 100.0); 3]);
        assert!(reviewed("jr4_cci") && run("jr4_cci", &Ctx::new(&r, &r, &[]), 0, 2, &Params::new()).is_none());
    }

    #[test]
    fn catalogue_ids_are_reviewed_live_and_have_params() {
        let cat = catalogue();
        assert_eq!(cat.iter().filter(|d| d.id != "jr_camelback").count(), REVIEWED.len());
        for d in cat.iter().filter(|d| d.id != "jr_camelback") {
            assert!(reviewed(d.id) && d.status == Status::Live && d.book.starts_with("jr_") && d.claim.is_none(), "{}", d.id);
            assert!(params(d.id).is_some() && family_of(d.id).is_some(), "{}", d.id);
        }
    }
    #[test]
    fn cci_tradable_readings_follow_the_book() {
        // rules 3-6, pp.174-175
        let top = cci_top(cci_top(None, -120.0, -50.0), -50.0, 20.0); // passed -100 and 0
        assert_eq!((top, cci_need(top, true, 20.0)), (Some(0.0), 0.0)); // p.176: through two lines, tradable
        assert_eq!(cci_need(cci_top(None, -50.0, 20.0), false, 20.0), 100.0); // only 0 passed
        let top = cci_top(top, 20.0, 180.0); // at +175: next line +200
        assert_eq!(cci_need(top, false, 180.0), 200.0);
        let top = cci_top(top, 180.0, 160.0); // rule 4: recrossed +175, cross it again
        assert_eq!(cci_need(top, false, 160.0), 175.0);
        let top = cci_top(top, 160.0, 50.0); // one visible line recrossed
        assert_eq!(cci_need(top, false, 50.0), 150.0);
        assert_eq!(cci_top(top, 50.0, -10.0), None); // rule 6
        assert_eq!(cci_need(None, false, -10.0), 100.0);
    }
    #[test]
    fn bollinger_123_from_the_lower_band_takes_half_then_leaves_at_breakeven() {
        let mut v: Vec<(f64, f64, f64, f64)> = vec![(100.0, 101.0, 99.0, 100.0); 40];
        v.extend([
            (91.0, 92.0, 90.0, 91.5), // 40: point 1, through the lower band
            (92.0, 93.0, 91.0, 92.5),
            (92.5, 95.0, 92.0, 94.5), // 42: point 2
            (94.0, 94.5, 91.8, 93.0),
            (93.0, 93.8, 91.5, 92.0), // 44: point 3
            (92.0, 94.2, 92.0, 94.0),
            (94.0, 96.0, 93.8, 95.8), // 46: entry one tick above point 2
            (96.0, 101.0, 95.5, 100.0), // 47: the average is reached
            (99.0, 99.5, 90.0, 91.0), // 48: back through the entry price
        ]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let p = Params::from([("tick_pct".to_string(), 0.01), ("trend_bars".to_string(), 0.0)]);
        let t = run("jr_bb123_std_l", &x, 0, v.len() - 1, &p).unwrap();
        let px = 95.0 + 94.0 * 0.0001;
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].exits.len()), (1, 46, 48, 2));
        assert!((t[0].legs[0].px - px).abs() < 1e-9 && (t[0].exits[1].1 - px).abs() < 1e-9);
        // the short card on the mirrored bars takes the same trade
        let m: Vec<(f64, f64, f64, f64)> = v.iter().map(|b| (200.0 - b.0, 200.0 - b.2, 200.0 - b.1, 200.0 - b.3)).collect();
        let r = rows(&m);
        let t = run("jr_bb123_std_s", &Ctx::new(&r, &r, &[]), 0, m.len() - 1, &p).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].exits.len(), t[0].dir), (1, 46, 48, 2, -1.0));
    }

    #[test]
    fn ledge_prior_leg_books_the_stop_when_both_sides_trade_on_the_entry_bar() {
        // rising leg, a ledge 110/108 and a bar that opens near the buy side and trades through both
        let mut v: Vec<(f64, f64, f64, f64)> = (0..10).map(|i| { let b = 90.0 + 2.0 * i as f64; (b, b + 1.5, b - 0.5, b + 1.0) }).collect();
        v.extend([(109.0, 110.0, 108.0, 109.0), (109.0, 109.5, 108.5, 109.0), (109.0, 110.0, 108.0, 109.0), (109.8, 111.0, 107.0, 110.0)]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let p = Params::from([("tick_pct".to_string(), 0.01), ("prior_leg".to_string(), 1.0)]);
        let t = run("jr_ledge_tbtb", &x, 0, v.len() - 1, &p).unwrap();
        let last = t.last().unwrap();
        assert_eq!((last.legs[0].i, last.exit_i, last.dir, last.reason.as_str()), (13, 13, 1.0, "stop (both sides traded on the entry bar)"));
        let mut p = p;
        p.insert("reverse".into(), 1.0);
        let t = run("jr_ledge_tbtb", &x, 0, v.len() - 1, &p).unwrap();
        let (a, b) = (&t[t.len() - 2], &t[t.len() - 1]);
        assert_eq!((b.dir, b.legs[0].i, b.legs[0].px), (-1.0, 13, a.exit_px));
    }
    #[test]
    fn rhythm_cycle_low_matches_the_printed_example_and_ignores_a_dip_in_the_second_count() {
        // p.106-107: point 1 at bar 1, point 3 at bar 7, counted on to bar 14, low at 16, confirmed by bar 17
        let (mut h, mut l) = (vec![20.0; 18], vec![15.0; 18]);
        h[9] = 25.0; // top of the second count
        (h[11], l[11]) = (19.0, 11.0); // a dip inside the second count, turned up by bar 12
        (h[15], l[15], h[16], l[16]) = (19.0, 13.0, 18.0, 12.0);
        (h[17], l[17]) = (21.0, 14.0);
        assert_eq!(cycle_low(&h, &l, 1, 7, 16), None); // bar 17, which confirms it, has not closed
        assert_eq!(cycle_low(&h, &l, 1, 7, 17), Some(16)); // 16 - 1 = 15 steps
    }

    #[test]
    fn gimmee_buys_the_reversal_at_the_lower_band_and_exits_at_the_average() {
        // flat market swinging 99/101, then a dip through the lower band that closes up
        let mut v: Vec<(f64, f64, f64, f64)> = (0..45).map(|i| { let c = if i % 2 == 0 { 99.0 } else { 101.0 }; (c, c + 0.6, c - 0.6, c) }).collect();
        v.push((97.0, 98.2, 96.5, 98.0)); // gimmee bar
        v.push((98.0, 100.5, 97.9, 100.3)); // entry above 98.2, average about 99.9 reached
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jr_gimmee_std_l", &x, 0, v.len() - 1, &tp(0.01)).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (46, 46, "target"));
        // an opening gap above the gimmee bar cancels the order
        v[46] = (98.5, 100.5, 98.4, 100.3);
        let r2 = rows(&v);
        assert!(run("jr_gimmee_std_l", &Ctx::new(&r2, &r2, &[]), 0, v.len() - 1, &tp(0.01)).unwrap().is_empty());
        // the order stands: a quiet bar, then a gap through the price fills at the open
        v[46] = (98.0, 98.1, 97.5, 97.9);
        v.push((98.6, 99.0, 98.4, 98.8));
        let r3 = rows(&v);
        let x = Ctx::new(&r3, &r3, &[]);
        let t = run("jr_gimmee_std_l", &x, 0, v.len() - 1, &tp(0.01)).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px), (1, 47, 98.6));
        // a gap past the average is no trade and uses the order up
        v[47] = (101.0, 101.5, 100.8, 101.2);
        v.push((98.0, 98.5, 97.8, 98.4));
        let r4 = rows(&v);
        assert!(run("jr_gimmee_std_l", &Ctx::new(&r4, &r4, &[]), 0, v.len() - 1, &tp(0.01)).unwrap().is_empty());
        let one = Params::from([("tick_pct".to_string(), 0.01), ("one_bar".to_string(), 1.0)]);
        assert!(run("jr_gimmee_std_l", &x, 0, r3.len() - 1, &one).unwrap().is_empty());
    }

    #[test]
    fn camelback_buys_over_the_local_low_and_takes_thirds() {
        // 40 rising bars fill the channel, then a lower low (local low) far above it, then its high is broken
        let mut v: Vec<(f64, f64, f64, f64)> = (0..45).map(|i| { let p = 100.0 + 2.0 * i as f64; (p, p + 1.0, p - 1.0, p) }).collect();
        v.push((188.0, 188.5, 185.0, 188.0)); // local low, high 188.5
        v.push((188.0, 195.0, 187.0, 194.0)); // entry above 188.5
        v.push((194.0, 195.0, 180.0, 181.0)); // trail: below 187
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jr_camel_std_l", &x, 0, v.len() - 1, &tp(0.01)).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 46, 47));
        assert!(t[0].exits.is_empty() && (t[0].exit_px - (187.0 - 194.0 * 0.0001)).abs() < 1e-9);
        let three = run("jr_camel_std_l", &x, 0, v.len() - 1, &Params::from([("tick_pct".to_string(), 0.01), ("thirds".to_string(), 1.0)])).unwrap();
        assert_eq!(three[0].exits.len(), 3); // +0.5 % and +2 % both inside the entry bar
    }
    #[test]
    fn zulu_gap_down_buys_one_tick_above_the_low_and_hits_the_target() {
        // tick_pct 1 -> 1 tick = 1% of the previous close (100 -> 1.0)
        let r = rows(&[(100., 101., 99., 100.), (97., 100.5, 96., 100.), (100., 135., 99.5, 130.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jr_zulu", &x, 0, 2, &tp(1.0)).unwrap();
        // entry 99 + 1 = 100; stop 100 - 16 = 84; target 100 + 32 = 132 (entry bar high 100.5 < 132)
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (1, 100.0, 2, 132.0, "target"));
    }
    #[test]
    fn ambush_reverses_on_the_opposite_gap() {
        // bar1 gaps up (open 103 > high 101) and trades back to 101: long at 101; bar2 gaps down below 100 and trades up
        // to 100: reverse short at 100
        let r = rows(&[(100., 101., 99., 100.), (103., 104., 100.5, 102.), (98., 100.5, 97., 99.), (99., 99.5, 98.5, 99.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jr_ambush", &x, 0, 3, &tp(1.0)).unwrap();
        assert_eq!(t[0].reason, "reversed");
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1.0, 101.0, 2, 100.5));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px, t[1].open), (-1.0, 2, 100.5, true));
    }
    #[test]
    fn simple_count_needs_a_correction_by_default() {
        // three higher highs (bars 1-3), bar 4 lower low (correction), bar 5 breaks bar 3's high
        let r = rows(&[(10., 10., 9., 9.5), (9.6, 10.5, 9.4, 10.), (10., 11., 9.8, 10.8), (10.8, 12., 10.5, 11.5), (11.5, 11.8, 10.4, 11.), (11.2, 12.5, 11., 12.2), (12.2, 12.6, 11.9, 12.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jr_sne_l", &x, 0, 6, &tp(0.01)).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 5);
        assert!((t[0].legs[0].px - (12.0 + 11.0 * 0.0001)).abs() < 1e-12);
        // bar 6 low 11.9 < bar 5 low 11 - tick? no: 11.9 > 10.9989 -> still open
        assert!(t[0].open);
        let no_corr = run("jr_sne_l", &x, 0, 6, &Params::from([("correction".to_string(), 0.0), ("tick_pct".to_string(), 0.01)])).unwrap();
        assert_eq!(no_corr[0].legs[0].i, 5); // working from bar 4 already, but bar 4 (high 11.8) does not reach 12
    }

    #[test]
    fn sne_vol_matches_independent_reference() {
        // authors/titles-1030/K1w/k1_snevol_ref.py (written from the German Day-Trading text, not from this module)
        let txt = include_str!("../../testdata/jr_snevol_ref.txt");
        let (mut r, mut want) = (vec![], vec![]);
        for l in txt.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0] == "B" { let v: Vec<f64> = f[2..].iter().map(|s| s.parse().unwrap()).collect(); r.push(Row { ticker: "SPY".into(), date: f[1].into(), open: v[0], high: v[1], low: v[2], close: v[3], volume: None }); }
            else { want.push((f[1].parse::<f64>().unwrap(), f[2].parse::<usize>().unwrap(), f[3].parse::<f64>().unwrap(), f[4].parse::<usize>().unwrap(), f[5].parse::<f64>().unwrap(), f[6] == "1")); }
        }
        let x = Ctx::new(&r, &r, &[]);
        for (id, d) in [("jr_sne_vol_l", 1.0), ("jr_sne_vol_s", -1.0)] {
            let t = run(id, &x, 0, r.len() - 1, &tp(0.01)).unwrap();
            let w: Vec<_> = want.iter().filter(|w| w.0 == d).collect();
            assert_eq!(t.len(), w.len(), "{id}");
            assert!(w.len() > 20, "{id} {}", w.len());
            let _ = run(id, &x, 0, r.len() - 1, &Params::from([("correction".to_string(), 1.0), ("tick_pct".to_string(), 0.01)])).unwrap(); // the labelled option still runs
            for (a, w) in t.iter().zip(&w) {
                assert_eq!((a.legs[0].i, a.exit_i, a.open), (w.1, w.3, w.5), "{id}");
                assert!((a.legs[0].px - w.2).abs() < 1e-9 && (a.exit_px - w.4).abs() < 1e-9, "{id} {:?} {:?}", (a.legs[0].px, a.exit_px), w);
            }
        }
    }
}
