//! Mark Leibovit, "The Trader's Book of Volume" (2011), Ch.11 Trend Identification Volume Overlay (pdf pp.424-426, A/D defined
//! in Ch.9 pdf pp.250-251): the weekly Accumulation/Distribution line and price both against their 40-week averages.
//! Book id `ltbvo`. Lane K3 (catalogue row D042201, lead 19 Dec 2026, audit-found rule). The "A/D line" of the book is the
//! volume-weighted close-location line, not the NYSE advance/decline line.
//! Lane K5 (31 Dec 2026): the indicator setups of Ch.7-10 (catalogue rows 5640-5696) and the Klinger option (row 5627).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use super::atm03::ema;

pub const REVIEWED: &[&str] = &["ltbvo_ad_price_40w", "ltbvo_ad_eom_weekly", "ltbvo_cvi_50", "ltbvo_udvol5", "ltbvo_udvol10", "ltbvo_udvol_sma20", "ltbvo_ii_willr", "ltbvo_nvi_255", "ltbvo_nvi_9_255", "ltbvo_obv_stoch", "ltbvo_vpt_stoch", "ltbvo_chaikin_trend", "ltbvo_cmf_rsi", "ltbvo_macd_eom", "ltbvo_vpt_force", "ltbvo_macd_klinger", "ltbvo_mfi14", "ltbvo_vpt_mfi", "ltbvo_vao_willr"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Weekly bars built from the daily rows (high, low, close of the last day, volume summed). Accumulation/Distribution as the book defines it in Ch.9: close location value = ((close - low) - (high - close)) / (high - low) of the weekly bar (zero when the bar has no range), A/D line = the previous A/D value + CLV x the week's volume, started at zero on the first week of data. Both the A/D line and the weekly close are compared with their own 40-week simple average (the book: 'a 40-week SMA as an equivalent to a 200-day SMA'). Long (only, when flat) at the close of the week in which the A/D line and the close are both above their 40-week averages after the week before did not have both above; flat at the close of the week in which both are below ('reduce risk when both the A/D crosses and price closes below'). A week with one above and one below leaves the position as it was. Fills at the open of the first trading day after the signal week (option: the week's last close). Counted unstated choices (R4 #339): (1) the book's 'reduce risk' is a full exit and its 'increase risk' a full long position, long only; (2) a mixed week holds the prior state; (3) the fill at the next open; (4) the A/D line starts at zero on the first week of the data. The book shows the S&P 500 (Charts 11.1-11.2, 2008-2009) with no trade list or result, so there is nothing to compare; it needs volume, so it runs only on instruments whose data holds daily volume: US ETFs and stocks (an index series without volume gets no run). Option klinger (off by default, pdf p.426): also long while the weekly Klinger Oscillator (34,55) is above zero, at the same full size. A day whose volume is missing adds 0 to its week's volume (data-gap handling, so one gap does not end every later signal).";

struct Spec { id: &'static str, name: &'static str, ch: &'static str, both: bool, nyse: bool, opts: &'static [(&'static str, &'static str, f64, f64, f64)], rules: &'static [&'static str], note: &'static str }
const UDVOL: &[&str] = &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
macro_rules! shared { () => { "[Shared readings] 'Trends higher' = the last two confirmed swing lows rise; 'trends lower' = the last two confirmed swing highs fall (a swing point is the extreme of the set number of bars on each side and is known only that many bars later). Signals are read at the close and filled at the next open (option: that close). A day with no volume adds nothing; no indicator value exists before the first day with volume." } }
const SPECS: &[Spec] = &[
    Spec { id: r##"ltbvo_ad_eom_weekly"##, name: r##"Leibovit: weekly A/D uptrend and 21-week Ease of Movement crossing zero"##, ch: r##"The Trader's Book of Volume (Ch.7)"##, both: false, nyse: false, opts: &[(r##"smooth"##, r##"Ease of Movement average, weeks (21)"##, 21., 2., 60.), (r##"swing"##, r##"Swing width, weeks"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the weekly Ease of Movement crosses above zero while the weekly A/D line trends higher (pdf p.154)"##, r##"X|Cash when the Ease of Movement crosses below zero"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the fill at the next open; (3) the 21-period average is taken from the later Ease of Movement chapter.]"##) },
    Spec { id: r##"ltbvo_cvi_50"##, name: r##"Leibovit: NYSE Cumulative Volume Index against its 50-day SMA"##, ch: r##"The Trader's Book of Volume (Ch.8)"##, both: true, nyse: true, opts: &[(r##"ma"##, r##"Average, days (50)"##, 50., 5., 300.)],
        rules: &[r##"E|Buy when the CVI crosses above its 50-day SMA (pdf p.192)"##, r##"X|Sell when it crosses below"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the sell signal also opens a short; (2) the fill at the next open.] NYSE up and down volume is held 1965 to February 2020."##) },
    Spec { id: r##"ltbvo_udvol5"##, name: r##"Leibovit: 5-day up/down volume oscillator crossing zero with the trend"##, ch: r##"The Trader's Book of Volume (Ch.8)"##, both: true, nyse: true, opts: &[(r##"n"##, r##"Days summed (5)"##, 5., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the 5-day sum of NYSE up volume minus down volume crosses above zero in an uptrend (pdf p.204)"##, r##"X|Sell short when it crosses below zero in a downtrend"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side) read on the close as the larger trend; (2) the exit is the opposite signal; (3) the fill at the next open.] NYSE up and down volume is held 1965 to February 2020."##) },
    Spec { id: r##"ltbvo_udvol10"##, name: r##"Leibovit: 10-day up/down volume oscillator crossing zero with the trend"##, ch: r##"The Trader's Book of Volume (Ch.8)"##, both: true, nyse: true, opts: &[(r##"n"##, r##"Days summed (10)"##, 10., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the 10-day sum of NYSE up volume minus down volume crosses above zero in an uptrend (pdf p.223)"##, r##"X|Sell short when it crosses below zero in a downtrend"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side) read on the close as the larger trend; (2) the exit is the opposite signal; (3) the fill at the next open.] NYSE up and down volume is held 1965 to February 2020."##) },
    Spec { id: r##"ltbvo_udvol_sma20"##, name: r##"Leibovit: 20-day average of the up-minus-down volume oscillator crossing zero"##, ch: r##"The Trader's Book of Volume (Ch.8)"##, both: true, nyse: true, opts: &[(r##"n"##, r##"Average, days (20)"##, 20., 2., 100.)],
        rules: &[r##"E|Buy when the 20-day SMA of NYSE up volume minus down volume crosses above zero (pdf p.237)"##, r##"X|Sell when it crosses below zero"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) NYSE volume (the book allows NYSE or Nasdaq; its chart is the Nasdaq); (2) the sell signal also opens a short; (3) the fill at the next open.] NYSE up and down volume is held 1965 to February 2020."##) },
    Spec { id: r##"ltbvo_ii_willr"##, name: r##"Leibovit: rising Intraday Intensity with a Williams %R(10) pullback"##, ch: r##"The Trader's Book of Volume (Ch.9)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"Williams %R length (10)"##, 10., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when Williams %R(10) leaves the oversold zone (the 80 line) while Intraday Intensity trends higher (pdf p.269)"##, r##"X|Sell short when it leaves the overbought zone (the 20 line) while Intraday Intensity trends lower"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the exit is the opposite signal; (3) the fill at the next open; (4) 10 periods as the text says (the chart is labelled 18).]"##) },
    Spec { id: r##"ltbvo_nvi_255"##, name: r##"Leibovit: Negative Volume Index above its 255-day average"##, ch: r##"The Trader's Book of Volume (Ch.9)"##, both: false, nyse: false, opts: &[(r##"ma"##, r##"Average, days (255)"##, 255., 20., 300.), (r##"ema"##, r##"1 = exponential average"##, 0., 0., 1.)],
        rules: &[r##"E|Buy when the NVI crosses above its 255-day average (pdf p.282)"##, r##"X|Out when it crosses below"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) a simple average (the text says one-year moving average); (2) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_nvi_9_255"##, name: r##"Leibovit: 9-day and 255-day EMA cross of the Negative Volume Index"##, ch: r##"The Trader's Book of Volume (Ch.9)"##, both: true, nyse: false, opts: &[(r##"fast"##, r##"Fast EMA, days (9)"##, 9., 2., 60.), (r##"slow"##, r##"Slow EMA, days (255)"##, 255., 20., 300.)],
        rules: &[r##"E|Buy when the 9-day EMA of the NVI crosses above its 255-day EMA (pdf p.283)"##, r##"X|Sell when it crosses below"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the sell signal also opens a short; (2) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_obv_stoch"##, name: r##"Leibovit: rising On-Balance Volume with a slow stochastic(10) pullback"##, ch: r##"The Trader's Book of Volume (Ch.9)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"Stochastic length (10)"##, 10., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the slow stochastic(10,3,3) crosses above 20 while OBV makes higher lows (pdf p.300)"##, r##"X|Sell short when it crosses below 80 while OBV makes lower highs"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the exit is the opposite signal; (3) the fill at the next open; (4) 3,3 smoothing of the stochastic.]"##) },
    Spec { id: r##"ltbvo_vpt_stoch"##, name: r##"Leibovit: rising Volume Price Trend with a slow stochastic(14) pullback"##, ch: r##"The Trader's Book of Volume (Ch.9)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"Stochastic length (14)"##, 14., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the slow stochastic(14,3,3) crosses above 20 while the VPT trends higher (pdf p.316)"##, r##"X|Sell short when it crosses below 80 while the VPT trends lower"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the exit is the opposite signal; (3) the fill at the next open; (4) 3,3 smoothing of the stochastic.]"##) },
    Spec { id: r##"ltbvo_chaikin_trend"##, name: r##"Leibovit: Chaikin A/D Oscillator crossing zero with the trend"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[(r##"fast"##, r##"Fast EMA, days (3)"##, 3., 2., 30.), (r##"slow"##, r##"Slow EMA, days (10)"##, 10., 3., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the 3-day minus 10-day EMA of the A/D line crosses above zero in an uptrend (pdf p.346)"##, r##"X|Sell short when it crosses below zero in a downtrend"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side) read on the close as the trend; (2) the exit is the opposite signal; (3) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_cmf_rsi"##, name: r##"Leibovit: Chaikin Money Flow above zero with RSI crossing up through 40"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: false, nyse: false, opts: &[(r##"n"##, r##"Money flow length, days (21)"##, 21., 5., 100.), (r##"rsi"##, r##"RSI length (14)"##, 14., 2., 30.)],
        rules: &[r##"E|Buy when RSI crosses above 40 while the 21-day Chaikin Money Flow is above zero (pdf p.356)"##, r##"X|Out when RSI crosses below 60 while the Money Flow is below zero"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) RSI length 14; (2) the exit mirrors the entry (RSI down through 60, money flow below zero); (3) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_macd_eom"##, name: r##"Leibovit: MACD above zero with Ease of Movement crossing zero"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[(r##"smooth"##, r##"Ease of Movement average, days (21)"##, 21., 2., 60.)],
        rules: &[r##"E|Buy when the 21-day Ease of Movement crosses above zero while MACD is above zero (pdf p.371)"##, r##"X|Sell short when it crosses below zero while MACD is below zero"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) MACD 12,26; (2) the exit is the opposite signal; (3) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_vpt_force"##, name: r##"Leibovit: rising Volume Price Trend with the 13-day Force Index crossing zero"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"Force Index EMA, days (13)"##, 13., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the 13-day EMA of the Force Index crosses above zero while the VPT trends higher (pdf p.378)"##, r##"X|Sell short when it crosses below zero while the VPT trends lower"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the exit is the opposite signal; (3) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_macd_klinger"##, name: r##"Leibovit: MACD above zero with the Klinger Oscillator crossing zero"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[],
        rules: &[r##"E|Buy when the Klinger Oscillator (34,55) crosses above zero while MACD is above zero (pdf p.393)"##, r##"X|Sell short when it crosses below zero while MACD is below zero"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) MACD 12,26; (2) the exit is the opposite signal; (3) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_mfi14"##, name: r##"Leibovit: 14-day Money Flow Index crossing 20 and 80"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"MFI length, days (14)"##, 14., 2., 60.)],
        rules: &[r##"E|Buy when the MFI(14) crosses up through 20 (pdf p.398)"##, r##"X|Sell when it crosses down through 80"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the sell signal also opens a short; (2) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_vpt_mfi"##, name: r##"Leibovit: rising Volume Price Trend with a Money Flow Index pullback to 30"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"MFI length, days (14)"##, 14., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when the MFI(14) crosses back above 30 while the VPT trends higher (pdf p.401)"##, r##"X|Sell short when it crosses below 70 while the VPT trends lower"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the exit is the opposite signal; (3) the fill at the next open.]"##) },
    Spec { id: r##"ltbvo_vao_willr"##, name: r##"Leibovit: rising Volume Accumulation Oscillator with a Williams %R(10) pullback"##, ch: r##"The Trader's Book of Volume (Ch.10)"##, both: true, nyse: false, opts: &[(r##"n"##, r##"Williams %R length (10)"##, 10., 2., 60.), (r##"swing"##, r##"Swing width, days"##, 5., 1., 20.)],
        rules: &[r##"E|Buy when Williams %R(10) leaves the oversold zone (the 80 line) while the VAO makes higher lows (pdf p.409)"##, r##"X|Sell short when it leaves the overbought zone (the 20 line) while the VAO makes lower highs"##], note: concat!(shared!(), r##" [Counted unstated choices: (1) the swing width of "trends higher/lower" (5 bars each side); (2) the exit is the opposite signal; (3) the fill at the next open.]"##) },
];
fn spec(id: &str) -> Option<&'static Spec> { SPECS.iter().find(|s| s.id == id) }

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "ltbvo_ad_price_40w", name: "Leibovit Trend Identification Volume Overlay: long while the weekly A/D line and price are both above their 40-week SMAs", group: "The Trader's Book of Volume (Ch.11)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "ltbvo", rules: &[
            "F|\"Accumulation/Distribution ... CLV = [(close - low) - (high - close)] / (high - low) ... A/D line = yesterday's A/D value + (CLV x period volume)\" (Ch.9, pdf pp.250-251); \"we will keep it simple and use a 40-week SMA as an equivalent to a 200-day SMA\" (pdf p.424)",
            "E|\"Buy signals are generated when the A/D line and price both close above their 40-week moving average.\" (pdf p.424)",
            "X|\"Traders should reduce risk when both the A/D crosses and price closes below the 40-week moving average.\" (pdf p.424)"],
        notes: NOTE, claim: None }]
        .into_iter().chain(SPECS.iter().map(|s| StrategyDef { id: s.id, name: s.name, group: s.ch, session: 0, dir: if s.both { "Long/Short" } else { "Long" }, status: Status::Live, needs_volume: true, needs_vix: false,
            needs_series: if s.nyse { UDVOL } else { &[] }, book: "ltbvo", rules: s.rules, notes: s.note, claim: None })).collect()
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if let Some(s) = spec(id) { return Some((s.id, "Leibovit volume indicator setups", s.name)); }
    (id == "ltbvo_ad_price_40w").then_some(("ltbvo_ad_price_40w", "Leibovit A/D and price 40-week overlay", "40-week SMA"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let open = p("open", "Fills: 1 = next trading day's open (default), 0 = signal bar's close", 1., 0., 1., 1.);
    if let Some(s) = spec(id) {
        let mut v: Vec<ParamDef> = s.opts.iter().map(|&(k, l, d, lo, hi)| p(k, l, d, lo, hi, 1.)).collect();
        if s.both { v.push(p("short", "Short on sell signals (1) or only leave the long (0)", 1., 0., 1., 1.)); }
        v.push(open);
        return Some(v);
    }
    (id == "ltbvo_ad_price_40w").then(|| vec![p("len", "Moving average length in weeks (40)", 40., 5., 104., 1.),
        p("klinger", "Also long while the weekly Klinger Oscillator is above zero (1)", 0., 0., 1., 1.), open])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> { run_trades(id, x, from, to, p) }

fn sma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|k| if k + 1 >= n { v[k + 1 - n..=k].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect() }

/// Daily or weekly bars; `i` is the bar's last daily row. Volume is NaN before the first day that has one, then 0 on a missing day.
struct Bars { i: Vec<usize>, h: Vec<f64>, l: Vec<f64>, c: Vec<f64>, v: Vec<f64> }
fn bars(x: &Ctx, weekly: bool) -> Bars {
    let ends = weekly.then(|| crate::books::mpts::period_ends(x, false));
    let mut b = Bars { i: vec![], h: vec![], l: vec![], c: vec![], v: vec![] };
    let (mut hi, mut lo, mut vol, mut seen) = (f64::NEG_INFINITY, f64::INFINITY, 0., false);
    for i in 0..x.c.len() {
        let v = x.r[i].volume.filter(|v| v.is_finite()).unwrap_or(0.);
        seen |= v > 0.;
        hi = hi.max(x.h[i]); lo = lo.min(x.l[i]); vol += v;
        if ends.as_ref().map_or(true, |e| e[i]) {
            b.i.push(i); b.h.push(hi); b.l.push(lo); b.c.push(x.c[i]); b.v.push(if seen { vol } else { f64::NAN });
            hi = f64::NEG_INFINITY; lo = f64::INFINITY; vol = 0.;
        }
    }
    b
}

/// Running total of f(k) from the first bar where it is a number; a later non-number adds nothing.
fn cum(n: usize, f: impl Fn(usize) -> f64) -> Vec<f64> {
    let mut total = None;
    (0..n).map(|k| { let d = f(k); if d.is_finite() { *total.get_or_insert(0.) += d; } total.unwrap_or(f64::NAN) }).collect()
}
fn clv_vol(b: &Bars, k: usize) -> f64 { if b.h[k] > b.l[k] { ((b.c[k] - b.l[k]) - (b.h[k] - b.c[k])) / (b.h[k] - b.l[k]) * b.v[k] } else { 0. * b.v[k] } }
fn ad_line(b: &Bars) -> Vec<f64> { cum(b.c.len(), |k| clv_vol(b, k)) }
fn vpt(b: &Bars) -> Vec<f64> { cum(b.c.len(), |k| if k == 0 { f64::NAN } else { b.v[k] * (b.c[k] / b.c[k - 1] - 1.) }) }
fn obv(b: &Bars) -> Vec<f64> { cum(b.c.len(), |k| if k == 0 { f64::NAN } else if b.c[k] == b.c[k - 1] { 0. * b.v[k] } else { (b.c[k] - b.c[k - 1]).signum() * b.v[k] }) }
/// Negative Volume Index as printed: the day's percent change is added when volume fell.
fn nvi(b: &Bars) -> Vec<f64> { cum(b.c.len(), |k| if k == 0 || !b.v[k - 1].is_finite() { f64::NAN } else if b.v[k] > 0. && b.v[k] < b.v[k - 1] { b.c[k] / b.c[k - 1] - 1. } else { 0. }) }
fn vao(b: &Bars) -> Vec<f64> { cum(b.c.len(), |k| b.v[k] * (b.c[k] - (b.h[k] + b.l[k]) / 2.)) }
/// Ease of Movement (midpoint move over the box ratio, volume in 10,000s), averaged over n bars.
fn eom(b: &Bars, n: usize) -> Vec<f64> {
    let raw: Vec<f64> = (0..b.c.len()).map(|k| if k == 0 || !b.v[k].is_finite() { f64::NAN } else if b.v[k] > 0. { ((b.h[k] + b.l[k]) - (b.h[k - 1] + b.l[k - 1])) / 2. * (b.h[k] - b.l[k]) / (b.v[k] / 10_000.) } else { 0. }).collect();
    sma(&raw, n)
}
fn klinger(b: &Bars) -> Vec<f64> {
    let tp = |k: usize| b.h[k] + b.l[k] + b.c[k];
    let mut sign = 0.;
    let signed: Vec<f64> = (0..b.c.len()).map(|k| { if k > 0 { if tp(k) > tp(k - 1) { sign = 1. } else if tp(k) < tp(k - 1) { sign = -1. } } sign * b.v[k] }).collect();
    ema(&signed, 34).iter().zip(&ema(&signed, 55)).map(|(f, s)| f - s).collect()
}
/// Close against the n-bar range, 0 = at the low, 100 = at the high (Williams %R read upright).
fn pos_in_range(b: &Bars, n: usize) -> Vec<f64> {
    (0..b.c.len()).map(|k| if k + 1 < n { f64::NAN } else {
        let (hh, ll) = (k + 1 - n..=k).fold((f64::NEG_INFINITY, f64::INFINITY), |(h, l), j| (h.max(b.h[j]), l.min(b.l[j])));
        if hh > ll { 100. * (b.c[k] - ll) / (hh - ll) } else { 50. }
    }).collect()
}
/// (rising, falling) per bar: the last two confirmed swing lows rise / the last two confirmed swing highs fall.
fn swings(v: &[f64], w: usize) -> (Vec<bool>, Vec<bool>) {
    let (mut up, mut dn) = (vec![false; v.len()], vec![false; v.len()]);
    let (mut lows, mut highs) = ([f64::NAN; 2], [f64::NAN; 2]);
    for k in 0..v.len() {
        if k >= 2 * w {
            let j = k - w;
            let (before, after) = (&v[j - w..j], &v[j + 1..=k]);
            if before.iter().all(|&a| v[j] < a) && after.iter().all(|&a| v[j] <= a) { lows = [lows[1], v[j]]; }
            if before.iter().all(|&a| v[j] > a) && after.iter().all(|&a| v[j] >= a) { highs = [highs[1], v[j]]; }
        }
        up[k] = lows[1] > lows[0];
        dn[k] = highs[1] < highs[0];
    }
    (up, dn)
}
fn cross_up(a: &[f64], b: &[f64], k: usize) -> bool { k > 0 && a[k - 1] <= b[k - 1] && a[k] > b[k] }
fn cross_dn(a: &[f64], b: &[f64], k: usize) -> bool { k > 0 && a[k - 1] >= b[k - 1] && a[k] < b[k] }

/// (buy, sell) events per bar.
fn signals(id: &str, x: &Ctx, b: &Bars, g: &dyn Fn(&str) -> f64) -> Option<(Vec<bool>, Vec<bool>)> {
    let n = b.c.len();
    let u = |k: &str| g(k).round().max(1.) as usize;
    let flat = |v: f64| vec![v; n];
    // cross of `a` up through `lo` (buy) and down through `hi` (sell), each only where its filter holds
    let ev = |a: &[f64], lo: &[f64], hi: &[f64], up: &dyn Fn(usize) -> bool, dn: &dyn Fn(usize) -> bool| -> (Vec<bool>, Vec<bool>) {
        ((0..n).map(|k| cross_up(a, lo, k) && up(k)).collect(), (0..n).map(|k| cross_dn(a, hi, k) && dn(k)).collect())
    };
    let any = |_: usize| true;
    let zero = flat(0.);
    let trend = |v: &[f64]| swings(v, u("swing"));
    let trended = |ind: &[f64], lo: f64, hi: f64, of: &[f64]| { let (up, dn) = trend(of); ev(ind, &flat(lo), &flat(hi), &|k| up[k], &|k| dn[k]) };
    let slow_k = |len: usize| sma(&pos_in_range(b, len), 3);
    // NYSE up minus down volume per day; 0 inside a gap of the series, NaN before its start and after its end
    let udvol = || -> Option<Vec<f64>> {
        let (up, dn) = (x.series(UDVOL[0])?, x.series(UDVOL[1])?);
        let d: Vec<f64> = (0..n).map(|k| up[b.i[k]] - dn[b.i[k]]).collect();
        let (s, e) = (d.iter().position(|v| v.is_finite())?, d.iter().rposition(|v| v.is_finite())?);
        Some((0..n).map(|k| if k < s || k > e { f64::NAN } else if d[k].is_finite() { d[k] } else { 0. }).collect())
    };
    let macd = || -> Vec<f64> { ema(&b.c, 12).iter().zip(&ema(&b.c, 26)).map(|(f, s)| f - s).collect() };
    let with_macd = |ind: &[f64]| { let m = macd(); ev(ind, &zero, &zero, &|k| m[k] > 0., &|k| m[k] < 0.) };
    Some(match id {
        "ltbvo_ad_eom_weekly" => { let (up, _) = trend(&ad_line(b)); ev(&eom(b, u("smooth")), &zero, &zero, &|k| up[k], &any) }
        "ltbvo_cvi_50" => { let d = udvol()?; let line = cum(n, |k| d[k]); let line: Vec<f64> = (0..n).map(|k| if d[k].is_finite() { line[k] } else { f64::NAN }).collect(); let m = sma(&line, u("ma")); ev(&line, &m, &m, &any, &any) }
        "ltbvo_udvol5" | "ltbvo_udvol10" => { let d = udvol()?; let w = u("n"); let s: Vec<f64> = sma(&d, w).iter().map(|v| v * w as f64).collect(); trended(&s, 0., 0., &b.c) }
        "ltbvo_udvol_sma20" => ev(&sma(&udvol()?, u("n")), &zero, &zero, &any, &any),
        "ltbvo_ii_willr" => trended(&pos_in_range(b, u("n")), 20., 80., &ad_line(b)),
        "ltbvo_vao_willr" => trended(&pos_in_range(b, u("n")), 20., 80., &vao(b)),
        "ltbvo_nvi_255" => { let v = nvi(b); let m = if g("ema") > 0.5 { ema(&v, u("ma")) } else { sma(&v, u("ma")) }; ev(&v, &m, &m, &any, &any) }
        "ltbvo_nvi_9_255" => { let v = nvi(b); let (f, s) = (ema(&v, u("fast")), ema(&v, u("slow"))); ev(&f, &s, &s, &any, &any) }
        "ltbvo_obv_stoch" => trended(&slow_k(u("n")), 20., 80., &obv(b)),
        "ltbvo_vpt_stoch" => trended(&slow_k(u("n")), 20., 80., &vpt(b)),
        "ltbvo_chaikin_trend" => { let a = ad_line(b); let o: Vec<f64> = ema(&a, u("fast")).iter().zip(&ema(&a, u("slow"))).map(|(f, s)| f - s).collect(); trended(&o, 0., 0., &b.c) }
        "ltbvo_cmf_rsi" => {
            let w = u("n");
            let mf: Vec<f64> = (0..n).map(|k| clv_vol(b, k)).collect();
            let (num, den) = (sma(&mf, w), sma(&b.v, w));
            let cmf: Vec<f64> = num.iter().zip(&den).map(|(a, v)| a / v).collect();
            ev(&crate::connors::rsi(&b.c, u("rsi")), &flat(40.), &flat(60.), &|k| cmf[k] > 0., &|k| cmf[k] < 0.)
        }
        "ltbvo_macd_eom" => with_macd(&eom(b, u("smooth"))),
        "ltbvo_macd_klinger" => with_macd(&klinger(b)),
        "ltbvo_vpt_force" => { let f: Vec<f64> = (0..n).map(|k| if k == 0 { f64::NAN } else { (b.c[k] - b.c[k - 1]) * b.v[k] }).collect(); trended(&ema(&f, u("n")), 0., 0., &vpt(b)) }
        "ltbvo_mfi14" => ev(&crate::books::scpenmfi::mfi(x, &b.v, u("n")), &flat(20.), &flat(80.), &any, &any),
        "ltbvo_vpt_mfi" => trended(&crate::books::scpenmfi::mfi(x, &b.v, u("n")), 30., 70., &vpt(b)),
        _ => return None,
    })
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let nxt = g("open") > 0.5;
    // the NYSE volume series ends before the price data: no position is carried past its last day
    let to = match spec(id).filter(|s| s.nyse) {
        Some(_) => { let (up, dn) = (x.series(UDVOL[0])?, x.series(UDVOL[1])?); to.min((0..x.c.len()).rev().find(|&i| up[i].is_finite() && dn[i].is_finite())?) }
        None => to,
    };
    if from >= to { return Some(vec![]); }
    let b = bars(x, matches!(id, "ltbvo_ad_price_40w" | "ltbvo_ad_eom_weekly"));
    // wanted position (1, 0, -1) after each bar
    let want: Vec<i8> = if id == "ltbvo_ad_price_40w" {
        let n = g("len").round() as usize;
        let ad = ad_line(&b);
        let ad: Vec<f64> = ad.iter().map(|v| if v.is_finite() { *v } else { 0. }).collect();
        let (sc, sa) = (sma(&b.c, n), sma(&ad, n));
        let ko = (g("klinger") > 0.5).then(|| klinger(&b));
        let mut long = false;
        (0..b.c.len()).map(|k| {
            if !(sc[k].is_finite() && sa[k].is_finite()) { return 0; }
            let (pa, pp) = (ad[k] > sa[k], b.c[k] > sc[k]);
            if pa && pp { long = true; } else if !pa && !pp { long = false; }
            i8::from(long || ko.as_ref().is_some_and(|v| v[k] > 0.))
        }).collect()
    } else {
        let s = spec(id)?;
        let (buy, sell) = signals(id, x, &b, &g)?;
        let low = if s.both && g("short") > 0.5 { -1 } else { 0 };
        let mut pos = 0;
        (0..b.c.len()).map(|k| { if buy[k] { pos = 1 } else if sell[k] { pos = low } pos }).collect()
    };
    let fill = |i: usize| if nxt { (i + 1, x.o[i + 1]) } else { (i, x.c[i]) };
    let kind = if nxt { "open" } else { "close" };
    let (mut out, mut cur, mut was) = (vec![], None::<(f64, usize, f64)>, 0);
    for (k, &w) in want.iter().enumerate() {
        let (i, changed) = (b.i[k], w != was);
        was = w;
        if i < from || i > to || (nxt && i >= to) || !changed { continue; }
        let (at, px) = fill(i);
        // signal_i is the bar on which the exit fired
        if let Some((d, e, ep)) = cur.take() { out.push(mk(d, e, ep, kind, at, px, if w == 0 { "exit signal" } else { "opposite signal" }, false, i)); }
        if w != 0 { cur = Some((w as f64, at, px)); }
    }
    if let Some((d, e, ep)) = cur { out.push(mk(d, e, ep, kind, to, x.c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn long_while_the_ad_line_and_price_are_both_above_their_averages() {
        // ~12 years of 5-day weeks (dated by real weekdays), a 6-year price cycle, closes near the high on up weeks
        let r: Vec<Row> = (0..3200).map(|k| { let w = (k / 5) as f64; let c = 100. * (1. + 0.4 * (w / 156. * std::f64::consts::TAU).sin()) + 0.05 * w;
            let up = (w / 156. * std::f64::consts::TAU).cos() > 0.;
            let d = 4 + (k / 5) * 7 + k % 5; // day 4 since 1970-01-01 is a Monday
            let (y, m, dd) = civil(d as i64);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{dd:02}"), open: c, high: c + 1., low: c - 1., close: if up { c + 0.9 } else { c - 0.9 }, volume: Some(1000. + (k % 7) as f64) } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ltbvo_ad_price_40w", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 2 && t.iter().all(|z| z.dir > 0.));
        for z in &t { assert_eq!(z.legs[0].px, x.o[z.legs[0].i]); }
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        for z in &t { assert_eq!(z.signal_i, if z.open { r.len() - 1 } else { z.exit_i - 1 }); }
        let n = run("ltbvo_ad_price_40w", &x, 0, r.len() - 1, &Params::from([("open".to_string(), 0.)])).unwrap();
        for z in &n { assert_eq!(z.legs[0].px, x.c[z.legs[0].i]); }
        assert!(run("ltbvo_x", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn every_setup_card_trades_and_dates_its_exits_by_the_exit_signal() {
        let r: Vec<Row> = (0..4000).map(|k| { let t = k as f64; let c = 100. + 20. * (t / 90.).sin() + 6. * (t / 11.).sin() + 2. * (t / 3.).sin() + 0.01 * t;
            let (y, m, d) = civil((4 + (k / 5) * 7 + k % 5) as i64);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: c, high: c + 1.5 + (t / 7.).cos(), low: c - 1.5 - (t / 5.).cos(), close: c + (t / 13.).sin(), volume: Some(1000. + 400. * (t / 17.).sin() + (k % 7) as f64) } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let last = r.len() - 1;
        for s in SPECS.iter().filter(|s| !s.nyse) {
            let t = run(s.id, &x, 0, last, &Params::new()).unwrap();
            assert!(!t.is_empty(), "{} has no trade", s.id);
            for z in &t { assert_eq!(z.signal_i, if z.open { last } else { z.exit_i - 1 }, "{}", s.id); assert!(s.both || z.dir > 0.); }
        }
    }
    #[test]
    fn a_swing_is_known_only_after_its_confirming_bars() {
        let (up, dn) = swings(&[5., 3., 1., 3., 5., 4., 2., 4., 6.], 2);
        assert_eq!(up.iter().position(|&u| u), Some(8));
        assert!(dn.iter().all(|&d| !d));
    }
    /// Days since 1970-01-01 -> (year, month, day) (Howard Hinnant's civil_from_days).
    fn civil(z: i64) -> (i64, i64, i64) {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097);
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { y + 1 } else { y }, m, d)
    }
}

// Instrument admission: Mark Leibovit, The Trader's Book of Volume, Ch.11 (lane K3, 19 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "ltbvo" && reviewed(def.id),
    label: "Leibovit shows the overlay on the S&P 500 weekly (Charts 11.1-11.2, 2008-2009). It needs daily volume; runs on US ETFs and stocks that hold a volume, and on other symbols, are a declared application.",
    basis: "Mark Leibovit, The Trader's Book of Volume (2011), Ch.11 Trend Identification Volume Overlay pdf pp.424-426 and the A/D definition in Ch.9 pdf pp.250-251 (catalogue row D042201, audit report D042201.md)",
};
