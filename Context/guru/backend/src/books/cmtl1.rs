//! The Market Technicians Association, 'CMT Level I: An Introduction to Technical Analysis' (2016), Ch.22 'Point-and-Figure' (Kaufman, 'Trading Techniques', PDF pp.524-536):
//! three-box-reversal point-and-figure chart on daily highs and lows; "Buy when the filled column of Xs, the current upswing, rises above the previous column of Xs by one box. Sell when
//! the filled column of Os, the current downswing, falls below the low of the previous column of Os by one box ... you are always in the market" (p.535-536). Book id `cmtl1`.
//! Lane K3 (catalogue-1214, D041907, TA category 17 Dec 2026). Independent reference authors/conv-1123/K3/cmtl1/cmtl1_ref.py.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cmtl1";
const ID: &str = "cmtl1_pnf_3box";
const AD: &str = "cmtl1_ad_3day";
const SERIES: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
const AD_NOTE: &str = "[UNVERIFIED; 4 counted unstated choices, R4 #770] Optimised by the authors (CMT Level I 2020 reading, printed p.329 = PDF p.341, Figure 14.7): 429.0% against 279.7% buy-and-hold, 8.51% a year, fall over 37%, over '20 years'. Lengths and lines (3 days, 0.92, 1.35) are in the figure legend. Choices, none printed in the text: (1) simple 3-day average (the caption says only 'moving average'); (2) NYSE advances and declines (held from 1965-03-01); (3) the trigger is the cross BACK over the line: buy when the ratio comes back up through 0.92, short when it comes back down through 1.35 (the figure's arrows show it); (4) stop and reverse, no other exit (the arrows on the price alternate). Days missing in the breadth file are never filled: the default run is the longest stretch without a missing day. Fill at the next open; DJI, SPX and NDX start where real opens do.";

const NOTE: &str = "[4 card-specific unstated choices, R4 #339] Printed (PDF pp.525-536): the first box is the close; a column of Xs is extended when the day's high fills a new box and only otherwise is the low tested for a reversal (and the mirror in a column of Os: 'if the trend is up the new high price is tested first; if the trend is down the low price is given preference', p.526); a new column needs the price to fill 3 boxes from the most extreme box of the last column (the extreme box stays blank, so the 4th box counted from it, p.526); the box size is 'initialized to a percentage of the price at the beginning of the test ... centered around 1 percent, so that gold at $1000 would have a box size of $10' (p.534, Table 22.2 tests 0.10 percent to 2.0 percent); buy when the column of Xs rises one box above the previous column of Xs, sell when the column of Os falls one box below the previous column of Os, always in the market (p.535-536). Unstated: (1) the start: the first mark is an X and no position is held until the first signal; (2) the fill: a signal formed on a day is filled at the next day's open (the book charts daily bars and gives no order); (3) one chart move a day: the day that starts a new column does not also extend it; (4) the ladder is anchored at the first close of the run. R4 #496(a): the 1 percent box is taken from the current price as each box forms, so the chart is a geometric ladder (box k holds the prices from c0 x (1.01)^k up to c0 x (1.01)^(k+1), c0 = the first close of the run); the anchor of the ladder at c0 is a counted reading (4); near-twin of kftsm_pf (same author and rule, other edition), not independent evidence; Table 22.2b prints trade counts for the book's futures (2000-2010) that depend on the book's own data and are not reproduced. The book's alternative entries (pullbacks, second reversal, two-box confirmation), 45 degree trendlines, Davis formations and variable box sizes are not part of the basic rule and are not coded. No costs. An O box is filled only when the day's low has reached its price (pp.526-527: the reversal must fill the 3 boxes, 15 points with 5-point boxes; R4 #1051).";

// ---------------------------------------------------------------- lane K1 row sweep (1 Jan 2027): eleven further printed rules
const DJT: &str = "DJ_TRANSPORT";
const DJI: &str = "DJ_INDUSTRIAL";
const COMP: &str = "NASDAQ_COMP";
const VL: &str = "VALUE_LINE_GEOM";
const AD3: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];
pub const GARTLEY: &str = "cmtl1_gartley_60";
const NEELY: &str = "cmtl1_neely_250";
const GAPS: &str = "cmtl1_three_gaps";
pub const DJTA_BAND: &str = "cmtl1_djta_band";
pub const DOW200: &str = "cmtl1_dow_both_200";
pub const THRUST: &str = "cmtl1_thrust_90";
pub const SLOPE: &str = "cmtl1_nasdaq_ma_slope";
const SQUEEZE: &str = "cmtl1_squeeze_alert";
pub const CMF: &str = "cmtl1_cmf_zero";
pub const SWING: &str = "cmtl1_swing_two_of_three";
pub const ROC: &str = "cmtl1_geom_roc26";
pub const SWEEP: [&str; 11] = [GARTLEY, NEELY, GAPS, DJTA_BAND, DOW200, THRUST, SLOPE, SQUEEZE, CMF, SWING, ROC];

struct Card { id: &'static str, name: &'static str, long_only: bool, volume: bool, series: &'static [&'static str], rules: &'static [&'static str], notes: &'static str, printed: &'static str, market: &'static str }
const CARDS: &[Card] = &[
    Card { id: GARTLEY, name: "Gartley breadth: 7-day decline ratio above 60% buys, advance ratio above 60% sells", long_only: false, volume: false, series: AD3,
        rules: &["E|\"whenever the seven-day moving averages of the ratio of advances to declines exceeds 60 percent of the total issues traded, it is likely to be the signal of a turning point\" (p.68)",
            "X|No exit is printed: our reading, stop and reverse at the opposite ratio"],
        notes: "[UNVERIFIED; 3 unstated choices] (1) The decline ratio above 60% of issues traded is the buy and the advance ratio above 60% the sell (a turning point against the broad move). (2) Stop and reverse. (3) Fill at the next open. NYSE advances, declines and unchanged from 1965.",
        printed: "not printed", market: "NYSE" },
    Card { id: NEELY, name: "Neely-Weller-Dittmar genetic rule: long while the normalized price stays above its 250-day average", long_only: true, volume: false, series: &[],
        rules: &["E|\"Take a long position at time t if the minimum of the normalized exchange rate over periods t – 1 and t – 2 is greater than the 250-day moving average.\" (p.139)",
            "X|No exit is printed: our reading, flat while the condition is false"],
        notes: "[UNVERIFIED; 3 unstated choices] (1) Normalized price = close divided by its own 250-day average (as in the 1997 paper; the page does not print it); the 250-day average in the rule is that of the normalized price. (2) Flat when false. (3) Fill at the next open. The book reports it on exchange rates; run here on index and fund closes.",
        printed: "not printed", market: "exchange rates 1981-1995" },
    Card { id: GAPS, name: "Three gaps in five sessions: enter against them, reverse on three gaps the other way", long_only: false, volume: false, series: &[],
        rules: &["E|\"if a stock gaps in one direction three times in five consecutive sessions, a trader may expect some filling action and will make entry in the direction opposite of the gaps\" (p.253)",
            "X|\"If an open position exhibits the same kind of gapping movement in a desired direction, it will be taken as an exit signal\" (p.253)"],
        notes: "[UNVERIFIED; 3 unstated choices] (1) A gap is a session whose whole range is beyond the previous session's range. (2) The exit signal is also the opposite entry, so the position reverses. (3) Fill at the next open.",
        printed: "not printed", market: "stocks" },
    Card { id: DJTA_BAND, name: "S&P 500 short while the Transportation Average is below its 200-day average less 3%, else long", long_only: false, volume: false, series: &[DJT],
        rules: &["E|\"Assume that a moving average with bands set at +3 percent and −3 percent is applied to the DJTA. The rule is to be short the S&P 500 while the DJTA is below the lower band ... and long at all other times.\" (p.593)",
            "X|The position changes with the rule; \"the rule tests assume execution at the opening price on the following day\" (p.597)"],
        notes: "[UNVERIFIED; 2 unstated choices] The book prints this as an example of a restrictive rule. (1) Average length 200 days. (2) Simple average.",
        printed: "not printed", market: "S&P 500" },
    Card { id: DOW200, name: "Dow Industrials long while both Dow averages are above their 200-day averages, out when both are below", long_only: true, volume: false, series: &[DJI, DJT],
        rules: &["E|\"the market has advanced at double-digit rates of gain ... when both the DJIA and DJTA are above their respective 200-day average prices\" (p.630)",
            "X|\"One actually lost money on the DJIA when both were below their smoothed 200-day trend.\" (p.630)"],
        notes: "[UNVERIFIED; 2 unstated choices] (1) While one is above and one below, the position is kept. (2) Fill at the next open. Printed (Figure 25.4, 1900-2014, without dividends): both above +11.27% a year, mixed +2.83%, both below -3.20%.",
        printed: "both above: +11.27% a year", market: "DJIA 1900-2014" },
    Card { id: THRUST, name: "Breadth thrust: above 90% of stocks over their 50-day average, held 253 sessions", long_only: true, volume: false, series: &[super::cmtl2::ABOVE50],
        rules: &["E|\"The indicator gives a buy whenever 90 percent of our database of institutional grade common stocks rises above their 50-day moving average.\" (p.666); chart: \"after falling to at least 75% in between\" (p.667)",
            "X|Figure 26.10 prints the results 10, 21, 42, 63, 84, 126 and 253 days after the signal (p.667): held 253 sessions by default"],
        notes: "[UNVERIFIED; 2 unstated choices] (1) The stock universe is this vault's S&P 500 basket with past members (100 stocks or more), not the author's multi-cap database. (2) Fill at the next open. The holding period is one of the printed columns (a parameter).",
        printed: "17 cases, all up after 253 days, mean 17.2% (p.667)", market: "S&P 500 1967-2014" },
    Card { id: SLOPE, name: "NASDAQ Composite long while its 200-day average is rising (0.5% reversal)", long_only: true, volume: false, series: &[COMP],
        rules: &["E|\"When the moving average rises a specified amount from a low ... an uptrend is in place\" (p.663); Figure 26.7: \"Moving average direction based on reversals of 0.5% or greater\"",
            "X|\"while a decline of a specified amount from a peak indicates a downtrend\" (p.663)"],
        notes: "[UNVERIFIED; 1 unstated choice] Fill at the next open. Printed (Figure 26.7, 1972-2014): +13.4% a year while rising, -1.7% while falling.",
        printed: "+13.4% a year while rising", market: "NASDAQ Composite" },
    Card { id: SQUEEZE, name: "Candle squeeze alert: long candle, two shrinking bodies inside it, trade against it for 3 sessions", long_only: false, volume: false, series: &[],
        rules: &["E|\"This involves a long candle session followed by two sessions each smaller on both the opening and closing (they are squeezed within the range of the first session). A bear squeeze alert starts out with a white session, but it predicts a coming price decline.\" (p.206)",
            "X|No exit is printed"],
        notes: "[UNVERIFIED; 4 unstated choices] (1) Long candle: body above the average body of the 10 sessions before it; each later body lies strictly inside the one before. (2) No confirmation signal is required (the page asks for one without naming it). (3) Held 3 sessions. (4) Fill at the next open. The bull alert (black first candle) is the mirror.",
        printed: "not printed", market: "stocks" },
    Card { id: CMF, name: "Chaikin money flow (20) crossing zero, stop and reverse", long_only: false, volume: true, series: &[],
        rules: &["E|\"The indicator changes any time it crosses the zero line, demonstrating that the pressure from buyers has switched to pressure by sellers, or vice versa.\" (p.242)",
            "X|The opposite crossing reverses the position"],
        notes: "[UNVERIFIED; 1 unstated choice] Fill at the next open. The sum of money-flow volume is divided by the sum of volume (the page's fourth step is garbled; its stated range of -1 to 1 needs this).",
        printed: "not printed", market: "stocks" },
    Card { id: SWING, name: "Swing reversal: 3-session trend, then two of narrow-range, reversal and volume-spike day", long_only: false, volume: true, series: &[],
        rules: &["E|\"An uptrend is made up of consecutive higher high prices and higher lows ... When any two of the three popular signals occur in the same session, reversal is very likely.\" (p.310)",
            "X|\"positions for periods usually not exceeding three to five sessions\" (p.310): held 3 sessions by default"],
        notes: "[UNVERIFIED; 3 unstated choices] (1) Narrow-range (near-doji) day: body at most 10% of the range. (2) Volume spike: more than twice the average volume of the 10 sessions before. (3) Fill at the next open. The trend is three sessions in a row, before the signal session, each with a higher high and higher low (mirror for a downtrend); a reversal session closes against it.",
        printed: "not printed", market: "stocks" },
    Card { id: ROC, name: "26-week rate of change of the Value Line Geometric Index: S&P 500 long or cash at two brackets", long_only: true, volume: false, series: &[VL],
        rules: &["E|\"Signals Generated When Rate of Change: Rises Above Lower Bracket = Buy\" (Figure 26.12, p.670)",
            "X|\"Falls Below Upper Bracket = Sell\"; S = switch into commercial paper (Figure 26.12, p.670)"],
        notes: "[UNVERIFIED; 4 unstated choices; declared adaptation] (1) Lower bracket 1, (2) upper bracket 12, both read from the chart. (3) Two-week front-weighted average = (2 x this week + last week) / 3. (4) Weekly signal, fill at the next open. The author uses a multi-cap geometric total-return index; here the Value Line Geometric price index. Cash earns nothing.",
        printed: "91% profitable, 10.6% a year against 6.6% buy and hold (p.670)", market: "S&P 500 1966-2014" },
];

fn sweep_catalogue() -> impl Iterator<Item = StrategyDef> {
    CARDS.iter().map(|c| StrategyDef { id: c.id, name: c.name, group: "CMT · Level I rules", session: 0, dir: if c.long_only { "Long" } else { "Long/Short" }, status: Status::Live,
        needs_volume: c.volume, needs_vix: false, needs_series: c.series, book: BOOK, rules: c.rules, notes: c.notes, claim: claim("not printed", "n/a", c.printed, "days to months", c.market) })
}
/// (key, label, default, min, max, step)
fn sweep_params(id: &str) -> Vec<(&'static str, &'static str, f64, f64, f64, f64)> { match id {
    GARTLEY => vec![("days", "Days averaged (printed 7)", 7., 1., 30., 1.), ("level", "Share of issues traded, percent (printed 60)", 60., 40., 90., 1.)],
    NEELY => vec![("len", "Average length (printed 250)", 250., 20., 400., 10.)],
    GAPS => vec![("gaps", "Gaps needed (printed 3)", 3., 1., 5., 1.), ("window", "Sessions (printed 5)", 5., 2., 20., 1.)],
    DJTA_BAND => vec![("len", "Average length", 200., 10., 400., 10.), ("band", "Band, percent (printed 3)", 3., 0., 15., 0.5)],
    DOW200 => vec![("len", "Average length (printed 200)", 200., 20., 400., 10.)],
    THRUST => vec![("level", "Thrust level, percent (printed 90)", 90., 50., 99., 1.), ("reset", "Fall needed before a new thrust, percent (printed 75)", 75., 10., 90., 1.), ("hold", "Sessions held (printed 10 to 253)", 253., 1., 504., 1.)],
    SLOPE => vec![("len", "Average length (printed 200)", 200., 20., 400., 10.), ("rev", "Reversal, percent (printed 0.5)", 0.5, 0.1, 10., 0.1)],
    SQUEEZE => vec![("hold", "Sessions held", 3., 1., 20., 1.), ("body", "Sessions in the average body", 10., 2., 50., 1.)],
    CMF => vec![("len", "Sessions (printed 20)", 20., 2., 100., 1.)],
    SWING => vec![("hold", "Sessions held (printed 3 to 5)", 3., 1., 10., 1.), ("body", "Narrow-range body, share of range", 0.1, 0.01, 0.5, 0.01), ("spike", "Volume spike, times average", 2., 1.1, 5., 0.1)],
    ROC => vec![("weeks", "Rate-of-change weeks (printed 26)", 26., 4., 104., 1.), ("lower", "Lower bracket (chart)", 1., -20., 20., 0.5), ("upper", "Upper bracket (chart)", 12., 0., 40., 0.5)],
    _ => vec![],
} }

fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| if i + 1 >= n { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect() }

/// A timed position: a signal starts it while flat, it lasts `hold` sessions.
fn timed(sig: &[i8], hold: usize) -> Vec<i8> {
    let (mut dir, mut left) = (0, 0);
    sig.iter().map(|&s| {
        if left > 0 { left -= 1; }
        if left == 0 { dir = s; if s != 0 { left = hold; } }
        dir
    }).collect()
}

/// A position kept until the next signal.
fn latch(sig: impl Iterator<Item = i8>) -> Vec<i8> { sig.scan(0, |s, v| { if v != 0 { *s = v; } Some(*s) }).collect() }

/// 2408: the direction of an average, turned by a reversal of `rev` (a fraction) from its low or peak.
fn slope_state(ma: &[f64], rev: f64) -> Vec<i8> {
    let (mut state, mut lo, mut hi) = (0i8, f64::INFINITY, f64::NEG_INFINITY);
    ma.iter().map(|&m| {
        if m.is_finite() {
            lo = lo.min(m); hi = hi.max(m);
            if state != 1 && m >= lo * (1.0 + rev) { state = 1; hi = m; }
            else if state != 0 - 1 && m <= hi * (1.0 - rev) { state = -1; lo = m; }
        }
        (state == 1) as i8
    }).collect()
}

/// 2466: weekly closes of `v`, their rate of change, the front-weighted average and the two brackets. The state is set on
/// the last row of a week (the next row is in another week, or there is none and it is a Friday).
fn roc_state(dates: &[String], v: &[f64], weeks: usize, lower: f64, upper: f64) -> Vec<i8> {
    let week = |d: &str| (crate::day_number(d) + 3).div_euclid(7);
    let (mut closes, mut roc, mut avg, mut state) = (vec![], vec![], f64::NAN, 0i8);
    (0..v.len()).map(|i| {
        let ends = match dates.get(i + 1) { Some(n) => week(n) != week(&dates[i]), None => (crate::day_number(&dates[i]) + 3).rem_euclid(7) == 4 };
        if ends && v[i].is_finite() {
            closes.push(v[i]);
            if closes.len() > weeks {
                roc.push(100.0 * (v[i] / closes[closes.len() - 1 - weeks] - 1.0));
                if roc.len() >= 2 {
                    let a = (2.0 * roc[roc.len() - 1] + roc[roc.len() - 2]) / 3.0;
                    if avg <= lower && a > lower { state = 1; }
                    if avg >= upper && a < upper { state = 0; }
                    avg = a;
                }
            }
        }
        state
    }).collect()
}

/// The wanted position at each bar's close, over `past` history rows and then the bars; `end` = the last bar with data.
fn sweep_target(id: &str, x: &Ctx, to: usize, p: &Params) -> Option<(usize, Vec<i8>, usize)> {
    let card = CARDS.iter().find(|c| c.id == id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| sweep_params(id).iter().find(|d| d.0 == k).map_or(0.0, |d| d.2));
    let n = |k: &str| g(k).round().max(1.) as usize;
    if !card.series.is_empty() {
        let (past, cols) = super::history(x, card.series)?;
        let end = (0..=to).rev().find(|&i| cols.iter().all(|c| c[past + i].is_finite()))?;
        let refs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let dates = super::history_dates(x, card.series[0]);
        let tgt = match id {
            GARTLEY => { let (len, level) = (n("days"), g("level") / 100.0);
                super::own_rows(&refs, 0, |c| {
                    let share = |k: usize| sma(&(0..c[0].len()).map(|i| c[k][i] / (c[0][i] + c[1][i] + c[2][i])).collect::<Vec<_>>(), len);
                    let (adv, dec) = (share(0), share(1));
                    latch((0..adv.len()).map(|i| if dec[i] > level { 1 } else if adv[i] > level { -1 } else { 0 }))
                }) }
            DJTA_BAND => { let (len, band) = (n("len"), g("band") / 100.0);
                super::own_rows(&refs, 0, |c| c[0].iter().zip(sma(&c[0], len)).map(|(v, m)| if !m.is_finite() { 0 } else if *v < m * (1.0 - band) { -1 } else { 1 }).collect()) }
            DOW200 => { let len = n("len");
                super::own_rows(&refs, 0, |c| {
                    let (a, b) = (sma(&c[0], len), sma(&c[1], len));
                    let sig = latch((0..a.len()).map(|i| if c[0][i] > a[i] && c[1][i] > b[i] { 1 } else if c[0][i] < a[i] && c[1][i] < b[i] { -1 } else { 0 }));
                    sig.into_iter().map(|s| s.max(0)).collect()
                }) }
            THRUST => { let (level, reset, hold) = (g("level"), g("reset"), n("hold"));
                super::own_rows(&refs, 0, |c| {
                    let mut armed = false;
                    let sig: Vec<i8> = c[0].iter().map(|&v| { if v <= reset { armed = true; } let s = armed && v > level; if s { armed = false; } s as i8 }).collect();
                    timed(&sig, hold)
                }) }
            SLOPE => { let (len, rev) = (n("len"), g("rev") / 100.0); super::own_rows(&refs, 0, |c| slope_state(&sma(&c[0], len), rev)) }
            _ => roc_state(&dates, &cols[0], n("weeks"), g("lower"), g("upper")),
        };
        return Some((past, tgt, end));
    }
    let r = x.r;
    let len = to + 1;
    let tgt = match id {
        NEELY => {
            let l = n("len");
            let m = sma(&x.c[..len], l);
            let norm: Vec<f64> = (0..len).map(|i| x.c[i] / m[i]).collect();
            let first = (l - 1).min(len);
            let mut of_norm = vec![f64::NAN; first];
            of_norm.extend(sma(&norm[first..], l));
            (0..len).map(|i| (i >= 2 && norm[i - 1].min(norm[i - 2]) > of_norm[i]) as i8).collect()
        }
        GAPS => {
            let (need, w) = (n("gaps"), n("window"));
            let up: Vec<bool> = (0..len).map(|i| i > 0 && x.l[i] > x.h[i - 1]).collect();
            let down: Vec<bool> = (0..len).map(|i| i > 0 && x.h[i] < x.l[i - 1]).collect();
            latch((0..len).map(|i| {
                let count = |v: &[bool]| v[(i + 1).saturating_sub(w)..=i].iter().filter(|g| **g).count();
                if up[i] && count(&up) >= need { -1 } else if down[i] && count(&down) >= need { 1 } else { 0 }
            }))
        }
        SQUEEZE => {
            let l = n("body");
            let body = |i: usize| (x.c[i] - x.o[i]).abs();
            let top = |i: usize| x.c[i].max(x.o[i]);
            let bot = |i: usize| x.c[i].min(x.o[i]);
            let sig: Vec<i8> = (0..len).map(|i| {
                if i < l + 2 { return 0; }
                let a = i - 2;
                let long = body(a) > (a - l..a).map(body).sum::<f64>() / l as f64;
                let inside = (a + 1..=i).all(|k| top(k) < top(k - 1) && bot(k) > bot(k - 1));
                if !long || !inside { 0 } else if x.c[a] > x.o[a] { -1 } else { 1 }
            }).collect();
            timed(&sig, n("hold"))
        }
        CMF => {
            let l = n("len");
            let vol: Vec<f64> = r[..len].iter().map(|b| b.volume.unwrap_or(0.0) as f64).collect();
            let flow: Vec<f64> = (0..len).map(|i| if x.h[i] > x.l[i] { ((x.c[i] - x.l[i]) - (x.h[i] - x.c[i])) / (x.h[i] - x.l[i]) * vol[i] } else { 0.0 }).collect();
            latch((0..len).map(|i| {
                if i + 1 < l || vol[i + 1 - l..=i].iter().any(|v| *v <= 0.0) { return 0; }
                let s: f64 = flow[i + 1 - l..=i].iter().sum();
                if s > 0.0 { 1 } else if s < 0.0 { -1 } else { 0 }
            }))
        }
        _ => {
            let (body, spike) = (g("body"), g("spike"));
            let vol: Vec<f64> = r[..len].iter().map(|b| b.volume.unwrap_or(0.0) as f64).collect();
            let sig: Vec<i8> = (0..len).map(|i| {
                if i < 10 || vol[i - 10..=i].iter().any(|v| *v <= 0.0) { return 0; }
                let run = |d: f64| (i - 3..i).all(|k| d * (x.h[k] - x.h[k - 1]) > 0.0 && d * (x.l[k] - x.l[k - 1]) > 0.0);
                let trend = if run(1.0) { 1.0 } else if run(-1.0) { -1.0 } else { return 0 };
                let narrow = (x.c[i] - x.o[i]).abs() <= body * (x.h[i] - x.l[i]);
                let turned = trend * (x.c[i] - x.c[i - 1]) < 0.0;
                let loud = vol[i] > spike * vol[i - 10..i].iter().sum::<f64>() / 10.0;
                if (narrow as u8 + turned as u8 + loud as u8) >= 2 { -trend as i8 } else { 0 }
            }).collect();
            timed(&sig, n("hold"))
        }
    };
    Some((0, tgt, to))
}

/// Every change of the wanted position fills at the next open; a position already wanted before the first bar is not entered.
fn follow(x: &Ctx, past: usize, tgt: &[i8], from: usize, end: usize, to: usize) -> Vec<Trade> {
    let mut out = Vec::new();
    let mut held: Option<(usize, f64, usize)> = None; // fill bar, direction, signal bar
    let trade = |(e, dir, s): (usize, f64, usize), j: usize, px: f64, open: bool, reason: &str|
        Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: j, exit_px: px, reason: reason.into(), entry_kind: "open", signal_i: s, open, exits: vec![] };
    for i in from.saturating_sub(1)..end {
        let k = past + i;
        if k == 0 || tgt[k] == tgt[k - 1] { continue; }
        if let Some(h) = held.take() { out.push(trade(h, i + 1, x.o[i + 1], false, "signal")); }
        if tgt[k] != 0 { held = Some((i + 1, tgt[k] as f64, i)); }
    }
    if let Some(h) = held { out.push(trade(h, end, x.c[end], end == to, if end == to { "open" } else { "the signal series ends" })); }
    out
}

pub fn catalogue() -> Vec<StrategyDef> {
    let mut all = vec![StrategyDef { id: ID, name: "Point-and-figure 3-box reversal, always in (CMT Level I, Kaufman)", group: "CMT · Level I Point-and-figure", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"The traditional point-and-figure method calls for the use of a 3-box reversal, that is, the price must reverse direction by an amount that fills 3 boxes from the most extreme box of the last column before a new column can begin.\" (p.526)",
            "F|\"if the trend is up (represented by a column of Xs), the new high price is tested first; if the trend is down, the low price is given preference\" (p.526)",
            "F|Box size \"initialized to a percentage of the price at the beginning of the test ... centered around 1%\" (p.534)",
            "E|\"Buy when the filled column of Xs, the current upswing, rises above the previous column of Xs by one box.\" (p.536)",
            "E|\"Sell when the filled column of Os, the current downswing, falls below the low of the previous column of Os by one box.\" (p.536)",
            "X|\"Using the basic rules, you are always in the market, reversing from long to short and from short to long\" (p.536)"],
        notes: NOTE, claim: claim("not printed for this rule", "n/a", "Table 22.2: net profits per box size (futures 2000-2010, images)", "days to months", "futures, 2000-2010") },
    StrategyDef { id: AD, name: "3-day NYSE average advances / average declines: buy back above 0.92, short back below 1.35", group: "CMT · Level I Breadth", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|\"We constructed an average of all the advances and an average of all the declines and then divided the advance average by the decline average.\" (printed p.329, PDF p.341)",
            "E|\"Two signal lines were established for buys and short sales.\" (printed p.329, PDF p.341); Figure 14.7: 3 days, buy trigger 0.92, short sale trigger 1.35 (crossing back over the line is our reading of its arrows)",
            "X|Our reading, no exit is printed: stop and reverse at the other line"],
        notes: AD_NOTE, claim: claim("not printed", "n/a", "429.0% total, 8.51% a year, fall over 37% (20 years)", "days", "S&P 500") }];
    all.extend(sweep_catalogue());
    all
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("cmtl1_pnf_3box", "Point-and-figure 3-box reversal", "box size percent of the current price")),
    AD => Some((AD, "Advance / decline average ratio", "3 days, lines 0.92 and 1.35")),
    _ => CARDS.iter().find(|c| c.id == id).map(|c| (c.id, c.name, "printed values")),
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == AD { return Some(vec![p("days", "Days averaged (printed 3)", 3., 1., 20., 1.), p("buy", "Buy line (printed 0.92)", 0.92, 0.5, 1.5, 0.01), p("short", "Short sale line (printed 1.35)", 1.35, 1., 3., 0.01)]); }
    if SWEEP.contains(&id) { return Some(sweep_params(id).into_iter().map(|d| p(d.0, d.1, d.2, d.3, d.4, d.5)).collect()); }
    if id != ID { return None; }
    Some(vec![p("pct", "Box size, percent of the current price (printed: around 1)", 1., 0.1, 5., 0.05), p("rev", "Reversal boxes (printed 3)", 3., 1., 6., 1.)])
}

/// R4 #496(a): the geometric box ladder, box k holds the prices from c0 x (1 + pct/100)^k up to c0 x (1 + pct/100)^(k+1)
fn box_index(v: f64, c0: f64, pct: f64) -> i64 { ((v / c0).ln() / (1.0 + pct / 100.0).ln()).floor() as i64 }
/// Box of a low: an O box counts only when the low has reached its price (p.526-527: the reversal must fill the 3 boxes, 15 points at a 5-point box).
fn box_index_low(v: f64, c0: f64, pct: f64) -> i64 { ((v / c0).ln() / (1.0 + pct / 100.0).ln() - 1e-9).ceil() as i64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !(id == ID || id == AD || SWEEP.contains(&id)) || from >= to || to >= x.r.len() { return None; }
    if SWEEP.contains(&id) { let (past, tgt, end) = sweep_target(id, x, to, p)?; return Some(follow(x, past, &tgt, from, end, to)); }
    if id == AD { return ad(x, from, to, p); }
    let pct = p.get("pct").copied().unwrap_or(1.0).max(0.01);
    let rev = p.get("rev").copied().unwrap_or(3.0).round().max(1.0) as i64;
    // R4 #496(a): the box is a percentage of the CURRENT price as each box forms, i.e. a geometric ladder anchored at the first close of the run (box k holds the prices from c0 (1+p)^k up to c0 (1+p)^(k+1))
    let c0 = x.c[from];
    let bi = |v: f64| box_index(v, c0, pct);
    // column state: dir 1 = column of Xs (top = highest X box, bot = lowest), -1 = column of Os
    let (mut dir, mut top, mut bot) = (1i8, bi(x.c[from]), bi(x.c[from]));
    let (mut last_x_top, mut last_o_bot): (Option<i64>, Option<i64>) = (None, None);
    let mut pos = 0i8;
    let mut want: Vec<(usize, i8)> = Vec::new(); // (signal bar, direction)
    for i in from + 1..=to {
        let (hb, lb) = (bi(x.h[i]), box_index_low(x.l[i], c0, pct));
        let mut sig = 0i8;
        if dir == 1 {
            if hb > top { top = hb; if last_x_top.is_some_and(|t| top > t) { sig = 1; } }
            else if lb <= top - rev {
                last_x_top = Some(top); dir = -1; bot = lb; top -= 1;
                if last_o_bot.is_some_and(|b| bot < b) { sig = -1; }
            }
        } else if lb < bot {
            bot = lb; if last_o_bot.is_some_and(|b| bot < b) { sig = -1; }
        } else if hb >= bot + rev {
            last_o_bot = Some(bot); dir = 1; top = hb; bot += 1;
            if last_x_top.is_some_and(|t| top > t) { sig = 1; }
        }
        if sig != 0 && sig != pos { pos = sig; want.push((i, sig)); }
    }
    let mut out = Vec::new();
    let mut cur: Option<(usize, i8, usize)> = None; // fill bar, dir, signal bar
    for &(s, d) in &want {
        let f = s + 1;
        if f > to { break; }
        if let Some((e, cd, sg)) = cur.take() {
            out.push(Trade { dir: cd as f64, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: f, exit_px: x.o[f], reason: if cd > 0 { "sell signal: column of Os below the previous O column".into() } else { "buy signal: column of Xs above the previous X column".into() }, entry_kind: "open", signal_i: sg, open: false, exits: vec![] });
        }
        cur = Some((f, d, s));
    }
    if let Some((e, cd, sg)) = cur { out.push(Trade { dir: cd as f64, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}

fn ad(x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let (past, cols) = super::history(x, &[SERIES[0], SERIES[1]])?; // R4 #933
    let (a, d) = (&cols[0][..], &cols[1][..]);
    let g = |k: &str, def: f64| p.get(k).copied().unwrap_or(def);
    let (n, buy, short) = (g("days", 3.).round().max(1.) as usize, g("buy", 0.92), g("short", 1.35));
    // the run ends with the breadth file
    let end = (0..=to).rev().find(|&i| a[past + i].is_finite() && d[past + i].is_finite())?;
    let ratio = |i: usize| a[i + 1 - n..=i].iter().sum::<f64>() / d[i + 1 - n..=i].iter().sum::<f64>();
    let trade = |(e, dir): (usize, f64), signal_i: usize, j: usize, px: f64, open: bool, reason: &str|
        Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: j, exit_px: px, reason: reason.into(), entry_kind: "open", signal_i, open, exits: vec![] };
    let mut out = Vec::new();
    let mut held: Option<(usize, f64)> = None; // fill bar, direction
    let signal = |k: usize| { let (prev, now) = (ratio(k - 1), ratio(k)); if prev <= buy && now > buy { Some(1.0) } else if prev >= short && now < short { Some(-1.0) } else { None } };
    let start = n.saturating_sub(past).max(from.saturating_sub(1));
    let standing = (n..past + start).filter_map(signal).last(); // R4 #926 / #930: the line crossed last before the walk is not entered again
    for i in start..end {
        let Some(dir) = signal(past + i) else { continue };
        if held.map_or(standing, |h| Some(h.1)) == Some(dir) { continue; }
        if let Some(h) = held { out.push(trade(h, i, i + 1, x.o[i + 1], false, "opposite line")); }
        held = Some((i + 1, dir));
    }
    if let Some(h) = held { out.push(trade(h, end, end, x.c[end], end == to, if end == to { "open" } else { "the breadth file ends" })); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_box_ladder_is_geometric_in_the_current_price() {
        // R4 #496(a): box k holds c0 x 1.01^k up to c0 x 1.01^(k+1); c0 = 100: 100.99 is box 0, 101.01 box 1, 110.45 box 9, 110.47 box 10, 90.5 box -11 (0.905 = 1.01^-10.03)
        let bi = |v: f64| box_index(v, 100.0, 1.0);
        assert_eq!((bi(100.0), bi(100.99), bi(101.01), bi(110.47), bi(110.45), bi(90.5)), (0, 0, 1, 10, 9, -11));
        // lows: 100.99 has not come down to box 0's price (100), 90.5 not to box -11's
        assert_eq!((box_index_low(100.0, 100.0, 1.0), box_index_low(100.99, 100.0, 1.0), box_index_low(90.5, 100.0, 1.0)), (0, 1, -10));
    }
    #[test]
    fn ad_ratio_buys_back_above_the_low_line_and_shorts_back_below_the_high_line() {
        let r: Vec<Row> = (0..12).map(|i| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: 100. + i as f64, high: 120., low: 90., close: 101., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // one-day ratio (days=1): under 0.92, back above on bar 3, above 1.35 on bar 6, back below on bar 8
        x.extra.insert(SERIES[0].into(), vec![1., 0.5, 0.5, 1., 1., 1., 2., 2., 1., 1., 1., 1.]);
        x.extra.insert(SERIES[1].into(), vec![1.; 12]);
        let mut p = Params::new(); p.insert("days".into(), 1.0);
        let t = run(AD, &x, 0, 11, &p).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir, z.signal_i, z.legs[0].i)).collect::<Vec<_>>(), vec![(1., 8, 4), (-1., 11, 9)]);
    }
    #[test]
    fn the_sweep_helpers_hold_and_turn_as_declared() {
        assert_eq!(timed(&[0, 1, 0, -1, 0, -1], 3), vec![0, 1, 1, 1, 0, -1]);
        assert_eq!(latch([0, 1, 0, -1, 0].into_iter()), vec![0, 1, 1, -1, -1]);
        // rising needs 0.5% off the low, falling 0.5% off the peak
        assert_eq!(slope_state(&[100., 100.4, 100.6, 102., 101.6, 101.4], 0.005), vec![0, 0, 1, 1, 1, 0]);
        assert_eq!(CARDS.iter().map(|c| c.id).collect::<Vec<_>>(), SWEEP.to_vec());
    }
    #[test]
    fn a_change_of_the_wanted_position_fills_at_the_next_open() {
        let r: Vec<Row> = (0..6).map(|i| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: 10. + i as f64, high: 20., low: 5., close: 12., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        // the state standing before bar 2 is not entered
        let t = follow(&x, 0, &[1, 1, 1, -1, -1, 0], 2, 5, 5);
        assert_eq!(t.iter().map(|z| (z.dir, z.signal_i, z.legs[0].i, z.open)).collect::<Vec<_>>(), vec![(-1., 3, 4, true)]);
    }
    #[test]
    fn rising_then_falling_series_reverses_once_and_always_in() {
        let mut r = vec![]; let mut v = 100.0f64;
        for i in 0..1200 { v += match (i / 100) % 4 { 0 => 0.6, 1 => -0.5, 2 => 0.9, _ => -1.0 }; r.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + (i / 28) % 12, 1 + i % 28), open: v - 0.1, high: v + 0.4, low: v - 0.4, close: v, volume: None }); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 1199, &Params::new()).unwrap();
        assert!(t.len() >= 2 && t.windows(2).all(|w| w[0].dir != w[1].dir && w[1].legs[0].i == w[0].exit_i));
        assert!(run("x", &x, 0, 1199, &Params::new()).is_none());
    }
}
