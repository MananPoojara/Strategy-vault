//! Alexander Elder, "Trading for a Living" (Wiley 1993). Sections 25-31 (indicators), 41 Elder-ray,
//! 42 Force Index, 43 Triple Screen, 44 Parabolic, 45 Channels. Only rules with an exact entry AND exit are Live.
//! Source, extraction and verification: library/eltfl/README.md. Uses the helpers in books/elcim.rs.
use super::elcim::{ema, falling, force, macd_hist, rising, simulate, tick, weekly, Entry, Protect, Rules};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, filled, Bar1};
use crate::intraday_ep::{day_bars, BarN, Fill};

pub const BOOK: &str = "eltfl";
/// Elder author review (23 Oct 2026, authors/elder/admission/SOURCE-CONTRACT.md): admitted on indices, ETFs and stocks.
pub const REVIEWED: &[&str] = &["eltfl_fi2", "eltfl_ts_elderray", "eltfl_sroc", "eltfl_adx_wake", "eltfl_ema_dip", "eltfl_congestion_break", "eltfl_false_break", "eltfl_tail", "eltfl_sperandeo_123", "eltfl_trendline_channel", "eltfl_channel_quarter", "eltfl_roc7", "eltfl_ts_stoch", "eltfl_channels", "eltfl_sroc_div", "eltfl_wmr_div", "eltfl_fi_div", "eltfl_channel_fade", "eltfl_wmr_swing", "eltfl_vol_dry", "eltfl_vol_peak", "eltfl_common_gap", "eltfl_exhaustion_gap", "eltfl_half_back", "eltfl_nhnl_div", "eltfl_nhnl_flat", "eltfl_ad_div", "eltfl_head_shoulders", "eltfl_hs_failed", "eltfl_climax_retest", "eltfl_channel_return", "eltfl_nhnl_cross", "eltfl_trin_div", "eltfl_obv_range", "eltfl_flat_channel", "eltfl_line_retest", "eltfl_rectangle", "eltfl_rsi_line", "eltfl_two_channels"];

const BREAKOUT: &[&str] = &[
    "E|\"More cautious traders buy after an upside breakout and place a stop in the middle of a congestion area ... Reverse this procedure in downtrends.\" (p.79)",
    "X|\"A true upside breakout should not be followed by a pullback into the range\" (p.79): stop in the middle of the area",
    "X|[Book silent] No profit target: the stop moves to the middle of each newer congestion area that forms in the trade's favour.",
];
const SPERANDEO: &[&str] = &[
    "E|\"Sperandeo draws an uptrendline from the lowest low of the move to the highest minor low prior to the highest high ... When that trendline is broken, it gives the first signal of a trend change. The second signal is given when prices retest the recent high and back away from it. The third signal occurs when prices break through the previous minor low. It confirms that the uptrend has reversed.\" (p.88-89)",
    "X|[Book silent] No exit and no stop are printed: the trade is held until the opposite 1-2-3 is complete.",
];
const TRENDLINE: &[&str] = &[
    "E|\"A trendline provides support or resistance. When prices rise, place buy orders at the uptrendline and protective orders below. Reverse the procedure in downtrends.\" (p.93)",
    "X|\"Draw a channel line parallel to a trendline and use it as a target for profit taking.\" (p.93)",
    "X|\"A trendline break is valid only if prices close on the other side of a trendline.\" (p.92): out at that close.",
];
const QUARTER: &[&str] = &[
    "E|\"going long in the lower quarter or half of a rising channel and selling short in the upper quarter or half of a falling channel\" (p.93)",
    "X|\"Profits should be taken at the opposite channel wall.\" (p.93)",
    "X|\"A trendline break is valid only if prices close on the other side of a trendline.\" (p.92): out at that close.",
];
const TAIL: &[&str] = &[
    "E|\"As soon as you recognize a tail, trade against it.\" (p.88)",
    "X|\"Place your protective stop halfway through the tail. If the market starts 'chewing its tail,' it is time to get out.\" (p.88)",
    "X|[Book silent] Profit target: the far side of the congestion area the tail stuck out of.",
];
const FALSE_BREAK: &[&str] = &[
    "E|\"They wait until an upside breakout stops reaching new highs or a downside breakout stops making new lows. Then they pounce - they fade the breakout (trade against it)\" (p.79-80)",
    "X|\"place a protective stop at the latest extreme point\" (p.80)",
    "X|\"a big profit potential from a pullback into the congestion zone\" (p.80): target in the middle of the zone",
];

const EMA_DIP: &[&str] = &[
    "F|\"When an EMA rises, trade that market from the long side.\" \"When the EMA falls ... trade that market from the short side.\" \"When the EMA goes flat ... Do not trade using a trend-following method.\" (13-day EMA, Fig 25-2; p.125-126, PDF p.140-141)",
    "E|\"Buy when prices dip near or slightly below the moving average.\" Short: \"Sell short when prices rally toward or slightly above the EMA\" (p.125)",
    "X|\"place a protective stop below the latest minor low and move the stop to the break-even point as soon as prices close above their EMA.\" Short: above the latest minor high; lower it when prices close below the EMA (p.125)",
    "X|[Book silent] No profit target: the trade is also closed at the next open after the EMA turns against it.",
];

const ROC7: &[&str] = &[
    "E|\"When the trend is up, buy whenever ROC declines below its centerline and ticks up.\" (p.148) \"When the trend is down, sell short whenever ROC rallies above its centerline and ticks down.\"",
    "X|[Book silent for this rule] No exit is printed: out at the next open after weekly MACD-Histogram turns against the trade (Triple Screen, p.243).",
];
const TS_STOCH: &[&str] = &[
    "F|Screen one: the slope of weekly MACD-Histogram (p.237).",
    "E|\"When weekly MACD-Histogram rises but daily Stochastic falls below 30, it identifies an oversold area, a buying opportunity. When the weekly MACD-Histogram declines but daily Stochastic rises above 70, it identifies ... a shorting opportunity.\" (p.240)",
    "E|Screen three: the trailing buy-stop one tick above the latest bar's high, lowered each day (sell-stop mirrored) (p.241).",
    "X|Stop one tick below the low of the trade day or the previous day, whichever is lower (shorts mirrored); stay until the weekly trend reverses or stopped out (p.243).",
];
const CHANNEL: &[&str] = &[
    "F|Channel = 13-day EMA plus and minus a percent of it that holds about 95 percent of prices (p.249-250; fitted on the 100 days before, R4 #1183).",
    "E|\"Go long below the moving average when the channel is rising, and take profits at the upper channel line. Go short when the channel is falling, and take profits at the lower channel line.\" (p.251)",
    "X|The opposite wall (p.251); a fill of the opposite order reverses the trade. No stop is printed.",
];

const SROC_DIV: &[&str] = &[
    "F|S-ROC = 21-day Rate of Change of the 13-day EMA of closes (p.150).",
    "E|\"A bearish divergence between S-ROC and price gives a strong signal to sell short.\" (p.150) \"A bullish divergence gives a strong signal to cover shorts and buy.\" (p.151)",
    "X|The opposite divergence reverses the trade. No stop is printed.",
];
const WMR_DIV: &[&str] = &[
    "E|\"A bullish divergence occurs when Wm%R falls below its lower reference line, rallies, and then cannot decline below that line when prices slide again.\" (p.155) Bearish mirrored at the upper line (p.154).",
    "E|\"When you identify a bullish divergence, go long and place a protective stop below the recent price low.\" (p.155) Short mirrored, stop above the recent price high.",
    "X|The protective stop, or the opposite divergence.",
];
const FI_DIV: &[&str] = &[
    "F|Force Index = volume x the change of the close, smoothed by a 2-day EMA (p.232); 13 days is the intermediate-term version.",
    "E|\"A bullish divergence occurs when prices fall to a new low while Force Index makes a more shallow bottom.\" (p.232) Bearish: a new high with a lower second top.",
    "X|The opposite divergence reverses the trade. No stop is printed.",
];

const FADE: &[&str] = &[
    "F|Channel = 13-day EMA plus and minus a percent of it that holds about 95 percent of prices (p.249-250).",
    "E|\"Professionals like to fade them - trade against them. They sell short as soon as an upside breakout stalls and buy when a downside breakout stops reaching new lows.\" (p.250)",
    "X|The return to the moving average. No stop is printed.",
];
const WMR_SWING: &[&str] = &[
    "E|\"When Wm%R stops rising in the middle of a rally and turns down without reaching its upper reference line, it produces a failure swing ... a sell signal.\" (p.155) Buy mirrored in a decline.",
    "X|The opposite failure swing reverses the trade.",
];
const VOL_DRY: &[&str] = &[
    "F|Low volume = at least 25 percent below the average of the past two weeks (p.171).",
    "E|\"When the dip continues but volume shrinks ... the reaction is nearing an end and the uptrend is ready to resume. This identifies a good buying opportunity.\" (p.171) After volume shrinks in a rally against a downtrend, sell short (p.172).",
    "X|Out when weekly MACD-Histogram turns against the trade.",
];
const VOL_PEAK: &[&str] = &[
    "E|\"When a market rises to a new peak on lower volume than its previous peak, look for a shorting opportunity.\" (p.171) The book says this works less well at bottoms; short side only.",
    "X|Cover at the first price low that forms after the entry.",
];

const COMMON_GAP: &[&str] = &[
    "F|A common gap opens inside a trading range (p.97-98).",
    "E|When an up gap stops making new highs, sell short (p.99-100). Down gap mirrored.",
    "X|Protective stop beyond the high (low) of the past few days; take profits at the far rim of the gap (p.99-100).",
];
const EXHAUSTION_GAP: &[&str] = &[
    "F|A gap after a long uptrend (p.100).",
    "E|\"When you identify an upside exhaustion gap, sell short and place a protective stop above the latest high.\" (p.100) Downside mirrored.",
    "X|\"Stay short as long as prices continue to reach new lows and cover the day after prices fail to make a new low.\" (p.100)",
];
const HALF_BACK: &[&str] = &[
    "E|A market that rallies and retraces 50 percent of the move is bought there (p.192). Declines mirrored.",
    "X|Back at the top of the rally, or reversed by the opposite order.",
    "F|p.192 describes what many traders do (\"Many traders watch price retracements ... traders try to add to long positions when the market retraces 50 percent\"); the author does not recommend it himself.",
];

const NHNL_DIV: &[&str] = &[
    "E|\"If NH-NL traces a more shallow bottom while the market declines to a new low, it creates a bullish divergence ... If the latest low in NH-NL is near -100 ... a major upside reversal is near.\" (p.199)",
    "E|\"If the last peak in NH-NL is about +100 or less, then a major reversal is probably at hand and it is time to get short.\" (p.199)",
    "E|\"A rise in NH-NL shows that it is safe to hold long positions ... If NH-NL declines while the broad market stays flat or rallies, it is time to take profits on short-term long positions ... If the market continues to fall but NH-NL rises, the downtrend is in question-it is time to cover shorts.\" (p.199, point 3; applied with option exit = 1)",
    "X|Reversed by the opposite divergence.",
];
const NHNL_FLAT: &[&str] = &[
    "E|\"If NH-NL rises on a flat day, it flashes a bullish message and gives a buy signal ... When NH-NL falls on a flat day, it gives a signal to sell short.\" (p.199)",
    "E|\"A rise in NH-NL shows that it is safe to hold long positions ... If NH-NL declines while the broad market stays flat or rallies, it is time to take profits on short-term long positions ... If the market continues to fall but NH-NL rises, the downtrend is in question-it is time to cover shorts.\" (p.199, point 3; applied with option exit = 1)",
    "X|Reversed by the opposite signal.",
];
const AD_DIV: &[&str] = &[
    "E|\"If the stock market reaches a new peak but the A/D line reaches a lower peak than during the previous rally ... the rally may be near its end. When the market falls to a new low but the A/D line traces a more shallow bottom ... the bear move is nearing an end.\" (p.207)",
    "X|Reversed by the opposite divergence.",
];

const HEAD_SHOULDERS: &[&str] = &[
    "E|\"When you sell short into the right shoulder, place your stop at the top of the head.\" (p.104) Bottoms mirrored.",
    "F|Low volume on the right shoulder (p.103): less than on the left shoulder.",
    "F|\"Make that order 'stop-and-reverse' - if stopped out of the short position, reverse and go long\" (p.104) is not tested on this card: the reversed trade would start inside the day at the head with its stop one tick away, and daily bars cannot order that. The card 'Failed head and shoulders' tests the reversal from the close.",
    "X|\"The distance from the top of the head to the neckline (A) provides a target for the decline\" (p.103), or the stop at the top of the head.",
];
const HS_FAILED: &[&str] = &[
    "E|\"When prices rise above the head, it is time to cover shorts, reverse, and go long.\" (p.105) Bottoms mirrored.",
    "X|\"Place a protective stop slightly below the top of the head.\" (p.105) No target is printed.",
];
const CLIMAX_RETEST: &[&str] = &[
    "E|\"If the market falls to a new low and the volume reaches a new high, that bottom is likely to be retested or exceeded. A 'climax bottom' is almost always retested on low volume, offering an excellent buying opportunity.\" (p.171)",
    "F|Low volume = at least 25 percent below the average of the past two weeks (p.171).",
    "X|Back at the top of the rally that followed the climax. No stop is printed.",
];
const NHNL_CROSS: &[&str] = &[
    "E|\"If NH-NL stays negative for several months but then rallies above its centerline\", \"look for buying opportunities, using oscillators for precise timing\"; the reverse to short (p.200)",
    "X|no exit is printed; closed when NH-NL returns to the other side of its centerline",
];
const TRIN_DIV: &[&str] = &[
    "E|\"A bearish divergence between TRIN and the stock market gives a strong sell signal\"; \"A bullish divergence between TRIN and the stock market gives a strong buy signal\" (p.206)",
    "X|no exit is printed; held until the opposite divergence",
];
const OBV_RANGE: &[&str] = &[
    "E|\"When prices are in a trading range and OBV breaks out to a new high, it gives a buy signal\"; a new low, a signal to sell short (p.174)",
    "X|no exit is printed; held until the opposite signal",
];
const FLAT_CHANNEL: &[&str] = &[
    "E|\"When a channel is relatively flat, the market is almost always a good buy near the bottom of its trading channel\" (p.250)",
    "X|\"and a good sell near the top\" (p.250)",
];
const LINE_RETEST: &[&str] = &[
    "E|\"After a very steep uptrend is broken, prices often rally again\" and \"touch their old uptrendline from below\": \"a near-perfect shorting opportunity\"; reverse for downtrends (p.92)",
    "X|no target is printed; a stop beyond the old high, or the opposite signal",
];
const RECTANGLE: &[&str] = &[
    "E|\"buy at the lower boundary and sell short at the upper boundary. Oscillators can help you decide when prices are ready to reverse\" (p.109)",
    "X|\"place your protective stop slightly below that rectangle\"; \"take profits at the first sign of a reversal\" (p.109)",
];
const RSI_LINE: &[&str] = &[
    "E|\"When RSI breaks its downtrendline, place an order to buy above the price trendline\"; the reverse to sell short (p.166)",
    "X|no exit is printed; held until the opposite order fills",
];
const TWO_CHANNELS: &[&str] = &[
    "E|\"Go long when prices are rising from the bottom to the top of the channel on both weekly and daily charts\"; short when sinking on both (p.255)",
    "X|no exit is printed; closed when the two charts stop agreeing",
];
const GAP_DAY: &[&str] = &[
    "E|\"Savvy day-traders tend to sell short higher openings and buy lower openings\", \"only after indicators tell you that the force behind the opening gap has been spent\" (p.101)",
    "X|S&P 500 futures that open higher \"almost always sink during the day and touch their previous day's high\"; lower openings rally to the previous day's low (p.101)",
];
const CHANNEL_RETURN: &[&str] = &[
    "E|\"It is normal for the market to return to its moving average after an upside penetration, offering an excellent buying opportunity.\" (p.250, Appel) Downtrends mirrored.",
    "X|\"Sell your long position when the market returns to the top of the channel.\" (p.250) No stop is printed.",
];

const ADX_WAKE: &[&str] = &[
    "E|\"Cuando el ADX sube cuatro puntos (p.e., de 9 a 13) desde el punto más profundo alcanzado por debajo de ambas líneas Direccionales ... Compre si +DI va por encima\" (PDF p.172-173): buy when the ADX rises four points from its lowest value below both lines and +DI is on top; sell short when -DI is on top",
    "X|\"coloque un stop por debajo del último mínimo. Venda al descubierto si es -DI la que está arriba y coloque un stop por arriba\" (PDF p.173): protective stop beyond the last low or high",
];

const FI2: &[&str] = &[
    "F|\"It pays to buy when the 2-day EMA is negative and sell when it is positive, as long as you trade in the direction of the 13-day EMA of prices.\" (p.228); trend = slope of the 13-day EMA (Fig 42-2, p.230).",
    "E|\"1. Buy when a 2-day EMA of Force Index turns negative during uptrends ... place a buy order above the high price of that day ... If prices continue to decline, your order will not be executed. Then lower your buy order to within one tick of the high of the latest bar.\" (p.231)",
    "E|\"2. Sell short when a 2-day EMA of Force Index turns positive in downtrends ... Place an order to sell short below the low of the latest price bar ... raise it daily to within a tick of the latest bar's low.\" (p.231)",
    "E|[Book silent] The order is cancelled when the 13-day EMA stops pointing in the trade's direction, by analogy with the same trailing-stop technique in Triple Screen (\"until the weekly indicator reverses and cancels its buy signal\", p.241).",
    "X|\"Once your buy stop is triggered, place a protective stop below the low of the trade day or the previous day, whichever is lower.\" Shorts: \"above the high of the latest price bar or the previous bar, whichever is higher.\" (p.231). One tick beyond (p.243, Triple Screen stop).",
    "X|\"A short-term trader who buys when this indicator is negative should sell when it turns positive. A short-term trader who goes short when this indicator is positive should cover when it turns negative.\" (p.231) Executed at the next open (default; 'at the close' = option).",
    "X|Not modelled: \"Move your stop down to a break-even level as early as possible\" (shorts, p.231) - no exact trigger is given.",
];
const TS_ER: &[&str] = &[
    "F|Screen one: \"The original system uses the slope of weekly MACD-Histogram ... The slope is defined as the relationship between the two latest bars.\" (p.237). \"you do not have to wait until Friday to get your signals ... weekly studies have to be performed each day\" (p.135): each day the latest weekly bar is the current week so far (closes at today's close) and is compared with the last completed week. Option weekly=1: completed calendar weeks only [old reading].",
    "F|Screen two: \"When the weekly trend is up, daily Elder-ray gives a buy signal when Bear Power declines below zero and then ticks back up toward the centerline. When the weekly trend is down, daily Elder-ray signals to go short when Bull Power rallies above zero and then ticks back down.\" (p.239-240). Bear Power = Low - 13-day EMA, Bull Power = High - 13-day EMA (p.221).",
    "E|Screen three: \"Place a buy order one tick above the high of the previous day ... Lower your buy order the next day to the level one tick above the latest price bar. Keep lowering your buy-stop each day until stopped in or until the weekly indicator reverses and cancels its buy signal.\" Shorts: \"one tick below the latest bar's low ... keep raising your sell order daily.\" (p.241)",
    "X|\"As soon as you buy, place a stop-loss order one tick below the low of the trade day or the previous day, whichever is lower. Once you sell short, place a protective stop-loss one tick above the high of the trade day or the previous day, whichever is higher.\" (p.243)",
    "X|\"Conservative traders should go long or short on the first signal of the Triple Screen trading system and stay with that position until the major trend reverses or until stopped out.\" (p.243) = exit at the next open after the weekly MACD-Histogram slope reverses against the trade (an unchanged weekly bar is not a reversal). An unfilled order is cancelled when the weekly indicator reverses (p.241).",
    "X|Not modelled: \"Move your stop to a break-even level as soon as the market moves in your favor. Afterwards, the rule of thumb is to move your stop to protect approximately 50 percent of paper profits\" (p.243) - no exact trigger; pyramiding (optional, p.243) not modelled.",
];
const SROC: &[&str] = &[
    "F|\"calculate a 13-day exponential moving average of closing prices and then apply a 21-day Rate of Change to it\" (p.146-147, Fig 28-4 p.151); Rate of Change \"divides the latest price by the closing price 7 days ago. If they are equal, ROC equals 1\" (p.146) - centerline 1.",
    "E|\"1. Buy when S-ROC turns up from below its centerline.\" (p.150) = S-ROC rises after a fall or flat bar, with the turning bar below 1.",
    "X|\"2. Sell when S-ROC stops rising and turns down.\" (p.150)",
    "X|[Book silent] Fills: next open after the signal close (default).",
];

/// EMA value if `x` were appended after `vals` (whose EMA is `ema_v`): seeding as in `ema` (SMA of the first n finite values).
fn ema_next(vals: &[f64], ema_v: &[f64], n: usize, x: f64) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    if let Some(&p) = ema_v.last().filter(|p| p.is_finite()) {
        let k = 2.0 / (n as f64 + 1.0);
        return x * k + p * (1.0 - k);
    }
    let run: Vec<f64> = vals.iter().rev().take_while(|v| v.is_finite()).copied().collect();
    if run.len() + 1 == n { (run.iter().sum::<f64>() + x) / n as f64 } else { f64::NAN }
}

/// TFL p.135 "weekly studies have to be performed each day": slope of weekly MACD-Histogram 12-26-9 at the close of each
/// day, where the latest weekly bar is the current calendar week so far (close = today's close) and the bar before it is
/// the last completed week. +1 rising, -1 falling, 0 unchanged/unknown.
fn weekly_hist_today(x: &Ctx, wk: &super::elcim::Weekly) -> Vec<i8> {
    let w = &wk.close;
    let (e12, e26) = (ema(w, 12), ema(w, 26));
    let line: Vec<f64> = e12.iter().zip(&e26).map(|(a, b)| a - b).collect();
    let sig = ema(&line, 9);
    let hist: Vec<f64> = line.iter().zip(&sig).map(|(a, b)| a - b).collect();
    (0..x.c.len()).map(|i| {
        // completed weeks before day i's own week (day i completes a week when `at` changes on it)
        let ends_week = wk.at[i].is_some() && (i == 0 || wk.at[i] != wk.at[i - 1]);
        let k = wk.at[i].map_or(0, |a| if ends_week { a } else { a + 1 });
        if k == 0 { return 0; }
        let lp = ema_next(&w[..k], &e12[..k], 12, x.c[i]) - ema_next(&w[..k], &e26[..k], 26, x.c[i]);
        let hp = lp - ema_next(&line[..k], &sig[..k], 9, lp);
        let prev = hist[k - 1];
        if hp > prev { 1 } else if hp < prev { -1 } else { 0 }
    }).collect()
}

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, vol, rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: vol, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    let minor = "protective stop 'below the latest minor low' / 'above the latest minor high' is not defined, and exits are by divergence or judgement";
    vec![
        d("eltfl_adx_wake", "Directional System: ADX wakes up from below both lines (13-day, rise of 4 points)", "Sec 27 · Directional System", "Long/Short", Live, false, ADX_WAKE,
          "[Declared readings] The source is the Spanish edition (Vivir del trading, PDF p.172-173). Four unstated choices: the stop is the lowest low (highest high) of the days the ADX was below both lines; one day below both lines is enough; besides the stop, the trade is closed when the two Directional lines cross against it (rule 1); daily bars. DI and ADX use Wilder smoothing (p.169 says any moving average). The stop can come from an earlier spell below the lines if no 4-point rise came in between. Entry at the close of the signal day. The book prints no result."),
        d("eltfl_ema_dip", "13-day EMA: buy the dip to a rising average, sell the rally to a falling one", "Sec 25 · Moving Averages", "Long/Short", Live, false, EMA_DIP,
          "p.125-126. Four unstated choices: the order is a limit at the previous close's 13-day EMA ('near' = option near, percent beyond the average); it fills at that price, or at the open if the day opens beyond it; a minor low (high) is a bar with a higher low (lower high) on each side, and the stop is one tick beyond the latest one beyond the fill price; the trade is also closed at the next open after the EMA turns against it. Rising = above the previous day's value; an unchanged value is flat (no new order). Break-even: from the bar after a close beyond both the EMA and the entry price. Book prints no result."),
        d("eltfl_congestion_break", "Buy the breakout of a congestion area, stop in its middle", "Sec 19 · Support and Resistance", "Long/Short", Live, false, BREAKOUT,
          "p.77-79. Four unstated choices: a congestion area is the last 10 days (the book's 2-week minimum) in which two separate days came within 0.5% of the highest high and two of the lowest low; the breakout is the first close beyond the area; in at the next open (not if that open is already past the stop); no exit is printed, so the stop moves to the middle of each newer area in the trade's favour. Stop below the whole area = printed alternative (option)."),
        d("eltfl_false_break", "Fade the false breakout of a congestion area", "Sec 19 · Support and Resistance", "Long/Short", Live, false, FALSE_BREAK,
          "p.79-80. Four unstated choices: the same congestion area as the breakout card; 'stops reaching new highs (lows)' = the first day without a new extreme; the order is filled at the next open, stop one tick beyond the extreme, no trade if the open is already past the stop or the target; the target is the middle of the zone."),
        d("eltfl_tail", "Trade against a tail sticking out of a congestion area", "Sec 21 · Trendlines", "Long/Short", Live, false, TAIL,
          "p.88-89, Fig 21-1. Four unstated choices: a tail is a day at least twice the average range of the congestion area (the same area as the breakout card), sticking out of one side and closing in the half of the bar nearer the area; the order is filled at the next open and dropped if the open is already past the stop or the target; the target is the far side of the area."),
        d("eltfl_sperandeo_123", "Sperandeo 1-2-3 trend reversal", "Sec 21 · Trendlines", "Long/Short", Live, false, SPERANDEO,
          "p.88-90, Fig 21-2. Four unstated choices: a minor high or low is beyond the 3 bars on each side; 'the move' is the last 100 days (the line runs from its highest high to the highest minor high before the lowest low that clears the prices between, mirrored for the other side; breaks and retests are judged on daily closes and minor lows); entry at the next open after the second signal, the retest, as Fig 21-2 prints (entry=3 = after the third); the trade is reversed by the opposite 1-2-3 (no exit is printed, no stop is added), so trades can last years. With no stop, a short can use up the whole account and the run ends there: on QQQ the short of 2016-10-24 did so on 2020-06-05; with entry=3, on SPY the short of 1994-02-25 on 1997-07-16 and on QQQ the short of 2017-07-05 on 2020-08-06."),
        d("eltfl_trendline_channel", "Buy at the rising trendline, take profit at the channel line", "Sec 21 · Trendlines", "Long/Short", Live, false, TRENDLINE,
          "p.92-93. Three unstated choices (the third: 'protective orders below' has no distance, so the stop is a close beyond the line, p.92): the trendline runs through the last two minor lows (lower than the 3 bars on each side), rising, with no close below it since (mirrored for downtrends); the channel line is the parallel through the highest high between those two lows. The order is a limit at the line, not placed if the day opens beyond it; no target on the entry day. Option fail=1 (printed, p.89): no limit; after a bar at the line, a bar that makes no new low, in at the next open."),
        d("eltfl_channel_quarter", "Buy in the lower quarter of a rising channel", "Sec 21 · Trendlines", "Long/Short", Live, false, QUARTER,
          "p.93. The same trendline and channel line as the trendline card and its close-beyond-the-line stop (three unstated choices); of 'quarter or half' the quarter is used (half = option)."),
        d("eltfl_fi2", "Force Index 2-day EMA · 13-day EMA trend, trailing stop entry", "Sec 42 · Force Index", "Long/Short", Live, true, FI2,
          "pp.227-232. Book prints no test results. 'Turns negative' = 2-day EMA of Force Index crosses from >= 0 to < 0 on the close while the 13-day EMA rose that day. Buy stop fills at the open on a gap, else at the stop; protective stop is active from the day after entry. Needs volume (NIFTY 50 from 2000). India = instrument swap only."),
        d("eltfl_ts_elderray", "Triple Screen (1993) · weekly MACD-Histogram + daily Elder-ray", "Sec 43 · Triple Screen", "Long/Short", Live, false, TS_ER,
          "pp.135, 235-243. Book prints no test results. Weekly MACD-Histogram 12-26-9 on calendar weeks, updated daily with the current week so far (p.135; completed weeks only = option weekly=1); a weekly reversal cancels pending orders and exits open trades at the next open. Re-entry after a stop-out is allowed on the next screen-two signal ('first signal' read per signal). Initial tight stop is fixed (break-even/50% trailing not exact, not modelled)."),
        d("eltfl_sroc", "Smoothed Rate of Change (S-ROC 13/21) · long", "Sec 28 · Momentum", "Long", Live, false, SROC,
          "p.150 (indicator by Fred G. Schutzman, presented with these rules by Elder). Book prints no test results. Turn-up = S[i] > S[i-1] and S[i-1] <= S[i-2] with S[i-1] < 1; exit when S[i] < S[i-1]. Fills at the next open (book silent). The section gives no protective stop; none is added (Elder's general advice to use stops gives no level for this rule)."),
        d("eltfl_sroc_short", "Smoothed Rate of Change · short", "Sec 28 · Momentum", "Short", NotTestable("no cover rule: only 'Sell short when S-ROC turns down from above its centerline' (p.150); the book never states when to cover except by divergence"),
          false, &["E|\"Sell short when S-ROC turns down from above its centerline.\" (p.150)"], "p.150."),
        d("eltfl_ts_fi", "Triple Screen (1993) · Force Index second screen", "Sec 43 · Triple Screen", "Long/Short", NotTestable("second-screen rule 'as long as it does not fall to a new multiweek low' gives no number of weeks; the 2002 version without this clause is elcim_ts_fi"),
          true, &["F|\"When the weekly MACD-Histogram rises, the 2-day EMA of Force Index gives buy signals when it falls below its centerline, as long as it does not fall to a new multiweek low.\" (p.239)", "X|\"if a trader is long and Force Index becomes positive ... he may sell and take profits\" (p.242)"], "pp.239-242."),
        d("eltfl_ts_stoch", "Triple Screen (1993) · weekly MACD-Histogram + daily Stochastic", "Sec 43 · Triple Screen", "Long/Short", Live, false, TS_STOCH,
          "pp.237-243. Book prints no test results. Two unstated choices: the Stochastic is the 5-bar Slow one the book calls popular (p.157), and both its lines must be in the 30 / 70 zone. Weekly MACD-Histogram, orders, stop and exit as the Elder-ray version of this system."),
        d("eltfl_roc7", "7-day Rate of Change dip in the weekly trend", "Sec 28 · Momentum", "Long/Short", Live, false, ROC7,
          "p.146-148. Book prints no result for this rule. Two unstated choices: in at the next open; out at the next open after weekly MACD-Histogram turns against the trade. The trend is the slope of weekly MACD-Histogram (p.237), updated daily. No stop is printed or added."),
        d("eltfl_sroc_div", "Smoothed Rate of Change divergence", "Sec 28 · Momentum", "Long/Short", Live, false, SROC_DIV,
          "p.150-151. Book prints no test results. Three unstated choices: a price low (high) is below (above) the 2 bars on each side and S-ROC is read at those two bars; the signal is the first S-ROC up-tick (down-tick) once the second low is confirmed, filled at the next open; the trade is held until the opposite divergence reverses it. No stop is printed, so trades can last years."),
        d("eltfl_wmr_div", "7-day Williams %R divergence with a stop", "Sec 29 · Williams %R", "Long/Short", Live, false, WMR_DIV,
          "p.153-155. Book prints no test results. Reference lines 10 and 90 percent. Three unstated choices: price lows (highs) with 2 bars on each side, the second one lower (higher), %R read at those bars; the first %R up-tick (down-tick) once it is confirmed, filled at the next open; also closed by the opposite divergence. The stop is one tick beyond the second low (high), as printed."),
        d("eltfl_fi_div", "Force Index divergence", "Sec 42 · Force Index", "Long/Short", Live, true, FI_DIV,
          "p.232-233. Book prints no test results. 2-day EMA by default, 13 as the option. Three unstated choices: price lows (highs) with 2 bars on each side, Force Index read at those bars; the first up-tick (down-tick) once the second is confirmed, filled at the next open; held until the opposite divergence reverses it. No stop is printed, so trades can last years. Needs real volume."),
        d("eltfl_channel_fade", "Fade a stalled breakout from the channel", "Sec 45 · Channels", "Long/Short", Live, false, FADE,
          "p.249-251. Book prints no test results. Three unstated choices: a breakout has stalled after one day without a new high (low); in at the next open; out at the previous day's 13-day EMA, the return to normal the text describes. The width is fitted on the 100 days before each day (p.249-250). No stop is printed, so a runaway move is held until prices return."),
        d("eltfl_wmr_swing", "7-day Williams %R failure swing", "Sec 29 · Williams %R", "Long/Short", Live, false, WMR_SWING,
          "p.153-155. Book prints no test results. Reference lines 10 and 90 percent. Three unstated choices: the middle of a rally is a %R peak in the upper half but below the upper line (mirrored for lows); in at the next open; the trade is held until the opposite failure swing reverses it. No stop is printed."),
        d("eltfl_vol_dry", "Drying volume on a move against the weekly trend", "Sec 32 · Volume", "Long/Short", Live, true, VOL_DRY,
          "p.171-172. Book prints no test results. Three unstated choices: the trend is the slope of weekly MACD-Histogram and the dip (rally) is a lower (higher) close; in at the next open; out at the next open after the weekly slope turns against the trade. No stop is printed. Needs real volume."),
        d("eltfl_vol_peak", "Short a new price peak made on lower volume", "Sec 32 · Volume", "Short", Live, true, VOL_PEAK,
          "p.171. Book prints no test results. Three unstated choices: a peak is a high above the 2 bars on each side and its volume is that day's; in at the next open once the peak is confirmed; cover at the next open once a price low (2 bars each side) has formed after the entry. No stop is printed. Needs real volume."),
        d("eltfl_common_gap", "Fade a common gap back to its far rim", "Sec 22 · Gaps", "Long/Short", Live, false, COMMON_GAP,
          "p.97-100. Book prints no test results. Three unstated choices: in a trading range = the gap day stays inside the high-low range of the 20 days before; stopped making new highs (lows) = the first day without one; in at the next open. The stop is one tick beyond the extreme since the gap. If the stop and the rim are both inside one day, the stop is taken."),
        d("eltfl_exhaustion_gap", "Trade against an exhaustion gap", "Sec 22 · Gaps", "Long/Short", Live, false, EXHAUSTION_GAP,
          "p.100. Book prints no test results. Three unstated choices: a long uptrend = the close before the gap is above the close 60 days earlier; exhausted = the first day without a new high; in at the next open. Downtrends mirrored."),
        d("eltfl_half_back", "Buy the 50 percent retracement", "Sec 36 · Retracements", "Long/Short", Live, false, HALF_BACK,
          "p.192. Book prints no test results. Three unstated choices: the move runs between the last price low and the last price high (2 bars on each side), known once confirmed; the order is a limit at half way (the open if the day starts beyond it), one per move, dropped if the start of the move is passed first; out at the top of the move, or reversed. 61.8 percent is the printed alternative. No stop is printed."),
        StrategyDef { needs_series: &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"], ..d("eltfl_nhnl_div", "New High-New Low divergence", "Sec 37 · New High-New Low Index", "Long/Short", Live, false, NHNL_DIV,
          "p.199. Book prints no test results. NYSE daily new 52-week highs minus new lows against this instrument's highs and lows. Three unstated choices: a price low (high) is a bar beyond the 2 bars on each side; the trade is entered at the next open after NH-NL ticks back up (down); it is held until the opposite divergence. The book's 'about 100' level is used for both sides (option level).") },
        StrategyDef { needs_series: &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"], ..d("eltfl_nhnl_flat", "New High-New Low turn on a flat day", "Sec 37 · New High-New Low Index", "Long/Short", Live, false, NHNL_FLAT,
          "p.199. Book prints no test results. Three unstated choices: a flat day is a close within 0.1% of the previous close; NH-NL rises (falls) when above (below) the previous day; in at the next open and held until the opposite signal. NYSE counts.") },
        StrategyDef { needs_series: &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"], ..d("eltfl_ad_div", "Advance/Decline line divergence", "Sec 38 · Advance/Decline", "Long/Short", Live, false, AD_DIV,
          "p.207. Book prints no test results. The running sum of NYSE advances minus declines against this instrument's highs and lows. Three unstated choices: a price low (high) is a bar beyond the 2 bars on each side; the trade is entered at the next open after the line ticks back up (down); it is held until the opposite divergence.") },
        d("eltfl_head_shoulders", "Head and shoulders: short the right shoulder", "Sec 23 · Chart Patterns", "Long/Short", Live, true, HEAD_SHOULDERS,
          "p.102-104. Book prints no test results. Three unstated choices: peaks and troughs are bars beyond the 2 bars on each side, and the left shoulder must top the peak before it; shoulder volume is read on the peak day; in at the next open once the right shoulder is confirmed. Needs real volume."),
        d("eltfl_hs_failed", "Failed head and shoulders (Hound of the Baskervilles)", "Sec 23 · Chart Patterns", "Long/Short", Live, true, HS_FAILED,
          "p.105. Book prints no test results. Three unstated choices: the pattern as in the head-and-shoulders card; the breakout is a close beyond the head, traded at the next open; slightly below the top of the head is one tick. Only the stop closes the trade."),
        d("eltfl_climax_retest", "Buy the quiet retest of a climax bottom", "Sec 32 · Volume", "Long", Live, true, CLIMAX_RETEST,
          "p.171. Book prints no test results. Three unstated choices: new low and new volume high = of the past 20 days; a retest is a later day back down to the climax day's high or lower, in at the next open; out at the highest high between the climax and the retest. No stop is printed. Needs real volume."),
        StrategyDef { needs_series: &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"], ..d("eltfl_nhnl_cross", "New High-New Low crosses its centerline after months on one side", "Sec 37 · New High-New Low Index", "Long/Short", Live, false, NHNL_CROSS,
          "p.200, point 5, on NYSE new highs minus new lows. Three unstated choices: 'several months' is 60 trading days; the oscillator for timing is the 5-day Slow Stochastic %D, below 30 to buy and above 70 to short (one trade per crossing, at the next open); no exit is printed, so the trade is closed at the next open after NH-NL is back on the other side of zero. Such long one-sided spells are rare, so there are very few trades (SPY 2, QQQ none). Book prints no result.") },
        StrategyDef { needs_series: &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"], ..d("eltfl_trin_div", "Traders' Index (TRIN) divergence", "Sec 38 · TRIN", "Long/Short", Live, false, TRIN_DIV,
          "p.205-206, points 5 and 6. TRIN is the 13-day EMA of NYSE (advances / declines) / (advancing volume / declining volume), read upside down as the book plots it, against this instrument's highs and lows. Three unstated choices: a price low (high) is a bar beyond the 2 bars on each side; the trade is entered at the next open after the indicator ticks back up (down); it is held until the opposite divergence. The volume figures are blank for 20 Aug 2019, so the run ends on 19 Aug 2019. Book prints no result.") },
        d("eltfl_obv_range", "On-Balance Volume breaks out while prices stay in a trading range", "Sec 34 · Volume", "Long/Short", Live, true, OBV_RANGE,
          "p.174 point 3. Three unstated choices: a trading range is the breakout card's congestion area (the last 10 days, two separate days within 0.5% of the top and two of the bottom) with today's close still inside it, and an OBV new high or low is beyond those same 10 days; in at the next open; no exit is printed, so the trade is held until the opposite signal. With no stop a short can use up the whole account and the run ends there (NIFTY 50: 8 Feb 2000). Book prints no result."),
        d("eltfl_flat_channel", "Flat channel: buy at the lower line, sell at the upper line", "Sec 45 · Channels", "Long/Short", Live, false, FLAT_CHANNEL,
          "p.250, Appel's rule 1. Three unstated choices (the channel is the 13-day EMA with the width that holds 95% of the last 100 days, as on the other channel cards): flat = the average moved at most 1% in the last 10 days; 'near' = a limit at the previous day's line (the open if it opens beyond); no stop is printed and none is added, the trade is closed at the opposite line and reversed there if the channel is still flat. Nothing is closed on the entry day. Book prints no result."),
        d("eltfl_line_retest", "Pullback to a broken steep trendline: short it from below (mirror: buy)", "Sec 21 · Trendlines", "Long/Short", Live, false, LINE_RETEST,
          "p.92. Four unstated choices: a minor low (high) is a bar beyond the 3 bars on each side; 'very steep' is Figure 21-3's acceleration, the line through the last two minor lows being steeper than the one through the two before; the stop is one tick beyond the old high; (4) the pullback may come any number of days after the break, until a new high past the old one or a newer minor low (mirror: a new low or a newer minor high). The first close beyond the line is the break; the order is a limit at the line. No target is printed: a trade ends at its stop or on the opposite signal, so it can last years. With no target, a short can use up the account and the run then stops. Book prints no result."),
        d("eltfl_rectangle", "Inside a rectangle: buy the lower boundary, short the upper, timed by Stochastic", "Sec 23 · Chart Patterns", "Long/Short", Live, false, RECTANGLE,
          "p.109. Three unstated choices: the rectangle is the breakout card's congestion area (10 days, two separate days within 0.5% of each wall); the oscillator is the 5-day Slow Stochastic %D turning from below 30 (above 70) on a day that reaches the wall; profits are taken at the next open after %D first turns back. The stop is one tick outside the rectangle (printed). Entry at the next open. Book prints no result."),
        d("eltfl_rsi_line", "RSI breaks its trendline: stop order beyond the price trendline", "Sec 31 · Relative Strength Index", "Long/Short", Live, false, RSI_LINE,
          "p.166. Four unstated choices: 7-day RSI (the book's Figure 31-2); a minor high (low) is a bar beyond the 3 bars on each side, and a trendline runs through the last two; no exit is printed, so the trade is held until the opposite order fills; (4) the armed buy or sell order has no time limit and its level follows the newest price trendline, until it fills or the opposite order is armed. With no stop, a short can use up the account and the run then stops (NIFTY 50: 5 Feb 2007). Book prints no result."),
        d("eltfl_two_channels", "Weekly and daily channels agree: long from the bottom toward the top, short the reverse", "Sec 45 · Channels", "Long/Short", Live, false, TWO_CHANNELS,
          "p.255. Three unstated choices: both channels are the 13-bar EMA with the width that holds 95% of the last 100 bars; prices are 'rising from the bottom to the top' from a touch of the lower line until the upper line is touched; the trade is closed at the next open when the two charts stop agreeing. The weekly chart counts completed weeks only. Book prints no result."),
        d("eltfl_gap_day", "Day trade: fade the opening gap once its momentum turns, out at the previous day's high or low", "Day trading", "Long/Short", Live, false, GAP_DAY,
          "p.101, written for S&P 500 futures; run on SPY 1-minute bars. Printed: a gap is an opening outside the previous day's range; sell a higher opening and buy a lower one, only after indicators show its force is spent; the gap closes when price touches the previous day's high (low). Three unstated choices: 'force spent' is the first tick of the 5-minute MACD-Histogram (12, 26, 9) against the gap; entry at the open of the next 5-minute bar (no trade if the gap has closed by then); no stop is printed and none is added, so a trade that does not reach its target leaves at the day's last price. Book prints no result."),
        d("eltfl_channel_return", "Buy the return to the average after a channel breakout", "Sec 45 · Channels", "Long/Short", Live, false, CHANNEL_RETURN,
          "p.250. Book prints no test results. Three unstated choices: sharply rising = the 13-day EMA is above its value 5 days earlier; a penetration is a high above the upper line; the order waits at the previous day's average until the average stops rising. The channel holds 95 percent of the past 100 days. No stop is printed."),
        d("eltfl_elderray", "Elder-ray stand-alone", "Sec 41 · Elder-ray", "Long/Short", NotTestable(minor),
          false, &["E|\"When Bear Power ticks up, place a buy order above the high of the last two days ... Once long, place a protective stop below the latest minor low.\" (p.225)", "X|\"A sell signal is given when prices reach a new high but Bull Power reaches a lower peak\" (p.226)"], "pp.220-227."),
        d("eltfl_indicator_signals", "MA / MACD / MACD-Histogram / Directional / ROC / RSI / OBV signals", "Sec 25-33 · Indicators", "Long/Short", NotTestable(minor),
          false, &["E|MACD: \"When the fast MACD line crosses above the slow Signal line, it gives a buy signal. Go long, and place a protective stop below the latest minor low.\" (p.129)", "E|MACD-Histogram: \"Buy when MACD-Histogram stops falling and ticks up. Place a protective stop below the latest minor low.\" (p.132)", "E|EMA: \"Buy when prices dip near or slightly below the moving average\" (p.125)"],
          "pp.121-205. The 'old mechanical' MA system (p.125) gives no MA length and is described as obsolete."),
        d("eltfl_parabolic", "Parabolic (Wilder) as an exit", "Sec 44 · Parabolic", "Long/Short", NotTestable("Elder uses Parabolic only to trail stops in a trade 'entered using any method' and says 'Do not use it as an automatic trading method' (p.246)"),
          false, &["X|\"AF increases by 0.02 each day the rally reaches a new high ... up to the maximum of 0.20\" (p.244-245)"], "pp.244-247."),
        d("eltfl_channels", "Buy below the average of a rising channel, sell at the upper line", "Sec 45 · Channels", "Long/Short", Live, false, CHANNEL,
          "p.249-251. Three unstated choices: rising (falling) = the 13-day EMA above (below) the day before; the order is a limit at the previous day's EMA (the open if the day starts beyond it); an opposite order that fills closes the trade and reverses it. The width is fitted on the 100 days before each day. No target on the entry day; no stop is printed, so a trade can wait long for its wall."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "eltfl_adx_wake" => ("el_directional", "Elder Directional System", "ADX wake-up, 4 points"),
        "eltfl_ema_dip" => ("el_ema_dip", "Elder 13-day EMA", "Buy the dip / sell the rally"),
        "eltfl_congestion_break" => ("el_breakout", "Elder support and resistance", "Buy the breakout"),
        "eltfl_false_break" => ("el_breakout", "Elder support and resistance", "Fade the false breakout"),
        "eltfl_tail" => ("el_tail", "Elder tails", "Trade against the tail"),
        "eltfl_sperandeo_123" => ("el_trendline", "Elder trendlines", "Sperandeo 1-2-3 reversal"),
        "eltfl_trendline_channel" => ("el_trendline", "Elder trendlines", "At the line, target the channel line"),
        "eltfl_channel_quarter" => ("el_trendline", "Elder trendlines", "Lower quarter of the channel"),
        "eltfl_fi2" => ("el_force_index", "Elder Force Index", "13-day EMA trend, trailing stop (1993)"),
        "eltfl_ts_elderray" => ("el_triple_screen", "Elder Triple Screen", "1993 · Elder-ray"),
        "eltfl_ts_fi" => ("el_triple_screen", "Elder Triple Screen", "1993 · Force Index (not testable)"),
        "eltfl_ts_stoch" => ("el_triple_screen", "Elder Triple Screen", "1993 · Stochastic"),
        "eltfl_roc7" => ("el_momentum", "Elder Momentum", "7-day ROC dip"),
        "eltfl_sroc_div" => ("el_momentum", "Elder Momentum", "S-ROC divergence"),
        "eltfl_wmr_div" => ("el_williams", "Elder Williams %R", "7-day divergence"),
        "eltfl_fi_div" => ("el_force_index", "Elder Force Index", "Divergence"),
        "eltfl_channel_fade" => ("el_channel", "Elder channels", "Fade the breakout"),
        "eltfl_wmr_swing" => ("el_williams", "Elder Williams %R", "Failure swing"),
        "eltfl_vol_dry" => ("el_volume", "Elder Volume", "Drying volume"),
        "eltfl_vol_peak" => ("el_volume", "Elder Volume", "Lower-volume peak"),
        "eltfl_common_gap" => ("el_gaps", "Elder gaps", "Common gap fade"),
        "eltfl_exhaustion_gap" => ("el_gaps", "Elder gaps", "Exhaustion gap"),
        "eltfl_half_back" => ("el_retracement", "Elder retracements", "50 percent"),
        "eltfl_nhnl_div" => ("el_breadth", "Elder breadth", "NH-NL divergence"),
        "eltfl_nhnl_flat" => ("el_breadth", "Elder breadth", "NH-NL on a flat day"),
        "eltfl_ad_div" => ("el_breadth", "Elder breadth", "A/D divergence"),
        "eltfl_nhnl_cross" => ("el_breadth", "Elder breadth", "NH-NL zero cross"),
        "eltfl_trin_div" => ("el_breadth", "Elder breadth", "TRIN divergence"),
        "eltfl_head_shoulders" => ("el_patterns", "Elder chart patterns", "Head and shoulders"),
        "eltfl_hs_failed" => ("el_patterns", "Elder chart patterns", "Failed head and shoulders"),
        "eltfl_climax_retest" => ("el_volume", "Elder Volume", "Climax retest"),
        "eltfl_channel_return" => ("el_channel", "Elder channels", "Return to the average"),
        "eltfl_gap_day" => ("el_daytrade", "Elder day trade", "Fade the opening gap"),
        "eltfl_channels" => ("el_channel", "Elder channels", "Buy below the average"),
        "eltfl_flat_channel" => ("el_channel", "Elder channels", "Flat channel, line to line"),
        "eltfl_two_channels" => ("el_channel", "Elder channels", "Weekly and daily together"),
        "eltfl_line_retest" => ("el_trendline", "Elder trendlines", "Pullback to a broken steep line"),
        "eltfl_rectangle" => ("el_patterns", "Elder chart patterns", "Trade inside a rectangle"),
        "eltfl_rsi_line" => ("el_tools_rsi", "Elder Relative Strength Index", "RSI trendline break"),
        "eltfl_obv_range" => ("el_volume", "Elder Volume", "OBV breaks out of a price range"),
        "eltfl_sroc" | "eltfl_sroc_short" => ("eltfl_sroc", "Smoothed Rate of Change", if id == "eltfl_sroc" { "Long" } else { "Short (not testable)" }),
        "eltfl_elderray" | "eltfl_indicator_signals" | "eltfl_parabolic" => ("eltfl_tools", "Elder indicator signals", "Not testable"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "eltfl_adx_wake" => Some(vec![
            p("n", "Directional System days", 13., 5., 40., 1.),
            p("rise", "ADX rise from its low, points", 4., 1., 15., 0.5),
        ]),
        "eltfl_ema_dip" => Some(vec![
            p("ema", "Trend EMA length", 13., 5., 30., 1.),
            p("near", "Order this many percent before the EMA (0 = at it, negative = beyond it)", 0., -2., 2., 0.25),
            p("ticks", "Ticks beyond the minor low or high for the stop", 1., 0., 2., 1.),
        ]),
        "eltfl_congestion_break" => Some(vec![
            p("n", "Congestion area, days", 10., 5., 60., 1.),
            p("tol", "Days within this percent of the top or bottom count as a touch", 0.5, 0.1, 3., 0.1),
            p("ticks", "Ticks beyond the far side for the far stop", 1., 0., 2., 1.),
            p("far_stop", "Stop: 0 = middle of the area, 1 = beyond its far side", 0., 0., 1., 1.),
        ]),
        "eltfl_false_break" => Some(vec![
            p("n", "Congestion area, days", 10., 5., 60., 1.),
            p("tol", "Days within this percent of the top or bottom count as a touch", 0.5, 0.1, 3., 0.1),
            p("ticks", "Ticks beyond the extreme for the stop", 1., 0., 2., 1.),
        ]),
        "eltfl_tail" => Some(vec![
            p("n", "Congestion area, days", 10., 5., 60., 1.),
            p("tol", "Days within this percent of the top or bottom count as a touch", 0.5, 0.1, 3., 0.1),
            p("long", "Tail: day's range at least this many times the area's average range", 2., 1., 5., 0.25),
        ]),
        "eltfl_sperandeo_123" => Some(vec![
            p("move", "Days that make up the move", 100., 40., 300., 10.),
            p("k", "Bars on each side of a minor high or low", 3., 2., 10., 1.),
            p("entry", "Enter after signal 2 (the retest, Fig 21-2) or signal 3 (the confirmation)", 2., 2., 3., 1.),
            p("pivots", "1 = Drummond's 1-2-3 (pp.186-207): a second isolated high that fails to pass the first, sell stop at the lowest low between; mirrored at bottoms", 0., 0., 1., 1.),
        ]),
        "eltfl_trendline_channel" | "eltfl_channel_quarter" => Some(vec![
            p("k", "Bars on each side of a minor high or low", 3., 2., 10., 1.),
            p("zone", "Buy this many percent of the channel width above the line", if id == "eltfl_channel_quarter" { 25. } else { 0. }, 0., 50., 25.),
            p("fail", "Entry: 0 = limit at the line, 1 = next open after a bar that fails to make a new low", 0., 0., 1., 1.),
        ]).map(|mut v: Vec<ParamDef>| {
            if id == "eltfl_trendline_channel" {
                v.push(p("weekly", "1 = weekly bars: a week touches the line and closes in its upper half (short: lower), in at the next week's open, stop under that week's low (Gujral and Khemariya p.81-82)", 0., 0., 1., 1.));
            }
            if id == "eltfl_channel_quarter" {
                v.push(p("confirm", "1 = only after the short term has turned: the last close above the high of the bar before (short: below its low). Khoo p.80-82", 0., 0., 1., 1.));
                v.push(p("range", "1 = sideways range instead of a sloping channel: the two minor lows (highs) within 3 percent, the line flat (Navarro p.136-137)", 0., 0., 1., 1.));
            }
            v
        }),
        "eltfl_fi2" => Some(vec![
            p("ema", "Trend EMA length", 13., 5., 30., 1.),
            p("fi", "Force Index EMA length", 2., 1., 13., 1.),
            p("ticks", "Ticks beyond the bar for orders and stops", 1., 0., 2., 1.),
            p("next_open", "Indicator exit: 1 = next open (default), 0 = at the signal close", 1., 0., 1., 1.),
        ]),
        "eltfl_ts_elderray" => Some(vec![
            p("ema", "Elder-ray EMA length", 13., 5., 30., 1.),
            p("ticks", "Ticks beyond the bar for orders and stops", 1., 0., 2., 1.),
            p("weekly", "Weekly bar: 0 = updated daily with the current week (book, p.135), 1 = completed weeks only", 0., 0., 1., 1.),
        ]),
        "eltfl_ts_stoch" => Some(vec![
            p("n", "Stochastic days", 5., 3., 30., 1.),
            p("zone", "Buy zone below this (sell zone = 100 minus it)", 30., 10., 45., 5.),
            p("ticks", "Ticks beyond the bar for orders and stops", 1., 0., 2., 1.),
        ]),
        "eltfl_sroc_div" => Some(vec![
            p("ema", "EMA length", 13., 5., 30., 1.),
            p("roc", "Rate of Change days", 21., 5., 40., 1.),
            p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.),
        ]),
        "eltfl_wmr_div" => Some(vec![
            p("n", "Williams %R days", 7., 4., 28., 1.),
            p("line", "Lower reference line, percent of the range (upper = 100 minus it)", 10., 5., 30., 5.),
            p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.),
        ]),
        "eltfl_fi_div" => Some(vec![
            p("len", "Force Index EMA days (book: 2 or 13)", 2., 2., 13., 11.),
            p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.),
        ]),
        "eltfl_channel_fade" => Some(vec![
            p("ema", "Channel EMA length", 13., 5., 40., 1.),
            p("fit", "Days the channel width is fitted on", 100., 50., 250., 10.),
            p("cover", "Percent of those days inside the channel", 95., 90., 95., 1.),
        ]),
        "eltfl_wmr_swing" => Some(vec![
            p("n", "Williams %R days", 7., 4., 28., 1.),
            p("line", "Lower reference line, percent of the range (upper = 100 minus it)", 10., 5., 30., 5.),
        ]),
        "eltfl_vol_dry" => Some(vec![
            p("days", "Volume average days", 10., 5., 30., 1.),
            p("below", "Percent below that average", 25., 10., 50., 5.),
        ]),
        "eltfl_vol_peak" => Some(vec![p("k", "Bars on each side of a price peak or low", 2., 1., 5., 1.)]),
        "eltfl_common_gap" => Some(vec![p("range", "Days of the trading range before the gap", 20., 5., 60., 5.)]),
        "eltfl_exhaustion_gap" => Some(vec![p("trend", "Days of the trend before the gap", 60., 20., 250., 10.)]),
        "eltfl_half_back" => Some(vec![
            p("back", "Percent of the move given back (book: 50 or 61.8)", 50., 38.2, 61.8, 11.8),
            p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.),
        ]),
        "eltfl_nhnl_div" => Some(vec![
            p("level", "Short only if the NH-NL peak is at most this, buy only if the low is at least minus this (book: about 100)", 100., 50., 5000., 50.),
            p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.),
            p("exit", "1 = also take profits when NH-NL turns against the trade (p.199 point 3)", 0., 0., 1., 1.),
        ]),
        "eltfl_nhnl_flat" => Some(vec![
            p("flat", "A flat day: close within this percent of the previous close", 0.1, 0., 1., 0.05),
            p("exit", "1 = also take profits when NH-NL turns against the trade (p.199 point 3)", 0., 0., 1., 1.),
        ]),
        "eltfl_ad_div" => Some(vec![p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.)]),
        "eltfl_head_shoulders" | "eltfl_hs_failed" => Some(vec![p("k", "Bars on each side of a peak or trough", 2., 1., 5., 1.)]),
        "eltfl_climax_retest" => Some(vec![p("days", "Days for the new low and the new volume high", 20., 10., 60., 5.)]),
        "eltfl_gap_day" | "eltfl_two_channels" => Some(vec![]),
        "eltfl_line_retest" | "eltfl_rsi_line" => Some(vec![p("k", "Bars on each side of a minor high or low", 3., 1., 5., 1.)]),
        "eltfl_rectangle" => Some(vec![p("n", "Days of the rectangle", 10., 5., 60., 5.)]),
        "eltfl_obv_range" => Some(vec![p("n", "Days of the trading range and of the OBV high or low", 10., 5., 60., 5.)]),
        "eltfl_flat_channel" => Some(vec![p("flat", "Flat: the average moved at most this many percent in 10 days", 1., 0.25, 3., 0.25)]),
        "eltfl_nhnl_cross" => Some(vec![p("months", "Days NH-NL must have stayed on one side before it crosses", 60., 20., 120., 10.)]),
        "eltfl_trin_div" => Some(vec![p("k", "Bars on each side of a price low or high", 2., 1., 5., 1.)]),
        "eltfl_channel_return" => Some(vec![
            p("ema", "Average days", 13., 5., 50., 1.),
            p("fit", "Days the channel width is fitted on", 100., 50., 200., 10.),
            p("cover", "Percent of prices inside the channel", 95., 80., 99., 1.),
            p("slope", "Days over which the average must rise", 5., 1., 20., 1.),
        ]),
        "eltfl_roc7" => Some(vec![p("n", "Rate of Change days", 7., 3., 30., 1.)]),
        "eltfl_channels" => Some(vec![
            p("ema", "Channel EMA length", 13., 5., 40., 1.),
            p("fit", "Days the channel width is fitted on", 100., 50., 250., 10.),
            p("cover", "Percent of those days inside the channel", 95., 90., 95., 1.),
        ]),
        "eltfl_sroc" => Some(vec![
            p("ema", "S-ROC EMA length", 13., 5., 30., 1.),
            p("roc", "S-ROC rate-of-change length", 21., 5., 40., 1.),
        ]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("2-day Force Index", "{fi}-day Force Index")]);
    Some(out)
}

/// p.156-157: 5-bar Slow Stochastic: %K = 3-day sums (the Fast %D), %D = its 3-day average.
fn slow_stoch(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>) {
    let len = x.c.len();
    let (mut up, mut range) = (vec![f64::NAN; len], vec![f64::NAN; len]);
    for t in n.max(1) - 1..len {
        let lo = x.l[t + 1 - n..=t].iter().copied().fold(f64::MAX, f64::min);
        let hi = x.h[t + 1 - n..=t].iter().copied().fold(f64::MIN, f64::max);
        (up[t], range[t]) = (x.c[t] - lo, hi - lo);
    }
    let sum3 = |v: &[f64], t: usize| v[t - 2] + v[t - 1] + v[t];
    let k: Vec<f64> = (0..len).map(|t| if t < 2 { f64::NAN } else { 100.0 * sum3(&up, t) / sum3(&range, t) }).collect();
    let d: Vec<f64> = (0..len).map(|t| if t < 2 { f64::NAN } else { sum3(&k, t) / 3.0 }).collect();
    (k, d)
}

/// p.251: limit at the previous EMA in the direction of its slope, target the opposite wall of the fitted channel.
fn channel(x: &Ctx, from: usize, to: usize, len: usize, fit: usize, cover: f64) -> Vec<Trade> {
    let e = ema(&x.c, len);
    let widths = channel_widths(x, &e, fit, cover);
    let mut pos = crate::books::tselhs::Book::new();
    for t in from.max(fit + 1)..=to {
        let y = t - 1;
        let width = widths[t];
        if !width.is_finite() { continue; }
        let slope = if e[y] > e[y - 1] { 1.0 } else if e[y] < e[y - 1] { -1.0 } else { 0.0 };
        let d = pos.side();
        if slope != 0.0 && slope != d && if slope > 0.0 { x.l[t] <= e[y] } else { x.h[t] >= e[y] } {
            pos.enter(slope, t, if slope * (x.o[t] - e[y]) < 0.0 { x.o[t] } else { e[y] }, "limit");
            continue;
        }
        if d != 0.0 {
            let wall = e[y] * (1.0 + d * width);
            if if d > 0.0 { x.h[t] >= wall } else { x.l[t] <= wall } {
                pos.exit(t, if d * (x.o[t] - wall) > 0.0 { x.o[t] } else { wall }, "opposite channel wall");
            }
        }
    }
    pos.done(to, x.c[to])
}

/// Trade price / indicator divergences: in at the next open, reversed by the opposite one; `stop` = ticks beyond the second
/// price low (high); `line` = the indicator's first trough must be below it and the second above (mirrored for tops).
fn diverge(x: &Ctx, from: usize, to: usize, ind: &[f64], k: usize, line: Option<f64>, stop: Option<f64>) -> Vec<Trade> {
    let neg = |v: &[f64]| v.iter().map(|q| -q).collect::<Vec<f64>>();
    let bull = crate::books::schmacd::divergence(&x.l, ind, k, line.unwrap_or(f64::NAN), true, false);
    let bear = crate::books::schmacd::divergence(&neg(&x.h), &neg(ind), k, line.map_or(f64::NAN, |z| z - 100.0), true, false);
    diverge_run(x, from, to, &bull, &bear, stop, &|_, _| false)
}

fn diverge_run(x: &Ctx, from: usize, to: usize, bull: &[Option<f64>], bear: &[Option<f64>], stop: Option<f64>, leave: &dyn Fn(usize, f64) -> bool) -> Vec<Trade> {
    let mut pos = crate::books::tselhs::Book::new();
    let (mut pending, mut level): (Option<(f64, f64)>, f64) = (None, f64::NAN);
    let mut out = false;
    for t in from..=to {
        if std::mem::take(&mut out) { pos.exit_next(t, x.o[t], "NH-NL turned against the trade"); }
        if let Some((d, lv)) = pending.take() {
            // an open already beyond the stop is no trade, but still ends the opposite one
            if stop.is_some() && d * (x.o[t] - lv) <= 0.0 {
                if pos.side() == -d { pos.exit_next(t, x.o[t], "opposite divergence"); }
            } else if pos.side() != d {
                pos.enter(d, t, x.o[t], "next open");
                level = lv;
            }
        }
        let d = pos.side();
        if stop.is_some() && d != 0.0 && if d > 0.0 { x.l[t] <= level } else { x.h[t] >= level } {
            pos.exit(t, if d * (x.o[t] - level) < 0.0 { x.o[t] } else { level }, "protective stop");
        }
        if t < to {
            let off = x.dollars(t, stop.unwrap_or(0.0));
            pending = match (bull[t], bear[t]) {
                (Some(low), None) => Some((1.0, low - off)),
                (None, Some(high)) => Some((-1.0, -high + off)),
                _ => None,
            };
            // an opposite divergence at the same close reverses instead
            if d != 0.0 && pending.is_none_or(|p| p.0 == d) && leave(t, d) { (out, pending) = (true, None); }
        }
    }
    pos.done(to, x.c[to])
}

/// p.199 point 3: NH-NL down while the market is not (leave a long), NH-NL up while the market falls (leave a short).
fn nhnl_leave(x: &Ctx, s: &[f64], t: usize, d: f64) -> bool {
    t > 0 && if d > 0.0 { s[t] < s[t - 1] && x.c[t] >= x.c[t - 1] } else { s[t] > s[t - 1] && x.c[t] < x.c[t - 1] }
}

/// Divergences kept only if the indicator's second trough is at least -level (second peak at most +level).
fn nhnl_div(x: &Ctx, from: usize, to: usize, s: &[f64], k: usize, level: f64, exit: bool) -> Vec<Trade> {
    let neg = |v: &[f64]| v.iter().map(|q| -q).collect::<Vec<f64>>();
    let keep = |price: &[f64], ind: &[f64]| {
        let mut out = crate::books::schmacd::divergence(price, ind, k, f64::NAN, true, false);
        for t in 0..out.len() {
            out[t] = out[t].filter(|&v| (0..=t).rev().find(|&b| price[b] == v).is_some_and(|b| ind[b] >= -level));
        }
        out
    };
    diverge_run(x, from, to, &keep(&x.l, s), &keep(&neg(&x.h), &neg(s)), None, &|t, d| exit && nhnl_leave(x, s, t, d))
}

fn flat_day(x: &Ctx, from: usize, to: usize, s: &[f64], flat: f64, exit: bool) -> Vec<Trade> {
    let sig = |t: usize| {
        if t == 0 || !((x.c[t] / x.c[t - 1] - 1.0).abs() <= flat) { return None; }
        if s[t] > s[t - 1] { Some(1.0) } else if s[t] < s[t - 1] { Some(-1.0) } else { None }
    };
    flip(x, from, to, &sig, &|t, d, _| exit && nhnl_leave(x, s, t, d), "NH-NL turned against the trade")
}

/// p.102-104: tops confirmed at each bar (d = -1 short; d = +1 is the mirrored bottom):
/// (signal bar, trade side, head price, neckline bar 1, price 1, bar 2, price 2, head bar).
struct Shoulders { t: usize, d: f64, head: f64, i1: usize, n1: f64, i2: usize, n2: f64, at: usize }
impl Shoulders {
    fn neck(&self, i: usize) -> f64 { self.n1 + (self.n2 - self.n1) * (i as f64 - self.i1 as f64) / (self.i2 - self.i1) as f64 }
    fn target(&self, i: usize) -> f64 { self.neck(i) + self.d * (self.neck(self.at) - self.head).abs() }
}
fn shoulders(x: &Ctx, k: usize) -> Vec<Shoulders> {
    let mut found = vec![];
    for d in [-1.0, 1.0] {
        // "up" = away from the neckline: highs for a top, lows upside down for a bottom
        let up = |i: usize| if d < 0.0 { x.h[i] } else { -x.l[i] };
        let down = |i: usize| if d < 0.0 { x.l[i] } else { -x.h[i] };
        let mut peaks: Vec<usize> = vec![];
        for t in 2 * k..x.c.len() {
            let j = t - k;
            if !(j - k..=t).all(|i| i == j || up(i) < up(j)) { continue; }
            peaks.push(j);
            let [.., before, left, head, right] = peaks[..] else { continue };
            if !(up(left) > up(before) && up(head) > up(left) && up(right) < up(head)) { continue; }
            if !x.r[right].volume.zip(x.r[left].volume).is_some_and(|(r, l)| r > 0.0 && r < l) { continue; }
            let trough = |a: usize, b: usize| (a + 1..b).min_by(|&p, &q| down(p).total_cmp(&down(q)));
            let (Some(i1), Some(i2)) = (trough(left, head), trough(head, right)) else { continue };
            let price = |i: usize| -d * down(i);
            let s = Shoulders { t, d, head: -d * up(head), i1, n1: price(i1), i2, n2: price(i2), at: head };
            if up(right) > -d * s.neck(right) { found.push(s); }
        }
    }
    found.sort_by_key(|s| s.t);
    found
}

fn head_shoulders(x: &Ctx, from: usize, to: usize, k: usize) -> Vec<Trade> {
    let found = shoulders(x, k);
    let mut next = found.iter().skip_while(|s| s.t + 1 < from.max(1)).peekable();
    let mut pos = crate::books::tselhs::Book::new();
    let mut live: Option<&Shoulders> = None;
    for t in from.max(1)..=to {
        while next.peek().is_some_and(|s| s.t < t) {
            let s = next.next().unwrap();
            // the open must lie between the head (stop) and the target
            if s.t == t - 1 && pos.side() == 0.0 && s.d * (x.o[t] - s.head) > 0.0 && s.d * (s.target(s.t) - x.o[t]) > 0.0 {
                pos.enter(s.d, t, x.o[t], "next open");
                live = Some(s);
            }
        }
        let d = pos.side();
        let Some(s) = live.filter(|_| d != 0.0) else { continue };
        let goal = s.target(t - 1);
        if if d > 0.0 { x.l[t] <= s.head } else { x.h[t] >= s.head } {
            pos.exit(t, if d * (x.o[t] - s.head) < 0.0 { x.o[t] } else { s.head }, "stop at the top of the head");
        } else if if d > 0.0 { x.h[t] >= goal } else { x.l[t] <= goal } {
            pos.exit(t, if d * (x.o[t] - goal) > 0.0 { x.o[t] } else { goal }, "head-to-neckline target");
        }
    }
    pos.done(to, x.c[to])
}

/// p.105: the pattern's head is passed at a close: trade that way, stop one tick back inside the head.
fn hs_failed(x: &Ctx, from: usize, to: usize, k: usize, tick: f64) -> Vec<Trade> {
    let found = shoulders(x, k);
    let mut next = found.iter().peekable();
    let mut pos = crate::books::tselhs::Book::new();
    let mut armed: Option<&Shoulders> = None;
    let mut pending: Option<(f64, f64)> = None; // side, stop
    let mut stop = f64::NAN;
    for t in 0..=to {
        if let Some((s, st)) = pending.take() {
            if t >= from && pos.side() != s && s * (x.o[t] - st) > 0.0 { pos.enter(s, t, x.o[t], "next open"); stop = st; }
        }
        let d = pos.side();
        if d != 0.0 && if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
            pos.exit(t, if d * (x.o[t] - stop) < 0.0 { x.o[t] } else { stop }, "protective stop");
        }
        while next.peek().is_some_and(|s| s.t <= t) { armed = next.next(); }
        if let Some(s) = armed {
            let side = -s.d; // against the pattern
            if side * (x.c[t] - s.head) > 0.0 {
                if t < to { pending = Some((side, s.head - side * x.dollars(t, tick))); }
                armed = None;
            } else if if side > 0.0 { x.l[t] <= s.target(t) } else { x.h[t] >= s.target(t) } {
                armed = None; // the pattern worked
            }
        }
    }
    pos.done(to, x.c[to])
}

/// p.171: new n-day low on the heaviest volume of n days; buy the first quiet day back at that bar.
fn climax_retest(x: &Ctx, from: usize, to: usize, n: usize) -> Vec<Trade> {
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|&v| v > 0.0).unwrap_or(f64::NAN)).collect();
    let mut pos = crate::books::tselhs::Book::new();
    let mut climax: Option<(usize, bool, f64)> = None; // bar, has left the bar, top of the rally since
    let mut pending: Option<f64> = None; // target
    let mut target = f64::NAN;
    for t in n..=to {
        if let Some(goal) = pending.take() {
            if t >= from && pos.side() == 0.0 && x.o[t] < goal { pos.enter(1.0, t, x.o[t], "next open"); target = goal; }
        }
        if pos.side() > 0.0 && x.h[t] >= target { pos.exit(t, x.o[t].max(target), "top of the rally"); }
        if (t - n..t).all(|i| x.l[t] < x.l[i] && v[t] > v[i]) { climax = Some((t, false, f64::MIN)); continue; }
        let Some((c, left, top)) = climax else { continue };
        let top = top.max(x.h[t]);
        climax = Some((c, left, top));
        if x.l[t] > x.h[c] { climax = Some((c, true, top)); continue; }
        if left && v[t] <= 0.75 * v[t - 10.min(t)..t].iter().sum::<f64>() / 10.min(t) as f64 {
            if t < to { pending = Some(top); }
            climax = None;
        }
    }
    pos.done(to, x.c[to])
}

/// p.250: after a push through a rising channel, buy at the average, sell at the upper line (mirrored).
fn channel_return(x: &Ctx, from: usize, to: usize, len: usize, fit: usize, cover: f64, slope: usize) -> Vec<Trade> {
    let e = ema(&x.c, len);
    let w = channel_widths(x, &e, fit, cover);
    let mut pos = crate::books::tselhs::Book::new();
    let mut order = 0.0;
    for t in from.max(slope + 1)..=to {
        let y = t - 1;
        let d = pos.side();
        if d != 0.0 {
            let line = e[y] * (1.0 + d * w[y]);
            if if d > 0.0 { x.h[t] >= line } else { x.l[t] <= line } { pos.exit(t, if d * (x.o[t] - line) > 0.0 { x.o[t] } else { line }, "channel line"); }
        } else if order != 0.0 && if order > 0.0 { x.l[t] <= e[y] } else { x.h[t] >= e[y] } {
            pos.enter(order, t, if order * (x.o[t] - e[y]) < 0.0 { x.o[t] } else { e[y] }, "limit at the average");
            order = 0.0;
        }
        let trend = if e[t] > e[t - slope] { 1.0 } else if e[t] < e[t - slope] { -1.0 } else { 0.0 };
        if order != trend { order = 0.0; }
        if trend != 0.0 && if trend > 0.0 { x.h[t] > e[t] * (1.0 + w[t]) } else { x.l[t] < e[t] * (1.0 - w[t]) } { order = trend; }
    }
    pos.done(to, x.c[to])
}

/// Where the close sits in the n-day range, 0 = at the low (Williams %R upside down).
fn range_pos(x: &Ctx, n: usize) -> Vec<f64> {
    (0..x.c.len()).map(|i| {
        if i + 1 < n { return f64::NAN; }
        let lo = x.l[i + 1 - n..=i].iter().copied().fold(f64::MAX, f64::min);
        let hi = x.h[i + 1 - n..=i].iter().copied().fold(f64::MIN, f64::max);
        100.0 * (x.c[i] - lo) / (hi - lo)
    }).collect()
}

/// Day t's channel half-width as a share of the EMA: the share that held `cover` percent of the `fit` days before t.
fn channel_widths(x: &Ctx, e: &[f64], fit: usize, cover: f64) -> Vec<f64> { widths_of(&x.h, &x.l, e, fit, cover) }
fn widths_of(h: &[f64], l: &[f64], e: &[f64], fit: usize, cover: f64) -> Vec<f64> {
    let need: Vec<f64> = (0..e.len()).map(|i| (h[i] / e[i] - 1.0).max(1.0 - l[i] / e[i])).collect();
    let rank = ((fit as f64 * cover / 100.0).ceil() as usize).clamp(1, fit);
    (0..e.len()).map(|t| {
        if t < fit || need[t - fit..t].iter().any(|v| !v.is_finite()) { return f64::NAN; }
        let mut s = need[t - fit..t].to_vec();
        s.sort_by(f64::total_cmp);
        s[rank - 1]
    }).collect()
}

/// Signal at a close, filled at the next open; an opposite signal reverses, `done(t, side, entry bar)` closes.
fn flip(x: &Ctx, from: usize, to: usize, sig: &dyn Fn(usize) -> Option<f64>, done: &dyn Fn(usize, f64, usize) -> bool, why: &str) -> Vec<Trade> {
    let mut pos = crate::books::tselhs::Book::new();
    let mut pending: Option<f64> = None; // side to hold from the next open, 0 = none
    for t in from..=to {
        match pending.take() {
            Some(d) if d == 0.0 => pos.exit_next(t, x.o[t], why),
            Some(d) => pos.enter(d, t, x.o[t], "next open"),
            None => {}
        }
        if t == to { break; }
        let d = pos.side();
        pending = sig(t).filter(|&s| s != d).or_else(|| pos.entry_bar().filter(|&e| done(t, d, e)).map(|_| 0.0));
    }
    pos.done(to, x.c[to])
}

/// p.250: against a breakout once it makes no new extreme, out at the average.
fn fade(x: &Ctx, from: usize, to: usize, len: usize, fit: usize, cover: f64) -> Vec<Trade> {
    let e = ema(&x.c, len);
    let w = channel_widths(x, &e, fit, cover);
    let mut pos = crate::books::tselhs::Book::new();
    let mut pending: Option<f64> = None;
    for t in from.max(1)..=to {
        if let Some(d) = pending.take() {
            // an open already back at the average leaves nothing to trade
            if d * (e[t - 1] - x.o[t]) > 0.0 { pos.enter(d, t, x.o[t], "next open"); }
        }
        let d = pos.side();
        if d != 0.0 && if d > 0.0 { x.h[t] >= e[t - 1] } else { x.l[t] <= e[t - 1] } {
            pos.exit(t, if d * (x.o[t] - e[t - 1]) > 0.0 { x.o[t] } else { e[t - 1] }, "back to the average");
        }
        if t < to && t >= 2 {
            let y = t - 1;
            let up = x.h[y] > e[y] * (1.0 + w[y]) && x.h[t] <= x.h[y];
            let down = x.l[y] < e[y] * (1.0 - w[y]) && x.l[t] >= x.l[y];
            pending = match (up, down) { (true, false) => Some(-1.0), (false, true) => Some(1.0), _ => None };
        }
    }
    pos.done(to, x.c[to])
}

/// p.99-100: against a full gap on the first day it makes no new extreme; stop beyond the extreme since the gap.
/// Common (`trend` false): the gap day stays inside the n-day range, target the far rim. Exhaustion: a gap after an n-day
/// move, out at the open after the first day without a new extreme in the trade's favour.
fn gap_fade(x: &Ctx, from: usize, to: usize, n: usize, trend: bool, tick: f64) -> Vec<Trade> {
    // high / low in the gap's own direction: d = +1 reads an up gap, -1 reads a down gap upside down
    let top = |i: usize, d: f64| if d > 0.0 { x.h[i] } else { -x.l[i] };
    let bot = |i: usize, d: f64| if d > 0.0 { x.l[i] } else { -x.h[i] };
    let mut pos = crate::books::tselhs::Book::new();
    let (mut stop, mut rim) = (f64::NAN, f64::NAN);
    let mut gaps: Vec<(usize, f64)> = vec![]; // open gaps still waiting for the day without a new extreme
    let mut pending: Option<(f64, f64, f64)> = None; // trade side, stop, rim
    let mut leave = false;
    for t in from.max(n + 1)..=to {
        if std::mem::take(&mut leave) { pos.exit_next(t, x.o[t], "no new extreme"); }
        if let Some((s, st, r)) = pending.take() {
            if pos.side() != s && s * (x.o[t] - st) > 0.0 && (trend || s * (r - x.o[t]) > 0.0) {
                pos.enter(s, t, x.o[t], "next open");
                (stop, rim) = (st, r);
            }
        }
        let s = pos.side();
        if s != 0.0 {
            if if s > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
                pos.exit(t, if s * (x.o[t] - stop) < 0.0 { x.o[t] } else { stop }, "protective stop");
            } else if !trend && if s > 0.0 { x.h[t] >= rim } else { x.l[t] <= rim } {
                pos.exit(t, if s * (x.o[t] - rim) > 0.0 { x.o[t] } else { rim }, "far rim of the gap");
            } else if trend && pos.entry_bar().is_some_and(|e| t >= e) && if s < 0.0 { x.l[t] >= x.l[t - 1] } else { x.h[t] <= x.h[t - 1] } {
                leave = t < to;
            }
        }
        let mut signal = None;
        gaps.retain(|&(g, d)| {
            let edge = top(g - 1, d);
            if (g..=t).any(|i| bot(i, d) <= edge) { return false; } // closed before it could be traded
            if top(t, d) > top(t - 1, d) { return true; }
            let ext = (g..=t).map(|i| top(i, d)).fold(f64::MIN, f64::max);
            signal = Some((-d, d * ext + d * x.dollars(t, tick), d * edge));
            false
        });
        if t < to { pending = signal; }
        for d in [1.0, -1.0] {
            let gap = bot(t, d) > top(t - 1, d);
            let fits = if trend { d * (x.c[t - 1] - x.c[t - 1 - n]) > 0.0 } else { top(t, d) <= (t - n..t).map(|i| top(i, d)).fold(f64::MIN, f64::max) };
            if gap && fits { gaps.push((t, d)); }
        }
    }
    pos.done(to, x.c[to])
}

/// p.192: limit at `share` of the last swing-to-swing move, out at the move's end.
fn half_back(x: &Ctx, from: usize, to: usize, share: f64, k: usize) -> Vec<Trade> {
    let swing = |v: &[f64], j: usize, up: bool| j >= k && (j - k..=j + k).all(|i| i == j || if up { v[i] < v[j] } else { v[i] > v[j] });
    let mut pos = crate::books::tselhs::Book::new();
    let (mut lo, mut hi): (Option<usize>, Option<usize>) = (None, None);
    let mut order: Option<(f64, f64, f64, f64)> = None; // side, limit, start of the move, its end
    let mut target = f64::NAN;
    for t in from..=to {
        if let Some((d, px, start, end)) = order {
            if pos.side() != d && if d > 0.0 { x.l[t] <= px } else { x.h[t] >= px } {
                pos.enter(d, t, if d * (x.o[t] - px) < 0.0 { x.o[t] } else { px }, "limit");
                target = end;
                order = None;
            } else if d * (if d > 0.0 { x.l[t] } else { x.h[t] } - start) <= 0.0 {
                order = None;
            }
        }
        let d = pos.side();
        if d != 0.0 && pos.entry_bar() != Some(t) && if d > 0.0 { x.h[t] >= target } else { x.l[t] <= target } {
            pos.exit(t, if d * (x.o[t] - target) > 0.0 { x.o[t] } else { target }, "top of the move");
        }
        if t < 2 * k { continue; }
        let j = t - k;
        // a new confirmed high ends a rally from the last low; a new confirmed low ends a decline from the last high
        for up in [true, false] {
            if !swing(if up { &x.h } else { &x.l }, j, up) { continue; }
            if up { hi = Some(j) } else { lo = Some(j) }
            let (a, b, d) = if up { (lo, hi, 1.0) } else { (hi, lo, -1.0) };
            let (Some(a), Some(b)) = (a, b) else { continue };
            let (start, end) = if up { (x.l[a], x.h[b]) } else { (x.h[a], x.l[b]) };
            if a < b && d * (end - start) > 0.0 { order = Some((d, end - share * (end - start), start, end)); }
        }
    }
    pos.done(to, x.c[to])
}

fn adx_wake(x: &Ctx, from: usize, to: usize, n: usize, rise: f64) -> Vec<Trade> {
    let (pdi, mdi, adx) = crate::books::bfmmx::dmi3(x, n);
    let mut pos = crate::books::tselhs::Book::new();
    // armed: (lowest ADX below both lines, lowest low and highest high of those days)
    let (mut armed, mut stop): (Option<(f64, f64, f64)>, f64) = (None, f64::NAN);
    for t in 0..=to {
        let d = pos.side();
        if d != 0.0 {
            let hit = if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop };
            if hit { pos.exit(t, if d > 0.0 { x.o[t].min(stop) } else { x.o[t].max(stop) }, "stop beyond the last low or high"); }
            else if d * (pdi[t] - mdi[t]) < 0.0 { pos.exit(t, x.c[t], "Directional lines crossed against the trade"); }
        }
        if adx[t] < pdi[t] && adx[t] < mdi[t] {
            let (a, lo, hi) = armed.unwrap_or((f64::MAX, f64::MAX, f64::MIN));
            armed = Some((a.min(adx[t]), lo.min(x.l[t]), hi.max(x.h[t])));
        }
        let Some((low_adx, lo, hi)) = armed else { continue };
        if adx[t] < low_adx + rise { continue; }
        armed = None;
        let side = if pdi[t] > mdi[t] { 1.0 } else if mdi[t] > pdi[t] { -1.0 } else { 0.0 };
        if t < from || side == 0.0 || side == pos.side() { continue; }
        stop = if side > 0.0 { lo } else { hi };
        pos.enter(side, t, x.c[t], "close");
    }
    pos.done(to, x.c[to])
}

/// (top, bottom) of the n days before `t`, if two separate days came within `tol` percent of each side.
fn congestion(x: &Ctx, t: usize, n: usize, tol: f64) -> Option<(f64, f64)> {
    if t < n { return None; }
    let top = x.h[t - n..t].iter().copied().fold(f64::MIN, f64::max);
    let bot = x.l[t - n..t].iter().copied().fold(f64::MAX, f64::min);
    let twice = |hit: &dyn Fn(usize) -> bool| {
        let first = (t - n..t).find(|&i| hit(i));
        let last = (t - n..t).rev().find(|&i| hit(i));
        matches!((first, last), (Some(a), Some(b)) if b >= a + 2)
    };
    (twice(&|i| x.h[i] >= top * (1.0 - tol / 100.0)) && twice(&|i| x.l[i] <= bot * (1.0 + tol / 100.0))).then_some((top, bot))
}

/// p.79: stop order beyond the congestion area, stop in its middle, moved to the middle of newer areas.
fn congestion_break(x: &Ctx, from: usize, to: usize, n: usize, tol: f64, off: f64, far_stop: bool) -> Vec<Trade> {
    let mut pos = crate::books::tselhs::Book::new();
    let mut stop = f64::NAN;
    let mut order = 0.0;
    for t in from.max(1)..=to {
        let area = congestion(x, t, n, tol);
        if order != 0.0 {
            if order * (x.o[t] - stop) > 0.0 { pos.enter(order, t, x.o[t], "open"); }
            order = 0.0;
        } else if pos.side() != 0.0 {
            let d = pos.side();
            if let Some((top, bot)) = area {
                let new = if far_stop { if d > 0.0 { bot - x.dollars(t, off) } else { top + x.dollars(t, off) } } else { (top + bot) / 2.0 };
                if d * (new - stop) > 0.0 && d * (x.c[t - 1] - new) > 0.0 { stop = new; }
            }
        }
        let d = pos.side();
        if d != 0.0 && if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
            let gap = pos.entry_bar() != Some(t) && d * (x.o[t] - stop) < 0.0;
            pos.exit(t, if gap { x.o[t] } else { stop }, "stop in the congestion area");
        }
        if pos.side() == 0.0 {
            if let Some((top, bot)) = area {
                order = if x.c[t] > top { 1.0 } else if x.c[t] < bot { -1.0 } else { 0.0 };
                if order != 0.0 { stop = if far_stop { if order > 0.0 { bot - x.dollars(t, off) } else { top + x.dollars(t, off) } } else { (top + bot) / 2.0 }; }
            }
        }
    }
    pos.done(to, x.c[to])
}

/// p.88: trade against a long bar sticking out of the area, stop halfway through it.
fn tail(x: &Ctx, from: usize, to: usize, n: usize, tol: f64, long: f64) -> Vec<Trade> {
    let mut pos = crate::books::tselhs::Book::new();
    let (mut stop, mut target) = (f64::NAN, f64::NAN);
    let mut order = 0.0;
    for t in from.max(1)..=to {
        if order != 0.0 && order * (x.o[t] - stop) > 0.0 && order * (target - x.o[t]) > 0.0 { pos.enter(order, t, x.o[t], "open"); }
        order = 0.0;
        let d = pos.side();
        if d != 0.0 {
            let later = pos.entry_bar() != Some(t);
            if if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
                pos.exit(t, if later && d * (x.o[t] - stop) < 0.0 { x.o[t] } else { stop }, "stop halfway through the tail");
            } else if if d > 0.0 { x.h[t] >= target } else { x.l[t] <= target } {
                pos.exit(t, if later && d * (x.o[t] - target) > 0.0 { x.o[t] } else { target }, "far side of the area");
            }
            continue;
        }
        let Some((top, bot)) = congestion(x, t, n, tol) else { continue };
        let average = (t - n..t).map(|i| x.h[i] - x.l[i]).sum::<f64>() / n as f64;
        if x.h[t] - x.l[t] < long * average { continue; }
        let half = (x.h[t] + x.l[t]) / 2.0;
        if x.h[t] > top && x.l[t] >= bot && x.c[t] <= half { order = -1.0; target = bot; }
        else if x.l[t] < bot && x.h[t] <= top && x.c[t] >= half { order = 1.0; target = top; }
        if order != 0.0 { stop = half; }
    }
    pos.done(to, x.c[to])
}

/// True when the third signal of a downtrend reversal is first given by the close of day `t`.
fn three_signals(h: &[f64], l: &[f64], c: &[f64], t: usize, n: usize, k: usize, third: bool) -> bool {
    let w = (t + 1).saturating_sub(n);
    let low = (w..=t).rev().min_by(|&i, &j| l[i].total_cmp(&l[j])).unwrap(); // lowest low of the move, latest of ties
    if low == w { return false; }
    let a = (w..low).max_by(|&i, &j| h[i].total_cmp(&h[j]).then(std::cmp::Ordering::Greater)).unwrap();
    let line = |b: usize, i: usize| h[a] + (h[b] - h[a]) / (b - a) as f64 * (i - a) as f64;
    let mut b: Option<usize> = None;
    for i in a + 1..low.saturating_sub(k) {
        let minor = i >= k && (i - k..=i + k).all(|j| j == i || h[i] > h[j]);
        if minor && b.map_or(true, |b| h[i] > h[b]) && (a + 1..i).all(|j| h[j] <= line(i, j) + 1e-9) { b = Some(i); }
    }
    let Some(b) = b else { return false };
    let Some(one) = (low + 1..=t).find(|&i| c[i] > line(b, i)) else { return false };
    for s in one + 1..(t + 1).saturating_sub(k) {
        if l[s] > l[low] && (s - k..=s + k).all(|j| j == s || l[s] < l[j]) {
            if !third { return s + k == t; } // Fig 21-2: buy at the retest
            let level = h[one..=s].iter().copied().fold(f64::MIN, f64::max);
            return (s + 1..=t).find(|&i| c[i] > level) == Some(t);
        }
    }
    false
}

/// p.88-90: stop-and-reverse on the completed 1-2-3, both directions.
fn sperandeo(x: &Ctx, from: usize, to: usize, n: usize, k: usize, third: bool) -> Vec<Trade> {
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    let (mh, ml, mc) = (neg(&x.l), neg(&x.h), neg(&x.c));
    let mut pos = crate::books::tselhs::Book::new();
    let mut order = 0.0;
    for t in from.max(1)..=to {
        if order != 0.0 { pos.enter(order, t, x.o[t], "open"); }
        let (up, down) = (three_signals(&x.h, &x.l, &x.c, t, n, k, third), three_signals(&mh, &ml, &mc, t, n, k, third));
        order = if up && !down { 1.0 } else if down && !up { -1.0 } else { 0.0 };
    }
    pos.done(to, x.c[to])
}

/// Option (R4 #1225, row 4630): the last two isolated highs (higher than the bar on each side), the second no higher than
/// the first; a sell stop at the lowest low between them, once per pair, stop-and-reverse. Bottoms are the negated chart.
fn isolated_123(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    let charts = [(-1.0, x.o.clone(), x.h.clone(), x.l.clone()), (1.0, neg(&x.o), neg(&x.l), neg(&x.h))];
    let mut pos = crate::books::tselhs::Book::new();
    let mut tops: [Vec<usize>; 2] = [vec![], vec![]];
    for t in 2..=to {
        let mut fills = vec![];
        for (n, (side, o, h, l)) in charts.iter().enumerate() {
            let i = t - 2; // confirmed by the close of t-1
            if i >= 1 && h[i] > h[i - 1] && h[i] > h[i + 1] { tops[n].push(i); }
            let [.., a, b] = tops[n][..] else { continue };
            if h[b] > h[a] { continue; }
            let level = l[a + 1..b].iter().copied().fold(f64::MAX, f64::min);
            // once per pair: nothing since the second high may have passed the level or the first high
            if level == f64::MAX || (b + 1..t).any(|j| l[j] <= level || h[j] > h[a]) || l[t] > level { continue; }
            fills.push((*side, -side * o[t].min(level)));
        }
        if t >= from { if let [(side, px)] = fills[..] { pos.enter(side, t, px, "stop"); } }
    }
    pos.done(to, x.c[to])
}

/// p.92-93: limit order at (or `zone` of the width above) the line through the last two rising minor lows, target at the
/// parallel channel line, out on a close beyond the trendline. Downtrends are the same rule on the negated chart.
fn trendline(x: &Ctx, from: usize, to: usize, k: usize, zone: f64, fail: bool, confirm: bool, flat: bool) -> Vec<Trade> {
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    let charts = [(1.0, x.o.clone(), x.h.clone(), x.l.clone(), x.c.clone()), (-1.0, neg(&x.o), neg(&x.l), neg(&x.h), neg(&x.c))];
    let lows: Vec<Vec<usize>> = charts.iter()
        .map(|(_, _, _, l, _)| (k..l.len().saturating_sub(k)).filter(|&i| (i - k..=i + k).all(|j| j == i || l[i] < l[j])).collect())
        .collect();
    let mut pos = crate::books::tselhs::Book::new();
    let mut open: Option<(usize, usize, usize)> = None; // chart, anchor lows of the position's line
    let mut width = 0.0;
    for t in from.max(1)..=to {
        if pos.side() == 0.0 {
            let mut fills = vec![];
            for (n, (_, o, h, l, c)) in charts.iter().enumerate() {
                let known = lows[n].partition_point(|&i| i + k < t);
                if known < 2 { continue; }
                let (a, b) = (lows[n][known - 2], lows[n][known - 1]);
                if if flat { (l[b] - l[a]).abs() > 0.03 * l[a].abs() } else { l[b] <= l[a] } { continue; }
                if confirm && (t < 2 || c[t - 1] <= h[t - 2]) { continue; }
                let line = |i: usize| if flat { l[a].min(l[b]) } else { l[a] + (l[b] - l[a]) / (b - a) as f64 * (i - a) as f64 };
                if (a..t).any(|i| c[i] < line(i)) { continue; }
                let w = (a..=b).map(|i| h[i] - line(i)).fold(f64::MIN, f64::max);
                let level = line(t) + zone * w;
                let px = if fail { o[t] } else { o[t].min(level) };
                // entry=fail (p.89): the bar before last touched the line, the last bar made no new low; in at the open
                let due = if fail { t >= 2 && l[t - 2] <= line(t - 2) && l[t - 1] >= l[t - 2] } else { l[t] <= level };
                if o[t] > line(t) && due && line(t) + w > px { fills.push((n, a, b, px, w)); }
            }
            if let [(n, a, b, px, w)] = fills[..] {
                pos.enter(charts[n].0, t, charts[n].0 * px, if fail { "open" } else { "limit" });
                open = Some((n, a, b));
                width = w;
            }
        }
        if pos.side() == 0.0 { continue; }
        let Some((n, a, b)) = open else { continue };
        let (s, o, h, l, c) = &charts[n];
        let line = if flat { l[a].min(l[b]) } else { l[a] + (l[b] - l[a]) / (b - a) as f64 * (t - a) as f64 };
        if (fail || pos.entry_bar() != Some(t)) && h[t] >= line + width {
            pos.exit(t, s * o[t].max(line + width), "channel line");
        } else if c[t] < line {
            pos.exit(t, s * c[t], "close beyond the trendline");
        }
    }
    pos.done(to, x.c[to])
}

/// Gujral pp.81-82: the trendline rule on weekly bars with a strong-close week, previous-week stop, channel-line target.
fn weekly_line(x: &Ctx, from: usize, to: usize, k: usize) -> Vec<Trade> {
    let (w, last) = crate::books::btp::weekly(x.r);
    // (side, lows, closes) with shorts mirrored
    let charts = [1.0, -1.0].map(|s: f64| (s,
        w.iter().map(|r| if s > 0.0 { r.low } else { -r.high }).collect::<Vec<_>>(),
        w.iter().map(|r| if s > 0.0 { r.high } else { -r.low }).collect::<Vec<_>>(),
        w.iter().map(|r| s * r.close).collect::<Vec<_>>()));
    let pivots = charts.each_ref().map(|c| (k..w.len().saturating_sub(k)).filter(|&i| (i - k..=i + k).all(|j| j == i || c.1[i] < c.1[j])).collect::<Vec<_>>());
    let mut pos = crate::books::tselhs::Book::new();
    let (mut order, mut stop) = (None::<(f64, f64)>, f64::NAN); // (side, stop) to take at this open
    let mut line = (0usize, 0.0, 0.0, 0.0); // anchor week, price there, slope, channel width
    let mut wk = 0; // the week of session t
    for t in 0..=to {
        while last[wk] < t { wk += 1; }
        if t >= from.max(1) {
            if let Some((s, st)) = order.take() {
                if pos.side() == 0.0 && s * (x.o[t] - st) > 0.0 { pos.enter(s, t, x.o[t], "open"); stop = st; }
            }
            let s = pos.side();
            if s != 0.0 {
                let target = s * (line.1 + line.2 * (wk - line.0) as f64 + line.3);
                let (worse, better) = if s > 0.0 { (x.l[t], x.h[t]) } else { (x.h[t], x.l[t]) };
                if s * (worse - stop) <= 0.0 { pos.exit(t, if s * (x.o[t] - stop) <= 0.0 { x.o[t] } else { stop }, "previous week's low"); }
                else if s * (better - target) >= 0.0 { pos.exit(t, if s * (x.o[t] - target) >= 0.0 { x.o[t] } else { target }, "channel line"); }
            }
        }
        if t != last[wk] || t >= to || pos.side() != 0.0 { continue; }
        let mut fills = vec![];
        for (n, (s, l, h, c)) in charts.iter().enumerate() {
            let known = pivots[n].partition_point(|&i| i + k < wk);
            if known < 2 { continue; }
            let (a, b) = (pivots[n][known - 2], pivots[n][known - 1]);
            if l[b] <= l[a] { continue; }
            let m = (l[b] - l[a]) / (b - a) as f64;
            let at = |i: usize| l[a] + m * (i - a) as f64;
            if (a..wk).any(|i| c[i] < at(i)) || !(l[wk] <= at(wk) && c[wk] > at(wk) && c[wk] > (h[wk] + l[wk]) / 2.0) { continue; }
            let width = (a..=b).map(|i| h[i] - at(i)).fold(f64::MIN, f64::max);
            fills.push(((*s, s * l[wk]), (a, l[a], m, width)));
        }
        if let [(o, ln)] = fills[..] { order = Some(o); line = ln; }
    }
    pos.done(to, x.c[to])
}

/// p.79-80: fade a breakout on the first day without a new extreme.
fn false_break(x: &Ctx, from: usize, to: usize, n: usize, tol: f64, off: f64) -> Vec<Trade> {
    let mut pos = crate::books::tselhs::Book::new();
    let (mut stop, mut target) = (f64::NAN, f64::NAN);
    let mut broke: Option<(f64, f64, f64)> = None; // breakout side, latest extreme, middle of the area
    let mut order = 0.0; // side to take at this open
    for t in from.max(1)..=to {
        if order != 0.0 && order * (x.o[t] - stop) > 0.0 && order * (target - x.o[t]) > 0.0 { pos.enter(order, t, x.o[t], "open"); }
        order = 0.0;
        let d = pos.side();
        if d != 0.0 {
            let later = pos.entry_bar() != Some(t);
            if if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
                pos.exit(t, if later && d * (x.o[t] - stop) < 0.0 { x.o[t] } else { stop }, "stop at the latest extreme");
            } else if if d > 0.0 { x.h[t] >= target } else { x.l[t] <= target } {
                pos.exit(t, if later && d * (x.o[t] - target) > 0.0 { x.o[t] } else { target }, "back into the zone");
            }
            continue;
        }
        if let Some((s, peak, mid)) = broke {
            let ext = if s > 0.0 { x.h[t] } else { x.l[t] };
            if s * (ext - peak) > 0.0 { broke = Some((s, ext, mid)); } else { order = -s; stop = peak + s * x.dollars(t, off); target = mid; broke = None; }
        } else if let Some((top, bot)) = congestion(x, t, n, tol) {
            let (up, down) = (x.h[t] > top, x.l[t] < bot);
            if up != down { broke = Some(if up { (1.0, x.h[t], (top + bot) / 2.0) } else { (-1.0, x.l[t], (top + bot) / 2.0) }); }
        }
    }
    pos.done(to, x.c[to])
}

/// p.125: limit order at the EMA in the direction of its slope, stop beyond the latest minor low/high, break-even after a
/// close beyond the EMA, out at the next open once the EMA turns against the trade.
fn ema_dip(x: &Ctx, from: usize, to: usize, n: usize, near: f64, off: f64) -> Vec<Trade> {
    let e = ema(&x.c, n);
    let slope = |i: usize| if i == 0 { 0.0 } else if e[i] > e[i - 1] { 1.0 } else if e[i] < e[i - 1] { -1.0 } else { 0.0 };
    let mut pos = crate::books::tselhs::Book::new();
    let (mut stop, mut why) = (f64::NAN, "stop beyond the latest minor low or high");
    for t in from.max(1)..=to {
        if pos.side() != 0.0 && slope(t - 1) == -pos.side() { pos.exit_next(t, x.o[t], "EMA turned against the trade · next open"); }
        let d = slope(t - 1);
        if pos.side() == 0.0 && d != 0.0 {
            // long: buy limit; `d *` mirrors every comparison for shorts
            let lim = e[t - 1] * (1.0 + d * near / 100.0);
            let touch = if d > 0.0 { x.l[t] <= lim } else { x.h[t] >= lim };
            if touch {
                let px = if d * (x.o[t] - lim) < 0.0 { x.o[t] } else { lim };
                let extreme = if d > 0.0 { &x.l } else { &x.h };
                let found = (1..t.saturating_sub(1)).rev()
                    .filter(|&k| d * (extreme[k - 1] - extreme[k]) > 0.0 && d * (extreme[k + 1] - extreme[k]) > 0.0)
                    .map(|k| extreme[k] - d * x.dollars(k, off)).find(|s| d * (px - s) > 0.0);
                if let Some(s) = found {
                    pos.enter(d, t, px, "limit");
                    stop = s;
                    why = "stop beyond the latest minor low or high";
                }
            }
        }
        let d = pos.side();
        if d == 0.0 { continue; }
        let entry_bar = pos.entry_bar() == Some(t);
        if if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
            let px = if !entry_bar && d * (x.o[t] - stop) < 0.0 { x.o[t] } else { stop };
            pos.exit(t, px, why);
        } else if d * (x.c[t] - e[t]) > 0.0 && d * (x.c[t] - pos.entry_px()) > 0.0 && d * (pos.entry_px() - stop) > 0.0 {
            stop = pos.entry_px();
            why = "break-even stop";
        }
    }
    pos.done(to, x.c[to])
}

/// p.200 point 5: after `months` days on one side of zero NH-NL crosses over; the Slow Stochastic times one entry.
fn nhnl_cross(x: &Ctx, from: usize, to: usize, s: &[f64], months: usize) -> Vec<Trade> {
    let (_, sd) = slow_stoch(x, 5);
    let mut sig = vec![None; s.len()];
    let (mut side, mut run, mut armed) = (0.0, 0usize, 0.0);
    for t in 0..s.len() {
        if !s[t].is_finite() { (side, run, armed) = (0.0, 0, 0.0); continue; }
        let now = if s[t] > 0.0 { 1.0 } else if s[t] < 0.0 { -1.0 } else { 0.0 };
        if now != 0.0 {
            if now != side {
                armed = if side != 0.0 && run >= months { now } else { 0.0 };
                (side, run) = (now, 0);
            }
            run += 1;
        }
        if armed > 0.0 && sd[t] < 30.0 || armed < 0.0 && sd[t] > 70.0 { sig[t] = Some(armed); armed = 0.0; }
    }
    flip(x, from, to, &|t| sig[t], &|t, d, _| d * s[t] < 0.0, "NH-NL back across its centerline")
}

/// p.174: OBV to a new n-day high (low) while the close is still inside the congestion area.
fn obv_range(x: &Ctx, from: usize, to: usize, n: usize) -> Vec<Trade> {
    let mut sum = 0.0;
    let obv: Vec<f64> = (0..x.c.len()).map(|i| match x.r[i].volume {
        Some(v) if v > 0.0 => { if i > 0 && x.c[i] != x.c[i - 1] { sum += v * (x.c[i] - x.c[i - 1]).signum(); } sum }
        _ => f64::NAN,
    }).collect();
    let sig = |t: usize| {
        let (top, bot) = congestion(x, t, n, 0.5)?;
        let w = &obv[t - n..t];
        if x.c[t] > top || x.c[t] < bot || !obv[t].is_finite() || w.iter().any(|v| !v.is_finite()) { return None; }
        if w.iter().all(|&v| obv[t] > v) { Some(1.0) } else if w.iter().all(|&v| obv[t] < v) { Some(-1.0) } else { None }
    };
    flip(x, from, to, &sig, &|_, _, _| false, "")
}

/// p.250: limit orders at yesterday's channel lines while the average is flat.
fn flat_channel(x: &Ctx, from: usize, to: usize, flat: f64) -> Vec<Trade> {
    let e = ema(&x.c, 13);
    let widths = channel_widths(x, &e, 100, 95.0);
    let mut pos = crate::books::tselhs::Book::new();
    for t in from.max(101)..=to {
        let y = t - 1;
        let w = widths[t];
        if !w.is_finite() { continue; }
        let (low, high) = (e[y] * (1.0 - w), e[y] * (1.0 + w));
        let calm = (e[y] / e[y - 10] - 1.0).abs() <= flat;
        // the fill at a line: the line, or the open if the day opens beyond it
        let at = |d: f64| { let line = if d > 0.0 { low } else { high }; if d * (x.o[t] - line) < 0.0 { x.o[t] } else { line } };
        let hit = |d: f64| if d > 0.0 { x.l[t] <= low } else { x.h[t] >= high };
        let d = pos.side();
        if d != 0.0 {
            if hit(-d) {
                if calm { pos.enter(-d, t, at(-d), "limit"); } else { pos.exit(t, at(-d), "opposite line"); }
            }
        } else if calm && hit(1.0) != hit(-1.0) {
            // both lines in one day: the order inside the day is unknown, no new trade
            let s = if hit(1.0) { 1.0 } else { -1.0 };
            pos.enter(s, t, at(s), "limit");
        }
    }
    pos.done(to, x.c[to])
}

/// Bars of `v` below (`low`) or above the `k` bars on each side, as (bar) list.
fn minor(v: &[f64], k: usize, low: bool) -> Vec<usize> {
    (k..v.len().saturating_sub(k)).filter(|&i| (i - k..=i + k).all(|j| j == i || if low { v[i] < v[j] } else { v[i] > v[j] })).collect()
}
fn on_line(v: &[f64], a: usize, b: usize, i: usize) -> f64 { v[a] + (v[b] - v[a]) / (b - a) as f64 * (i - a) as f64 }

/// p.92: a steeper (accelerated) trendline is broken on a close; fade the first pullback to it.
fn line_retest(x: &Ctx, from: usize, to: usize, k: usize, off: f64) -> Vec<Trade> {
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    // chart 0: rising lows, short the retest; chart 1: the negated chart, long
    let charts = [(-1.0, x.o.clone(), x.h.clone(), x.l.clone(), x.c.clone()), (1.0, neg(&x.o), neg(&x.l), neg(&x.h), neg(&x.c))];
    let lows: Vec<Vec<usize>> = charts.iter().map(|c| minor(&c.3, k, true)).collect();
    let mut pos = crate::books::tselhs::Book::new();
    let mut stop = f64::NAN;
    let mut used = [None; 2];
    for t in from.max(1)..=to {
        let mut fills = vec![];
        for (n, (side, o, h, l, c)) in charts.iter().enumerate() {
            let known = lows[n].partition_point(|&i| i + k < t);
            if known < 3 { continue; }
            let (a, b, z) = (lows[n][known - 3], lows[n][known - 2], lows[n][known - 1]);
            if used[n] == Some(z) || !(l[b] > l[a] && l[z] > l[b]) || (l[z] - l[b]) / (z - b) as f64 <= (l[b] - l[a]) / (b - a) as f64 { continue; }
            let Some(br) = (z + 1..t).find(|&i| c[i] < on_line(l, b, z, i)) else { continue };
            let top = h[b..=br].iter().copied().fold(f64::MIN, f64::max);
            // a new high after the break ends the setup
            if h[br + 1..t].iter().any(|&v| v > top) { continue; }
            let line = on_line(l, b, z, t);
            if h[t] < line { continue; }
            used[n] = Some(z);
            let px = o[t].max(line);
            let s = top + x.dollars(t, off);
            if px < s { fills.push((*side, -side * px, -side * s)); }
        }
        // both charts on one day: order inside the day unknown, no trade
        if let [(d, px, s)] = fills[..] {
            if pos.side() != d { pos.enter(d, t, px, "limit"); stop = s; }
        }
        let d = pos.side();
        if d != 0.0 && if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
            pos.exit(t, if d * (x.o[t] - stop) < 0.0 && pos.entry_bar() != Some(t) { x.o[t] } else { stop }, "protective stop");
        }
    }
    pos.done(to, x.c[to])
}

/// p.109: trade between the walls of a congestion area on a Stochastic turn.
fn rectangle(x: &Ctx, from: usize, to: usize, n: usize, off: f64) -> Vec<Trade> {
    let (_, sd) = slow_stoch(x, 5);
    let mut pos = crate::books::tselhs::Book::new();
    let (mut order, mut leave, mut stop): (Option<(f64, f64)>, bool, f64) = (None, false, f64::NAN);
    for t in from.max(n + 1)..=to {
        if std::mem::take(&mut leave) { pos.exit_next(t, x.o[t], "first turn of the Stochastic"); }
        if let Some((d, s)) = order.take() {
            if d * (x.o[t] - s) > 0.0 { pos.enter(d, t, x.o[t], "next open"); stop = s; }
        }
        let d = pos.side();
        if d != 0.0 && if d > 0.0 { x.l[t] <= stop } else { x.h[t] >= stop } {
            pos.exit(t, if d * (x.o[t] - stop) < 0.0 { x.o[t] } else { stop }, "protective stop");
        }
        if t == to { break; }
        let d = pos.side();
        if d != 0.0 {
            leave = d * (sd[t] - sd[t - 1]) < 0.0;
        } else if let Some((top, bot)) = congestion(x, t, n, 0.5) {
            if x.c[t] > top || x.c[t] < bot { continue; }
            if x.l[t] <= bot * 1.005 && sd[t - 1] < 30.0 && sd[t] > sd[t - 1] { order = Some((1.0, bot - x.dollars(t, off))); }
            else if x.h[t] >= top * 0.995 && sd[t - 1] > 70.0 && sd[t] < sd[t - 1] { order = Some((-1.0, top + x.dollars(t, off))); }
        }
    }
    pos.done(to, x.c[to])
}

/// p.166: after an RSI trendline break, a stop order beyond the price trendline.
fn rsi_line(x: &Ctx, from: usize, to: usize, k: usize, off: f64) -> Vec<Trade> {
    let r = crate::connors::rsi(&x.c, 7);
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    // chart 0: falling highs, buy; chart 1: negated, sell short
    let charts = [(1.0, x.o.clone(), x.h.clone(), x.c.clone(), r.clone()), (-1.0, neg(&x.o), neg(&x.l), neg(&x.c), neg(&r))];
    let peaks: Vec<(Vec<usize>, Vec<usize>)> = charts.iter().map(|c| (minor(&c.2, k, false), minor(&c.4, k, false))).collect();
    let mut pos = crate::books::tselhs::Book::new();
    let mut armed = [false; 2];
    // the last two peaks known at the close of t, if they fall
    let falling_pair = |p: &[usize], v: &[f64], t: usize| {
        let known = p.partition_point(|&i| i + k <= t);
        (known >= 2).then(|| (p[known - 2], p[known - 1])).filter(|&(a, b)| v[b] < v[a])
    };
    for t in from.max(8)..=to {
        let mut fills = vec![];
        for (n, (side, o, h, _, _)) in charts.iter().enumerate() {
            if !armed[n] { continue; }
            let Some((a, b)) = falling_pair(&peaks[n].0, h, t - 1) else { continue };
            let level = on_line(h, a, b, t) + x.dollars(t, off);
            if h[t] >= level { fills.push((n, *side, side * o[t].max(level))); }
        }
        if let [(n, d, px)] = fills[..] {
            armed[n] = false;
            if pos.side() != d { pos.enter(d, t, px, "stop"); }
        }
        for (n, (_, _, h, c, ind)) in charts.iter().enumerate() {
            let Some((a, b)) = falling_pair(&peaks[n].1, ind, t - 1) else { continue };
            let broke = ind[t] > on_line(ind, a, b, t) && ind[t - 1] <= on_line(ind, a, b, t - 1);
            if !broke { continue; }
            let Some((pa, pb)) = falling_pair(&peaks[n].0, h, t) else { continue };
            if c[t] < on_line(h, pa, pb, t) { armed[n] = true; armed[1 - n] = false; }
        }
    }
    pos.done(to, x.c[to])
}

/// +1 from a touch of the lower channel line until the upper one is touched, -1 the reverse.
fn channel_leg(h: &[f64], l: &[f64], c: &[f64]) -> Vec<f64> {
    let e = ema(c, 13);
    let w = widths_of(h, l, &e, 100, 95.0);
    let mut leg = 0.0;
    (0..c.len()).map(|t| {
        if t > 0 && w[t].is_finite() {
            let (down, up) = (l[t] <= e[t - 1] * (1.0 - w[t]), h[t] >= e[t - 1] * (1.0 + w[t]));
            if down != up { leg = if down { 1.0 } else { -1.0 }; }
        }
        leg
    }).collect()
}

/// p.255: both the weekly and the daily chart on the same leg of their channels.
fn two_channels(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let wk = weekly(x);
    let (mut wh, mut wl) = (vec![f64::MIN; wk.close.len()], vec![f64::MAX; wk.close.len()]);
    let mut i = 0;
    for t in 0..x.c.len() {
        if i < wk.close.len() {
            (wh[i], wl[i]) = (wh[i].max(x.h[t]), wl[i].min(x.l[t]));
            if wk.at[t] == Some(i) { i += 1; }
        }
    }
    let (week, day) = (channel_leg(&wh, &wl, &wk.close), channel_leg(&x.h, &x.l, &x.c));
    let agree = |t: usize| wk.at[t].map_or(0.0, |w| if week[w] == day[t] { day[t] } else { 0.0 });
    flip(x, from, to, &|t| Some(agree(t)).filter(|&s| s != 0.0), &|t, d, _| agree(t) != d, "the two charts no longer agree")
}

/// p.101: fade an opening outside yesterday's range after the 5-minute MACD-Histogram ticks against it; target yesterday's high or low.
fn gap_day(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let mut out = vec![];
    let mut past: Vec<f64> = vec![]; // five-minute closes of the sessions before
    for i in from.saturating_sub(10)..=to {
        let Some((_, _, m, b)) = day_bars(x, i, 5) else { continue };
        if i >= from.max(1) && past.len() >= 300 { out.extend(gap_day_trade(x, i, &m, &b, &past)) }
        past.extend(b.iter().map(|z| z.c));
        past.drain(..past.len().saturating_sub(300));
    }
    out
}

fn gap_day_trade(x: &Ctx, i: usize, m: &[Bar1], b: &[BarN], past: &[f64]) -> Option<Trade> {
    let o = m[0].o;
    let (d, level) = if o > x.h[i - 1] { (-1.0, x.h[i - 1]) } else if o < x.l[i - 1] { (1.0, x.l[i - 1]) } else { return None };
    let mut c = past.to_vec();
    c.extend(b.iter().map(|z| z.c));
    let hist = macd_hist(&c, 12, 26, 9);
    let j = (1..b.len().saturating_sub(1)).find(|&j| d * (hist[past.len() + j] - hist[past.len() + j - 1]) > 0.0)?;
    let k = b[j + 1].a;
    let reached = |q: &Bar1| if d < 0.0 { q.l <= level } else { q.h >= level };
    let (q0, ep) = (&m[k], m[k].o);
    // the gap already closed before the entry
    if m[..k].iter().any(reached) || d * (level - ep) <= 0.0 { return None; }
    let (xm, xp, xf, why) = match m[k..].iter().find(|q| reached(q)) {
        Some(q) => {
            let px = if d < 0.0 { q.o.min(level) } else { q.o.max(level) };
            (q.m, px, Fill::level(q, px), "gap closed")
        }
        None => { let q = &m[m.len() - 1]; (q.m, q.c, Fill::Close, "end of day") }
    };
    Some(filled(&x.r[i].ticker, day_trade(d, i, ep, i, xp, why, "market", false), (q0.m, Fill::Open), (xm, xf)))
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if super::elcim::validate_with(&schema, p).is_some() || from > to || to >= x.c.len() {
        return None;
    }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k) as usize;
    let both: &[f64] = &[1.0, -1.0];
    let never = |_: usize, _: f64| false;
    match id {
        "eltfl_ema_dip" => Some(ema_dip(x, from, to, u("ema"), g("near"), g("ticks") * tick(x))),
        "eltfl_congestion_break" => Some(congestion_break(x, from, to, u("n"), g("tol"), g("ticks") * tick(x), g("far_stop") > 0.0)),
        "eltfl_false_break" => Some(false_break(x, from, to, u("n"), g("tol"), g("ticks") * tick(x))),
        "eltfl_tail" => Some(tail(x, from, to, u("n"), g("tol"), g("long"))),
        "eltfl_sperandeo_123" => Some(if g("pivots") >= 0.5 { isolated_123(x, from, to) } else { sperandeo(x, from, to, u("move"), u("k"), g("entry") > 2.0) }),
        "eltfl_trendline_channel" if g("weekly") > 0.0 => Some(weekly_line(x, from, to, u("k"))),
        "eltfl_trendline_channel" | "eltfl_channel_quarter" => Some(trendline(x, from, to, u("k"), g("zone") / 100.0, id == "eltfl_trendline_channel" && g("fail") > 0.0, id == "eltfl_channel_quarter" && g("confirm") > 0.0, id == "eltfl_channel_quarter" && g("range") > 0.0)),
        "eltfl_adx_wake" => Some(adx_wake(x, from, to, u("n"), g("rise"))),
        "eltfl_fi2" => {
            let e = ema(&x.c, u("ema"));
            let fi = ema(&force(x), u("fi"));
            let off = g("ticks") * tick(x);
            let trend = |i: usize, d: f64| if d > 0.0 { rising(&e, i) } else { falling(&e, i) };
            let trig = |i: usize, d: f64| i > 0 && trend(i, d) && if d > 0.0 { fi[i] < 0.0 && fi[i - 1] >= 0.0 } else { fi[i] > 0.0 && fi[i - 1] <= 0.0 };
            let exit = |i: usize, d: f64| if d > 0.0 { fi[i] > 0.0 } else { fi[i] < 0.0 };
            Some(simulate(x, from, to, &Rules { sides: both, trig: &trig, keep: &trend, exit: &exit, entry: Entry::Stop(off),
                exit_next_open: u("next_open") == 1, protect: Protect::TwoBar(off), exit_reason: "2-day Force Index crossed zero" }))
        }
        "eltfl_ts_elderray" => {
            let e = ema(&x.c, u("ema"));
            let bear: Vec<f64> = x.l.iter().zip(&e).map(|(l, m)| l - m).collect();
            let bull: Vec<f64> = x.h.iter().zip(&e).map(|(h, m)| h - m).collect();
            let wk = weekly(x);
            let wm = macd_hist(&wk.close, 12, 26, 9);
            let off = g("ticks") * tick(x);
            let live = if u("weekly") == 0 { Some(weekly_hist_today(x, &wk)) } else { None };
            let slope = |i: usize| live.as_ref().map_or_else(|| wk.slope(&wm, i), |v| v[i]);
            let tide = |i: usize, d: f64| slope(i) == d as i8;
            let reversed = |i: usize, d: f64| slope(i) == -(d as i8);
            let alive = |i: usize, d: f64| !reversed(i, d);
            let trig = |i: usize, d: f64| i > 0 && tide(i, d) && if d > 0.0 { bear[i - 1] < 0.0 && bear[i] < 0.0 && bear[i] > bear[i - 1] } else { bull[i - 1] > 0.0 && bull[i] > 0.0 && bull[i] < bull[i - 1] };
            Some(simulate(x, from, to, &Rules { sides: both, trig: &trig, keep: &alive, exit: &reversed, entry: Entry::Stop(off),
                exit_next_open: true, protect: Protect::TwoBar(off), exit_reason: "weekly MACD-Histogram reversed" }))
        }
        "eltfl_ts_stoch" => {
            let (k, d) = slow_stoch(x, u("n"));
            let (z, off) = (g("zone"), g("ticks") * tick(x));
            let wk = weekly(x);
            let slope = weekly_hist_today(x, &wk);
            let trig = |i: usize, s: f64| slope[i] == s as i8 && if s > 0.0 { k[i] < z && d[i] < z } else { k[i] > 100.0 - z && d[i] > 100.0 - z };
            let reversed = |i: usize, s: f64| slope[i] == -(s as i8);
            let alive = |i: usize, s: f64| !reversed(i, s);
            Some(simulate(x, from, to, &Rules { sides: both, trig: &trig, keep: &alive, exit: &reversed, entry: Entry::Stop(off),
                exit_next_open: true, protect: Protect::TwoBar(off), exit_reason: "weekly MACD-Histogram reversed" }))
        }
        "eltfl_roc7" => {
            let n = u("n");
            let r: Vec<f64> = (0..x.c.len()).map(|i| if i >= n { x.c[i] / x.c[i - n] - 1.0 } else { f64::NAN }).collect();
            let wk = weekly(x);
            let slope = weekly_hist_today(x, &wk);
            // below the centerline after a fall, then up (short mirrored)
            let trig = |i: usize, s: f64| i > 1 && slope[i] == s as i8 && s * r[i - 1] < 0.0 && s * (r[i - 1] - r[i - 2]) <= 0.0 && s * (r[i] - r[i - 1]) > 0.0;
            let reversed = |i: usize, s: f64| slope[i] == -(s as i8);
            Some(simulate(x, from, to, &Rules { sides: both, trig: &trig, keep: &never, exit: &reversed, entry: Entry::NextOpen,
                exit_next_open: true, protect: Protect::None, exit_reason: "weekly MACD-Histogram reversed" }))
        }
        "eltfl_sroc_div" => {
            let e = ema(&x.c, u("ema"));
            let n = u("roc");
            let s: Vec<f64> = (0..e.len()).map(|i| if i >= n { e[i] / e[i - n] - 1.0 } else { f64::NAN }).collect();
            Some(diverge(x, from, to, &s, u("k"), None, None))
        }
        "eltfl_fi_div" => Some(diverge(x, from, to, &ema(&force(x), u("len")), u("k"), None, None)),
        "eltfl_wmr_div" => {
            // the book's scale upside down: where the close sits in the range, 0 = at the low
            let n = u("n");
            let r = range_pos(x, n);
            Some(diverge(x, from, to, &r, u("k"), Some(g("line")), Some(tick(x))))
        }
        "eltfl_channel_fade" => Some(fade(x, from, to, u("ema"), u("fit"), g("cover"))),
        "eltfl_wmr_swing" => {
            let (r, line) = (range_pos(x, u("n")), g("line"));
            let sig = |t: usize| {
                if t < 2 { return None; }
                let (a, b, c) = (r[t - 2], r[t - 1], r[t]);
                if b > a && c < b && b > 50.0 && b < 100.0 - line { Some(-1.0) }
                else if b < a && c > b && b < 50.0 && b > line { Some(1.0) }
                else { None }
            };
            Some(flip(x, from, to, &sig, &|_, _, _| false, "opposite failure swing"))
        }
        "eltfl_vol_dry" => {
            let (n, share) = (u("days"), 1.0 - g("below") / 100.0);
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|&v| v > 0.0).unwrap_or(f64::NAN)).collect();
            let wk = weekly(x);
            let slope = weekly_hist_today(x, &wk);
            let sig = |t: usize| {
                if t < n || !(v[t] <= share * v[t - n..t].iter().sum::<f64>() / n as f64) { return None; }
                if slope[t] == 1 && x.c[t] < x.c[t - 1] { Some(1.0) } else if slope[t] == -1 && x.c[t] > x.c[t - 1] { Some(-1.0) } else { None }
            };
            Some(flip(x, from, to, &sig, &|t, d, _| slope[t] == -(d as i8), "weekly MACD-Histogram reversed"))
        }
        "eltfl_vol_peak" => {
            let k = u("k");
            let swing = |v: &[f64], j: usize, up: bool| j >= k && (j - k..=j + k).all(|i| i == j || if up { v[i] < v[j] } else { v[i] > v[j] });
            let mut signal = vec![false; x.c.len()];
            let mut last: Option<usize> = None;
            for t in 2 * k..x.c.len() {
                let j = t - k;
                if swing(&x.h, j, true) {
                    signal[t] = last.is_some_and(|a| x.h[j] > x.h[a] && x.r[j].volume.zip(x.r[a].volume).is_some_and(|(now, then)| now > 0.0 && now < then));
                    last = Some(j);
                }
            }
            let sig = |t: usize| signal[t].then_some(-1.0);
            let low = |t: usize, _: f64, entry: usize| t >= k && t - k >= entry && swing(&x.l, t - k, false);
            Some(flip(x, from, to, &sig, &low, "price low formed"))
        }
        "eltfl_common_gap" => Some(gap_fade(x, from, to, u("range"), false, tick(x))),
        "eltfl_exhaustion_gap" => Some(gap_fade(x, from, to, u("trend"), true, tick(x))),
        "eltfl_half_back" => Some(half_back(x, from, to, g("back") / 100.0, u("k"))),
        "eltfl_channels" => Some(channel(x, from, to, u("ema"), u("fit"), g("cover"))),
        "eltfl_nhnl_div" | "eltfl_nhnl_flat" => {
            let (Some(nh), Some(nl)) = (x.series("NYSE_NEW_HIGHS"), x.series("NYSE_NEW_LOWS")) else { return Some(vec![]) };
            let s: Vec<f64> = nh.iter().zip(nl).map(|(a, b)| a - b).collect();
            let exit = g("exit") == 1.0;
            Some(if id == "eltfl_nhnl_div" { nhnl_div(x, from, to, &s, u("k"), g("level"), exit) } else { flat_day(x, from, to, &s, g("flat") / 100.0, exit) })
        }
        "eltfl_ad_div" => {
            let (Some(a), Some(d)) = (x.series("NYSE_ADV_DEC.Advances"), x.series("NYSE_ADV_DEC.Declines")) else { return Some(vec![]) };
            let mut sum = 0.0;
            let line: Vec<f64> = a.iter().zip(d).map(|(a, d)| if (a - d).is_finite() { sum += a - d; sum } else { f64::NAN }).collect();
            Some(diverge(x, from, to, &line, u("k"), None, None))
        }
        "eltfl_nhnl_cross" => {
            let (Some(nh), Some(nl)) = (x.series("NYSE_NEW_HIGHS"), x.series("NYSE_NEW_LOWS")) else { return Some(vec![]) };
            let s: Vec<f64> = nh.iter().zip(nl).map(|(a, b)| a - b).collect();
            Some(nhnl_cross(x, from, to, &s, u("months")))
        }
        "eltfl_trin_div" => {
            let (Some(a), Some(d), Some(av), Some(dv)) = (x.series("NYSE_ADV_DEC.Advances"), x.series("NYSE_ADV_DEC.Declines"), x.series("NYSE_ADV_DEC.AdvVolume"), x.series("NYSE_ADV_DEC.DecVolume")) else { return Some(vec![]) };
            let trin: Vec<f64> = (0..a.len()).map(|i| (a[i] / d[i]) / (av[i] / dv[i])).collect();
            // p.205: plotted upside down, so a "lower peak" is a higher TRIN
            let line: Vec<f64> = ema(&trin, 13).iter().map(|v| -v).collect();
            Some(diverge(x, from, to, &line, u("k"), None, None))
        }
        "eltfl_obv_range" => Some(obv_range(x, from, to, u("n"))),
        "eltfl_flat_channel" => Some(flat_channel(x, from, to, g("flat") / 100.0)),
        "eltfl_line_retest" => Some(line_retest(x, from, to, u("k"), tick(x))),
        "eltfl_rectangle" => Some(rectangle(x, from, to, u("n"), tick(x))),
        "eltfl_rsi_line" => Some(rsi_line(x, from, to, u("k"), tick(x))),
        "eltfl_two_channels" => Some(two_channels(x, from, to)),
        "eltfl_head_shoulders" => Some(head_shoulders(x, from, to, u("k"))),
        "eltfl_hs_failed" => Some(hs_failed(x, from, to, u("k"), tick(x))),
        "eltfl_climax_retest" => Some(climax_retest(x, from, to, u("days"))),
        "eltfl_channel_return" => Some(channel_return(x, from, to, u("ema"), u("fit"), g("cover"), u("slope"))),
        "eltfl_gap_day" => Some(gap_day(x, from, to)),
        "eltfl_sroc" => {
            let e = ema(&x.c, u("ema"));
            let n = u("roc");
            let s: Vec<f64> = (0..e.len()).map(|i| if i >= n { e[i] / e[i - n] } else { f64::NAN }).collect();
            let trig = |i: usize, _: f64| i > 1 && s[i] > s[i - 1] && s[i - 1] <= s[i - 2] && s[i - 1] < 1.0;
            let exit = |i: usize, _: f64| falling(&s, i);
            Some(simulate(x, from, to, &Rules { sides: &[1.0], trig: &trig, keep: &never, exit: &exit, entry: Entry::NextOpen,
                exit_next_open: true, protect: Protect::None, exit_reason: "S-ROC turned down" }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn weekly_histogram_updated_daily_equals_completed_week_on_its_last_day() {
        // 400 weekdays of a wavy series: on the last day of each week the daily-updated weekly slope (TFL p.135) must equal
        // the completed-week slope; inside a week it compares the week so far with the last completed week.
        let mut d = 0i64; // 2001-01-01 is a Monday
        let r: Vec<Row> = (0..400).map(|i| {
            let c = 100.0 + 10.0 * ((i as f64) / 23.0).sin() + i as f64 * 0.05;
            let date = { let t = 11323 + d; d += if i % 5 == 4 { 3 } else { 1 }; super::super::elcim::tests_date(t) };
            Row { ticker: "SPY".into(), date, open: c, high: c + 1.0, low: c - 1.0, close: c, volume: Some(1.0) }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let wk = weekly(&x);
        let wm = macd_hist(&wk.close, 12, 26, 9);
        let live = weekly_hist_today(&x, &wk);
        let mut checked = 0;
        for i in 1..r.len() {
            if wk.at[i] != wk.at[i - 1] && wk.at[i].is_some_and(|k| k > 0 && wm[k - 1].is_finite()) {
                assert_eq!(live[i], wk.slope(&wm, i), "bar {i}");
                checked += 1;
            }
        }
        assert!(checked > 40);
        // mid-week day: compare by hand with the series where today's close is appended to the completed weeks
        let i = 302; // a Wednesday
        let k = wk.at[i].unwrap() + 1;
        let mut v = wk.close[..k].to_vec(); v.push(x.c[i]);
        let h = macd_hist(&v, 12, 26, 9);
        let want = if h[k] > h[k - 1] { 1 } else if h[k] < h[k - 1] { -1 } else { 0 };
        assert_eq!(live[i], want);
    }
    #[test]
    fn slow_stochastic_and_channel_orders() {
        let day = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1.0) };
        // every close three quarters up its range: both slow lines are 75
        let r: Vec<Row> = (0..12).map(|i| day(i, 100.0, 101.0, 97.0, 100.0)).collect();
        let (k, d) = slow_stoch(&Ctx::new(&r, &r, &[]), 5);
        assert!((k[11] - 75.0).abs() < 1e-9 && (d[11] - 75.0).abs() < 1e-9);
        // a rising average: the limit at yesterday's EMA fills on the dip, the next rally takes the upper wall
        let mut r: Vec<Row> = (0..12).map(|i| { let c = 100.0 + i as f64; day(i, c, c + 1.0, c - 1.0, c) }).collect();
        r.push(day(12, 111.0, 112.0, 100.0, 112.0));
        r.push(day(13, 109.0, 130.0, 109.0, 120.0));
        let x = Ctx::new(&r, &r, &[]);
        let y = ema(&x.c, 3);
        let t = channel(&x, 12, 13, 3, 5, 95.0);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (1.0, 12, 13, "opposite channel wall"));
        assert!((t[0].legs[0].px - y[11]).abs() < 1e-9 && t[0].exit_px > y[12]);
    }
    #[test]
    fn divergence_enters_next_open_and_stops_under_the_second_low() {
        // two price lows (bars 3 and 8), the second lower with a higher indicator; then a fall through it
        let lows = [10., 9., 8., 5., 8., 9., 8., 7., 4., 6., 7., 7., 7., 3.];
        let r: Vec<Row> = lows.iter().enumerate().map(|(i, &l)| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: l + 1.0, high: l + 2.0, low: l, close: l + 1.0, volume: Some(1.0) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let ind = [0., 0., 0., -9., -5., -4., -4., -4., -6., -5., -4., -3., -2., -1.];
        let t = diverge(&x, 0, 13, &ind, 2, None, Some(0.01));
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].reason.as_str()), (1.0, 11, 13, "protective stop"));
        assert!((t[0].exit_px - 3.99).abs() < 1e-9);
    }
    #[test]
    fn signals_fill_next_open_and_reverse() {
        let r: Vec<Row> = (0..8).map(|i| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: 100.0 + i as f64, high: 110.0, low: 90.0, close: 100.0, volume: Some(1.0) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = flip(&x, 0, 7, &|t| match t { 1 => Some(1.0), 3 => Some(-1.0), _ => None }, &|t, _, _| t == 5, "done");
        let got: Vec<_> = t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.exit_px)).collect();
        assert_eq!(got, vec![(1.0, 2, 4, 104.0), (-1.0, 4, 6, 106.0)]);
    }
    #[test]
    fn gap_fade_and_half_retracement() {
        let day = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1.0) };
        // flat 10..12, then a day with range up to 12 before it, gap up inside the 5-day range, no new high, back to the rim
        let mut r: Vec<Row> = (0..6).map(|i| day(i, 11.0, if i == 1 { 20.0 } else { 12.0 }, 10.0, 11.0)).collect();
        r.push(day(6, 13.0, 14.0, 12.5, 13.5));
        r.push(day(7, 13.5, 13.8, 12.8, 13.0));
        r.push(day(8, 13.0, 13.2, 11.8, 12.0));
        let x = Ctx::new(&r, &r, &[]);
        let t = gap_fade(&x, 0, 8, 5, false, 0.01);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (-1.0, 8, 8, 12.0));
        // rally 5 -> 15 between a swing low and a swing high: bought half way, sold back at 15
        let p = [(8.0, 7.0), (6.0, 5.0), (8.0, 7.0), (12.0, 11.0), (15.0, 13.0), (14.0, 12.0), (12.0, 9.0), (16.0, 12.0)];
        let r: Vec<Row> = p.iter().enumerate().map(|(i, &(h, l))| day(i, l + 0.5, h, l, l + 0.5)).collect();
        let t = half_back(&Ctx::new(&r, &r, &[]), 0, 7, 0.5, 1);
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_px, t[0].exit_i), (1.0, 9.5, 15.0, 7));
    }
    #[test]
    fn fade_judges_a_breakout_against_that_days_channel() {
        let day = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1.0) };
        // flat 99..101 around 100; `top` and `close` make day 10, day 11 adds no new high, day 12 opens above the average
        let run = |top: f64, close: f64| {
            let mut r: Vec<Row> = (0..10).map(|i| day(i, 100.0, 101.0, 99.0, 100.0)).collect();
            r.push(day(10, 100.0, top, 99.5, close));
            r.push(day(11, 100.8, 101.0, 100.6, 100.8));
            r.push(day(12, 100.9, 101.0, 100.7, 100.8));
            let x = Ctx::new(&r, &r, &[]);
            fade(&x, 0, 12, 3, 5, 95.0)
        };
        // above the day before's channel (101) but inside its own day's (the average rose to 100.5): no breakout
        assert!(run(101.2, 101.0).is_empty());
        let t = run(103.0, 100.0);
        assert_eq!((t[0].dir, t[0].legs[0].i), (-1.0, 12));
    }
    #[test]
    fn congestion_break_and_fade() {
        // 12 days swinging between 99 and 101, a breakout day to 103, one day without a new high, then back inside
        let day = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1.0) };
        let mut r: Vec<Row> = (0..12).map(|i| day(i, 100.0, 101.0, 99.0, 100.0)).collect();
        r.push(day(12, 100.5, 103.0, 100.5, 102.5));
        r.push(day(13, 102.0, 102.5, 101.5, 102.0));
        r.push(day(14, 102.0, 102.2, 99.5, 99.8));
        let x = Ctx::new(&r, &r, &[]);
        let b = run("eltfl_congestion_break", &x, 10, 14, &Params::new()).unwrap();
        assert_eq!((b[0].legs[0].i, b[0].exit_i), (13, 14));
        assert!((b[0].legs[0].px - 102.0).abs() < 1e-9 && (b[0].exit_px - 100.0).abs() < 1e-9);
        let f = run("eltfl_false_break", &x, 10, 14, &Params::new()).unwrap();
        assert_eq!((f[0].dir, f[0].legs[0].i, f[0].exit_i), (-1.0, 14, 14));
        assert!((f[0].legs[0].px - 102.0).abs() < 1e-9 && (f[0].exit_px - 100.0).abs() < 1e-9);
    }
    #[test]
    fn sperandeo_buys_at_the_retest_or_after_the_third_signal() {
        // fall from 120, rally to 112 (minor high), new low 90, break of the line, higher low, break of the rally high
        let path = [110., 115., 120., 114., 108., 104., 108., 112., 106., 100., 96., 92., 90., 94., 98., 103., 108., 104., 100., 97., 100., 103., 106., 109., 110., 111.];
        let r: Vec<Row> = path.iter().enumerate().map(|(i, &c)| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: c, high: c + 0.5, low: c - 0.5, close: c, volume: Some(1.0) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let early = run("eltfl_sperandeo_123", &x, 1, path.len() - 1, &Params::new()).unwrap();
        let t = run("eltfl_sperandeo_123", &x, 1, path.len() - 1, &Params::from([("entry".to_string(), 3.0)])).unwrap();
        assert!(early[0].legs[0].i < t[0].legs[0].i);
        assert_eq!((t.len(), t[0].dir), (1, 1.0));
        assert!(x.c[t[0].legs[0].i - 1] > 108.5);
    }
    #[test]
    fn isolated_123_sells_the_low_between() {
        let high = [10., 12., 11., 10., 11.5, 10., 9.];
        let low = [9., 11., 10., 8., 10., 8.5, 7.];
        let r: Vec<Row> = (0..7).map(|i| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: high[i] - 0.5, high: high[i], low: low[i], close: low[i] + 0.5, volume: Some(1.0) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("eltfl_sperandeo_123", &x, 1, 6, &Params::from([("pivots".to_string(), 1.0)])).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1, -1.0, 6, 8.0));
    }
    #[test]
    fn trendline_limit_then_close_beyond() {
        // minor lows at bars 4 (100) and 10 (103): the line rises 0.5 a day; bar 16 dips to it and closes below
        let low = [106., 105., 104., 102., 100., 102., 105., 107., 106., 104.5, 103., 105., 108., 109., 109., 108., 104.];
        let r: Vec<Row> = low.iter().enumerate().map(|(i, &l)| {
            let (o, c) = if i == 16 { (108.0, 105.0) } else { (l + 1.0, l + 1.0) };
            Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: l + 2.0_f64.max(o - l), low: l, close: c, volume: Some(1.0) }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("eltfl_trendline_channel", &x, 8, 16, &Params::new()).unwrap();
        let z = t.last().unwrap();
        assert_eq!((z.dir, z.legs[0].i, z.exit_i), (1.0, 16, 16));
        assert!((z.legs[0].px - 106.0).abs() < 1e-9 && (z.exit_px - 105.0).abs() < 1e-9);
    }
    #[test]
    fn trendline_fail_enters_after_no_new_low() {
        // the same minor lows (100 at bar 4, 103 at bar 10); bar 16 is on the line, bar 17 holds above it
        let low = [106., 105., 104., 102., 100., 102., 105., 107., 106., 104.5, 103., 105., 108., 109., 109., 108., 106., 106.2, 107.5];
        let r: Vec<Row> = low.iter().enumerate().map(|(i, &l)| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: l + 1.0, high: l + 2.0, low: l, close: l + 1.0, volume: Some(1.0) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new();
        p.insert("fail".into(), 1.0);
        let t = run("eltfl_trendline_channel", &x, 8, 18, &p).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i), (1, 1.0, 18));
        assert!((t[0].legs[0].px - 108.5).abs() < 1e-9);
    }
    #[test]
    fn tail_is_faded_with_the_stop_halfway() {
        let day = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(1.0) };
        let mut r: Vec<Row> = (0..12).map(|i| day(i, 100.0, 101.0, 99.0, 100.0)).collect();
        r.push(day(12, 100.5, 106.0, 100.0, 101.0)); // range 6 against an average of 2, closes low
        r.push(day(13, 101.0, 101.5, 98.5, 99.0));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("eltfl_tail", &x, 10, 13, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (-1.0, 13, 13));
        assert!((t[0].legs[0].px - 101.0).abs() < 1e-9 && (t[0].exit_px - 99.0).abs() < 1e-9);
    }
    #[test]
    fn ema_dip_limit_stop_and_breakeven() {
        // rising series with one minor low at bar 25 (low 118), a dip to the EMA at 30, a close above it, then a fall
        let mut r: Vec<Row> = (0..34).map(|i| {
            let c = 100.0 + i as f64;
            Row { ticker: "SPY".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c + 1.0, low: c - 1.0, close: c, volume: Some(1.0) }
        }).collect();
        r[25].low = 118.0;
        r[30].low = 115.0;
        r[30].close = 100.0; r[30].low = 99.0; // EMA falls at 30, entry bar
        let x = Ctx::new(&r, &r, &[]);
        let e = ema(&x.c, 13);
        let t = run("eltfl_ema_dip", &x, 15, 33, &Params::new()).unwrap();
        assert_eq!(t[0].legs[0].i, 30);
        assert!((t[0].legs[0].px - e[29]).abs() < 1e-9);
        // entry bar trades through the stop below the minor low at 25
        assert_eq!(t[0].exit_i, 30);
        assert!((t[0].exit_px - 117.99).abs() < 1e-9);
    }
    #[test]
    fn fi2_trailing_buy_stop_tick_stop_and_exit() {
        // Uptrend, then one down day turns the 2-day Force Index negative; next day lower high (order trails),
        // then a breakout fills at the trailed stop; protective stop = lower low of entry/prior bar - 1 tick.
        let mut r: Vec<Row> = (0..40).map(|i| {
            let c = 100.0 + i as f64;
            Row { ticker: "SPX".into(), date: format!("2001-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c + 1.0, low: c - 1.0, close: c, volume: Some(10.0) }
        }).collect();
        // bar 30: down close -> FI negative (EMA13 still rising)
        r[30].close = 125.0; r[30].open = 128.0; r[30].high = 129.5; r[30].low = 124.0;
        // bar 31: lower high, no fill at 129.51; order trails to 31's high + tick
        r[31].open = 125.0; r[31].high = 126.0; r[31].low = 123.0; r[31].close = 124.5;
        // bar 32: trades through 126.01 -> long
        r[32].open = 125.5; r[32].high = 131.0; r[32].low = 125.0; r[32].close = 130.0;
        let x = Ctx::new(&r, &r, &[]);
        let ts = run("eltfl_fi2", &x, 15, 39, &Params::new()).unwrap();
        let t = &ts[0];
        assert_eq!(t.legs[0].i, 32);
        assert!((t.legs[0].px - 126.01).abs() < 1e-9);
        assert_eq!(t.dir, 1.0);
        // FI2 positive at close of 32 -> exit at open of 33
        assert_eq!(t.exit_i, 33);
        assert_eq!(t.exit_px, r[33].open);
    }

    #[test]
    fn nhnl_flat_day_reverses_and_divergence_respects_the_level() {
        let row = |i: usize, l: f64| Row { ticker: "SPX".into(), date: format!("2001-01-{:02}", i + 1), open: 100., high: 110., low: l, close: 100., volume: None };
        // flat closes: NH-NL up at bar 1 buys at bar 2's open, down at bar 3 reverses at bar 4's open
        let r: Vec<Row> = (0..6).map(|i| row(i, 90.)).collect();
        let t = flat_day(&Ctx::new(&r, &r, &[]), 0, 5, &[0., 5., 5., 1., 1., 1.], 0.001, false);
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(1.0, 2, 4), (-1.0, 4, 5)]);
        // exit = 1: the long bought at bar 2's open leaves at bar 4's open after NH-NL falls on an unchanged close at bar 3
        let r2: Vec<Row> = (0..6).map(|i| Row { close: if i == 1 { 100. } else if i == 3 { 101. } else { 100. }, ..row(i, 90.) }).collect();
        let t = flat_day(&Ctx::new(&r2, &r2, &[]), 0, 5, &[0., 5., 5., 1., 1., 1.], 0.001, true);
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i)).collect::<Vec<_>>(), vec![(1.0, 2, 4)]);
        // lows 95 then 90 with a shallower NH-NL bottom (-80): bought; the same shape at -800/-400 is not
        let l = [99., 98., 95., 98., 99., 98., 90., 98., 99., 99.];
        let r: Vec<Row> = l.iter().enumerate().map(|(i, &l)| row(i, l)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let s = [0., 0., -200., 0., 0., 0., -80., -10., 0., 0.];
        assert_eq!(nhnl_div(&x, 0, 9, &s, 2, 100., false).len(), 1);
        let deep: Vec<f64> = s.iter().map(|v| v * 5.0).collect();
        assert_eq!(nhnl_div(&x, 0, 9, &deep, 2, 100., false).len(), 0);
    }

    #[test]
    fn head_and_shoulders_top_is_shorted_to_its_target_and_a_close_above_the_head_reverses() {
        let row = |i: usize, h: f64, v: f64| Row { ticker: "SPX".into(), date: format!("2001-01-{:02}", i + 1), open: h - 1., high: h, low: h - 2., close: h - 1., volume: Some(v) };
        // peaks: 100 (before), 110 (left, volume 9), 120 (head), 111 (right, volume 5), then down
        let h = [90., 95., 100., 95., 96., 104., 110., 104., 102., 110., 120., 108., 102., 106., 111., 106., 104., 100., 92., 80.];
        let r: Vec<Row> = h.iter().enumerate().map(|(i, &h)| row(i, h, if i == 14 { 5. } else { 9. })).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = head_shoulders(&x, 0, h.len() - 1, 2);
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i)).collect::<Vec<_>>(), vec![(-1.0, 17)]);
        assert!(hs_failed(&x, 0, h.len() - 1, 2, 0.01).is_empty());
    }
}
