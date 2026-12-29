//! Active Trader Magazine, 2010 (partial issues Feb-May/June 2010 on the research drive Trading Knowledge II/@NewsLetters-Mags/
//! Active Trader Magazine/2010/; scanned PDFs read by OCR + page images). Book id "atm10". Notes: library/atm10/README.md.
//! Uses the atm03 helpers (own simulator; no jkbwts::sim).
use crate::books::atm03::{done, ema, finish, new_trade, stop_dn, stop_up};
use crate::connors::{atr, rsi, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use Status::*;

pub const BOOK: &str = "atm10";
/// Admitted ids (authors/activetrader2/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["atm10_sysdes_long", "atm10_turtle_revised", "atm10_rsi_scaleout", "atm10_vol_scalein", "atm10_sysdes_short"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes, claim| StrategyDef { id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim };
    let c = crate::connors::claim;
    vec![
        d("atm10_rsi_scaleout", "RSI scale-out system · buy RSI(14) < 30, sell quarters at RSI 45/60/75/90", "TSL Feb 2010 p.40-43 (Knapp)", "Long", Live,
          &["E|\"1. Buy at tomorrow's open when the 14-period RSI goes below 30.\"",
            "X|\"2. Exit a quarter of the position at tomorrow's open each time the 14-period RSI increases by 15 points (e.g., 45, 60, 75, and 90).\"",
            "X|\"3. Exit the entire position when price falls below the entry price by five times the 20-day ATR.\"",
            "X|\"4. Exit the entire position at the market after 300 days of inactivity (i.e., no exit condition has triggered).\""],
          "Readings [B]: 'goes below 30' = crosses below 30; rule 3 tested on the close with the current Wilder ATR(20), exit at the next open; 'inactivity' = 300 bars since the entry or the last partial exit; each RSI level is used once per trade. Scale-outs are the trade's exit pieces. Book: 17-stock AT portfolio 11/1999-10/2009, 20% of equity per position.",
          c("444", "70.05%", "+9.2%", "97.73 bars", "AT 17-stock portfolio 11/1999-10/2009: +75.9%, PF 1.65, max DD -21.13%")),
        d("atm10_vol_scalein", "Volatility scale-in system · EMA(20/50) cross above SMA(200), add every 3 x ATR(10)", "TSL Apr 2010 p.52-55 (Knapp)", "Long", Live,
          &["E|\"1. Buy tomorrow's open when the 20-day exponential moving average (EMA) of closing prices crosses above the 50-day EMA of closing prices and the daily close is above the 200-day simple moving average (SMA) of closing prices.\"",
            "A|\"2. Scale in by adding to the position every time prices advance three times the 10-day ATR above the last entry price. Limit the number of total positions in a stock to four (i.e., scale in no more than three times).\"",
            "X|\"3. Exit the entire position at the close when the 20-day EMA of closing prices crosses below the 50-day EMA of closing prices.\"",
            "X|\"4. Exit the whole position with a stop at six times the 10-period ATR below the most recent trade entry if price goes against the most recently entered position.\"",
            "F|\"Allocate 3 percent of account equity per entry (maximum of four entries per total position).\""],
          "Readings [B]: adds are buy stops at last entry + 3 x ATR(10) of the previous bar (gap = open); the protective stop is a stop order at last entry - 6 x ATR(10) of the previous bar, from the bar after the last entry; EMA = Wealth-Lab EMA (SMA seed). Leg weight p.w = 0.03 (book). Book: 17-stock AT portfolio 1/2000-12/2009.",
          c("345", "43%", "+6.6%", "81 days", "AT 17-stock portfolio 1/2000-12/2009: +86.95%, max DD -13.16%")),
        d("atm10_one_pct", "1-percent strategy (QQQQ) · buy the close of a 1% down day, +1% target / -1% stop next day", "Trading Strategies May 2010 p.28-31", "Long", Live,
          &["E|Down day: \"closes and lows at least 1 percent below the previous days' prices\" (both close-to-close and low-to-low); \"going long on the close of each down day\"",
            "X|\"1. Exit the next day 1 percent above the down day's closing price. 2. If the next day's opening price is more than 1 percent below the previous close, exit on the open. 3. If the 1-percent target is not reached and rule 2 is false, exit on the close or with a stop-loss 1 percent below the down day's closing price.\""],
          "Next day: an open more than 1% below the entry close exits at the open; otherwise the target (limit, an open above it fills at the open) and the 1% stop work intraday, stop first if both trade [B]; otherwise exit at the close. Book: QQQQ 2/25/2000-2/24/2010, 500 shares, $5 per trade.",
          c("411", "72.5% (298 of 411)", "net $29,627 / 500 sh", "1 day", "QQQQ 2/25/2000-2/24/2010")),
        d("atm10_fut_one_pct", "1-percent strategy on NIFTY / BANKNIFTY futures daily bars · buy the close of a 1% down day, +1% target / -1% stop next day", "Trading Strategies May 2010 p.28-31", "Long", Live,
          &["E|Down day: \"closes and lows at least 1 percent below the previous days' prices\" (both close-to-close and low-to-low); \"going long on the close of each down day\"",
            "X|\"1. Exit the next day 1 percent above the down day's closing price. 2. If the next day's opening price is more than 1 percent below the previous close, exit on the open. 3. If the 1-percent target is not reached and rule 2 is false, exit on the close or with a stop-loss 1 percent below the down day's closing price.\"",
            "A|Adapted (R4 #340, lead 23 Nov 2026), UNVERIFIED: the book trades QQQQ (Nasdaq-100 ETF); the rule is a pure percentage timing rule, so it runs on the NIFTY 50 / NIFTYBANK FUTURES (the tradable instrument, not the cash index): daily bars from the FUT1 1-minute series (lane DI, before 15:30 IST, nearest-expiry continuous, NOT back-adjusted: a roll day's close-to-close change includes the roll basis, so some 'down days' and gaps are roll artefacts). Same code and readings as atm10_one_pct (on the day after the signal the open check, the 1% stop and the 1% target are walked on the FUT1 1-minute bars, R4 #175/#240: the first minute that reaches either level decides, a stop fills at min(minute open, stop), a target at max(minute open, target); a single minute spanning both levels would take the stop first [B], and none occurs in the data; 6.6% of NIFTY 50 and 4.0% of NIFTYBANK trades had both levels inside the daily bar, so the daily-bar order would have mattered there); no costs; the book's QQQQ table is not comparable."],
          "Same rule as atm10_one_pct on NIFTY futures daily bars (see the adaptation line). Unverified.", None),
        d("atm10_weak_rotation", "Weak-stock rotation (Dow 30) · buy the 5 biggest 14-day decliners, hold >= 5 days", "TSL Mar 2010 p.44-47 (Knapp)", "Long",
          Live,
          &["E|\"1. Go long tomorrow at the open the five stocks that made the largest percentage declines over the past 14 days. 2. Hold the stocks at least five days.\"", "X|\"3. Sell tomorrow at the open when a stock is no longer among the five biggest percentage decliners over the past 14 days.\""],
          "Book: Dow 30 12/1999-11/2009, 1,820 trades, 55.44%, +0.44%/trade, +176.65%. Size: 15% of account equity per position (p.44). Stocks: the article's own 30 (p.45); the printed list is the Dow of 2009, so for 1999-2009 it is chosen with hindsight. Alcoa, Kraft and United Technologies are read from the later files HWM, MDLZ and RTX; the DuPont file ends August 2017, so 29 stocks after that; a stock is ranked from its first held bar. Choices the article does not state: (1) only falling stocks qualify; (2) the purchase day counts as holding day 1; (3) never more than five positions, so a stock still inside its five days keeps its place; (4) equal 14-day changes are taken in alphabetical order of the vault file name. Costs: the article deducts $0.01 a share and 0.05% slippage; this run has none. Gap to the print: with the article's costs our average trade is +0.466% (print +0.44%); the number of trades depends on the unstated position limit (6 positions 1,927; print 1,820); the article prices are Yahoo's, ours Norgate's; the difference in holding time is not explained. Options: every past Dow stock, or the 2020 members (p.members 1 or 2); 20% per position, our own figure (p.w).", c("1,820", "55.44%", "+0.44%", "8.22 days", "Dow 30 12/1999-11/2009")),
        d("atm10_sma30_soy", "30-day average crossover on soybean futures, $1,000 stop (stop and reverse)", "Active Trader Apr 2010 p.26-31 (Davey)", "Long/Short", Live,
          &["E|\"1. Go long (and exit shorts) at tomorrow's open if today's closing price crosses above the 30-day SMA.\" (p.28)",
            "E|\"2. Sell short (and exit longs) at tomorrow's open if today's closing price crosses below the 30-day SMA.\" (p.28)",
            "X|\"3. Exit any trade if its open loss climbs to $1,000 per contract.\" (p.28)"],
          "[3 counted unstated choices (R4 #339); unverified] (1) The $1,000 loss exit is a resting stop order from the entry day, $1,000 / $50 a cent = 20 cents from the entry price; a gap past it fills at the open. (2) 'Crosses above' is a close above the average after a close at or below it (below: mirrored). (3) After a stop the system waits for the next cross; going back in the same direction at the next open instead gives 134 trades and $36,550 in the article's window. Data adaptation: Norgate back-adjusted soybean continuous contract, not the article's own; its prices go below zero in places, so entry and exit prices can look odd while the gains, which use differences only, are unaffected; the article's $50 round-turn cost is the run's commission setting, not built in. The article's window is 15 Dec 2004 to 15 Dec 2009: there this card makes 120 trades and +$43,462 after $50 a trade, against about 110 trades and $44,875 printed. The winners are the same, 29; the book has about 10 fewer losing trades, and the cause is not found. Over 1977-2020 it makes $15,812 on 1,078 trades after $50 a trade, about $15 a trade, profit factor 1.03 ($3,525 if the stop is not live on the entry day); 1990-1999 lose $19,675 and 2010-2020 lose $8,912. The printed result does not hold outside its window. The open-price months named below overlap the first three years of the magazine's window: 82 of the 120 entries are in them, 10 at exactly the previous close. Filling every order at the previous close instead still gives 120 trades (19% winners, $40,638), so this does not explain the trade gap. Fills are daily bars: no minute data.", None),
        d("atm10_turtle_revised", "Revised Turtle system · 90-day breakout with a 50/300-day filter, 5-ATR stop, 45-day exit, scale out half every 10 ATR", "Active Trader Feb 2010 p.32-33", "Long/Short", Live,
          &["E|\"buy the market at a new 90-day high and sell short at a new 90-day low\"; \"go long (short) only if the 50-day moving average (MA) is above (below) the 300-day MA.\" (p.32)",
            "X|Exit long (short) trades at a new 45-day low (high); a five-ATR stop (p.32).",
            "X|\"Exit half the trade each time a profit target of, say, 10 ATRs is reached.\" (p.32). The trade example sells 29 of 59 contracts, then 15 more."],
          "Three choices: (1) a breakout is read on the day's high or low and filled at the next open, as in the article's trade example (p.entry 1 = resting stop order at the 90-day level); the 45-day exit likewise; (2) ATR length 20, the Turtles' N (not printed); (3) stop and targets are measured with the ATR at entry and stay fixed (p.trail 1 = the stop follows the current ATR from the entry price). Targets repeat every further 10 ATR (the printed example). Not coded: the article's sector and portfolio risk limits and its 100-market futures portfolio, so its performance table is not comparable.",
          None),
        d("atm10_sysdes_long", "System design long rule · buy the three-down-closes pullback (2.1%), sell on a high close-in-range reading", "Active Trader Mar 2010 p.24-27, Apr 2010 p.32-35 (Trading Strategies)", "Long", Live,
          &["E|\"If: low[0] < low[1] and low[1] < low[2] and high[0] < high[1] and high[1] < high[2] and close[0] < close[1] and close[1] < close[2] and close[2] < close[3] and (low[2] - low[0])/low[2] > 2.1 percent Then buy today on the close\" (p.33)",
            "X|\"If momentum indicator(length) >= x, then exit this bar on the close\" — the indicator is where the close stands in the high-low range of the past n days, 0 to 100 (p.33).",
            "X|\"all trades were also offset by entry signals in the opposite direction.\" (p.34): the short signal of atm10_sysdes_short sells the long."],
          "UNVERIFIED. The article does not print the indicator length or the exit level (they are in earlier installments, not on the drive): 10 days and 80 are OUR values (p.len, p.level), so the printed long results cannot be checked. Fill at the next open by default (p.fill 1 = the close, as printed). Up to three units, a third of the account each (the article's later 'six' is not used). Not coded: Entry 2 and the true-range variant of the pullback (April).",
          None),
        d("atm10_soy_extended", "30-day average crossover on soybean futures, extended: $15,000 target, one added contract, 20-day exit", "Active Trader Apr 2010 p.26-31 (Davey)", "Long/Short", Live,
          &["E|\"1. Go long (and exit shorts) at tomorrow's open if today's closing price crosses above the 30-day SMA.\" (p.28; 2 is the mirror)",
            "X|\"3. Exit any trade if its open loss climbs to $1,000 per contract.\" (p.28)",
            "A|The system adds a second contract after an open profit of $1,500, once per trade; if that contract is stopped out, no further one is added (p.31).",
            "X|$15,000 profit target; exit after 20 trading days (p.30-31)."],
          "Three choices: (1) the added contract is a resting stop order $1,500 beyond the first entry, from the bar after it (p.add_fill 1 = next open after a close that far in profit); (2) after a target, stop or time exit the system waits for the next cross (p.reenter 1 = same direction again at the next open); (3) the target is measured on the first contract and closes both (the article says per contract). The added contract has its own $1,000 stop (p.31). Inside one daily bar, which the article does not settle, the first contract's stop is tested before the second contract is added, and a contract added during a bar has its stop from the next bar (the opposite order changes 26 of 1,078 trades). Each contract is shown as half the account, so returns are on a two-contract account. The 20 days count from the first entry; the exit is at an open. The $15,000, $1,500 and 20 days were picked on the article's own test data (2004-2009), so results in that window are in-sample. Data: Norgate back-adjusted soybeans, not the article's contract; $50 round-turn cost is the run's commission setting.",
          None),
        d("atm10_sysdes_short", "System design short rule · sell 4 higher highs when the 20-day median close is not above the 62-day, cover after 4 days", "Active Trader Mar 2010 p.24-27, Apr 2010 p.32-35 (Trading Strategies)", "Short",
          Live,
          &["E|\"If: high[0] > high[1] and high[1] > high[2] and high[2] > high[3] and high[3] > high[4] and Median(close,20) <= Median(close,62) Then: 1. Sell short today at the close.\" (p.33)",
            "X|\"2. Exit: Cover short on the close four days after entry.\" (p.33)",
            "X|\"all trades were also offset by entry signals in the opposite direction.\" (p.34). The long entry that covers: low[0]<low[1]<low[2], high[0]<high[1]<high[2], close[0]<close[1]<close[2]<close[3] and (low[2]-low[0])/low[2] > 2.1 percent (p.33).",
            "F|\"maximum allowable number of consecutive long or short signals was doubled from three to six\" (p.34): the original system takes up to three units. The article trades 100 shares a unit on $25,000 (p.33); a third of the account per unit is our declared sizing adaptation."],
          "UNVERIFIED: the printed result is not reproduced. The article sells short at the close of the signal day (p.33); the default here sells at the next open, because the signal needs that day's close and high (p.fill 1 = the close). Four choices (R4 #339, #873): (1) fill at the next open; (2) four days (the rules box; the text on p.34 says five-day exit, p.days 5); (3) the long entry that covers is the original 2.1% pullback, not the true-range variant or Entry 2; (4) the short side alone: the long side's exits are not printed, so an open long never blocks a short. Not choices: the median includes today and an even window takes the mean of the two middle values (standard definition); all units leave together, counted from the first, as the March trade list shows. Printed, SPY, 100 shares, $20 a round trip: 1994-2003 57 trades, 61.40% winners, $6,001; 2004-2006 14 trades, 35.71%, -$1,193. Ours per unit at the next open: 50, 56.00%, $3,453 and 17, 35.29%, -$390; at the signal close: 50, 48.00%, $3,275 and 17, 35.29%, -$731 (five days: 50, 62.00%, $5,594 and 16, 31.25%, -$691). March issue, short side, May 1993-August 2003 (p.26): printed 62 trades, 53.23%, $5,175; ours 54, 51.85%, $3,335 at the next open and 54, 46.30%, $3,160 at the close. Its trade list (Table 2, p.26) has short sales on 8 and 9 July and 12 August 2003 although the printed median filter is false on those days, and covers the sale of 3 March 2003 on 6 March, which the printed exit does not produce. Short selling: no borrow cost, dividend or margin is modelled, and an index itself cannot be sold short.",
          c("57", "61.40%", "+$6,001", "-", "SPY 1994-2003, short trades, 100 shares (April 2010 Table 1, p.33)")),
        d("atm10_ttm_momentum", "TTM squeeze momentum: first green dot with rising momentum, out in thirds (SPY 60-minute)", "Active Trader Jun 2010 p.26-31 (Carter)", "Long/Short", Live,
          &["E|\"Long entry: When the Bollinger Bands widen beyond the Keltner channels (a TTM squeeze green dot appears after a series of red dots) and the momentum histogram is rising, enter long at the next bar's open.\" Short: mirrored (p.28)",
            "F|Bollinger 20 periods, 2 standard deviations; Keltner 20 periods, 1.5 ATR; histogram = 5-period EMA of a 12-period momentum (p.26-27)",
            "X|Stop two 14-period ATRs from the entry; a third off at one ATR (stop to one ATR against the entry), a third at two ATRs (stop to the entry), the last third when the TTM trend changes colour two bars in a row, which also closes any trade; no trailing (p.28-29, Table 1)"],
          "Article: TTM trend bar green when the average of the six closes before it is in the upper half of those bars' range, else red (p.27). Entry at the next bar's open is printed. Stops and targets are walked on the 1-minute bars, the stop first inside one minute. Choices (3): (1) SPY regular-session 60-minute bars (the last one 30 minutes) stand in for the article's E-mini S&P chart; (2) a trend change counts only once a bar has had the trade's colour, which the article says for its reversion trades (p.30); (3) the trend-change exit is filled at the next bar's open. The article shows single trades and no result table. Unverified.", None),
        d("atm10_ttm_reversion", "Weekly-pivot reversion: buy at weekly S1, sell at R1, target the weekly pivot (SPY 60-minute)", "Active Trader Jun 2010 p.30-31 (Carter)", "Long/Short", Live,
          &["E|\"Long entry: If price drops near the weekly first pivot support level (S1), enter limit buy order above the pivot value.\" (\"one point for the E-Mini S&P 500\"); short: mirrored above R1 (p.30-31)",
            "X|\"Profit target: Exit trade if price moves to the weekly central pivot value.\" (p.31)",
            "X|\"Stop-loss: Exit if price moves in the wrong direction by two times the 14-period ATR or if the TTM trend changes color two bars in a row.\" (p.31)",
            "F|Weekly pivot = (high + low + close) / 3 of the week before, S1 = 2 x pivot - high, R1 = 2 x pivot - low (p.27); momentum trades take precedence over these (p.31)"],
          "ATR and trend colour on 60-minute bars; the colour exit counts only once a bar has had the trade's colour (p.31). One E-mini point = 10 SPY cents. Stop first inside one minute, no target in the entry minute. Choices (4): (1) SPY regular-session 60-minute bars stand in for the article's E-mini chart; (2) the order rests all week and only while price is on its far side; (3) the colour exit is filled at the next bar's open; (4) precedence: no new order in a bar in which a momentum trade (atm10_ttm_momentum) is on; a reversion trade already on is kept. The article shows single trades and no result table. Unverified.", None),
        d("atm10_not_testable", "Other 2010 strategy articles (System design series, Turtle revision, crude-oil breakouts, optimised extensions of the 30-day soybean system, VIXRSI, Pinocchio bars)", "Feb-Jun 2010", "Long/Short",
          NotTestable("System design parts 10-13: the long exit (momentum length/threshold) is defined in earlier installments not on the drive (the short side of part 11 is atm10_sysdes_short); Turtle revision and crude-oil breakout: parameters optimized/illegible; SMA-30 soybean system: the rule with the $1,000 stop is coded as atm10_sma30_soy; the combined version with the $15,000 target is atm10_soy_extended (adding to losers, the alternative on p.30, is not coded); VIXRSI and Pinocchio bars: no exit rule. The TTM squeeze momentum article is coded as atm10_ttm_momentum."),
          &["E|e.g. System design part 11 (Apr 2010): \"low[0]<low[1] and low[1]<low[2] and low[2]<low[3] and close<open and close<close[2] and close[1]<close[3] ... Then buy today on the close\""],
          "See README. The original Turtle rules are already in the vault (covel); the June 2010 TSL breakout (85/20 channels) is atm03_ch100_20 with other lengths.", None),
    ]
}

/// SPY regular-session 60-minute bars running on from day to day: high, low, close, (daily bar, its minutes), 14-period Wilder ATR.
struct Hours { h: Vec<f64>, l: Vec<f64>, c: Vec<f64>, bars: Vec<(usize, Vec<crate::intraday::Bar1>)>, atr: Vec<f64> }

fn hours(x: &Ctx, to: usize) -> Hours {
    let (mut h, mut l, mut c, mut bars) = (vec![], vec![], vec![], vec![]);
    for i in 0..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let ms: Vec<crate::intraday::Bar1> = m.iter().copied().filter(|z| (570..960).contains(&z.m)).collect();
        for b in crate::books::jcarter::chunk(&ms, 60) {
            h.push(b.iter().map(|z| z.h).fold(f64::MIN, f64::max));
            l.push(b.iter().map(|z| z.l).fold(f64::MAX, f64::min));
            c.push(b[b.len() - 1].c);
            bars.push((i, b.to_vec()));
        }
    }
    let tr = |k: usize| if k == 0 { h[0] - l[0] } else { (h[k] - l[k]).max((h[k] - c[k - 1]).abs()).max((l[k] - c[k - 1]).abs()) };
    let mut atr = vec![0.; c.len()];
    for k in 13..c.len() { atr[k] = if k == 13 { (0..14).map(tr).sum::<f64>() / 14. } else { (atr[k - 1] * 13. + tr(k)) / 14. }; }
    Hours { h, l, c, bars, atr }
}

/// The TTM trend colour; an exact tie (average of six closes on the midpoint) is not above it, whatever the float noise says.
fn trend(h: &[f64], l: &[f64], c: &[f64], i: usize) -> f64 {
    if i >= 6 {
        let mid = (h[i - 6..i].iter().copied().fold(f64::MIN, f64::max) + l[i - 6..i].iter().copied().fold(f64::MAX, f64::min)) / 2.;
        if (c[i - 6..i].iter().sum::<f64>() / 6. - mid).abs() < 1e-9 { return -1.; }
    }
    crate::books::jcarter::ttm_of(h, l, c, i)
}

/// p.27, p.30: two bars in a row against the trade, counted only after a bar has had the trade's colour.
#[derive(Default)]
struct Colour { agreed: bool, against: u32 }

impl Colour {
    fn leaves(&mut self, colour: f64, d: f64) -> bool {
        if colour == d { self.agreed = true; self.against = 0; } else if self.agreed { self.against += 1; }
        self.against >= 2
    }
}

/// Carter, Active Trader June 2010 p.26-31: TTM squeeze momentum. Also returns, per 60-minute bar, whether a trade was on in it.
fn momentum(x: &Ctx, hb: &Hours, from: usize, to: usize, side: f64) -> (Vec<Trade>, Vec<bool>) {
    use crate::books::jcarter::squeeze_bars;
    let Hours { h, l, c, bars, atr } = hb;
    let (mut out, mut busy) = (vec![], vec![false; bars.len()]);
    if bars.len() < 22 { return (out, busy); }
    let (inside, mom) = squeeze_bars(h, l, c, 20, 12, 2., 1.5);
    let mut hist = vec![0.; c.len()];
    for k in 12..c.len() { hist[k] = if k == 12 { mom[k] } else { hist[k - 1] + (mom[k] - hist[k - 1]) / 3. }; }
    struct Held { t: Trade, a: f64, stop: f64, left: f64, taken: u32, colour: Colour, leave: bool }
    let close = |mut p: Held, j: usize, px: f64, why: &str| {
        let px = if p.t.exits.is_empty() { px } else { p.t.exits.push((j, px, p.left)); p.t.exits.iter().map(|e| e.1 * e.2).sum() };
        done(p.t, j, px, j, why)
    };
    let mut cur: Option<Held> = None;
    for k in 21..bars.len() {
        let (i, ms) = (bars[k].0, &bars[k].1);
        if cur.as_ref().is_some_and(|p| p.leave) { busy[k] = true; out.push(close(cur.take().unwrap(), i, ms[0].o, "TTM trend changed two bars in a row")); }
        if cur.is_none() && i >= from && inside[k - 2] && !inside[k - 1] {
            let d = if hist[k - 1] > hist[k - 2] { 1. } else if hist[k - 1] < hist[k - 2] { -1. } else { 0. };
            if d != 0. && (side == 0. || side == d) {
                let (px, a) = (ms[0].o, atr[k - 1]);
                cur = Some(Held { t: new_trade(d, i, px, "open"), a, stop: px - d * 2. * a, left: 1., taken: 0, colour: Colour { agreed: trend(h, l, c, k - 1) == d, against: 0 }, leave: false });
            }
        }
        let Some(mut p) = cur.take() else { continue };
        busy[k] = true;
        let (d, e) = (p.t.dir, p.t.legs[0].px);
        let mut stopped = None;
        for m in ms {
            let (worst, best) = if d > 0. { (m.l, m.h) } else { (m.h, m.l) };
            if d * (worst - p.stop) <= 0. { stopped = Some(if d * (m.o - p.stop) < 0. { m.o } else { p.stop }); break; }
            while p.taken < 2 {
                let tgt = e + d * (p.taken + 1) as f64 * p.a;
                if d * (best - tgt) < 0. { break; }
                p.t.exits.push((i, if d * (m.o - tgt) > 0. { m.o } else { tgt }, 1. / 3.));
                p.left -= 1. / 3.;
                p.stop = if p.taken == 0 { e - d * p.a } else { e };
                p.taken += 1;
            }
        }
        if let Some(px) = stopped { out.push(close(p, i, px, "stop")); continue; }
        p.leave = p.colour.leaves(trend(h, l, c, k), d);
        cur = Some(p);
    }
    if let Some(p) = cur { let mut t = close(p, to, x.c[to], "open"); t.open = true; out.push(t); }
    (out, busy)
}

/// p.30-31: limit order just inside the weekly first support (resistance), out at the weekly central pivot, stop 2 ATR.
fn reversion(x: &Ctx, hb: &Hours, busy: &[bool], from: usize, to: usize, side: f64) -> Vec<Trade> {
    let Hours { h, l, c, bars, atr } = hb;
    // weekly pivot, S1 and R1 for each daily bar, from the week before it
    let mut levels = vec![None; to + 1];
    let (mut week, mut hi, mut lo, mut last, mut now) = (i64::MIN, 0f64, 0f64, 0., None);
    for i in 0..=to {
        let w = crate::options::week_of(crate::options::ymd(&x.r[i].date));
        if w != week {
            if week != i64::MIN { let p = (hi + lo + last) / 3.; now = Some((p, 2. * p - hi, 2. * p - lo)); }
            (week, hi, lo) = (w, f64::MIN, f64::MAX);
        }
        (hi, lo, last) = (hi.max(x.h[i]), lo.min(x.l[i]), x.c[i]);
        levels[i] = now;
    }
    struct Held { t: Trade, stop: f64, target: f64, colour: Colour, leave: bool }
    let mut out = vec![];
    let mut cur: Option<Held> = None;
    let (mut prev, mut prev_week) = (f64::NAN, i64::MIN);
    for k in 21..bars.len() {
        let (i, ms) = (bars[k].0, &bars[k].1);
        if let Some(p) = cur.take() {
            if p.leave { out.push(done(p.t, i, ms[0].o, i, "TTM trend changed two bars in a row")); } else { cur = Some(p); }
        }
        let w = crate::options::week_of(crate::options::ymd(&x.r[i].date));
        for m in ms {
            // an order waits only while price is on the far side of it
            let from_price = if w == prev_week { prev } else { m.o };
            (prev, prev_week) = (m.c, w);
            let mut entered = false;
            if cur.is_none() && i >= from && !busy[k] {
                let Some((pivot, s1, r1)) = levels[i] else { continue };
                for (d, level) in [(1., s1 + 0.10), (-1., r1 - 0.10)] {
                    let near = if d > 0. { m.l } else { m.h };
                    if (side != 0. && side != d) || d * (from_price - level) <= 0. || d * (near - level) > 0. || d * (pivot - level) <= 0. { continue; }
                    let px = if d * (m.o - level) < 0. { m.o } else { level };
                    cur = Some(Held { t: new_trade(d, i, px, "limit"), stop: px - d * 2. * atr[k - 1], target: pivot, colour: Colour { agreed: trend(h, l, c, k - 1) == d, against: 0 }, leave: false });
                    entered = true;
                    break;
                }
            }
            let Some(p) = cur.take() else { continue };
            let d = p.t.dir;
            let (worst, best) = if d > 0. { (m.l, m.h) } else { (m.h, m.l) };
            if d * (worst - p.stop) <= 0. {
                let px = if !entered && d * (m.o - p.stop) < 0. { m.o } else { p.stop };
                out.push(done(p.t, i, px, i, "stop"));
            } else if !entered && d * (best - p.target) >= 0. {
                let px = if d * (m.o - p.target) > 0. { m.o } else { p.target };
                out.push(done(p.t, i, px, i, "weekly pivot"));
            } else {
                cur = Some(p);
            }
        }
        if let Some(p) = cur.as_mut() { p.leave = p.colour.leaves(trend(h, l, c, k), p.t.dir); }
    }
    if let Some(p) = cur { let mut t = done(p.t, to, x.c[to], to, "open"); t.open = true; out.push(t); }
    out
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let v: &'static str = catalogue().into_iter().find(|d| d.id == id)?.name;
    match id { s if s.starts_with("atm10_") => Some(("atm10", "Active Trader 2010", v)), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "atm10_ttm_momentum" | "atm10_ttm_reversion" => vec![p("side", "Side: 0 = both, 1 = long only, -1 = short only", 0., -1., 1., 1.)],
        "atm10_rsi_scaleout" => vec![p("n", "RSI length", 14., 5., 30., 1.), p("entry", "Buy when RSI goes below", 30., 10., 40., 1.), p("step", "Scale-out step (RSI points)", 15., 5., 25., 1.),
            p("atr_n", "ATR length", 20., 5., 50., 1.), p("atr_k", "Stop: ATR multiple below entry", 5., 1., 10., 0.5), p("idle", "Exit after bars without an exit", 300., 20., 500., 10.)],
        "atm10_vol_scalein" => vec![p("fast", "Fast EMA", 20., 5., 50., 1.), p("slow", "Slow EMA", 50., 20., 200., 5.), p("trend", "Trend SMA", 200., 50., 300., 10.),
            p("add_k", "Add every x ATR above the last entry", 3., 0.5, 6., 0.5), p("stop_k", "Stop x ATR below the last entry", 6., 1., 10., 0.5), p("atr_n", "ATR length", 10., 5., 30., 1.),
            p("max", "Maximum entries", 4., 1., 8., 1.), p("w", "Weight per entry (fraction of equity)", 0.03, 0.01, 1., 0.01)],
        "atm10_one_pct" | "atm10_fut_one_pct" => vec![p("drop", "Down-day size %", 1., 0.25, 5., 0.25), p("tgt", "Target % above the entry close", 1., 0.25, 5., 0.25), p("stop", "Stop % below the entry close", 1., 0.25, 5., 0.25), p("tgt_first", "1 = target before stop when both trade in one bar (the daily card) / in one minute (the futures card; the futures card reads the order from the minute path otherwise)", 0., 0., 1., 1.)],
        "atm10_weak_rotation" => vec![ParamDef { key: "members", label: "Stocks: 0 = the article's own 30 (p.45, default), 1 = every stock ever in the Dow 30, 2 = the 2020 members only (both labelled options)", def: 0., min: 0., max: 2., step: 1. },
            ParamDef { key: "w", label: "Position size as a fraction of equity: 0.15 = the article (p.44, default); 0.20 is our own option (some buys are then cut to the cash left)", def: 0.15, min: 0.15, max: 0.2, step: 0.05 }],
        "atm10_sma30_soy" => vec![p("n", "Average length (30)", 30., 5., 200., 1.), p("stop_usd", "Loss exit, US$ per contract (1000)", 1000., 100., 10000., 100.)],
        "atm10_turtle_revised" => vec![p("in_n", "Breakout length (90)", 90., 10., 250., 5.), p("out_n", "Exit length (45)", 45., 5., 150., 5.),
            p("fast", "Filter fast average (50)", 50., 10., 100., 5.), p("slow", "Filter slow average (300)", 300., 100., 400., 10.),
            p("stop_k", "Stop, ATR multiple (5)", 5., 1., 10., 0.5), p("tgt_k", "Scale out half every ATR multiple (10; 0 = never)", 10., 0., 30., 1.), p("atr_n", "ATR length (our value)", 20., 5., 100., 1.),
            p("entry", "0 = next open after the breakout, 1 = stop order at the level", 0., 0., 1., 1.), p("trail", "1 = stop distance follows the current ATR", 0., 0., 1., 1.)],
        "atm10_sysdes_long" => vec![p("len", "Range length, days (our value)", 10., 3., 60., 1.), p("level", "Sell when the close stands at or above this (our value)", 80., 50., 100., 5.),
            p("pct", "Pullback % (2.1)", 2.1, 0.5, 5., 0.1), p("fill", "Fill: 0 = next open (default), 1 = the signal close (article)", 0., 0., 1., 1.)],
        "atm10_soy_extended" => vec![p("n", "Average length (30)", 30., 5., 200., 1.), p("stop_usd", "Loss exit, US$ per contract (1000)", 1000., 100., 10000., 100.),
            p("add_usd", "Add a second contract at this open profit, US$ (1500; 0 = never)", 1500., 0., 10000., 100.), p("target_usd", "Profit target, US$ per contract (15000)", 15000., 1000., 50000., 500.),
            p("days", "Exit after trading days (20)", 20., 1., 200., 1.), p("add_fill", "Added contract: 0 = stop order at the level, 1 = next open after a close there", 0., 0., 1., 1.),
            p("reenter", "1 = after a target, stop or time exit, re-enter the same side at the next open", 0., 0., 1., 1.)],
        "atm10_sysdes_short" => vec![p("fill", "Fill: 0 = next open (default), 1 = the signal close (article)", 0., 0., 1., 1.), p("days", "Cover: days after the first unit (4; text p.34: 5)", 4., 1., 20., 1.),
            p("pct", "Covering long entry: pullback % (2.1)", 2.1, 0.5, 5., 0.1)],
        "atm10_not_testable" => vec![],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("5 x ATR below entry", "{atr_k} x ATR below entry"), ("300 bars without an exit", "{idle} bars without an exit"), ("6 x ATR stop below", "{stop_k} x ATR stop below"), ("EMA20 crossed below EMA50", "EMA{fast} crossed below EMA{slow}"), ("more than 1% lower", "more than {drop}% lower"), ("1% stop", "{stop}% stop"), ("1% target", "{tgt}% target")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    let n = x.r.len();
    if !p.keys().all(|k| schema.iter().any(|d| d.key == k)) || from > to || to >= n { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let u = |k: &str| g(k).max(1.) as usize;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    Some(match id {
        "atm10_ttm_momentum" | "atm10_ttm_reversion" if x.minutes.is_none() => vec![],
        "atm10_ttm_momentum" => momentum(x, &hours(x, to), from, to, g("side")).0,
        "atm10_ttm_reversion" => {
            let hb = hours(x, to);
            let busy = momentum(x, &hb, from, to, 0.).1;
            reversion(x, &hb, &busy, from, to, g("side"))
        }
        "atm10_turtle_revised" => {
            let (in_n, out_n, slow, stop_order, trail) = (u("in_n"), u("out_n"), u("slow"), g("entry") >= 0.5, g("trail") >= 0.5);
            let (f, s, a) = (sma(c, u("fast")), sma(c, slow), atr(x.r, u("atr_n")));
            let (sk, tk) = (g("stop_k"), g("tgt_k"));
            let top = |i: usize, n: usize| h[i - n..i].iter().copied().fold(f64::MIN, f64::max);
            let bot = |i: usize, n: usize| l[i - n..i].iter().copied().fold(f64::MAX, f64::min);
            let (mut out, mut cur) = (vec![], None::<Trade>);
            let (mut left, mut hits, mut n0, mut exit_next) = (1., 0u32, 0., false);
            let close = |mut t: Trade, left: f64, j: usize, px: f64, sig: usize, why: &str| {
                let px = if t.exits.is_empty() { px } else { t.exits.push((j, px, left)); t.exits.iter().map(|e| e.1 * e.2).sum() };
                done(t, j, px, sig, why)
            };
            for j in (from + 1).max(in_n.max(slow) + 1)..=to {
                let i = j - 1;
                if exit_next { out.push(close(cur.take().unwrap(), left, j, o[j], i, "new exit-channel extreme")); exit_next = false; }
                if cur.is_none() {
                    let (up, dn) = (f[i] > s[i], f[i] < s[i]);
                    let entry = if stop_order {
                        if let Some(px) = stop_up(x, j, top(j, in_n)).filter(|_| up) { Some((1., px, "stop")) }
                        else { stop_dn(x, j, bot(j, in_n)).filter(|_| dn).map(|px| (-1., px, "stop")) }
                    } else if up && h[i] > top(i, in_n) { Some((1., o[j], "open")) }
                    else if dn && l[i] < bot(i, in_n) { Some((-1., o[j], "open")) } else { None };
                    let Some((dir, px, kind)) = entry else { continue };
                    cur = Some(new_trade(dir, j, px, kind));
                    (left, hits, n0) = (1., 0, a[i]);
                }
                let Some(mut t) = cur.take() else { continue };
                let (d, e, first) = (t.dir, t.legs[0].px, t.legs[0].i);
                let sl = e - d * sk * if trail { a[i] } else { n0 };
                if let Some(px) = if d > 0. { stop_dn(x, j, sl) } else { stop_up(x, j, sl) } { out.push(close(t, left, j, px, j, "ATR stop")); continue; }
                // targets rest from the bar after a stop-order fill (the bar's order of prices is unknown)
                while tk > 0. && !(stop_order && j == first) && hits < 6 {
                    let lvl = e + d * tk * n0 * (hits + 1) as f64;
                    let Some(px) = (if d > 0. { stop_up(x, j, lvl) } else { stop_dn(x, j, lvl) }) else { break };
                    left /= 2.;
                    t.exits.push((j, px, left));
                    hits += 1;
                }
                exit_next = if d > 0. { l[j] < bot(j, out_n) } else { h[j] > top(j, out_n) };
                cur = Some(t);
            }
            if let Some(t) = cur { let mut t = close(t, left, to, c[to], to, "open"); t.open = true; out.push(t); }
            out
        }
        "atm10_sysdes_long" => {
            let (close_fill, len, level, pc) = (g("fill") >= 0.5, u("len"), g("level"), g("pct") / 100.);
            let med = |i: usize, n: usize| { let mut v = c[i + 1 - n..=i].to_vec(); v.sort_by(f64::total_cmp); (v[(n - 1) / 2] + v[n / 2]) / 2. };
            let short = |i: usize| i >= 61 && (i - 3..=i).all(|j| h[j] > h[j - 1]) && med(i, 20) <= med(i, 62);
            let long = |i: usize| i >= 3 && l[i] < l[i - 1] && l[i - 1] < l[i - 2] && h[i] < h[i - 1] && h[i - 1] < h[i - 2]
                && c[i] < c[i - 1] && c[i - 1] < c[i - 2] && c[i - 2] < c[i - 3] && (l[i - 2] - l[i]) / l[i - 2] > pc;
            let high = |i: usize| i + 1 >= len && {
                let (mut hi, mut lo) = (f64::MIN, f64::MAX);
                for j in i + 1 - len..=i { hi = hi.max(h[j]); lo = lo.min(l[j]); }
                hi > lo && (c[i] - lo) / (hi - lo) * 100. >= level
            };
            let (mut out, mut cur) = (vec![], None::<Trade>);
            for i in from..=to {
                let Some((j, px, kind)) = (if close_fill { Some((i, c[i], "close")) } else { (i < to).then(|| (i + 1, o[i + 1], "open")) }) else { break };
                if cur.as_ref().is_some_and(|t| i >= t.legs[0].i && (high(i) || short(i))) {
                    out.push(done(cur.take().unwrap(), j, px, i, if high(i) { "close high in its range" } else { "short entry signal" }));
                } else if long(i) {
                    let w = 1. / 3.;
                    match &mut cur {
                        Some(t) => if t.legs.len() < 3 { t.legs.push(Leg { i: j, px, w }) },
                        None => { let mut t = new_trade(1., j, px, kind); t.legs[0].w = w; cur = Some(t); }
                    }
                }
            }
            finish(&mut out, cur, x, to);
            out
        }
        "atm10_sysdes_short" => {
            let (close_fill, days, pc) = (g("fill") >= 0.5, u("days"), g("pct") / 100.);
            let med = |i: usize, n: usize| { let mut v = c[i + 1 - n..=i].to_vec(); v.sort_by(f64::total_cmp); (v[(n - 1) / 2] + v[n / 2]) / 2. };
            let short = |i: usize| i >= 61 && (i - 3..=i).all(|j| h[j] > h[j - 1]) && med(i, 20) <= med(i, 62);
            let long = |i: usize| i >= 3 && l[i] < l[i - 1] && l[i - 1] < l[i - 2] && h[i] < h[i - 1] && h[i - 1] < h[i - 2]
                && c[i] < c[i - 1] && c[i - 1] < c[i - 2] && c[i - 2] < c[i - 3] && (l[i - 2] - l[i]) / l[i - 2] > pc;
            let mut out = vec![];
            let mut cur: Option<(usize, Trade)> = None; // (signal bar of the first unit, position)
            for i in from..=to {
                let fill = if close_fill { Some((i, c[i], "close")) } else { (i < to).then(|| (i + 1, o[i + 1], "open")) };
                let Some((j, px, kind)) = fill else { break };
                if let Some((first, t)) = cur.take() {
                    let why = if long(i) { Some("cover: long entry signal") } else if i - first >= days { Some("cover: time exit") } else { None };
                    match why { Some(w) => out.push(done(t, j, px, i, w)), None => cur = Some((first, t)) }
                }
                if short(i) {
                    let w = 1. / 3.;
                    match &mut cur {
                        Some((_, t)) => if t.legs.len() < 3 { t.legs.push(Leg { i: j, px, w }) },
                        None => { let mut t = new_trade(-1., j, px, kind); t.legs[0].w = w; cur = Some((i, t)); }
                    }
                }
            }
            finish(&mut out, cur.map(|x| x.1), x, to);
            out
        }
        "atm10_rsi_scaleout" => {
            let (r, a) = (rsi(c, u("n")), atr(x.r, u("atr_n")));
            let (ent, step, k, idle) = (g("entry"), g("step"), g("atr_k"), u("idle"));
            let (mut out, mut cur) = (vec![], None::<Trade>);
            let (mut done_q, mut last_ev) = (0usize, 0usize);
            for i in from.max(1)..to {
                let j = i + 1;
                if let Some(mut t) = cur.take() {
                    let e = t.legs[0].px;
                    let left = 1. - 0.25 * done_q as f64;
                    let full = c[i] < e - k * a[i] || i - last_ev >= idle;
                    if full {
                        t.exits.push((j, o[j], left));
                        let px = t.exits.iter().map(|q| q.1 * q.2).sum::<f64>();
                        let why = if c[i] < e - k * a[i] { "5 x ATR below entry: exit the rest next open" } else { "300 bars without an exit: exit the rest" };
                        out.push(done(t, j, px, i, why));
                        continue;
                    }
                    // RSI levels entry+step, +2 step, ... each once; a jump over several levels sells one quarter per level
                    let mut q = 0;
                    while done_q + q < 4 && r[i] >= ent + step * (done_q + q + 1) as f64 { q += 1; }
                    if q > 0 {
                        t.exits.push((j, o[j], 0.25 * q as f64));
                        done_q += q;
                        last_ev = i;
                        if done_q >= 4 {
                            let px = t.exits.iter().map(|q| q.1 * q.2).sum::<f64>();
                            out.push(done(t, j, px, i, "last quarter sold at RSI 90"));
                            continue;
                        }
                    }
                    cur = Some(t);
                } else if r[i] < ent && r[i - 1] >= ent {
                    cur = Some(new_trade(1., j, o[j], "open"));
                    done_q = 0;
                    last_ev = j;
                }
            }
            if let Some(mut t) = cur {
                let left = 1. - 0.25 * done_q as f64;
                t.exits.push((to, c[to], left));
                let px = t.exits.iter().map(|q| q.1 * q.2).sum::<f64>();
                t.exit_i = to; t.exit_px = px; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t);
            }
            // a trade's exits list is only kept when it has more than one piece
            for t in out.iter_mut() { if t.exits.len() == 1 { t.exits.clear(); } }
            out
        }
        "atm10_vol_scalein" => {
            let (f, s, tr, a) = (ema(c, u("fast")), ema(c, u("slow")), sma(c, u("trend")), atr(x.r, u("atr_n")));
            let (ak, sk, mx, w) = (g("add_k"), g("stop_k"), u("max"), g("w"));
            let (mut out, mut cur) = (vec![], None::<Trade>);
            for j in from.max(2)..=to {
                let i = j - 1;
                if let Some(mut t) = cur.take() {
                    let lastl = t.legs.last().unwrap().clone();
                    // protective stop below the most recent entry (from the bar after it)
                    if j > lastl.i { if let Some(px) = stop_dn(x, j, lastl.px - sk * a[i]) { out.push(done(t, j, px, j, "6 x ATR stop below the last entry")); continue; } }
                    // add on a buy stop 3 x ATR above the last entry
                    if t.legs.len() < mx && j > lastl.i { if let Some(px) = stop_up(x, j, lastl.px + ak * a[i]) { t.legs.push(Leg { i: j, px, w }); } }
                    if f[j] < s[j] && f[j - 1] >= s[j - 1] { out.push(done(t, j, c[j], j, "EMA20 crossed below EMA50: exit at the close")); continue; }
                    cur = Some(t);
                    continue;
                }
                if f[i] > s[i] && f[i - 1] <= s[i - 1] && c[i] > tr[i] { let mut t = new_trade(1., j, o[j], "open"); t.legs[0].w = w; cur = Some(t); }
            }
            finish(&mut out, cur, x, to);
            out
        }
        "atm10_one_pct" => {
            let (dr, tg, st, tf) = (1. - g("drop") / 100., 1. + g("tgt") / 100., 1. - g("stop") / 100., g("tgt_first") > 0.5);
            let mut out = vec![];
            for i in from.max(1)..=to {
                if !(c[i] <= c[i - 1] * dr && l[i] <= l[i - 1] * dr) { continue; }
                let t = new_trade(1., i, c[i], "close");
                if i == to { finish(&mut out, Some(t), x, to); break; }
                let j = i + 1;
                let e = c[i];
                let (px, why) = if o[j] < e * st { (o[j], "open more than 1% lower: exit at the open") }
                    else if o[j] >= e * tg || tf && h[j] >= e * tg { (o[j].max(e * tg), "1% target") }
                    else if let Some(v) = stop_dn(x, j, e * st) { (v, "1% stop") }
                    else if h[j] >= e * tg { (o[j].max(e * tg), "1% target") }
                    else { (c[j], "exit at the close") };
                out.push(done(t, j, px, j, why));
            }
            out
        }
        "atm10_sma30_soy" => {
            let (m, s) = (u("n"), g("stop_usd"));
            let a = sma(c, m);
            let side = |i: usize| { let d = c[i] - a[i]; if d.abs() < 1e-9 { 0. } else { d } };
            let (mut out, mut cur) = (vec![], None::<Trade>);
            for j in (from + 1).max(m + 1)..=to {
                let i = j - 1;
                let (p, q) = (side(i - 1), side(i));
                let want = if p <= 0. && q > 0. { 1. } else if p >= 0. && q < 0. { -1. } else { 0. };
                if want != 0. && cur.as_ref().map_or(true, |t| t.dir != want) {
                    if let Some(t) = cur.take() { out.push(done(t, j, o[j], i, "close crossed the average: reverse at the open")); }
                    cur = Some(new_trade(want, j, o[j], "open"));
                }
                let hit = cur.as_ref().and_then(|t| {
                    let d = crate::futures::usd_points(x, t.legs[0].i, s)?;
                    if t.dir > 0. { stop_dn(x, j, t.legs[0].px - d) } else { stop_up(x, j, t.legs[0].px + d) }
                });
                if let Some(px) = hit { let why = if s == 1000. { "$1,000 loss stop".to_string() } else { format!("${s} loss stop") };
                    out.push(done(cur.take().unwrap(), j, px, j, &why)); }
            }
            finish(&mut out, cur, x, to);
            out
        }
        "atm10_soy_extended" => {
            let (m, days) = (u("n"), u("days"));
            let a = sma(c, m);
            let side = |i: usize| { let d = c[i] - a[i]; if d.abs() < 1e-9 { 0. } else { d } };
            let (mut out, mut cur) = (vec![], None::<Trade>);
            let (mut added, mut again) = (false, 0.);
            // closes the trade; an added contract stopped earlier leaves two half pieces
            let close = |mut t: Trade, j: usize, px: f64, sig: usize, why: &str| {
                let px = match t.exits.first().copied() { Some(e) => { t.exits.push((j, px, 0.5)); (e.1 + px) / 2. } None => px };
                done(t, j, px, sig, why)
            };
            for j in (from + 1).max(m + 1)..=to {
                let i = j - 1;
                let (p, q) = (side(i - 1), side(i));
                let cross = if p <= 0. && q > 0. { 1. } else if p >= 0. && q < 0. { -1. } else { 0. };
                if cur.as_ref().is_some_and(|t| cross != 0. && t.dir != cross) {
                    out.push(close(cur.take().unwrap(), j, o[j], i, "close crossed the average: reverse at the open"));
                } else if cur.as_ref().is_some_and(|t| j - t.legs[0].i >= days) {
                    let t = cur.take().unwrap();
                    again = if g("reenter") >= 0.5 { t.dir } else { 0. };
                    out.push(close(t, j, o[j], i, "time exit"));
                }
                if cur.is_none() {
                    let want = if cross != 0. { cross } else if again != 0. && again * q > 0. { again } else { 0. };
                    if want != 0. { let mut t = new_trade(want, j, o[j], "open"); t.legs[0].w = 0.5; cur = Some(t); added = false; again = 0.; }
                }
                let Some(mut t) = cur.take() else { continue };
                let (d, e) = (t.dir, t.legs[0].px);
                let pts = |usd: f64| crate::futures::usd_points(x, t.legs[0].i, usd);
                let (Some(sl), Some(tg), Some(ad)) = (pts(g("stop_usd")), pts(g("target_usd")), pts(g("add_usd"))) else { cur = Some(t); continue };
                let stop_at = |s: f64| if d > 0. { stop_dn(x, j, s) } else { stop_up(x, j, s) };
                let fav = |lvl: f64| if d > 0. { stop_up(x, j, lvl) } else { stop_dn(x, j, lvl) };
                // the added contract's own stop is nearer than the first one's
                if t.legs.len() == 2 && t.exits.is_empty() && j > t.legs[1].i {
                    if let Some(px) = stop_at(t.legs[1].px - d * sl) { t.exits.push((j, px, 0.5)); }
                }
                if let Some(px) = stop_at(e - d * sl) {
                    again = if g("reenter") >= 0.5 { d } else { 0. };
                    out.push(close(t, j, px, j, "loss stop"));
                    continue;
                }
                if !added && ad > 0. && j > t.legs[0].i {
                    let fill = if g("add_fill") >= 0.5 { (d * (c[i] - e) >= ad).then_some(o[j]) } else { fav(e + d * ad) };
                    if let Some(px) = fill { t.legs.push(Leg { i: j, px, w: 0.5 }); added = true;
                        // filled at the open: the rest of this bar can reach its own stop
                        if px == o[j] { if let Some(s) = stop_at(px - d * sl) { t.exits.push((j, s, 0.5)); } }
                    }
                }
                if let Some(px) = fav(e + d * tg) {
                    again = if g("reenter") >= 0.5 { d } else { 0. };
                    out.push(close(t, j, px, j, "profit target"));
                    continue;
                }
                cur = Some(t);
            }
            if let Some(t) = cur { let mut t = close(t, to, c[to], to, "open"); t.open = true; out.push(t); }
            out
        }
        "atm10_weak_rotation" | "atm10_not_testable" => vec![],
        "atm10_fut_one_pct" => {
            // EP6-style minute walk (R4 #175/#240): the next day's open check, 1% stop and 1% target are resolved on the day's
            // FUT1 1-minute bars; only a single minute that spans both levels falls back to `tgt_first` (default: stop first).
            let (dr, tg, st, tf) = (1. - g("drop") / 100., 1. + g("tgt") / 100., 1. - g("stop") / 100., g("tgt_first") > 0.5);
            let (rows, map) = crate::books::sprfs::fut_daily_rows(id, x, from, to);
            let (Some(f), true) = (x.fut, rows.len() > 1) else { return Some(vec![]) };
            let mut out = vec![];
            for i in 1..rows.len() {
                let (c, l) = (rows[i].close, rows[i].low);
                if !(c <= rows[i - 1].close * dr && l <= rows[i - 1].low * dr) { continue; }
                let t = new_trade(1., map[i], c, "close");
                if i == rows.len() - 1 { out.push(Trade { exit_i: map[i], exit_px: c, signal_i: map[i], reason: "open".into(), open: true, ..t }); break; }
                let j = i + 1;
                let e = c;
                let Some((m, _)) = f.fut_bar(&rows[j].ticker, &rows[j].date) else { continue };
                let (px, why) = if m[0].o < e * st { (m[0].o, "open more than 1% lower: exit at the open") } else {
                    let mut r = None;
                    for z in &m {
                        let (sh, th) = (z.l <= e * st, z.h >= e * tg);
                        if sh && !(th && tf) && !(z.o >= e * tg) { r = Some((z.o.min(e * st), "1% stop")); break; }
                        if th { r = Some((z.o.max(e * tg), "1% target")); break; }
                    }
                    r.unwrap_or((m[m.len() - 1].c, "exit at the close"))
                };
                out.push(done(t, map[j], px, map[j], why));
            }
            crate::books::sprfs::fut_fills(x, out)
        }
        _ => return None,
    })
}


#[cfg(test)]
mod i2_dump {
    use super::*;
    /// Lane I2 hand-run dump for the pandas reference (I2_CSV=<idx_data.csv> I2_FUT_DIR=<data/intraday> I2_OUT=<file.csv>
    /// cargo test --release i2_atm10_fut_dump -- --ignored).
    #[test]
    #[ignore]
    fn i2_atm10_fut_dump() {
        use std::io::Write;
        let (csv, dir, out) = (std::env::var("I2_CSV").unwrap(), std::env::var("I2_FUT_DIR").unwrap(), std::env::var("I2_OUT").unwrap());
        let data = crate::load_csv(&csv).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px,reason").unwrap();
        for t in ["NIFTY 50", "NIFTYBANK"] {
            let rows = &data[t];
            let mut x = Ctx::new(rows, &[], &[]);
            x.fut = crate::intraday::Minutes::scan_fut(&format!("{dir}/{}.FUT1.m1.csv", t.replace(' ', "_"))).map(|m| &*Box::leak(Box::new(m)));
            for z in run("atm10_fut_one_pct", &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                writeln!(f, "atm10_fut_one_pct,{t},{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sma30_soybeans_stop_is_1000_dollars_a_contract() {
        // Unit-test fixture only (no market data): flat at 600, a close above the average, then a fall through entry - 20 cents.
        let mut r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "Soybeans (Norgate &ZS)".into(), date: format!("1990-{:02}-{:02}", 1 + i / 21, 1 + i % 21), open: 600., high: 600., low: 600., close: 600., volume: None }).collect();
        r[35].close = 610.; r[35].high = 610.;
        r[36].open = 610.; r[36].high = 612.; r[36].low = 585.; r[36].close = 605.;
        let x = Ctx::new(&r, &r, &[]);
        let t = run("atm10_sma30_soy", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1., 36, 610., 36, 590.));
    }
    #[test]
    fn soy_extended_two_contracts_stay_within_one_allocation() {
        // Unit-test fixture only (no market data): cross up, then a $1,500 gain adds the second contract.
        let mut r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "Soybeans (Norgate &ZS)".into(), date: format!("1990-{:02}-{:02}", 1 + i / 21, 1 + i % 21), open: 600., high: 600., low: 600., close: 600., volume: None }).collect();
        r[35].close = 610.; r[35].high = 610.;
        for i in 36..40 { r[i].open = 610.; r[i].high = 610.; r[i].low = 610.; r[i].close = 610.; }
        r[37].high = 645.;
        let x = Ctx::new(&r, &r, &[]);
        let t = run("atm10_soy_extended", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs.len(), t[0].deployed()), (2, 1.));
    }
    #[test]
    fn sysdes_short_units_leave_together() {
        // Unit-test fixture only (no market data): falling closes, then six higher highs.
        let r: Vec<crate::Row> = (0..80).map(|i| { let p = if i < 62 { 200. - i as f64 } else if i < 70 { 139. + (i - 62) as f64 } else { 146. }; crate::Row { ticker: "X".into(), date: format!("1990-{:02}-{:02}", 1 + i / 21, 1 + i % 21), open: p, high: p, low: p, close: p, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("atm10_sysdes_short", &x, 0, r.len() - 1, &[("fill".to_string(), 1.)].into_iter().collect()).unwrap();
        assert_eq!((t[0].dir, t[0].legs.len(), t[0].legs[0].i, t[0].exit_i), (-1., 3, 66, 70));
    }
}
