//! Thomas K. Carr, "Trend Trading for a Living" (McGraw-Hill 2008; book id `carrbs`, catalogue row D013527), Chapter 9 "The Blue Sky Breakout" (printed p.176-180) with
//! Chapter 11 "Entries and Exits" (p.227-237): the closing price makes a new high after a pivot high set within the past 20 trading days (a high followed by 5 to 20 bars of sell-off or
//! sideways), no higher close in the past three months, the close at most 3.0 times the 52-week low, the highest on-balance volume in three months, a white candle; entry on a stop
//! order above the previous day's high (a gap above it: a limit order at that price, a scratch if never filled, p.228); stop 2 x ATR(14) and target 3 x ATR (p.233, p.236), or the
//! trailing close stop (p.237). Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/carrbs_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "carrbs";
const ID: &str = "carrbs_bluesky";
const PULL: &str = "carrbs_pullback";
const BULLDIV: &str = "carrbs_bull_divergence";
const RELIEF: &str = "carrbs_relief_rally";
const BEARDIV: &str = "carrbs_bear_divergence";
const GAP: &str = "carrbs_gap_down";
const BLUESEA: &str = "carrbs_bluesea";
/// id, title, chapter, what the screen asks, the card's own unstated choice (if any).
const NEW: [(&str, &str, &str, &str, &str); 6] = [
    (PULL, "Carr Pullback: uptrend stock back between the 20 and 50 day averages, slow stochastic turned up", "Chapter 9",
        "E|Screen (p.161-162): 20-day average volume over 1,000,000, 60-day average close over 5; 20 SMA above 50 SMA above 200 SMA; 50 SMA above its value 10 days ago, 200 SMA above its value 20 days ago; close below the close 5 days ago; close 7 days ago above the close 20 days ago; close at or below the 20 SMA and at or above the 50 SMA; close at or above the open; slow stochastic(5,3) %K above %D",
        "the book prints two screens for this setup and the second (\"alternate\") one is used"),
    (BULLDIV, "Carr Bullish Divergence: higher MACD histogram, CCI and RSI(5) on a lower price low", "Chapter 9",
        "E|Screen (p.172-173): 60-day average volume over 500,000, 60-day average close over 10; yesterday's low below the low 20 days ago and below the low 3 days ago; MACD histogram(12,26,9), CCI(20) and RSI(5) all above their values 15 days ago; 50 SMA above 200 SMA; close above the open", ""),
    (RELIEF, "Carr Relief Rally short: a sharp rally in a downtrend ends on a bearish engulfing candle", "Chapter 10",
        "E|Screen (p.196): 60-day average volume over 500,000, 60-day average close over 10; bearish engulfing today; 20 SMA below 50 SMA; close above 1.15 times the close 5 days ago",
        "bearish engulfing = a white candle yesterday, a black candle today whose body covers yesterday's body"),
    (BEARDIV, "Carr Bearish Divergence short: weaker MACD histogram, ROC and RSI on a higher price high", "Chapter 10",
        "E|Screen (p.200-201): 60-day average volume over 500,000, 60-day average close over 10; yesterday's high above the high 20 days ago and above the high 3 days ago; MACD histogram(12,26,9), ROC(12) and RSI(14) all below their values 15 days ago; 50 SMA below 200 SMA; close below the open", ""),
    (GAP, "Carr Gap Down short: an unfilled gap down in a stretched uptrend, sold below the gap day's low", "Chapter 10",
        "E|Screen (p.204-205): an unfilled gap down (the day's high below the prior day's low, p.204), 60-day average volume over 500,000, 60-day average close over 10, 20 SMA above 1.1 times the 50 SMA. Sell short any time later below the gap day's low; a trade up into the gap first cancels",
        "a day that both reaches the sell point and trades into the gap counts as a sale"),
    (BLUESEA, "Carr Blue Sea Breakdown short: new closing low after a pivot low, OBV low, black candle", "Chapter 10",
        "F|Mirror of the Blue Sky Breakout (p.208-209): a new closing low after a pivot low set within the past 20 trading days, no lower close in three months, the 52-week high at most 2.0 times the close, the lowest OBV in three months, a black candle",
        "the pivot low is a new three-month closing low 6 to 20 bars back, not undercut since"),
];

/// Measurable setup conditions of the book that the card does not test (named on the card; no calculation).
fn left_out(id: &str) -> &'static str {
    match id {
        PULL => "Measurable setup conditions of the book that the printed screen leaves out, so the card does not test them (p.159-160): higher lows over at least three months; a stochastic(5,3) dip to 20 or below.",
        BULLDIV => "Measurable setup conditions of the book that the printed screen leaves out, so the card does not test them (p.171-172): a rising 200 SMA; price below the 50 SMA; at least two price lows five or more trading days apart.",
        RELIEF => "Measurable setup conditions of the book that the printed screen leaves out, so the card does not test them (p.195): a falling 50 SMA; a rally up into the 20 or 50 SMA; a stochastic(5) rise to 80 or above.",
        BEARDIV => "Measurable setup conditions of the book that the printed screen leaves out, so the card does not test them (p.199-200): a falling 200 SMA; price above the 50 SMA; at least two price highs five or more trading days apart.",
        GAP => "Measurable setup conditions of the book that the printed screen leaves out, so the card does not test them (p.203-204): the gap comes only after a significant new high (highest price for at least three months); a steadily rising 50 SMA; price above the 50 SMA for at least the past 40 trading days.",
        _ => "",
    }
}

fn new_card(&(id, name, chapter, screen, choice): &(&'static str, &'static str, &'static str, &'static str, &'static str)) -> StrategyDef {
    let short = ![PULL, BULLDIV].contains(&id);
    let n = if id == GAP || !choice.is_empty() { 4 } else { 3 };
    let choices = if id == GAP {
        "(1) ATR is the simple average of 14 true ranges; (2) on the entry day the stop is assumed hit after the fill (worst case); (3) a day that both reaches the sell point and trades into the gap counts as a sale; (4) a newer gap down replaces a waiting order. The printed trigger needs no offset.".to_string()
    } else {
        let own = if choice.is_empty() { String::new() } else { format!(" (4) {choice}.") };
        format!("(1) the $0.02/$0.05 offset is read as 0.1%; (2) ATR is the simple average of 14 true ranges; (3) on the entry day the stop is assumed hit after the fill (worst case).{own}")
    };
    let filter = if id == BLUESEA {
        "The five printed parameters are the entry filter, as on the Blue Sky card (R4 #1332); the printed screen beside them and by-eye wording are not used.".to_string()
    } else {
        format!("The printed screen is the entry filter (R4 #1332); the by-eye wording beside it (chart patterns, \"some kind of\" candle) is left out. {}", left_out(id))
    };
    let notes = format!("[Declared adaptation (R4 #340) + {n} unstated choices (#339); UNVERIFIED] {filter} The book prints chart examples only, no trade list. US stocks (S&P 500 basket); price and volume floors apply to the stored adjusted series. Entry order (p.228) and exits (p.233, p.236, p.237) as on the Blue Sky card: {choices}{} A setup whose 2 x ATR is over 8% of the entry price is skipped (p.233).", if short { " Borrowing cost and availability of shares to short are not modelled." } else { "" });
    let entry: &'static str = match id {
        GAP => "E|Sell stop at the gap day's low; a later open below it: a limit order at that price (p.228)",
        _ if short => "E|Sell stop $0.02 or $0.05 below the prior day's low on the next day; a gap below it: a limit order at that price, a scratch if never filled (p.228)",
        _ => "E|Buy stop $0.02 or $0.05 above the prior day's high on the next day; a gap above it: a limit order at that price, a scratch if never filled (p.228)",
    };
    let rules: Vec<&'static str> = vec![screen, entry, "X|Stop at 2 x ATR(14) (p.233), target at 3 x ATR (p.236); option: a stop trailed on closes instead of the target (p.237)"];
    StrategyDef { id, name, group: if chapter == "Chapter 9" { "Trend Trading for a Living · Chapter 9" } else { "Trend Trading for a Living · Chapter 10" }, dir: if short { "Short" } else { "Long" }, status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: Box::leak(notes.into_boxed_str()), claim: None, rules: Box::leak(rules.into_boxed_slice()) }
}

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] The book prints the five parameters (p.176-178), the entry order (p.228), the 2 x ATR stop and the 3 x ATR target with a worked example (RIMM entry 96.00, ATR 3.25: stop 89.50, target 105.75, p.233 and p.236) and the trailing close stop (p.237, 'the way I normally use'), but no trade list or result for the setup (only chart examples AAPL and CREE, Figures 9.8-9.9), so nothing is compared (R4 #368). Run on US stocks (S&P 500 basket). The 52-week low is the lowest low of 260 sessions, as in the book's own scan (p.178). Printed periods, not choices (R4 #479): the book prints \"three months\", read as 63 sessions (a labelled unit reading at the standard rate; the book's own OBV scan uses 60 days), and the 260-session 52-week low is printed (p.178); 'no higher closing price high' and 'the highest OBV reading' are read as written, a tie with the prior high is allowed (>=); OBV = running sum of volume signed by the close change (the standard built-in, labelled, not counted). (1) The pivot high (the first parameter, which the book says 'cannot be screened for') is read as a session j 6 to 20 bars before the signal bar whose close is a new high over the prior three months and is not exceeded by any close between j and the signal bar, so there are 5 to 19 consolidation bars. (2) The printed stop-order offset of $0.02 or $0.05 above the previous high is read as 0.1% of that high (a scaled adaptation, a fixed amount per share is not the book's for split-adjusted prices); the order is for the day after the signal: a stop order if the open is at or below that price, a limit order at that price if the open is above it (filled only if the day trades down to it); an unfilled order is a scratch. (3) ATR = the simple average of the true range of the 14 sessions ending on the signal bar (the book: 'default periodicity 14'), fixed at entry; the stop and target are measured from the entry price, and a setup whose 2 x ATR is more than 8% of the entry price is skipped (p.233: 'too volatile for a swing trade ... not entered at all'). (4) Within the entry bar the stop is assumed hit first if the bar's low is at or below it (worst case, the order of high and low is unknown), and in later bars the stop is tested before the target; a gap beyond the stop or target fills at the open. The default exit is the printed ATR pair; trail = 1 is the labelled option: no target, the stop follows each new close at 2 x ATR below it (never lowered). One position per stock at a time; a position still open at the end is marked at the last close.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![StrategyDef { id: ID, name: "Carr Blue Sky Breakout: new closing high after a pivot, OBV high, within 3x the 52-week low, white candle; buy stop above the previous high, 2 ATR stop, 3 ATR target", group: "Trend Trading for a Living · Chapter 9", dir: "Long", status: Status::Live,
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "F|\"the closing price of the stock must register a new high following a previous new pivot high set within the past 20 trading days\" (a pivot high is a high followed by a sell-off or sideways consolidation of at least five bars, not more than 20); \"no higher closing price high should be recorded in at least the past three months\" (p.176-177)",
            "F|\"the new closing high cannot have run too far above the 52-week low\": close divided by the 52-week low not more than 3.0; \"the highest OBV reading seen in at least the past three months\"; \"the candle on the day of the breakout must be a green or white candle (close higher than the open)\" (p.177-178)",
            "E|\"enter the trade on a stop order set at either $0.02 ... or $0.05 above the intraday high of the previous trading day\"; \"if the stock gaps up above this buy point, then set a limit order for that price ... if it never hits this buy price, then consider the trade a scratch\" (p.228)",
            "X|stop \"double the ATR value\" (14 periods, p.233), profit target ATR x 3 \"assuming you set your stop at 2*ATR\" (p.236); or the trailing stop moved \"on a closing basis\" (p.237)",
        ] }];
    static CARDS: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    v.extend(CARDS.get_or_init(|| NEW.iter().map(new_card).collect()).iter().cloned());
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        ID => Some(("carrbs_bluesky", "Blue sky breakout (Carr)", "New closing high, OBV high, ATR stop and target")),
        PULL => Some((PULL, "Pullback (Carr)", "Uptrend pullback screen, ATR stop and target")),
        BULLDIV => Some((BULLDIV, "Bullish divergence (Carr)", "Divergence screen, ATR stop and target")),
        RELIEF => Some((RELIEF, "Relief rally short (Carr)", "Engulfing after a sharp rally, ATR stop and target")),
        BEARDIV => Some((BEARDIV, "Bearish divergence short (Carr)", "Divergence screen, ATR stop and target")),
        GAP => Some((GAP, "Gap down short (Carr)", "Unfilled gap down, ATR stop and target")),
        BLUESEA => Some((BLUESEA, "Blue sea breakdown (Carr)", "New closing low, OBV low, ATR stop and target")),
        _ => None,
    }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    family_of(id)?;
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![
        p("months", "Sessions in three months (printed 'at least the past three months')", 63., 20., 130., 1.),
        p("offset", "Buy-stop offset above the previous high, % (the book's $0.02/$0.05 scaled)", 0.1, 0., 2., 0.05),
        p("atrn", "ATR sessions (printed default 14)", 14., 5., 40., 1.),
        p("stopx", "Stop distance in ATR (printed 2)", 2., 0.5, 6., 0.5),
        p("tgtx", "Target distance in ATR (printed 3)", 3., 0.5, 10., 0.5),
        p("trail", "0 = ATR stop and target; 1 = no target, stop trailed on closes (printed alternative)", 0., 0., 1., 1.),
    ].into_iter().filter(|d| !(d.key == "months" && id != ID && id != BLUESEA) && !(d.key == "offset" && id == GAP)).collect())
}

/// The printed screen (or, for the two breakouts, the printed parameters) on every bar.
fn signals(id: &str, x: &Ctx, vol: &[f64], m: usize) -> Vec<bool> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let sma = crate::connors::sma;
    let (s20, s50, s60, s200) = (sma(c, 20), sma(c, 50), sma(c, 60), sma(c, 200));
    let (v20, v60) = (sma(vol, 20), sma(vol, 60));
    let fast = super::apta::ema(c, 12);
    let macd: Vec<f64> = fast.iter().zip(super::apta::ema(c, 26)).map(|(a, b)| a - b).collect();
    let hist: Vec<f64> = macd.iter().zip(super::apta::ema(&macd, 9)).map(|(a, b)| a - b).collect();
    let (r5, r14, cci) = (super::as51ts::rsi(c, 5), super::as51ts::rsi(c, 14), super::whqcci::cci(h, l, c, 20));
    let raw: Vec<f64> = (0..n).map(|i| {
        if i < 4 { return f64::NAN; }
        let hi = h[i - 4..=i].iter().copied().fold(f64::MIN, f64::max);
        let lo = l[i - 4..=i].iter().copied().fold(f64::MAX, f64::min);
        if hi > lo { 100. * (c[i] - lo) / (hi - lo) } else { 50. }
    }).collect();
    let mean3 = |v: &[f64], i: usize| (v[i - 2] + v[i - 1] + v[i]) / 3.;
    let k: Vec<f64> = (0..n).map(|i| if i < 6 { f64::NAN } else { mean3(&raw, i) }).collect();
    let mut obv = vec![0.0f64; n];
    for i in 1..n { obv[i] = obv[i - 1] + if c[i] > c[i - 1] { vol[i] } else if c[i] < c[i - 1] { -vol[i] } else { 0. }; }
    // +1 for the breakout upward, -1 for its mirror: a new extreme close of the last `m` sessions.
    let extreme = |v: &[f64], j: usize, d: f64| v[j - m..j].iter().all(|&q| d * v[j] >= d * q);
    (0..n).map(|t| {
        if t < 260.max(m + 21) { return false; }
        let liquid = |avg_vol: &[f64], vmin: f64, cmin: f64| avg_vol[t] > vmin && s60[t] > cmin;
        match id {
            ID | BLUESEA => {
                let d = if id == ID { 1. } else { -1. };
                let near = if d > 0. { c[t] <= 3. * l[t - 259..=t].iter().copied().fold(f64::MAX, f64::min) }
                    else { h[t - 259..=t].iter().copied().fold(f64::MIN, f64::max) <= 2. * c[t] };
                near && extreme(c, t, d) && d * c[t] > d * o[t] && extreme(&obv, t, d)
                    && (t - 20..=t - 6).any(|j| extreme(c, j, d) && c[j + 1..t].iter().all(|&q| d * q <= d * c[j]))
            }
            PULL => liquid(&v20, 1e6, 5.) && s20[t] > s50[t] && s50[t] > s200[t] && s50[t] > s50[t - 10] && s200[t] > s200[t - 20]
                && c[t] < c[t - 5] && c[t - 7] > c[t - 20] && c[t] <= s20[t] && c[t] >= s50[t] && o[t] <= c[t] && k[t] > mean3(&k, t),
            BULLDIV => liquid(&v60, 5e5, 10.) && l[t - 1] < l[t - 20] && l[t - 1] < l[t - 3]
                && hist[t] > hist[t - 15] && cci[t] > cci[t - 15] && r5[t] > r5[t - 15] && s50[t] > s200[t] && o[t] < c[t],
            RELIEF => liquid(&v60, 5e5, 10.) && c[t - 1] > o[t - 1] && c[t] < o[t] && o[t] >= c[t - 1] && c[t] <= o[t - 1]
                && s20[t] < s50[t] && c[t] > 1.15 * c[t - 5],
            BEARDIV => liquid(&v60, 5e5, 10.) && h[t - 1] > h[t - 20] && h[t - 1] > h[t - 3]
                && hist[t] < hist[t - 15] && c[t] / c[t - 12] < c[t - 15] / c[t - 27] && r14[t] < r14[t - 15] && s50[t] < s200[t] && o[t] > c[t],
            GAP => liquid(&v60, 5e5, 10.) && h[t] < l[t - 1] && s20[t] > 1.1 * s50[t],
            _ => false,
        }
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    family_of(id)?;
    if from >= to || to >= x.r.len() || !x.has_volume { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let m = g("months", 63.).round().max(10.) as usize;
    let off = if id == GAP { 0. } else { g("offset", 0.1) / 100. };
    let an = g("atrn", 14.).round().max(2.) as usize;
    let (sx, tx) = (g("stopx", 2.), g("tgtx", 3.));
    let trail = g("trail", 0.) >= 0.5;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|q| q.is_finite() && *q >= 0.).unwrap_or(0.)).collect();
    let sig = signals(id, x, &vol, m);
    // d = +1 long, -1 short. Prices times d, so "higher is better" holds for both.
    let d = if [ID, PULL, BULLDIV].contains(&id) { 1. } else { -1. };
    let up = |i: usize| if d > 0. { h[i] } else { -l[i] };
    let down = |i: usize| if d > 0. { l[i] } else { -h[i] };
    let tr = |i: usize| (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs());
    let mut out = Vec::new();
    let mut t = from.max(260).max(m + 21);
    while t < to {
        if !sig[t] { t += 1; continue; }
        let trigger = (if d > 0. { h[t] } else { l[t] }) * (1. + d * off);
        let buy = d * trigger;
        // Entry day and order kind. The gap order stays until the gap is traded into or a newer gap replaces it.
        let mut e = t + 1;
        let found = loop {
            if id == GAP && o[e] > h[t] { break None; } // opened inside the gap: cancelled
            let open = d * o[e];
            if open > buy { if down(e) <= buy { break Some("limit"); } } else if up(e) >= buy { break Some("stop"); }
            if id != GAP || h[e] > h[t] || sig[e] || e >= to { break None; }
            e += 1;
        };
        let Some(kind) = found else { t = if id == GAP && sig[e] && e > t { e } else { t + 1 }; continue; };
        let atr = (t + 1 - an..=t).map(tr).sum::<f64>() / an as f64;
        if sx * atr > 0.08 * trigger { t += 1; continue; }
        let (mut stop, target) = (buy - sx * atr, buy + tx * atr);
        let mut exit: Option<(usize, f64, &str)> = None;
        let mut k = e;
        while exit.is_none() && k <= to {
            let open = d * o[k];
            if k == e {
                if down(k) <= stop { exit = Some((k, stop, "stop")); }
                else if !trail && up(k) >= target { exit = Some((k, target, "target")); }
            } else if open <= stop { exit = Some((k, open, "stop at open")); }
            else if !trail && open >= target { exit = Some((k, open, "target at open")); }
            else if down(k) <= stop { exit = Some((k, stop, "stop")); }
            else if !trail && up(k) >= target { exit = Some((k, target, "target")); }
            if exit.is_none() { if trail { stop = stop.max(d * c[k] - sx * atr); } k += 1; }
        }
        let (xi, xp, why) = match exit { Some((i, v, why)) => (i, d * v, why), None => (to, c[to], "open") };
        let open = why == "open";
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: trigger, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: t, open, exits: vec![] });
        if open { break; }
        t = xi + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Vec<crate::Row> {
        let mut r = super::super::sctraub::tests::bars(320);
        for (i, b) in r.iter_mut().enumerate() { let c = 100. - 0.001 * i as f64; b.open = c - 0.1; b.high = c + 1.; b.low = c - 1.; b.close = c; b.volume = Some(1.); } // a slow decline: no ties with an old high
        let set = |b: &mut crate::Row, o: f64, h: f64, l: f64, c: f64, v: f64| { b.open = o; b.high = h; b.low = l; b.close = c; b.volume = Some(v); };
        set(&mut r[300], 100., 104., 100., 103., 5000.); // pivot high
        for k in 301..310 { set(&mut r[k], 101., 102., 100.5, 101., 1.); } // nine bars of consolidation
        set(&mut r[310], 101., 106., 101., 105., 9000.); // new closing high, highest OBV, white candle
        set(&mut r[311], 106.2, 107., 105., 106.5, 1000.); // gaps above the buy point 106.106, trades down to it
        set(&mut r[312], 106.5, 114., 106., 113., 1000.); // reaches the 3 x ATR target
        r
    }
    #[test]
    fn carrbs_blue_sky_gap_limit_entry_and_atr_target() {
        let r = setup();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert_eq!((t[0].legs[0].i, t[0].signal_i, t[0].entry_kind), (311, 310, "limit"));
        assert!((t[0].legs[0].px - 106. * 1.001).abs() < 1e-9);
        let atr = (297..=310).map(|i| (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs())).sum::<f64>() / 14.;
        assert_eq!(t[0].reason, "target");
        assert!((t[0].exit_px - (106. * 1.001 + 3. * atr)).abs() < 1e-9);
        // a black candle on the breakout day gives no setup
        let mut r2 = setup(); r2[310].open = 106.; r2[310].close = 105.5; r2[310].high = 107.;
        let x2 = Ctx::new(&r2, &r2, &[]);
        assert!(run(ID, &x2, 0, r2.len() - 1, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn carrbs_runs_and_orders() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        for q in &t { assert!(q.exit_i >= q.legs[0].i && q.dir == 1.); }
    }
    #[test]
    fn carrbs_gap_down_short_waits_and_cancels() {
        let mut r = super::super::sctraub::tests::bars(320);
        for (i, b) in r.iter_mut().enumerate() { let c = if i < 280 { 50. } else { 50. + 2. * (i - 279) as f64 }; b.open = c; b.high = c + 1.; b.low = c - 1.; b.close = c; b.volume = Some(1e6); }
        let set = |b: &mut crate::Row, o: f64, h: f64, l: f64, c: f64| { b.open = o; b.high = h; b.low = l; b.close = c; };
        set(&mut r[310], 108., 108.5, 107., 108.); // gap down under 309's low (109)
        set(&mut r[311], 108., 108.4, 107.5, 108.); // nothing
        set(&mut r[312], 107.5, 107.8, 106.5, 107.); // sold at the gap day's low, 107
        for k in 313..320 { set(&mut r[k], 107., 107.5, 106.8, 107.); }
        let t = run(GAP, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].signal_i, t[0].legs[0].i, t[0].legs[0].px, t[0].dir), (310, 312, 107., -1.), "{t:?}");
        set(&mut r[311], 108., 109., 107.5, 108.); // trades into the gap first
        assert!(run(GAP, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
