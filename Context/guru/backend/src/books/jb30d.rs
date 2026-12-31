//! Jake Bernstein, "30 Days to Market Mastery: A Step-by-Step Guide to Profitable Trading" (Wiley Trading, 2007).
//! Book id `jb30d`. Source copy: Books/Jake Bernstein/30 Days to Market Mastery (Wiley 2007).pdf
//! (printed page = PDF page - 15 in the lessons). Transcription and checks: library/jb30d/.
//! The MAC (lessons 10-11), 2-day breakaway gap (lesson 13), PMF (6-9) and COT (16-17) repeat the 6-2-4
//! report word for word and are not re-coded here (see jb624_*). Helpers come from `jb624`.
use super::jb624::{bar_path, finish, getp, limit_fill, mac, mark_open, new_trade, stop_fill};
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jb30d";

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: None }
    };
}

const REV_BUY: &str = "E|\"low of day 2 is lower than low of day 1; close of day 2 is higher than close of day 1 and close of day 3 is lower than the low of day 2, then buy on the close of day 3\" (Lesson 2, p.13)";
const REV_NOTE: &str = "Book: S&P 500 futures, Genesis SP-067 back-adjusted continuous contract, 1982-2004, dollars at $250 per point. Stops are kept in S&P points on every index (instrument swap only). SPX opens before about 1999 often equal the prior close, which changes first-profitable-opening exits there.";

/// Daily rules admitted after the 2026-10-22 full reading (authors/bernstein/agents/jb30d) and an independent
/// chronological Python ledger check (authors/bernstein/g2-admission). Held: the gap trades (same-day stop order
/// unknown on daily bars), the sell reversal (no stop: a short stays open for decades), the simple reversal, the triggered seasonal, the 3-unit gap, the 8-bar target exits,
/// the commodity seasonals and the 30-minute breakout.
pub const REVIEWED_DAILY: &[&str] = &["jb30d_rev_buy_fpo", "jb30d_rev_buy_stop", "jb30d_rev_buy_3pc", "jb30d_sp_seasonal", "jb30d_cmc", "jb30d_oc8", "jb30d_rev_simple", "jb30d_sp_seasonal_trig", "jb30d_oc8_target"];
pub fn reviewed_daily(id: &str) -> bool { REVIEWED_DAILY.contains(&id) }
/// Stops in S&P points (book: dollars on one S&P contract at $250 a point, p.16 and p.44): actual SPX only.
pub const SPX_POINTS: &[&str] = &["jb30d_rev_buy_stop", "jb30d_rev_buy_3pc"];
/// Every admitted rule except the close-only seasonal reads the open (FPO exits, stop gaps, channel-target fills, MA of opens).
pub fn reads_open(id: &str) -> bool { (reviewed_daily(id) && !id.starts_with("jb30d_sp_seasonal")) || matches!(id, "jb30d_oc8_target" | "jb30d_gap_thirds" | "jb30d_cot_mac") }

/// Weekly long: trigger while commercials are net long; out if they turn net short before a profit, else trail the profit.
fn cot_mac(x: &Ctx, net: &[f64], from: usize, to: usize, at_support: bool, ad: bool, trail: f64, ad_n: usize, (mah, mal, bars): (usize, usize, usize)) -> Vec<Trade> {
    let (w, last) = crate::books::btp::weekly(x.r);
    let wx = Ctx::new(&w, &w, &[]);
    let m = crate::books::jb624::mac(&wx, mah, mal, bars);
    let a = crate::books::jb624::williams_ad(&wx);
    let adma = crate::connors::sma(&a, ad_n);
    let above = |k: usize| a[k] > adma[k];
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    let (mut peak, mut won) = (0.0f64, false);
    for k in 1..w.len() {
        let i = last[k];
        if i > to { break; }
        if let Some(t) = cur.as_ref() {
            let e = t.legs[0].px;
            let why = if won && wx.c[k] <= e + trail * (peak - e) { Some("Trailing stop (weekly close)") }
                else if !won && wx.c[k] <= e && net[i] < 0.0 { Some("Commercials net short before a profit") } else { None };
            if let Some(why) = why { let t = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, why)); continue; }
            won |= wx.c[k] > e;
            peak = peak.max(wx.h[k]);
            continue;
        }
        if i < from { continue; }
        let j0 = last[k - 1];
        if at_support {
            // support = last week's average of lows while the MAC trend is up and commercials were net long at last week's close
            let lvl = m.mal[k - 1];
            if !(net[j0] > 0.0) || m.trend[k - 1] != 1 || !lvl.is_finite() { continue; }
            let Some(j) = (j0 + 1..=i).find(|&j| j >= from && x.l[j] <= lvl) else { continue };
            if j < to {
                let px = x.o[j].min(lvl);
                let t = new_trade(1.0, j, px, "limit", j0);
                // the entry week's close counts too
                if net[i] < 0.0 && wx.c[k] <= px { out.push(finish(t, i, x.c[i], i, "Commercials net short before a profit")); }
                else { cur = Some(t); (peak, won) = (px.max(wx.c[k]), wx.c[k] > px); }
            }
        } else {
            let signal = if ad { adma[k - 1].is_finite() && above(k) && !above(k - 1) } else { m.trig[k] == 1 };
            if signal && net[i] > 0.0 && i < to { cur = Some(new_trade(1.0, i, x.c[i], "close", i)); (peak, won) = (x.c[i], false); }
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Held overnight from bar `i`: the first later open in profit, or the protective stop, whichever comes first.
fn first_profitable_open(x: &Ctx, i: usize, to: usize, d: f64, px: f64, stop: f64) -> (usize, f64, &'static str, bool) {
    for j in i + 1..=to {
        if (x.o[j] - px) * d > 0.0 { return (j, x.o[j], "First profitable opening", false); }
        if let Some(xp) = stop_fill(x, j, -d, stop) { return (j, xp, "Stop: 25% of yesterday's range", false); }
    }
    (to, x.c[to], "open", true)
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{Live, NeedsData, NotTestable};
    use crate::connors::claim;
    vec![
        StrategyDef { claim: claim("101", "91.1%", "$787", "5.13 bars", "S&P futures SP-067, PF 2.50"),
          ..def!("jb30d_rev_buy_fpo", "Reversal-up with trigger · first profitable opening", "Lesson 2 · Setup, Trigger, Follow-through", "Long", Live,
            &[REV_BUY, "X|\"and take profit on first profitable opening\" (p.13) [Unstated choices, honest count 1 (R4 #400/#990)] (1) no new entry on the close of the exit day (the book does not say).", "X|No stop is stated for Table 2.1"],
            "Table 2.1 (p.14) lists 9 losing trades (largest -$7,400), which a first-profitable-opening exit without a stop cannot produce, so the book's test had an exit it does not state. Coded as printed; see jb30d_rev_buy_stop for the stated stop.") },
        StrategyDef { claim: claim("115", "87.8%", "$3", "9.41 bars", "S&P futures SP-067, PF 1.00"),
          ..def!("jb30d_rev_sell_fpo", "Reversal-down with trigger · first profitable opening", "Lesson 2 · Setup, Trigger, Follow-through", "Short", Live,
            &["E|\"high of day 2 is higher than high of day 1; close of day 2 is lower than close of day 1 and close of day 3 is higher than high of day 2, then sell on close of day 3\" (p.13-14)",
              "X|\"and take profit on first profitable opening\" (p.14) [Unstated choices, honest count 1 (R4 #400/#990)] (1) no new entry on the close of the exit day (the book does not say).", "X|No stop is stated for Table 2.2"],
            "Table 2.2 (p.15) also has losers (14, largest -$8,950): an unstated exit, as for the buy side. Author: \"the sell pattern ... fails to make money ... we avoid it\".") },
        StrategyDef { claim: claim("105", "74.3%", "$363", "3.77 bars", "S&P futures SP-067, PF 1.55"),
          ..def!("jb30d_rev_buy_stop", "Reversal-up with trigger · $2,500 stop, first profitable opening", "Lesson 2 · Adding a Follow-through", "Long", Live,
            &[REV_BUY, "X|\"Using a stop-loss of $2,500 with exit on the first profitable opening\" (p.16): 10.0 S&P points at $250 per point, a resting stop from the day after entry [Unstated choices, honest count 2 (R4 #400/#983)] (1) the stop rests intraday from the day after the entry and fills at its level; (2) no new entry on the close of the exit day (the book does not say)."],
            "Author: \"these examples are not recommended as trading strategies. They are merely included as illustrations\" (p.16). A gap through the stop fills at the open.") },
        StrategyDef { claim: claim("102", "85.3%", "$923", "5.22 bars", "S&P futures SP-067, PF 2.27"),
          ..def!("jb30d_rev_buy_3pc", "Reversal-up with trigger · $4,900 stop, exit on the 3rd profitable close", "Lesson 2 · Adding a Follow-through", "Long", Live,
            &[REV_BUY, "X|\"change the exit method and the stop-loss to exit on the third profitable CLOSE with a $4900 stop-loss\" (p.16): 19.6 points; exit on the close of the third close above the entry price [Unstated choices, honest count 4 (R4 #400/#408/#983)] (1) 'the third profitable CLOSE' = the third close above the entry price, not necessarily consecutive; (2) the $4,900 stop rests intraday from the day after the entry and fills at its level; (3) on a bar that has both the stop and the third close, the stop is taken first; (4) no new entry on the close of the exit day (the book does not say)."],
            REV_NOTE) },
        def!("jb30d_rev_simple", "Simple daily reversal up / down", "Lesson 2 · Common Setups", "Long/Short", Live,
            &["E|\"Daily reversal up. The market drops below the previous daily low and closes above the previous daily close\"; down mirrored; \"a position was taken on the close of trading on the day of the reversal\" (p.10)",
              "X|\"How often after this pattern could a profit have been achieved the next day\" (p.10) states no exit order. Default: first profitable opening, the exit the book uses for the reversal with trigger (p.13); exit = 1: next close. [Unstated choices, honest count 1 (R4 #1075)] (1) the exit.",
              "X|No stop is printed"],
            "Author, on the buy side: \"At best this is a marginal system.\" Printed (p.11-12): up 589 trades 75.9% $67; down 550 trades 70.0% $28, S&P futures 1982-2004. One position at a time; no new entry on the close of the exit day. The book tests each side by itself: use Sides to compare."),
        StrategyDef { claim: claim("23", "95.65%", "14.9068 pts avg profit", "10/27-11/1", "Dec S&P futures 1982-2004"),
          ..def!("jb30d_sp_seasonal", "S&P key-date seasonal: long Oct 27 to Nov 1", "Lessons 3-5 · Seasonality", "Long", Live,
            &["E|\"Long Dec S&P  Enter: 10/27  Exit: 11/1  Stop %: 1.50\" (Table 5.1, p.46): buy on the close of the entry date",
              "E|\"If a market is closed on the ideal day of entry or exit, then the trade is executed on the close of trading the next business day\" (p.47)",
              "X|Exit on the close of the exit date (\"On the exit date for the trade, it is closed out at the end of the day using a market-on-close (MOC) order\", p.43)",
              "X|\"The stops are close only\" (p.43): exit on the close if it is 1.50% or more below the entry price"],
            "This is the seasonal setup history exactly as Table 5.1 lists it (no stochastic trigger, no break-even move): the table is the setup's own record. Dec S&P futures replaced by the index (same underlying). The triggered version is listed separately.") },
        def!("jb30d_sp_seasonal_trig", "S&P key-date seasonal with stochastic trigger and follow-through", "Lessons 3-5 · Seasonality", "Long", Live,
            &["E|\"A buy trigger occurs when SI %K has been below 25 percent and has gone back above it\" (14-period slow %K, 5-bar smoothing) (p.31-32); entry on that close",
              "E|\"If it does not trigger on the entry date, or on the close of trading the next business day, then allow the trade 15 percent more time\" (p.33): 15% of the trade's calendar length, rounded up, in trading days",
              "X|Exit date and close-only stop as for the plain seasonal; once the average profit per trade (14.9068 S&P points, Table 5.1) is reached the close-only stop moves to the entry price (p.43, one contract). Holding past the exit date with a 75% trailing stop (p.44) and units 2 or 3 are options. The target is in S&P index points, not rescaled: on SPY it is rarely reached, on NIFTY much sooner. [Unstated choices, honest count 2 (R4 #1075)] (1) %K must have been below 25 within the last `back` bars (default 10); (2) the 15% extra days are trading days, rounded up as in the p.33 example."],
            "Example (p.44-45): 2004 long on the close 10/27/04 at 1128.80, exit 11/1/04 at 1130.80, +6.00 points. A close still below 25 on every allowed day means no trade that year."),
        def!("jb30d_kd_crude_0127", "Crude oil key date · long Jan 27 to Feb 2, 4% close-only stop", "Lessons 3-5 · Seasonality", "Long", Live,
            &["E|Buy May crude oil on the close of January 27 (the next trading day when closed) (p.4)",
              "X|Exit on the close of February 2 (the next trading day when closed); stop: a close 4% below the entry price (p.4)",
              "X|[Unstated choice, honest count 1 (R4 #1074)] the record is the May contract; the card runs the Norgate crude oil continuous contract (back-adjusted), the stop % on the unadjusted entry close."],
            "TABLE 1.1 (p.4): 21 trades 1984-2004, 19 winners (90.48%). The book calls it a setup only, before the trigger of step 2. A key-date card like jb624_kd_*."),
        def!("jb30d_seasonal_futures", "Commodity key-date seasonals (hogs, heating oil, soybeans, Canadian dollar)", "Lessons 3-5 · Seasonality", "Long/Short", NotTestable("duplicate of the 6-2-4 report's four setups: the setup records run as jb624_kd_*, and the stochastic-triggered version leaves the trigger's validity undefined (jb624_seasonal)"),
            &["E|Same four setups and stochastic trigger as the 6-2-4 report (Tables 3.1-3.4, 4.1-4.2, p.24-36)"], "Duplicate of jb624_seasonal."),
        StrategyDef { needs_series: &["COT_COMMNET.CommNet", "COT_COMMNET.Seq"], ..def!("jb30d_cot_mac", "COT commercials above zero with a weekly MAC trigger", "Lesson 17 · COT Triggers", "Long", Live,
            &["E|\"When the COT commercials net positions rises above the zero level, begin monitoring the weekly MAC\"; buy on the MAC buy signal (p.141); with entry=1 buy a decline to MAC support, the average of lows (p.142); with trigger=1 the Williams A/D crossing above its 28-week average instead (p.143)",
              "X|\"Exit the position if COT commercials go negative before you have achieved a profit\"; \"Use a trailing stop-loss procedure once you have achieved a profit\" (p.142)",
              "X|[Unstated choices, honest count 2 (R4 #1075)] (1) the trail keeps `trail` (default 75%, as elsewhere in the book) of the highest open profit, on weekly closes; (2) a profit is reached on the first weekly close above the entry."],
            "Markets other than the financials (the author: it 'works best on all markets other than the financials', p.141). The book calls this a methodology that needs some judgement, not an automatic system (p.141). A sell trigger is printed as 'vice versa' (p.143) but no short exits, so the card is long only; no initial stop is printed. Weekly bars; COT by release date.") },
        def!("jb30d_gap_tick", "Gap trade · futures rule (2-tick gap and penetration)", "Lesson 12 · Gap Trade", "Long/Short", Live,
            &["F|\"Use day-session daily-price data only\"; \"If a market opens below the low of the previous day, the market has set up a gap buy trade\" (p.100)",
              "F|\"In futures markets, the GS should be at least two ticks\"; \"In futures the PA should be at least two ticks\" (p.102)",
              "E|\"a trigger occurs when and if the market goes back up through the low of the previous day by a certain number of ticks\" (p.100): buy stop at yesterday's low + PA; sell mirrored at yesterday's high - PA",
              "X|\"Use a stop-loss that is 25 percent of the previous daily range above the price at which your trade triggered\" (p.102); below for a long",
              "X|\"Exit your trade at the end of the day if not stopped out\" (p.102)"],
            "One tick = p.tick (NSE index tick 0.05). Entry-day stop counted along the bar path (open, nearer extreme, other extreme, close). Intraday wave 1: run on real SPX 1-minute bars by default (p.path=1), on SPX (2 ticks = 0.10 S&P points, the book's futures rule; no conversion to SPY), from 2014 (real SPX daily opens), and on NIFTY 50 futures minutes (R4 #1075/#1089): the book's 2 ticks are S&P points in its S&P example; on NIFTY they are not price-scaled, the rule is read as 2 ticks of the market traded, the real NIFTY futures tick of 0.05 (2 ticks = 0.10 NIFTY points). On NIFTY this filter is much weaker than on the S&P: 0.10 points is a far smaller part of the price (R4 #1095); the entry fills at the level or the minute's open; a minute that fills and also reaches the stop counts as filled then stopped, unless it opened beyond the stop: then only if it closed beyond it [convention]; p.path=0 = the old bar-path reading [Not from the book]. The 3-unit version (1/3 at a profit equal to yesterday's range, 1/3 at the close, 1/3 break-even stop or first profitable opening) is listed separately. [Unstated choices, honest count 4 (R4 #400/#408)] (1) the 1-minute path is the default (p.path=1) instead of the daily bar path; (2) the entry fills at the level, or at the minute's open; (3) a minute that fills and also reaches the stop counts as filled then stopped, unless it opened beyond the stop; (4) 2 ticks = 0.10 S&P points (tick 0.05), on SPX only ."),
        def!("jb30d_gap_pct", "Gap trade · stock rule (5% of yesterday's range)", "Lesson 12 · Gap Trade", "Long/Short", Live,
            &["F|\"In stocks the GS should be at least 5 percent of the previous daily trading range ... if a stock had a high of 35 and a low of 33 ... the size of the opening of the next day should be at least 35.10 for a gap up open or a 32.90 for a gap down open\" (p.102)",
              "E|\"In stocks the PA should be at least 5 percent of the previous daily range\" (p.102): buy stop at yesterday's low + 5% of yesterday's range",
              "X|Stop 25% of yesterday's range from the entry; exit at the end of the day (p.102)"],
            "Cash indices are run with the stock rule here; jb30d_gap_tick is the futures rule. Intraday wave 1: run on real 1-minute bars by default (p.path=1): the entry fills on the first minute that reaches it, at the level or at that minute's open when it opened through it; out on the official daily close. Instruments: SPY, SPX (from 2014, real daily opens), NIFTY 50 and NIFTYBANK, the only ones with cleaned minute data (declared application); days without minute data make no trade. p.path=0 = the old daily-bar reading [Not from the book]. Shared minute conventions (R4 #1130, not counted as this card's choices): the entry fills at the level or at a later minute's open; a minute that fills and also reaches the stop counts as filled then stopped, unless it opened beyond the stop: then only if it closed beyond it; days without minute data make no trade. [Unstated choices, honest count 0]."),
        def!("jb30d_gap_thirds", "Gap trade · three-unit follow-through", "Lesson 12 · Gap Trade", "Long/Short", Live,
            &["E|Entry as jb30d_gap_pct: gap beyond yesterday's high or low by 5% of yesterday's range, stop order 5% back through that level (p.102)",
              "X|\"When the trade has made a profit equal to the range of the previous day take profit on one-third of your position and place a follow-up stop-loss at breakeven. Exit another third of your position at the end of the day. Exit the remaining third of your position either at the breakeven stop-loss or on the first profitable opening\" (p.102)",
              "X|Stop 25% of yesterday's range from the entry until the target or a profitable close (p.102)"],
            "Run on real 1-minute bars. When the target is not reached, two thirds leave at the close; the last third then has the breakeven stop if the close is in profit, else keeps the first stop, and leaves on the first profitable opening. One position at a time. Shared minute conventions (R4 #1130, not counted as this card's choices): the entry fills at the level or at a later minute's open; a minute that fills and also reaches the stop counts as filled then stopped, unless it opened beyond the stop: then only if it closed beyond it; the target is looked for from the minute after the entry; days without minute data make no trade. [Unstated choices, honest count 1] the fate of the last third when the target is not reached."),
        def!("jb30d_cmc", "CMC (Cuban Missile Crisis) pattern", "Lesson 14 · CMC", "Long/Short", Live,
            &["F|MAC: 10-period simple MA of highs, 8-period simple MA of lows; two complete bars outside the channel set the trend (p.86, 118)",
              "E|\"Buy trigger. After an MAC buy signal has occurred and the market is in an uptrend, buy on the close of trading of a bar that is completely below the moving average channel low\" (p.119); sell mirrored",
              "X|\"Exit your position if the next day is completely below the channel low if you are long or completely above the channel high if you are short\" (p.119): exit on that day's close",
              "X|\"Exit your entire position at the channel high MA if you are long or the channel low MA if you are short\" (p.119): resting limit at yesterday's MA"],
            "The first two of the three printed follow-throughs are combined (the worst case \"one more consecutive bar below the channel\" and the channel target, p.118); the partial exit with a 75% trailing stop is not coded. No stop after the first day."),
        def!("jb30d_oc8", "Eight-bar open/close pattern · reverse on the opposite cross", "Lesson 15 · Eight-Bar Open/Close", "Long/Short", Live,
            &["E|\"A buy setup and trigger occur when the eight-bar moving average of the close goes above the eight-bar moving average of the open. Entry is on the close of the bar or on the open of the next bar\" (p.127); sell mirrored",
              "X|\"Exit your position by reversing when the moving averages change their orientation. This is not recommended because you will give up too much profit\" (p.128)"],
            "Only follow-through 1 is fully mechanical; the author calls the pattern \"not a trading system\" (p.127) and filters for \"small or minor crossovers\" have no printed size. Entry on the close."),
        def!("jb30d_oc8_target", "Eight-bar open/close · profit target", "Lesson 15 · Eight-Bar Open/Close", "Long/Short", Live,
            &["E|\"A buy setup and trigger occur when the eight-bar moving average of the close goes above the eight-bar moving average of the open\" (p.127); sell mirrored; entry on the close",
              "X|\"Exit a portion of your position at a profit target that is equal to the range of the last eight bars prior to the trigger\" (p.128): resting limit",
              "X|The rest is closed when the averages change their orientation (reverse) (p.128)"],
            "The author: \"this method is not totally objective\". No stop is printed, so none. p.part=1 = the third follow-through (whole position at the target, then wait). [Unstated choices, honest count 3] (1) the portion is half; (2) the opposite cross closes the rest; (3) no stop."),
        def!("jb30d_or30", "Advanced 30-minute breakout (S&P, E-mini, SPY)", "Lesson 18 · 30MBO", "Long/Short", Live, // lane K53: run in books/k53intra.rs
            &["F|\"uses the price high and price low of the first 30 minutes of each trading session (day session only) as the setup\" (p.151-152)",
              "E|\"A buy trigger occurs when and if any subsequent 30-minute price bar ends above the high of the first 30-minute price bar. A sell trigger occurs when any subsequent 30-minute price bar ends below the low\"; \"A trigger can occur at the end of any 30-minute bar up to, but no later than, the last hour of trading\"; \"All entry orders are at the market\" (p.152-153)",
              "X|\"As soon as a trade has triggered, your stop-loss becomes the opposite side of the trade ... a 30-minute ending price below the low of the first 30-minute ending bar\"; \"If you get a buy first and are stopped out, then reverse to a sell\"; \"Only take one reverse trade per day\"; \"If and when the trade achieves twice the range of the first 30 minutes place a stop at the first profit target\"; \"Exit MOC (market on close) on all positions not stopped out\" (p.153)",
              "A|Read [lane K53, decision 229]: one contract, so the partial exits and the break-even stop (\"If you have multiple contracts\") do not apply; session-aligned 30-minute bars from the 1-minute file; a trigger fills at the trigger bar's close (as jbcdt2_or30); the last trigger bar is the one ending one hour before the close (15:00 ET, 14:30 IST), and a stop-out after it exits without reversing; once the open profit has reached twice the first bar's range (minute path) a stop sits at the entry plus the range; a trade stopped there is not reversed and no new trade follows that day. Same method as jb624_or30 (6-2-4 report pp.51-55). [Unstated choices, honest count 8 (R4 #400/#408)] (1) session-aligned 30-minute bars are built from the 1-minute file; (2) a trigger fills at the trigger bar's close; (3) the last trigger bar is the one ending one hour before the close; (4) a stop-out after the last trigger bar exits without reversing; (5) the profit stop sits at the entry plus the range once the open profit has reached twice the range (minute path); (6) a trade stopped at that profit stop is not reversed and no new trade follows that day; (7) one contract, so the partial exits and the break-even stop do not apply; (8) the in-minute order and tie rules of the minute path apply to orders live together .",
              crate::books::n1intra2::MIN], "The book names S&P, E-mini S&P, SPY, DIA and QQQ (p.152); no performance table. Runs on SPY and SPX minutes (declared application on SPX); the NIFTY 50 and NIFTYBANK minute results are withdrawn (decisions #231/#234: NSE cash-index minutes are dominated by stale component prices). No costs in the vault's run. Cash-index shorts are hypothetical."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jb30d_rev_buy_fpo" => ("jb30d_rev", "Reversal pattern with trigger (S&P)", "Buy · first profitable opening"),
        "jb30d_rev_sell_fpo" => ("jb30d_rev", "Reversal pattern with trigger (S&P)", "Sell · first profitable opening"),
        "jb30d_rev_buy_stop" => ("jb30d_rev", "Reversal pattern with trigger (S&P)", "Buy · $2,500 stop + FPO"),
        "jb30d_rev_buy_3pc" => ("jb30d_rev", "Reversal pattern with trigger (S&P)", "Buy · $4,900 stop + 3rd profitable close"),
        "jb30d_rev_simple" => ("jb30d_rev", "Reversal pattern with trigger (S&P)", "Simple reversal, no trigger"),
        "jb30d_sp_seasonal" => ("jb30d_seasonal", "Key-date seasonals", "S&P Oct 27-Nov 1 · setup record"),
        "jb30d_sp_seasonal_trig" => ("jb30d_seasonal", "Key-date seasonals", "S&P with stochastic trigger"),
        "jb30d_kd_crude_0127" => ("jb30d_kd_crude", "Key-date seasonals", "Crude oil Jan 27-Feb 2"),
        "jb30d_seasonal_futures" => ("jb30d_seasonal", "Key-date seasonals", "Commodities · needs data"),
        "jb30d_cot_mac" => ("jb30d_cot", "COT commercials triggers", "Weekly MAC"),
        "jb30d_gap_tick" => ("jb30d_gap", "Gap trade (30 Days)", "Futures rule · 2 ticks"),
        "jb30d_gap_pct" => ("jb30d_gap", "Gap trade (30 Days)", "Stock rule · 5% of range"),
        "jb30d_gap_thirds" => ("jb30d_gap", "Gap trade (30 Days)", "Three units"),
        "jb30d_cmc" => ("jb30d_cmc", "CMC pattern", "Channel target, next-day exit"),
        "jb30d_oc8" => ("jb30d_oc8", "Eight-bar open/close", "Reverse on the opposite cross"),
        "jb30d_oc8_target" => ("jb30d_oc8", "Eight-bar open/close", "Profit target"),
        "jb30d_or30" => ("jb30d_or30", "Advanced 30-minute breakout", "30-minute bars"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jb30d_rev_buy_fpo" | "jb30d_rev_sell_fpo" | "jb30d_kd_crude_0127" => vec![],
        "jb30d_rev_simple" => vec![p("exit", "Exit: 0 first profitable opening; 1 next close", 0., 0., 1., 1.),
            p("side", "Sides (0 both, 1 long only, -1 short only)", 0., -1., 1., 1.)],
        "jb30d_rev_buy_stop" => vec![p("stop", "Stop loss (points; $2,500 / $250)", 10., 2., 40., 0.5)],
        "jb30d_rev_buy_3pc" => vec![p("stop", "Stop loss (points; $4,900 / $250)", 19.6, 2., 40., 0.2), p("closes", "Exit on this profitable close", 3., 1., 6., 1.)],
        "jb30d_sp_seasonal" => vec![p("entry_m", "Entry month", 10., 1., 12., 1.), p("entry_d", "Entry day", 27., 1., 31., 1.), p("exit_m", "Exit month", 11., 1., 12., 1.),
            p("exit_d", "Exit day", 1., 1., 31., 1.), p("stop_pct", "Close-only stop (% below entry; 0 = none. D056400 Figure 6-14 prints 26 October to 1 November with no stop)", 1.5, 0., 10., 0.5),
            p("units", "[Book, p.44] equal parts: 1; 2 = half at the average profit, half trails after the exit date; 3 = a third at the average profit, a third on a 75% trailing stop from then, a third out on the exit date", 1., 1., 3., 1.),
            p("be", "[Book, p.43] 1 = after the average profit, close-only stop moves to the entry price", 0., 0., 1., 1.),
            p("trail", "[Book, p.44] after the exit date keep a winner with a close-only stop locking this % of the best profit (0 = off; book 75)", 0., 0., 90., 5.),
            p("avg", "Printed average profit per trade, S&P points (Table 5.1; same years as the setup)", 14.9068, 1., 50., 0.0001)],
        "jb30d_sp_seasonal_trig" => vec![p("back", "Bars in which %K must have been below 25 (not stated)", 10., 1., 40., 1.), p("entry_m", "Entry month", 10., 1., 12., 1.), p("entry_d", "Entry day", 27., 1., 31., 1.), p("exit_m", "Exit month", 11., 1., 12., 1.),
            p("exit_d", "Exit day", 1., 1., 31., 1.), p("stop_pct", "Close-only stop (% below entry)", 1.5, 0.5, 10., 0.5),
            p("units", "[Book, p.44] equal parts: 1; 2 = half at the average profit, half trails after the exit date; 3 = a third at the average profit, a third on a 75% trailing stop from then, a third out on the exit date", 1., 1., 3., 1.),
            p("be", "[Book, p.43] 1 = after the average profit, close-only stop moves to the entry price", 1., 0., 1., 1.),
            p("trail", "[Book, p.44] after the exit date keep a winner with a close-only stop locking this % of the best profit (0 = off; book 75)", 0., 0., 90., 5.),
            p("avg", "Printed average profit per trade, S&P points (Table 5.1; same years as the setup)", 14.9068, 1., 50., 0.0001)],
        "jb30d_cot_mac" => vec![p("entry", "0 = close of the trigger week, 1 = limit at MAC support", 0., 0., 1., 1.), p("trigger", "0 = MAC buy signal, 1 = Williams A/D above its average", 0., 0., 1., 1.),
            p("trail", "Share of the highest open profit the trailing stop keeps", 0.75, 0.25, 0.95, 0.05), p("ad_ma", "Average of Williams A/D (weeks)", 28., 10., 60., 1.),
            p("mah", "MA of highs (weeks)", 10., 5., 20., 1.), p("mal", "MA of lows (weeks)", 8., 4., 20., 1.), p("bars", "Consecutive complete bars for a MAC trigger", 2., 1., 4., 1.)],
        "jb30d_gap_tick" => vec![p("tick", "One tick (index points)", 0.05, 0.01, 1., 0.01), p("gs", "Gap size, ticks (at least)", 2., 0., 10., 1.), p("pa", "Penetration, ticks", 2., 0., 10., 1.),
            p("stop_frac", "Stop as a fraction of yesterday's range", 0.25, 0.1, 1., 0.05),
            p("exit", "[Book, p.100] 0 = out at the close; 1 = out on the first profitable opening, the stop stays live overnight", 0., 0., 1., 1.),
            // intraday wave 1
            p("path", "1 = real 1-minute bars (SPX only: S&P futures ticks; fills at the level or the minute's open; days without minute data make no trade), 0 = [Not from the book] daily bar path", 1., 0., 1., 1.)],
        "jb30d_gap_pct" => vec![p("gs_pct", "Gap size, % of yesterday's range", 5., 0., 25., 1.), p("pa_pct", "Penetration, % of yesterday's range", 5., 0., 25., 1.),
            p("stop_frac", "Stop as a fraction of yesterday's range", 0.25, 0.1, 1., 0.05),
            p("exit", "[Book, p.100] 0 = out at the close; 1 = out on the first profitable opening, the stop stays live overnight", 0., 0., 1., 1.),
            // intraday wave 1
            p("path", "1 = real 1-minute bars (fills at the level or the minute's open; days without minute data make no trade), 0 = [Not from the book] daily bar path", 1., 0., 1., 1.)],
        "jb30d_gap_thirds" => vec![p("gs_pct", "Gap size, % of yesterday's range", 5., 0., 25., 1.), p("pa_pct", "Penetration, % of yesterday's range", 5., 0., 25., 1.),
            p("stop_frac", "Stop as a fraction of yesterday's range", 0.25, 0.1, 1., 0.05)],
        "jb30d_cmc" => vec![p("mah", "MA of highs (bars)", 10., 5., 20., 1.), p("mal", "MA of lows (bars)", 8., 4., 20., 1.), p("bars", "Consecutive complete bars for a trigger", 2., 1., 4., 1.),
            p("trail", "[Book, p.119] half out at the channel average, the rest trails locking this % of the best profit (0 = off: all out at the average; book 75)", 0., 0., 90., 5.)],
        "jb30d_oc8" => vec![p("n", "MA of opens and of closes (bars)", 8., 3., 20., 1.),
            p("exit_bar", "[Book, p.128] all out on this close after entry if profitable (0 = off; book 5)", 0., 0., 20., 1.),
            p("time_stop", "[Book, p.128] all out on this close after entry if losing (0 = off; book 8)", 0., 0., 20., 1.)],
        "jb30d_oc8_target" => vec![p("n", "MA of opens and of closes (bars)", 8., 3., 20., 1.),
            p("part", "Fraction taken at the target (book: \"a portion\"; 1 = all out and wait for the next cross)", 0.5, 0.25, 1., 0.25)],
        _ => return None,
    })
}

/// Key-date seasonal (long): buy on the close of the first trading day on/after the entry date, sell on the close of the
/// first trading day on/after the exit date, close-only stop `stop_pct`% below the entry. Shared with jbssf.
pub fn seasonal(x: &Ctx, from: usize, to: usize, ent_md: (f64, f64), ext_md: (f64, f64), stop_pct: f64) -> Vec<Trade> {
    seasonal_when(x, from, to, ext_md, stop_pct, |i| first_on_or_after(x, i, ent_md))
}

fn first_on_or_after(x: &Ctx, i: usize, md: (f64, f64)) -> bool {
    let ent = md_target(&x.r[i].date, md.0, md.1);
    x.r[i].date.as_str() >= ent.as_str() && x.r[i - 1].date.as_str() < ent.as_str()
}

/// The stochastic-triggered entry (p.31-33): first close in the allowed window where slow %K is back above 25.
fn triggered(x: &Ctx, from: usize, to: usize, ent: (f64, f64), ext: (f64, f64), stop_pct: f64, back: usize) -> Vec<Trade> {
    let k = crate::books::jb624::slow_k(x, 14, 5, 1);
    let day = |(m, d): (f64, f64)| [0., 31., 59., 90., 120., 151., 181., 212., 243., 273., 304., 334.][m as usize - 1] + d;
    let length = (day(ext) - day(ent)).rem_euclid(365.);
    // entry date, next business day, then 15% more of the trade's length
    let allow = 2 + (0.15 * length).ceil() as usize;
    let trig = |j: usize| k[j] > 25. && k[j.saturating_sub(back)..j].iter().any(|&v| v < 25.);
    seasonal_when(x, from, to, ext, stop_pct, |i| {
        let lo = (i + 1).saturating_sub(allow).max(1);
        (lo..=i).rev().find(|&s| first_on_or_after(x, s, ent)).is_some_and(|s| trig(i) && !(s..i).any(trig))
    })
}

fn seasonal_when(x: &Ctx, from: usize, to: usize, ext_md: (f64, f64), stop_pct: f64, enter: impl Fn(usize) -> bool) -> Vec<Trade> {
    let stop = stop_pct / 100.0;
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (Vec::new(), None);
    for i in from.max(1)..=to {
        let d = &x.r[i].date;
        let ext = md_target(d, ext_md.0, ext_md.1);
        if let Some(t) = cur.as_ref().filter(|t| t.legs[0].i < i) {
            let e = t.legs[0].px;
            let ext_e = md_target(&x.r[t.legs[0].i].date, ext_md.0, ext_md.1);
            if d.as_str() >= ext_e.as_str() {
                out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Exit date (close)"));
            } else if stop > 0.0 && x.c[i] <= e * (1.0 - stop) {
                out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Close-only stop"));
            }
            continue;
        }
        if cur.is_none() && i < to && d.as_str() < ext.as_str() && enter(i) {
            cur = Some(new_trade(1.0, i, x.c[i], "close", i));
        }
    }
    mark_open(&mut out, cur, x, to);
    out
}

/// Closes whatever is still open of a trade that may already have scaled out.
fn out_all(mut t: Trade, i: usize, px: f64, why: &str) -> Trade {
    let mut avg = px;
    if !t.exits.is_empty() {
        let done: f64 = t.exits.iter().map(|e| e.2).sum();
        t.exits.push((i, px, 1.0 - done));
        avg = t.exits.iter().map(|e| e.1 * e.2).sum();
    }
    finish(t, i, avg, i, why)
}

/// Seasonal follow-through (p.43-44) for one entry made on the close of bar `i0`: all stops are close only.
#[allow(clippy::too_many_arguments)]
fn follow(x: &Ctx, i0: usize, to: usize, ext_md: (f64, f64), stop: f64, units: usize, be: bool, trail: f64, avg: f64) -> Trade {
    let mut t = new_trade(1.0, i0, x.c[i0], "close", i0);
    let (e, due) = (x.c[i0], md_target(&x.r[i0].date, ext_md.0, ext_md.1));
    let runner = 1.0 / units.max(1) as f64;
    // units 2 and 3 always keep a trailing runner
    let trail = if trail > 0.0 { trail } else if units > 1 { 0.75 } else { 0.0 };
    let (mut peak, mut hit, mut past) = (e, false, false);
    // three units (p.44): the last third trails from the bar after the target, not only after the exit date
    let (mut hit_at, mut gone) = (usize::MAX, false);
    for i in i0 + 1..=to {
        if !hit && x.h[i] >= e + avg {
            (hit, hit_at) = (true, i);
            // after the exit date only the runner is left: nothing more to sell at the target
            if units > 1 && !past {
                t.exits.push((i, x.o[i].max(e + avg), runner));
            }
        }
        if x.c[i] <= e * (1.0 - stop) {
            return out_all(t, i, x.c[i], "Close-only stop");
        }
        if hit && (be || units > 1) && x.c[i] <= e {
            return out_all(t, i, x.c[i], "Breakeven stop (close)");
        }
        if past && x.c[i] <= e + trail * (peak - e) {
            return out_all(t, i, x.c[i], "Trailing stop (close)");
        }
        if units == 3 && !past && !gone && i > hit_at && x.c[i] <= e + trail * (peak - e) {
            t.exits.push((i, x.c[i], runner));
            gone = true;
        }
        peak = peak.max(x.h[i]);
        if !past && x.r[i].date.as_str() >= due.as_str() {
            if gone || trail <= 0.0 || x.c[i] <= e {
                return out_all(t, i, x.c[i], "Exit date (close)");
            }
            past = true;
            let rest = 1.0 - t.exits.iter().map(|z| z.2).sum::<f64>() - runner;
            if rest > 1e-9 {
                t.exits.push((i, x.c[i], rest));
            }
        }
    }
    let mut out = Vec::new();
    mark_open(&mut out, Some(t), x, to);
    out.remove(0)
}

fn md_target(date: &str, m: f64, d: f64) -> String {
    format!("{}-{:02}-{:02}", &date[0..4], m.round() as u32, d.round() as u32)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("jb30d_") || params(id).is_none() || to >= x.c.len() || from > to {
        return None;
    }
    let g = |k: &str| getp(id, p, k);
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let mut out = Vec::new();
    let mut cur: Option<Trade> = None;
    match id {
        "jb30d_rev_buy_fpo" | "jb30d_rev_sell_fpo" | "jb30d_rev_buy_stop" | "jb30d_rev_buy_3pc" => {
            let d = if id == "jb30d_rev_sell_fpo" { -1.0 } else { 1.0 };
            let stop_pts = if id.ends_with("_stop") || id.ends_with("_3pc") { g("stop") } else { f64::NAN };
            let n_closes = if id.ends_with("_3pc") { u("closes") } else { 0 };
            let mut profitable = 0usize;
            for i in from.max(2)..=to {
                if let Some(t) = cur.as_ref().filter(|t| t.legs[0].i < i) {
                    let e = t.legs[0].px;
                    if n_closes == 0 && (x.o[i] - e) * d > 0.0 {
                        out.push(finish(cur.take().unwrap(), i, x.o[i], i, "First profitable opening"));
                        continue;
                    }
                    if let Some(px) = stop_fill(x, i, -d, e - d * stop_pts) {
                        out.push(finish(cur.take().unwrap(), i, px, i, "Stop loss"));
                        continue;
                    }
                    if n_closes > 0 && (x.c[i] - e) * d > 0.0 {
                        profitable += 1;
                        if profitable >= n_closes {
                            out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Third profitable close"));
                        }
                    }
                    continue;
                }
                if cur.is_some() || i == to {
                    continue;
                }
                let sig = if d > 0.0 {
                    x.l[i - 1] < x.l[i - 2] && x.c[i - 1] > x.c[i - 2] && x.c[i] < x.l[i - 1]
                } else {
                    x.h[i - 1] > x.h[i - 2] && x.c[i - 1] < x.c[i - 2] && x.c[i] > x.h[i - 1]
                };
                if sig {
                    profitable = 0;
                    cur = Some(new_trade(d, i, x.c[i], "close", i));
                }
            }
        }
        "jb30d_rev_simple" => {
            let (next_close, side) = (g("exit") >= 0.5, g("side"));
            for i in from.max(1)..=to {
                if let Some(t) = cur.as_ref() {
                    let (d, e) = (t.dir, t.legs[0].px);
                    if next_close {
                        out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Next close"));
                    } else if (x.o[i] - e) * d > 0.0 {
                        out.push(finish(cur.take().unwrap(), i, x.o[i], i, "First profitable opening"));
                    }
                    continue;
                }
                let up = x.l[i] < x.l[i - 1] && x.c[i] > x.c[i - 1];
                let down = x.h[i] > x.h[i - 1] && x.c[i] < x.c[i - 1];
                let d = if up { 1.0 } else if down { -1.0 } else { continue };
                if i < to && (side == 0.0 || side == d) {
                    cur = Some(new_trade(d, i, x.c[i], "close", i));
                }
            }
        }
        "jb30d_cot_mac" => {
            let (Some(net), Some(_)) = (x.series("COT_COMMNET.CommNet"), x.series("COT_COMMNET.Seq")) else { return Some(out) };
            out = cot_mac(x, net, from, to, g("entry") >= 0.5, g("trigger") >= 0.5, g("trail"), u("ad_ma"), (u("mah"), u("mal"), u("bars")));
        }
        "jb30d_kd_crude_0127" => return crate::books::jb624kd::key_date(x, from, to, 1.0, (1, 27), (2, 2), 4.0),
        "jb30d_sp_seasonal" | "jb30d_sp_seasonal_trig" => {
            let (ent, ext) = ((g("entry_m"), g("entry_d")), (g("exit_m"), g("exit_d")));
            out = if id.ends_with("_trig") { triggered(x, from, to, ent, ext, g("stop_pct"), u("back")) } else { seasonal(x, from, to, ent, ext, g("stop_pct")) };
            let (units, be, trail) = (g("units").round() as usize, g("be") >= 0.5, g("trail") / 100.0);
            if units > 1 || be || trail > 0.0 {
                // the same entries (the plain rule's), followed through; a runner can outlast the next year's entry only by overlapping it
                out = out.iter().map(|t| follow(x, t.legs[0].i, to, ext, g("stop_pct") / 100.0, units, be, trail, g("avg"))).collect();
            }
            return Some(out);
        }
        // ---- intraday wave 1: real 1-minute path for the stock (percent) rule (default path = 1)
        "jb30d_gap_pct" | "jb30d_gap_tick" if g("path") >= 0.5 => {
            use crate::intraday::{day_trade, filled, stop_entry_day_at, Level};
            if x.minutes.is_none() { return Some(out); }
            let (sf, fpo) = (g("stop_frac"), g("exit") >= 0.5);
            if fpo && crate::fut1::active() { // shortcut: same-day futures rows are unadjusted, so an overnight hold would book the roll gap; back-adjust to allow it
                crate::fut1::refuse("calculation_unavailable: jb30d_gap_tick on NIFTY futures runs the same-day exit only (exit=0).".into());
                return Some(vec![]);
            }
            let mut busy = 0; // one position at a time when it is held overnight
            for i in from.max(1)..=to {
                if i < busy { continue; }
                let rng = x.h[i - 1] - x.l[i - 1];
                let (gs, pa) = if id == "jb30d_gap_tick" { (g("gs") * g("tick"), g("pa") * g("tick")) } else { (g("gs_pct") / 100.0 * rng, g("pa_pct") / 100.0 * rng) };
                let d = if x.o[i] <= x.l[i - 1] - gs && x.o[i] < x.l[i - 1] { 1.0 } else if x.o[i] >= x.h[i - 1] + gs && x.o[i] > x.h[i - 1] { -1.0 } else { continue };
                let Some(b) = crate::intraday_w2b::day(x, i) else { continue }; // intraday wave 3: days rejected by the daily-range check (R4 #361 (2), #362) make no trade
                let lvl = if d > 0.0 { x.l[i - 1] + pa } else { x.h[i - 1] - pa };
                let Some((_, px, xs, a, xa)) = stop_entry_day_at(&b, 0, &[Level { up: d > 0.0, px: lvl }], &|_, px| Some(Level { up: d < 0.0, px: px - d * sf * rng })) else { continue };
                let t = match xs {
                    Some(xp) => day_trade(d, i, px, i, xp, "Stop: 25% of yesterday's range", "stop", false),
                    None if fpo => {
                        let (j, xp, why, open) = first_profitable_open(x, i, to, d, px, px - d * sf * rng);
                        busy = j;
                        out.push(crate::intraday::filled_daily_exit(x, day_trade(d, i, px, j, xp, why, "stop", open), a, x.o[j]));
                        continue;
                    }
                    None => day_trade(d, i, px, i, x.c[i], "End of day", "stop", false),
                };
                out.push(filled(&x.r[i].ticker, t, a, xa));
            }
            return Some(out);
        }
        // ---- end intraday wave 1
        "jb30d_gap_thirds" => {
            use crate::intraday::{filled, stop_entry_day_at, Level};
            use crate::intraday_ep::Fill;
            if x.minutes.is_none() { return Some(out); }
            let mut busy = 0;
            for i in from.max(1)..=to {
                if i < busy { continue; }
                let rng = x.h[i - 1] - x.l[i - 1];
                let (gs, pa) = (g("gs_pct") / 100.0 * rng, g("pa_pct") / 100.0 * rng);
                let d = if x.o[i] <= x.l[i - 1] - gs && x.o[i] < x.l[i - 1] { 1.0 } else if x.o[i] >= x.h[i - 1] + gs && x.o[i] > x.h[i - 1] { -1.0 } else { continue };
                let Some(b) = crate::intraday_w2b::day(x, i) else { continue };
                let lvl = if d > 0.0 { x.l[i - 1] + pa } else { x.h[i - 1] - pa };
                let Some((_, px, _, a, _)) = stop_entry_day_at(&b, 0, &[Level { up: d > 0.0, px: lvl }], &|_, _| None) else { continue };
                let first = px - d * g("stop_frac") * rng;
                let (mut t, mut hit, mut stop, tgt) = (new_trade(d, i, px, "stop", i - 1), false, first, px + d * rng);
                let e = b.iter().position(|z| z.m == a.0).unwrap_or(0);
                let mut stopped = None;
                for (k, z) in b.iter().enumerate().skip(e) {
                    let (adverse, favour) = if d > 0.0 { (z.l, z.h) } else { (z.h, z.l) };
                    // the entry minute counts for the stop unless it opened beyond it: then only its close (as the day-trade walker)
                    let worst = if k == e && (z.o - stop) * d <= 0.0 { z.c } else { adverse };
                    if (worst - stop) * d <= 0.0 {
                        stopped = Some((z.m, if k > e && (z.o - stop) * d <= 0.0 { z.o } else { stop }));
                        break;
                    }
                    if k > e && !hit && (favour - tgt) * d >= 0.0 {
                        hit = true;
                        t.exits.push((i, if (z.o - tgt) * d >= 0.0 { z.o } else { tgt }, 1.0 / 3.0));
                        stop = px;
                    }
                }
                if let Some((m, xp)) = stopped {
                    let why = if hit { "Breakeven stop" } else { "Stop: 25% of yesterday's range" };
                    out.push(filled(&x.r[i].ticker, out_all(t, i, xp, why), a, (m, Fill::Touch)));
                    continue;
                }
                t.exits.push((i, x.c[i], if hit { 1.0 / 3.0 } else { 2.0 / 3.0 }));
                if (x.c[i] - px) * d > 0.0 { stop = px; }
                let (j, xp, why, open) = first_profitable_open(x, i, to, d, px, stop);
                busy = j;
                let why = if why.starts_with("Stop") && stop == px { "Breakeven stop" } else { why };
                let mut t = out_all(t, j, xp, why);
                t.open = open;
                out.push(crate::intraday::filled_daily_exit(x, t, a, x.o[j]));
            }
            return Some(out);
        }
        "jb30d_gap_tick" | "jb30d_gap_pct" => {
            let (sf, fpo) = (g("stop_frac"), g("exit") >= 0.5);
            let mut busy = 0;
            for i in from.max(1)..=to {
                if i < busy { continue; }
                let rng = x.h[i - 1] - x.l[i - 1];
                let (gs, pa) = if id == "jb30d_gap_tick" { (g("gs") * g("tick"), g("pa") * g("tick")) } else { (g("gs_pct") / 100.0 * rng, g("pa_pct") / 100.0 * rng) };
                let d = if x.o[i] <= x.l[i - 1] - gs && x.o[i] < x.l[i - 1] { 1.0 } else if x.o[i] >= x.h[i - 1] + gs && x.o[i] > x.h[i - 1] { -1.0 } else { continue };
                let lvl = if d > 0.0 { x.l[i - 1] + pa } else { x.h[i - 1] - pa };
                let Some(px) = stop_fill(x, i, d, lvl) else { continue };
                let stop = px - d * sf * rng;
                let t = new_trade(d, i, px, "stop", i - 1);
                let p4 = bar_path(x, i);
                let k = (0..4).find(|&k| (p4[k] - lvl) * d >= 0.0).unwrap_or(0);
                if (k..4).any(|m| (p4[m] - stop) * d <= 0.0) {
                    out.push(finish(t, i, stop, i, "Stop: 25% of yesterday's range"));
                } else if fpo {
                    let (j, xp, why, open) = first_profitable_open(x, i, to, d, px, stop);
                    busy = j;
                    let mut t = finish(t, j, xp, j, why);
                    t.open = open;
                    out.push(t);
                } else {
                    out.push(finish(t, i, x.c[i], i, "End of day"));
                }
            }
        }
        "jb30d_cmc" => {
            let m = mac(x, u("mah"), u("mal"), u("bars"));
            let trail = g("trail") / 100.0;
            let mut peak = f64::NAN;
            for i in from.max(1)..=to {
                if let Some(t) = cur.as_mut().filter(|t| t.legs[0].i < i) {
                    let (d, e) = (t.dir, t.legs[0].px);
                    if t.exits.is_empty() {
                        let lvl = if d > 0.0 { m.mah[i - 1] } else { m.mal[i - 1] };
                        if let Some(px) = limit_fill(x, i, -d, lvl) {
                            if trail <= 0.0 {
                                out.push(finish(cur.take().unwrap(), i, px, i, "Channel target"));
                                continue;
                            }
                            t.exits.push((i, px, 0.5));
                            peak = if d > 0.0 { x.h[i] } else { x.l[i] };
                        }
                    } else if let Some(px) = stop_fill(x, i, -d, e + trail * (peak - e)) {
                        out.push(out_all(cur.take().unwrap(), i, px, "Trailing stop on the balance"));
                        continue;
                    } else {
                        peak = if d > 0.0 { peak.max(x.h[i]) } else { peak.min(x.l[i]) };
                    }
                    let next_day = t.legs[0].i + 1 == i;
                    let outside = if d > 0.0 { m.dn_run[i] > 0 } else { m.up_run[i] > 0 };
                    if next_day && outside {
                        out.push(out_all(cur.take().unwrap(), i, x.c[i], "Second bar outside the channel"));
                    }
                    continue;
                }
                if cur.is_some() || i == to {
                    continue;
                }
                if m.trend[i] == 1 && m.dn_run[i] == 1 {
                    cur = Some(new_trade(1.0, i, x.c[i], "close", i));
                } else if m.trend[i] == -1 && m.up_run[i] == 1 {
                    cur = Some(new_trade(-1.0, i, x.c[i], "close", i));
                }
            }
        }
        "jb30d_oc8" | "jb30d_oc8_target" => {
            let n = u("n");
            let target = id == "jb30d_oc8_target";
            let part = if target { g("part") } else { 0.0 };
            let (xb, ts) = if target { (0, 0) } else { (g("exit_bar").round() as usize, g("time_stop").round() as usize) };
            let mut tgt = f64::NAN;
            let (mo, mc) = (sma(&x.o, n), sma(&x.c, n));
            // above / below with a float-noise tolerance (running-sum MAs of equal values must compare equal)
            let st = |i: usize| -> i8 { let e = 1e-9 * mo[i].abs(); if mc[i] - mo[i] > e { 1 } else if mo[i] - mc[i] > e { -1 } else { 0 } };
            for i in from.max(1)..=to {
                if !mc[i - 1].is_finite() || !mc[i].is_finite() {
                    continue;
                }
                if let Some(t) = cur.as_mut().filter(|t| t.legs[0].i < i) {
                    let (d, e, held) = (t.dir, t.legs[0].px, i - t.legs[0].i);
                    if target && t.exits.is_empty() {
                        if let Some(px) = limit_fill(x, i, -d, tgt) {
                            if part >= 1.0 {
                                out.push(finish(cur.take().unwrap(), i, px, i, "Target: range of the eight bars before the trigger"));
                            } else {
                                t.exits.push((i, px, part));
                            }
                        }
                    } else if held == xb && (x.c[i] - e) * d > 0.0 {
                        out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Profitable on the exit bar"));
                    } else if held == ts && (x.c[i] - e) * d < 0.0 {
                        out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Losing after the time limit"));
                    }
                }
                let (s0, s1) = (st(i - 1), st(i));
                let side = if s1 != 0 && s1 != s0 { s1 as f64 } else { 0.0 };
                if side == 0.0 {
                    continue;
                }
                if let Some(t) = cur.as_ref() {
                    if t.dir == side {
                        continue;
                    }
                    out.push(out_all(cur.take().unwrap(), i, x.c[i], "Opposite open/close cross (reverse)"));
                }
                // the target needs eight bars before the trigger bar
                if i < to && (!target || i >= 8) {
                    if target {
                        let hi = x.h[i - 8..i].iter().copied().fold(f64::MIN, f64::max);
                        let lo = x.l[i - 8..i].iter().copied().fold(f64::MAX, f64::min);
                        tgt = x.c[i] + side * (hi - lo);
                    }
                    cur = Some(new_trade(side, i, x.c[i], "close", i));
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
    fn cot_mac_buys_the_weekly_trigger_and_leaves_when_commercials_turn_short_before_a_profit() {
        // one bar a week (Mondays): flat, two bars wholly above the channel, then a slide with commercials short
        let px = [10., 10., 10., 12., 12.5, 11., 9.];
        let r: Vec<Row> = px.iter().enumerate().map(|(n, &c)| Row { ticker: "T".into(), date: format!("2024-0{}-{:02}", 1 + n / 4, [1, 8, 15, 22, 5, 12, 19][n]), open: c, high: c + 0.1, low: c - 0.1, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let net = [1., 1., 1., 1., 1., -1., -1.];
        let t = cot_mac(&x, &net, 0, 6, false, false, 0.75, 28, (2, 2, 2));
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 4, 5));
    }

    #[test]
    fn sp_seasonal_rolls_to_next_business_day() {
        // 1986: Oct 27 Monday entry; Nov 1 is a Saturday -> exit Monday Nov 3 (Table 5.1)
        let r = vec![
            row("1986-10-24", 100., 101., 99., 100.),
            row("1986-10-27", 100., 101., 99., 100.),
            row("1986-10-31", 100., 102., 99., 101.),
            row("1986-11-03", 101., 103., 100., 102.),
            row("1986-11-04", 102., 103., 100., 102.5),
        ];
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("jb30d_sp_seasonal", &x, 0, 4, &Params::new()).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!((ts[0].legs[0].i, ts[0].exit_i), (1, 3));
        assert_eq!(ts[0].exit_px, 102.);
    }
    #[test]
    fn sp_seasonal_two_units_take_half_and_trail_the_rest() {
        let r = vec![
            row("1986-10-24", 100., 101., 99., 100.),
            row("1986-10-27", 100., 101., 99., 100.),
            row("1986-10-31", 100., 120., 99., 118.),
            row("1986-11-03", 118., 119., 117., 118.),
            row("1986-11-04", 118., 119., 110., 111.),
        ];
        let x = Ctx::new(&r, &r, &[]);
        let p: Params = [("units".to_string(), 2.)].into_iter().collect();
        let t = run("jb30d_sp_seasonal", &x, 0, 4, &p).unwrap();
        // half at 100 + 14.9068; after Nov 3 the stop is 100 + 75% of 20 = 115, the close of 111 is below it
        assert_eq!((t[0].exit_i, t[0].exits.len(), t[0].exits[1]), (4, 2, (4, 111., 0.5)));
    }
    #[test]
    fn third_unit_trails_from_the_target_not_only_after_the_exit_date() {
        let r = vec![row("2000-10-27", 100., 100., 100., 100.), row("2000-10-30", 110., 120., 110., 118.),
            row("2000-10-31", 118., 118., 110., 110.), row("2000-11-01", 110., 112., 109., 111.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = follow(&x, 0, 3, (11., 1.), 0.015, 3, false, 0., 14.9068);
        // third at 114.9068; 110 is under 100 + 75% of 20; the last third leaves on the exit date
        assert_eq!(t.exits.iter().map(|z| (z.0, z.1)).collect::<Vec<_>>(), vec![(1, 100. + 14.9068), (2, 110.), (3, 111.)]);
    }
    #[test]
    fn target_hit_after_the_exit_date_sells_nothing_more() {
        let r = vec![row("2000-10-27", 100., 100., 100., 100.), row("2000-11-01", 105., 106., 104., 105.),
            row("2000-11-02", 105., 120., 105., 118.), row("2000-11-03", 118., 118., 101., 101.)];
        let x = Ctx::new(&r, &r, &[]);
        for units in [2usize, 3] {
            let t = follow(&x, 0, 3, (11., 1.), 0.015, units, false, 0., 14.9068);
            let sum: f64 = t.exits.iter().map(|e| e.2).sum();
            assert!((sum - 1.).abs() < 1e-9 && t.exits.len() == 2 && t.exits.iter().all(|e| e.2 > 0.), "units {units}: {:?}", t.exits);
        }
    }
    #[test]
    fn simple_reversal_exits_on_first_profitable_open_or_next_close() {
        let r = vec![
            row("2000-01-03", 100., 101., 99., 100.),
            row("2000-01-04", 100., 101., 98., 100.5),
            row("2000-01-05", 100., 101., 99., 100.),
            row("2000-01-06", 102., 103., 101., 102.),
        ];
        let x = Ctx::new(&r, &r, &[]);
        let go = |exit: f64| run("jb30d_rev_simple", &x, 0, 3, &[("exit".to_string(), exit), ("side".to_string(), 1.)].into_iter().collect()).unwrap();
        assert_eq!((go(0.)[0].exit_i, go(0.)[0].exit_px), (3, 102.));
        assert_eq!((go(1.)[0].exit_i, go(1.)[0].exit_px), (2, 100.));
    }
    #[test]
    fn oc8_target_takes_half_at_the_prior_range() {
        // flat bars of range 2, then one bar closing above its open (cross), then a jump past close + 2
        let mut r: Vec<Row> = (1..=20).map(|d| row(&format!("2000-01-{d:02}"), 100., 101., 99., 100.)).collect();
        r.push(row("2000-02-01", 100., 101., 100., 101.));
        r.push(row("2000-02-02", 101., 105., 101., 104.));
        r.push(row("2000-02-03", 104., 105., 103., 104.));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jb30d_oc8_target", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exits[0]), (20, (21, 103., 0.5)));
    }
}
