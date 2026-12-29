//! Mark Etzkorn, "Trading with Oscillators: Pinpointing Market Extremes" (Wiley, 1997). Book id `metwo`.
//! Reading: claude-continuation-20261020/authors/etzkorn/agents/. Ch.5 "Simple Tests" (p.62-69) tests three trend-following
//! oscillator signals as stop-and-reverse systems on the close (no stops, nine futures markets 4/2/1984-3/31/1994) and prints
//! the optimised lengths per market (Tables 5.2-5.3). Default = the book's S&P 500 row; the nine-market average row and the
//! standard 12-26-9 MACD are options. The stochastic overbought/oversold tests print only averages over a parameter grid (held).
//! Also book id `mewwot`: "What Works in Online Trading" (McGraw-Hill 2001, edited by Etzkorn), his own article "Clear-cut
//! chart pattern trading" (p.125-132): the spike-reversal day entered on the close and exited after eight days.
use crate::connors::{rsi, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::apta::ema;

pub const BOOK: &str = "metwo";
pub const REVIEWED: &[&str] = &["metwo_macd_sar", "metwo_rsi50_sar", "metwo_roc_sar", "mewwot_spike_rev"];
pub const TBOND_OCT: &str = "mewwot_tbond_oct";
pub const BALANCE: &str = "mewwot_balance_step";
pub const RSI9: &str = "mewwot_rsi9_double";
pub const VOLB: &str = "mewwot_vol_break";
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const TEST: &str = "F|Test method (p.62-63): \"Trades were executed on the close\"; \"No stops were used\"; stop and reverse; nine futures markets, 10 years of daily continuous data from April 2, 1984, to March 31, 1994";
const NOTE: &str = "Etzkorn calls these 'simple tests ... intended simply to give a rough idea of the behavior of some isolated oscillator signals' (p.68); the printed lengths are in-sample optimisations per futures market. Default = the S&P 500 row (the market closest to the vault's instruments); options give the nine-market average and, for the MACD, the standard 12-26-9. [Declared readings, not from the book] a signal needs a strict cross (equal = no change); the position is taken or reversed at that close; flat until the first signal of the window; indices, ETFs and stocks, US and India, are a declared application (book: futures).";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None };
    let nt = |id, name, group, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: NotTestable(why), needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes: "Held after the 2026-10-24 reading (authors/etzkorn/agents).", claim: None };
    vec![
        d("metwo_macd_sar", "MACD signal-line crossover, stop and reverse (S&P 500 12-24-13)", "Ch.5 · Simple tests (p.66-67, Table 5.2)",
          &["F|\"MACD = EMA1 - EMA2\", \"Signal line = EMA3 of MACD\" (p.41); S&P 500 optimised lengths 12, 24, 13 (Table 5.2, p.67); averages row 17-30-12; standard 12-26-9",
            "E|\"Trades for the MACD were triggered by signal line crossovers: Buy when the MACD crosses above its signal line and sell when it crosses below it.\" (p.66-67)",
            "X|Stop and reverse on the opposite crossover, on the close", TEST],
          NOTE),
        d("metwo_rsi50_sar", "RSI equilibrium (50) crossing, stop and reverse (S&P 500 RSI 64)", "Ch.5 · Simple tests (p.68, Table 5.3)",
          &["F|Wilder RSI (p.33-34): RS = average up close / average down close over the period, then Wilder's smoothing; S&P 500 length 64 (Table 5.3); average 41",
            "E|\"equilibrium line crossings\" (p.68): buy when the RSI crosses above 50, sell when it crosses below 50", "X|Stop and reverse on the opposite crossing, on the close", TEST],
          NOTE),
        d("metwo_roc_sar", "Rate-of-change equilibrium crossing, stop and reverse (S&P 500 ROC 32)", "Ch.5 · Simple tests (p.68, Table 5.3)",
          &["F|\"ROC = Price (today) / price (n days ago)\", equilibrium line 1 (p.27); S&P 500 length 32 (Table 5.3); average 36",
            "E|Buy when the ROC crosses above its equilibrium line, sell when it crosses below (p.68)", "X|Stop and reverse on the opposite crossing, on the close", TEST],
          NOTE),
        StrategyDef { id: "mewwot_spike_rev", name: "Spike-reversal day, entry on the close, out after eight days", group: "What Works in Online Trading · Clear-cut chart pattern trading (p.125-132)",
            session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mewwot",
            rules: &["F|\"Spike-reversal high = Today's high must be n percent higher than yesterday's high and today's close must be below yesterday's close. Spike-reversal low = Today's low must be n percent lower than yesterday's low and today's close must be above yesterday's close.\" (p.130); Fig 5.15 uses \"a 3 percent increase or decrease (from the previous high or low) ... and an accompanying close above or below the close of the previous bar\" (p.130) - default n = 3",
                     "E|\"enter short on the close of spike-reversal high days and enter long on the close of spike-reversal low days\" (p.131)",
                     "X|\"no stops were used and the exit was arbitrary (all trades were exited after eight days)\" (p.132): exit at the close of the eighth trading day after the entry day",
                     "F|The DJIA-stock test used spikes of 0.1-0.4 percent and close-to-close reversals of 0.1-0.4 percent (p.132): options"],
            notes: "Etzkorn's illustration in an anthology he edited; the printed test is an average over a small parameter grid on the 30 Dow stocks (1990-2000). [Declared readings, not from the book] one position at a time (signals during a trade are ignored); fills at the close; indices, ETFs and stocks, US and India, are a declared application (book: Dow stocks).",
            claim: None },
        StrategyDef { id: TBOND_OCT, name: "T-bond late October: long 23 Oct close to 31 Oct close", group: "What Works in Online Trading · Seasonal tendencies (pdf p.150-151)",
            session: 0, dir: "Long", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mewwot",
            rules: &["F|\"December T-Bonds have closed higher on or about October 31 than on or about October 23 for the past 15 years.\" (pdf p.151)",
                     "E|Buy at the close of October 23 (no session: the next one)", "X|Sell at the close of October 31 (no session: the last one before)", "X|No stop is printed; none is used"],
            notes: "[3 unstated choices] close-to-close fills; a closed entry day moves forward and a closed exit day back; the back-adjusted continuous contract stands for the December contract. \
The printed 15-year record holds on the continuous contract for 1985-1999 (15 of 15 up) but not after publication: 9 of 20 up in 2000-2019.", claim: None },
        StrategyDef { id: BALANCE, name: "Daily balance step turn with ECO filter, 78-minute HiLo Activator", group: "What Works in Online Trading · A matter of timing, Robert Krausz (pdf p.158-164)",
            session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mewwot",
            rules: &["F|78-minute bars (one fifth of the session). Daily balance step = 5-day average of the daily closes. ECO(26,5) = EMA26(EMA5(C-O)) / EMA26(EMA5(H-L)) x 100 on the 78-minute bars. HiLo Activator of 21 bars (pdf p.161-163)",
                     "E|Short at the close of the day the daily balance step turns down, with the close below it, the ECO below zero and the HiLo Activator above price (\"a short sell signal ... occurred on the close\", p.163); long as the mirror",
                     "X|Out at a 78-minute close that is beyond BOTH the HiLo Activator and the balance step by more than a point (\"take profits when price penetrates the balance step and the HiLo Activator by more than a point\", p.163-164)",
                     "F|Re-entry is the same entry rule again (p.164); no other stop is printed"],
            notes: "[4 unstated choices] the long side is the mirror; one point of the book's 80-dollar stock = 1.25% of price; a turn = the average falls (rises) today and did not the day before; the exit is taken at the 78-minute close. \
The HiLo Activator compares each close with the previous bar's average, as the other Gann cards do. The book shows one stock (America Online, 1999-2000); this runs on SPX and SPY 1-minute data, a declared adaptation.", claim: None },
        StrategyDef { id: RSI9, name: "30-minute RSI(9) double bottom / double top, always in the market", group: "What Works in Online Trading · Saidenberg interview (pdf p.283-284)",
            session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mewwot",
            rules: &["F|\"an always-in-the-market system based on 30-minute price bars and a nine-bar relative strength index (RSI) with overbought and oversold lines of 70 and 30\" (pdf p.283)",
                     "E|\"When the RSI moved below 30, I'd watch for the lowest value it reached ... Then I waited for it to move back above 30. If it made a bottom by coming down and then turning up, and the new bottom was within 10 RSI points of the initial bottom below 30, that was a basic buy signal\" (pdf p.283); a bottom further off stays working for a later one (p.283-284)",
                     "X|\"I reversed the rules to generate sells\" (pdf p.284): always in the market, the opposite signal reverses"],
            notes: "[4 unstated choices] (1) a bottom (top) is complete when the RSI is back above 30 (below 70); (2) fill at the open of the next 30-minute bar; (3) a signal uses up the working bottoms (tops); (4) SPY regular-session 30-minute bars stand in for the S&P futures. The interview also names a breakout component 'to get out of a trade' when the opposite signal did not come, and does not print it: it is MISSING here. Runs on SPY only.", claim: None },
        StrategyDef { id: VOLB, name: "Day-trade volatility breakout from the open, after a gap", group: "What Works in Online Trading · Saidenberg interview (pdf p.285-287)",
            session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mewwot",
            rules: &["F|\"take an average of the ranges of the previous days, maybe two to four days, then multiply that average by a factor, maybe a third\" (pdf p.286)",
                     "E|\"use today's open, and add and subtract that volatility amount to the open to get buy and sell levels for the day\", stop orders (pdf p.286)",
                     "F|Traded only when the gap between today's open and yesterday's close is \"more than one-third the previous day's range\" (pdf p.286)",
                     "X|Out on the close (\"An exit-on-close rule\", pdf p.285); protective stop half of one percent of the entry price, \"a reasonable percentage\" (pdf p.287)"],
            notes: "[4 unstated choices] (1) 3 days of ranges (book 2-4); (2) the gap is measured from yesterday's close (the page also likes the high or low: option); (3) orders work all day (the page says certain times help, without naming them); (4) only the first side triggered each day. SPY 1-minute bars stand in for the S&P futures (declared application) and it runs on SPY only. A minute touching both levels goes to the one nearer its open. The stop is read inside the entry minute too: at the defaults on SPY 31 of 2625 trades (938 stopped in all) are stopped in the minute they entered, where the order of prices is not known.", claim: None },
        nt("metwo_stoch_obos", "Stochastic overbought/oversold, initial penetration or retracement", "Ch.5 · Simple tests (p.63-65, Table 5.1)",
           "only averages over a grid of lengths (4-64) and zones (5/95-45/55) are printed; no single setting is given",
           &["E|\"Buy when the indicator became oversold, sell when the indicator became overbought\" (p.62)"]),
        nt("metwo_divergence", "Divergence, failure swings and combined-oscillator methods", "Ch.6-9", "signals read off the chart; no exits or settings",
           &["E|Divergences, Kase PeakOscillator, TD REI, TSI and other oscillators (Ch.6-9)"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "metwo_macd_sar" => ("metwo_sar", "Etzkorn oscillator stop-and-reverse tests", "MACD"),
        "metwo_rsi50_sar" => ("metwo_sar", "Etzkorn oscillator stop-and-reverse tests", "RSI 50"),
        "metwo_roc_sar" => ("metwo_sar", "Etzkorn oscillator stop-and-reverse tests", "ROC"),
        "mewwot_spike_rev" => ("mewwot_spike_rev", "Etzkorn spike-reversal day", "3% / 8 days"),
        BALANCE => (BALANCE, "Krausz balance step", "78-minute"),
        RSI9 => (RSI9, "Saidenberg RSI(9) double bottom", "30-minute"),
        VOLB => (VOLB, "Saidenberg day-trade volatility breakout", "open +/- range/3"),
        TBOND_OCT => (TBOND_OCT, "T-bond late-October seasonal", "Oct 23-31"),
        _ if id.starts_with("metwo_") || id.starts_with("mewwot_") => ("metwo_nt", "Etzkorn (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "metwo_macd_sar" => vec![p("fast", "Short EMA (S&P 12; average 17; standard 12)", 12., 2., 60., 1.),
            p("slow", "Long EMA (S&P 24; average 30; standard 26)", 24., 3., 120., 1.), p("signal", "Signal EMA (S&P 13; average 12; standard 9)", 13., 2., 60., 1.)],
        "metwo_rsi50_sar" => vec![p("n", "RSI days (S&P 64; average 41; Link p.133 uses 14)", 64., 4., 100., 1.)],
        "metwo_roc_sar" => vec![p("n", "ROC days (S&P 32; average 36)", 32., 4., 100., 1.)],
        TBOND_OCT => vec![],
        RSI9 => vec![p("side", "Side: 0 both, 1 long only, -1 short only", 0., -1., 1., 1.)],
        VOLB => vec![p("days", "Days of ranges averaged (book 2-4)", 3., 2., 4., 1.), p("gap", "Gap from: 0 yesterday's close; 1 yesterday's high or low", 0., 0., 1., 1.),
            p("both", "1 = the other side may trade after the first", 0., 0., 1., 1.), p("side", "Side: 0 both, 1 long only, -1 short only", 0., -1., 1., 1.)],
        BALANCE => vec![p("point", "\"More than a point\" as % of price (book: 1 point on an 80-dollar stock = 1.25)", 1.25, 0., 5., 0.25)],
        "mewwot_spike_rev" => vec![p("spike", "Spike: high above (low below) yesterday's by % (Fig 5.15: 3; test 0.1-0.4)", 3., 0.1, 10., 0.1),
            p("rev", "Close beyond yesterday's close by % (Fig 5.15: 0; test 0.1-0.4)", 0., 0., 2., 0.1), p("hold", "Trading days held after the entry day (book 8)", 8., 1., 20., 1.),
            p("exit", "Exit: 0 = after the days held (book test); 1 = volatility trailing stop, half the 8-day average true range plus 0.5% of the last close from that close (p.225-229)", 0., 0., 1., 1.)],
        _ if id.starts_with("metwo_") || id.starts_with("mewwot_") => vec![],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !(reviewed(id) || [TBOND_OCT, BALANCE, RSI9, VOLB].contains(&id)) || from > to || to >= x.r.len() { return None; }
    if id == "mewwot_spike_rev" { return Some(spike_rev(x, from, to, p)); }
    if id == BALANCE {
        let Some(m) = x.minutes else { return Some(vec![]) };
        let days: Vec<Vec<(f64, f64, f64, f64)>> = (0..=to).map(|i| m.day(&x.r[i].date).map_or(vec![], |d| bars78(&d))).collect();
        return Some(balance(x, &days, from, to, p.get("point").copied().unwrap_or(1.25) / 100.));
    }
    if id == TBOND_OCT { return Some(tbond_oct(x, from, to)); }
    if id == RSI9 || id == VOLB {
        let v = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
        return Some(if id == RSI9 { rsi9_double(x, from, to, v("side", 0.)) } else { vol_break(x, from, to, v("days", 3.).round().max(1.) as usize, v("gap", 0.) == 1., v("both", 0.) == 1., v("side", 0.)) });
    }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let n = x.c.len();
    // the oscillator minus its equilibrium level: > 0 bullish side, < 0 bearish side
    let osc: Vec<f64> = match id {
        "metwo_macd_sar" => {
            let (f, s) = (ema(&x.c, g("fast", 12.)), ema(&x.c, g("slow", 24.)));
            let macd: Vec<f64> = (0..n).map(|i| f[i] - s[i]).collect();
            let sig = ema(&macd, g("signal", 13.));
            (0..n).map(|i| macd[i] - sig[i]).collect()
        }
        "metwo_rsi50_sar" => rsi(&x.c, g("n", 64.)).iter().map(|v| v - 50.).collect(),
        _ => {
            let k = g("n", 32.);
            (0..n).map(|i| if i >= k && x.c[i - k] > 0. { x.c[i] / x.c[i - k] - 1. } else { f64::NAN }).collect()
        }
    };
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in from.max(1)..=to {
        let (a, b) = (osc[i - 1], osc[i]);
        if !(a.is_finite() && b.is_finite()) { continue; }
        let d = if a <= 0. && b > 0. { 1. } else if a >= 0. && b < 0. { -1. } else { continue };
        if cur.as_ref().is_some_and(|t| t.dir == d) { continue; }
        if let Some(mut t) = cur.take() {
            t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = "opposite crossing: reverse".into(); out.push(t);
        }
        cur = Some(Trade { dir: d, legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: i, exit_px: x.c[i], reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

/// Spike-reversal day (What Works in Online Trading p.130-132): entry at the close, exit at the close `hold` bars later.
fn spike_rev(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let sp = p.get("spike").copied().unwrap_or(3.) / 100.;
    let rv = p.get("rev").copied().unwrap_or(0.) / 100.;
    let hold = p.get("hold").copied().unwrap_or(8.).round().max(1.) as usize;
    let trail = p.get("exit").copied().unwrap_or(0.) == 1.;
    let (mut out, mut i) = (vec![], from.max(1));
    while i <= to {
        let hi = x.h[i] > x.h[i - 1] * (1. + sp) && x.c[i] < x.c[i - 1] * (1. - rv);
        let lo = x.l[i] < x.l[i - 1] * (1. - sp) && x.c[i] > x.c[i - 1] * (1. + rv);
        if !(hi || lo) { i += 1; continue; }
        let d = if lo { 1. } else { -1. };
        let (e, px, why, open) = if trail { atr_stop(x, i, to, d) } else {
            let e = (i + hold).min(to);
            (e, x.c[e], if i + hold <= to { format!("{hold} days held") } else { "open".into() }, i + hold > to)
        };
        out.push(Trade { dir: d, legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: e, exit_px: px, reason: why, entry_kind: "close", signal_i: e, open, exits: vec![] });
        i = e + 1;
    }
    out
}

/// One trade a year: in at the close of the first session from 23 Oct, out at the close of the last session up to 31 Oct.
fn tbond_oct(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let d = |i: usize| x.r[i].date.as_str();
    let mut out = vec![];
    for i in from.max(1)..=to {
        let y = &d(i)[..4];
        let (start, end) = (format!("{y}-10-23"), format!("{y}-10-31"));
        if !(d(i) >= start.as_str() && d(i) < end.as_str() && d(i - 1) < start.as_str()) { continue; }
        let mut e = i;
        while e < to && d(e + 1) <= end.as_str() { e += 1; }
        let done = d(e) == end || e < to;
        out.push(Trade { dir: 1., legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: e, exit_px: x.c[e], reason: if done { "31 October (close)".into() } else { "open".into() },
            entry_kind: "close", signal_i: i, open: !done, exits: vec![] });
    }
    out
}

/// Stridsman's fourth trailing stop (p.225-229), set anew each day from the previous close: (i, price, reason, open).
fn atr_stop(x: &Ctx, entry: usize, to: usize, d: f64) -> (usize, f64, String, bool) {
    let tr = |j: usize| if j == 0 { x.h[0] - x.l[0] } else { x.h[j].max(x.c[j - 1]) - x.l[j].min(x.c[j - 1]) };
    for k in entry + 1..=to {
        if k < 8 { continue; }
        let atr = (k - 8..k).map(tr).sum::<f64>() / 8.;
        let level = x.c[k - 1] - d * (0.5 * atr + 0.005 * x.c[k - 1].abs());
        if d * ((if d > 0. { x.l[k] } else { x.h[k] }) - level) <= 0. {
            let px = if d > 0. { x.o[k].min(level) } else { x.o[k].max(level) };
            return (k, px, "Volatility trailing stop".into(), false);
        }
    }
    (to, x.c[to], "open".into(), true)
}

/// The regular session's 1-minute bars of day `i`.
fn session(x: &Ctx, i: usize) -> Vec<crate::intraday::Bar1> {
    crate::intraday_w2b::day(x, i).map_or(vec![], |m| m.iter().copied().filter(|z| (570..960).contains(&z.m)).collect())
}

fn trade(d: f64, i: usize, px: f64, kind: &'static str) -> Trade {
    Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] }
}

/// Saidenberg in Etzkorn (2001) pdf p.283-284: two RSI(9) bottoms within 10 points buy, two tops sell; stop and reverse.
fn rsi9_double(x: &Ctx, from: usize, to: usize, side: f64) -> Vec<Trade> {
    let (mut c, mut bars) = (vec![], vec![]); // close; (day, open) per 30-minute bar
    for i in 0..=to {
        let m = session(x, i);
        for b in crate::books::jcarter::chunk(&m, 30) { c.push(b[b.len() - 1].c); bars.push((i, b[0].o)); }
    }
    let r = rsi(&c, 9);
    let (mut out, mut cur, mut order) = (vec![], None::<Trade>, 0f64);
    // per side (0 = bottoms below 30, 1 = tops above 70): extreme of the running excursion, completed ones still working
    let mut run = [None::<f64>; 2];
    let mut held: [Vec<f64>; 2] = [vec![], vec![]];
    for (k, &(i, open)) in bars.iter().enumerate() {
        if order != 0. {
            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = open; t.signal_i = i; t.reason = "opposite signal".into(); out.push(t); }
            if side == 0. || side == order { cur = Some(trade(order, i, open, "open")); }
            order = 0.;
        }
        if !r[k].is_finite() { continue; }
        for (s, d, v) in [(0, 1., r[k]), (1, -1., 100. - r[k])] {
            // tops are read on 100 - RSI, so both sides are "below 30"
            if v < 30. { run[s] = Some(run[s].map_or(v, |e: f64| e.min(v))); continue; }
            if v == 30. { continue; }
            let Some(e) = run[s].take() else { continue };
            if held[s].iter().any(|a| (a - e).abs() <= 10.) {
                held[s].clear();
                if i >= from && cur.as_ref().map_or(true, |t| t.dir != d) { order = d; }
            } else {
                held[s].push(e);
            }
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

/// Saidenberg pdf p.285-287: stops at the open +/- a third of the average range, only after a large enough gap; out on the close.
fn vol_break(x: &Ctx, from: usize, to: usize, days: usize, extreme: bool, both: bool, side: f64) -> Vec<Trade> {
    let mut out = vec![];
    for i in from.max(days)..=to {
        let p = i - 1;
        let avg = (i - days..i).map(|j| x.h[j] - x.l[j]).sum::<f64>() / days as f64;
        let m = session(x, i);
        if m.is_empty() || !(avg > 0.) { continue; }
        let o = m[0].o;
        let gap = if extreme { (o - x.h[p]).max(x.l[p] - o) } else { (o - x.c[p]).abs() };
        if !(gap > (x.h[p] - x.l[p]) / 3.) { continue; }
        let mut levels: Vec<(f64, f64)> = [(1., o + avg / 3.), (-1., o - avg / 3.)].into_iter().filter(|l| side == 0. || side == l.0).collect();
        let mut pos: Option<(Trade, f64)> = None;
        for z in &m {
            let mut entered = false;
            if pos.is_none() {
                let hit = levels.iter().copied().enumerate().filter(|(_, (d, lv))| d * ((if *d > 0. { z.h } else { z.l }) - lv) >= 0.)
                    .min_by(|a, b| (a.1 .1 - z.o).abs().total_cmp(&(b.1 .1 - z.o).abs()));
                if let Some((k, (d, lv))) = hit {
                    let px = if d * (z.o - lv) > 0. { z.o } else { lv };
                    pos = Some((trade(d, i, px, "stop"), px * (1. - d * 0.005)));
                    entered = true;
                    if both { levels.remove(k); } else { levels.clear(); }
                }
            }
            if let Some((t, stop)) = &pos {
                let (d, stop) = (t.dir, *stop);
                if d * ((if d > 0. { z.l } else { z.h }) - stop) <= 0. {
                    let mut t = pos.take().unwrap().0;
                    t.exit_px = if !entered && d * (z.o - stop) < 0. { z.o } else { stop };
                    t.reason = "stop".into();
                    out.push(t);
                }
            }
        }
        if let Some((mut t, _)) = pos { t.exit_px = m[m.len() - 1].c; t.reason = "close".into(); out.push(t); }
    }
    out
}

/// The session's 1-minute bars (from 09:30) as 78-minute bars (open, high, low, close).
fn bars78(m: &[crate::intraday::Bar1]) -> Vec<(f64, f64, f64, f64)> {
    let mut out: Vec<(f64, f64, f64, f64)> = vec![];
    let mut slot = None;
    for b in m {
        let s = b.m.saturating_sub(570) / 78;
        match out.last_mut() {
            Some(o) if slot == Some(s) => { o.1 = o.1.max(b.h); o.2 = o.2.min(b.l); o.3 = b.c; }
            _ => { out.push((b.o, b.h, b.l, b.c)); slot = Some(s); }
        }
    }
    out
}

/// Krausz (p.158-164): entry at the close of the day the 5-day balance step turns, exit on a 78-minute close through step and HiLo.
fn balance(x: &Ctx, days: &[Vec<(f64, f64, f64, f64)>], from: usize, to: usize, pt: f64) -> Vec<Trade> {
    let step: Vec<f64> = (0..=to).map(|i| if i >= 4 { x.c[i - 4..=i].iter().sum::<f64>() / 5. } else { f64::NAN }).collect();
    let (mut hs, mut ls) = (std::collections::VecDeque::new(), std::collections::VecDeque::new());
    let avg = |q: &std::collections::VecDeque<f64>| if q.len() == 21 { q.iter().sum::<f64>() / 21. } else { f64::NAN };
    let a = |n: f64| 2. / (n + 1.);
    let (mut e5n, mut e5d, mut e26n, mut e26d, mut n, mut state) = (0., 0., 0., 0., 0usize, 0i8);
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for i in 0..=to {
        for &(o, h, l, c) in &days[i] {
            let (up, dn) = (avg(&hs), avg(&ls));
            if up.is_finite() {
                if c > up { state = 1; } else if c < dn { state = -1; }
            }
            let line = if state == 1 { dn } else { up };
            if let Some(t) = cur.as_ref() {
                let (d, x_pt) = (t.dir, pt * c);
                if i > t.legs[0].i && state != 0 && d * (line - c) > x_pt && d * (step[i - 1] - c) > x_pt {
                    let mut t = cur.take().unwrap();
                    t.exit_i = i; t.exit_px = c; t.signal_i = i; t.reason = "through the HiLo Activator and the balance step".into(); out.push(t);
                }
            }
            hs.push_back(h); ls.push_back(l);
            if hs.len() > 21 { hs.pop_front(); ls.pop_front(); }
            let (co, hl) = (c - o, h - l);
            if n == 0 { e5n = co; e5d = hl; e26n = co; e26d = hl; } else {
                e5n += a(5.) * (co - e5n); e5d += a(5.) * (hl - e5d);
                e26n += a(26.) * (e5n - e26n); e26d += a(26.) * (e5d - e26d);
            }
            n += 1;
        }
        if cur.is_some() || i < from.max(6) || i >= to || days[i].is_empty() || n < 100 || e26d <= 0. { continue; }
        for d in [1., -1.] {
            // the step's change is (close - close 5 days back) / 5; subtracting two averages turns a flat step into +-1e-13
            let turned = d * (x.c[i] - x.c[i - 5]) > 0. && d * (x.c[i - 1] - x.c[i - 6]) <= 0.;
            if turned && d * (x.c[i] - step[i]) > 0. && d * e26n > 0. && f64::from(state) == d {
                cur = Some(Trade { dir: d, legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i: i, exit_px: x.c[i], reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
            }
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

// Instrument admission: Etzkorn 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/etzkorn/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"metwo"|"mewwot") && (crate::books::metwo::reviewed(def.id)),
    label: "Mark Etzkorn ran these oscillator tests on nine futures markets (1984-1994) and printed the best lengths per market; the S&P 500 row is the default. Runs on indices, ETFs and stocks, US and India, are a declared application, not the author's test. Cash-index shorts are hypothetical exposure.",
    basis: "Mark Etzkorn, Trading with Oscillators (Wiley 1997), Ch.5 Simple Tests (p.62-69): MACD signal-line crossover, RSI 50-line and ROC equilibrium crossings as stop-and-reverse systems on the close (Tables 5.2-5.3, S&P 500 lengths by default), and his spike-reversal day rule in What Works in Online Trading (2001, p.125-132: 3% spike, out after eight days). Reviewed in authors/etzkorn/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn minutes_group_into_78_minute_bars() {
        let m = |m, c| crate::intraday::Bar1 { m, o: c, h: c + 1., l: c - 1., c };
        assert_eq!(bars78(&[m(570, 10.), m(647, 12.), m(648, 11.)]), vec![(10., 13., 9., 12.), (11., 12., 10., 11.)]);
    }
    #[test]
    fn tbond_october_takes_the_next_day_in_and_the_last_day_out() {
        // 2004: 23 and 31 October fall on a weekend
        let r: Vec<Row> = [("2004-10-22", 100.), ("2004-10-25", 101.), ("2004-10-29", 103.), ("2004-11-01", 90.), ("2005-10-21", 100.), ("2005-10-24", 102.)]
            .iter().map(|&(d, c)| Row { ticker: "T".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(TBOND_OCT, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].open), (1, 2, false));
        assert_eq!((t[1].legs[0].i, t[1].exit_i, t[1].open), (5, 5, true));
    }
}
