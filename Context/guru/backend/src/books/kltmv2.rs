//! George Kleinman, Trading Commodities and Financial Futures, 3rd ed. (2005), D056870: the rules approved by R4 #1198 that had no card.
//! Lane K6 (1 Jan 2027). Page numbers are PDF pages. Reference: authors/conv-1123/k6-rowsweep/ref.py.
use super::tselhs::Book;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kltmv";
const CORN: &str = "kltmv_corn_dates";
const ENERGY: &str = "kltmv_energy_spring";
const WHEAT: &str = "kltmv_wheat_season";
const FALSE_BREAK: &str = "kltmv_false_break";
const THIRD: &str = "kltmv_third_reversal";
const OI: &str = "kltmv_oi_trend";
const DAY: &str = "kltmv_reversal_day";
const STRONG: &str = "kltmv_strong_weak";
const ROUND: &str = "kltmv_round_number";
pub const IDS: &[&str] = &[CORN, ENERGY, WHEAT, FALSE_BREAK, THIRD, OI, DAY, STRONG, ROUND];
/// Cards the instrument policy admits beyond the futures rows (futures::CARDS).
pub const CASH: &[&str] = &[FALSE_BREAK, THIRD, ROUND];

const N_CORN: &str = "Unstated choices (2): (1) a date with no session: Saturday = the Friday close, Sunday = the Monday close, else the next session (the author's own rule for his dates in his later book); (2) the 15 cent stop and 15 cent target (his 'simple optimizing rule') are used, not the trailing stop he also mentions. Declared: continuous corn in place of the named delivery months; the orders work from the day after the entry, the stop first when one day reaches both; a trade still open at the next sale date or purchase date is closed there. The author calls the corn dates less reliable than the wheat dates.";
const N_ENERGY: &str = "Unstated choices (2): (1) bought at the close of the first session of March; (2) sold at the close of the first session of May. No stop is printed and none is added. The author reports a March low and a rise into May in more than 80% of years (his research, not reproduced here). Continuous heating oil and RBOB gasoline.";
const N_WHEAT: &str = "Unstated choices (2): (1) bought at the close of the first session of July (the harvest window June to July); (2) sold at the close of the first session of February (the peak window January to March). No stop is printed and none is added. Continuous winter wheat contracts.";
const N_FALSE: &str = "Unstated choices (4): (1) the consolidation is the high-low range of the 20 days before the break; (2) 'quickly' = a close back inside within 3 days, counting the day of the break, and the trade is made at that close; (3) stop beyond the extreme of the false break; (4) the target is the other side of the range. 'No new fundamental' cannot be tested. The orders work from the next day, the stop first when one day reaches both.";
const N_THIRD: &str = "Unstated choices (2): (1) a reversal day makes a new 20-day high and closes lower (a new 20-day low and closes higher); the move ends, and the count restarts, when the opposite 20-day extreme is made; (2) 'keep moving it' = the stop follows the previous day's high (short) or low (long), only in the trade's favour. A reversal has failed when its extreme is exceeded (p.185). Entry at the close of the third reversal day, whose extreme is the first stop.";
const N_OI: &str = "Unstated choices (3): (1) the price trend is the close against the close 20 days before; (2) open interest is rising or falling against its value 20 days before; (3) the position is closed when open interest stops rising. Rules 5 and 6 (trading ranges) are not run: the range is not defined. Open interest = all NSE futures on the index, a day's figure is used from the next open. Expiry days lower open interest.";
const N_DAY: &str = "Unstated choice (1): the author trades only days he judges to be trending; every day is traded. Bars of 18 minutes (his choice; 15 to 45 allowed), 23 and 30 bar simple averages and a 9 bar RSI that run on across days. A set-up bar is the first close above both averages after a close below both; the buy stop is one tick above its high and holds to the end of that day or until the opposite set-up (mirror for sales). RSI is read on the set-up bar. The opposite signal is the first stop; his 4%-of-equity cap is position sizing and is not run. When one minute reaches both the entry and the stop, the stop is taken.";
const N_STRONG: &str = "Unstated choices (4): (1) strength is the percent change; (2) over 20 days; (3) each market's own trend is its close against its 20-day average; (4) the position is closed when the market is no longer the stronger (weaker) or its trend turns. Gold and silver, the book's pair: each market is traded on its own card, long as the stronger, short as the weaker. Signals at the close, filled at the next close. Changes are measured on the back-adjusted series against the unadjusted price.";
const N_ROUND: &str = "Unstated choices (3): (1) significant numbers are steps of one tenth of the price's power of ten (400, 410; 22,000, 23,000); (2) the book's example as shares of the number: buy stop 0.25% above (401), protective stop 1% below (396), mirrored for sales; (3) held until the protective stop or the opposite order fills. On futures the number is read on the unadjusted price of the day before. When one day reaches both orders the sale is taken.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, needs_series: &'static [&'static str], rules, notes| StrategyDef {
        id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None };
    vec![
        d(CORN, "Voice from the Tomb: corn bought on 1 March and 25 June, 15 cent stop and target", "Kleinman · Seasonals (pdf p.72-73)", "Long", &[], &[
            "E|\"Buy July corn on March 1; Sell July corn on May 20; Buy December corn on June 25; Sell December and March corn on August 10\" (p.72)",
            "X|\"use a 15¢ per bushel stop to make 15¢ per bushel\" (p.73)"], N_CORN),
        d(ENERGY, "Heating oil and gasoline spring low: buy March, sell May", "Kleinman · Seasonals (pdf p.130)", "Long", &[], &[
            "E|\"heating oil makes a bottom in March, rising in price into May. The same scenario applies to gasoline\" (p.130)",
            "X|sold in May"], N_ENERGY),
        d(WHEAT, "Winter wheat harvest low: buy at harvest, sell January to March", "Kleinman · Seasonals (pdf p.136)", "Long", &[], &[
            "E|\"Winter wheat tends to bottom out in the June to July period (harvest time)\" (p.136)",
            "X|\"and peaks in January to March when supplies are depleted\" (p.136)"], N_WHEAT),
        d(FALSE_BREAK, "False breakout: trade against a break of the range that comes straight back", "Kleinman · Breakouts (pdf p.162-163, 271)", "Long/Short", &[], &[
            "F|\"the market quickly bounces back above 95 as the shorts are covered\" (p.163)",
            "E|\"it's most likely a false breakout if the market again trades back into the consolidation range ... a reversal play will likely be the best course of action\" (p.271)",
            "X|stop beyond the false break, target at the other side of the range"], N_FALSE),
        d(THIRD, "George's third reversal: enter on the third reversal day after two that failed", "Kleinman · Reversals (pdf p.186)", "Long/Short", &[], &[
            "F|\"The third reversal (after two previous reversal failures) works more often than not.\" (p.186)",
            "E|\"Look to enter a position against the major trend on the close of the reversal day\" (p.186)",
            "X|\"place your stop at the extreme of the day, and keep moving it as the market moves your way\" (p.186)"], N_THIRD),
        d(OI, "Open interest trend rules: trade the price trend while open interest rises", "Kleinman · Open interest (pdf p.196-197)", "Long/Short", &[super::mhnats::FUT_OI], &[
            "E|\"If prices are in an uptrend and open interest is rising, this is a bullish sign.\" (p.196)",
            "E|\"If prices are in a downtrend and open interest is rising, this is a bearish sign.\" (p.196)",
            "X|\"If prices are in an uptrend and open interest is falling, this is a bearish sign.\" (p.196; mirror p.197)"], N_OI),
        d(DAY, "Day trend reversal: 18-minute close through the 23 and 30 bar averages, stop beyond that bar", "Kleinman · A day trader's secrets (pdf p.248-249)", "Long/Short", &[], &[
            "F|\"for a long set-up to occur, the market must have one bar close above both averages (if previously below)\" (p.248)",
            "E|\"When the high of a long set-up bar is exceeded, a buy signal is generated\"; \"Take a buy signal only when the RSI is less than 60\", a sell only above 40 (p.248)",
            "X|first stop the reversal signal; RSI above 75 (below 25): stop to the previous bar's low (high); else out at the close (p.248-249)"], N_DAY),
        d(STRONG, "Relative strength: buy the stronger of gold and silver, sell the weaker, each with its own trend", "Kleinman · Secret 23 (pdf p.272)", "Long/Short", &[], &[
            "E|\"follow the trend of each market and always buy the strong one and sell the weak one\" (p.272)",
            "X|the position is closed when that no longer holds"], N_STRONG),
        d(ROUND, "Round-number breakout: buy stop just above a significant number, stop just below it", "Kleinman · Stop orders (pdf p.61)", "Long/Short", &[], &[
            "E|\"if a trader believes gold can trade above the psychologically significant $400 mark ... He places a buy stop at 401\" (p.61)",
            "X|\"the trader can place a sell stop at, say, 396, to limit losses\" (p.61)"], N_ROUND),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let v = match id { CORN => "Corn dates", ENERGY => "Energy spring low", WHEAT => "Wheat harvest low", FALSE_BREAK => "False breakout", THIRD => "Third reversal", OI => "Open interest trend", DAY => "Day trend reversal", STRONG => "Stronger of a pair", ROUND => "Round-number breakout", _ => return None };
    Some(("kltmv_rules", "Kleinman rules", v))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        CORN => vec![p("cents", "Stop and target, cents", 15., 1., 100., 1.)],
        ENERGY => vec![p("in", "Buy month", 3., 1., 12., 1.), p("out", "Sell month", 5., 1., 12., 1.)],
        WHEAT => vec![p("in", "Buy month", 7., 1., 12., 1.), p("out", "Sell month", 2., 1., 12., 1.)],
        FALSE_BREAK => vec![p("range", "Range, days", 20., 5., 250., 1.), p("back", "Days to come back (with the break day)", 3., 1., 20., 1.)],
        THIRD => vec![p("move", "Days of the move's high or low", 20., 5., 100., 1.), p("count", "Which reversal is traded", 3., 1., 5., 1.)],
        OI => vec![p("price", "Price trend, days", 20., 2., 250., 1.), p("oi", "Open interest change, days", 20., 2., 250., 1.)],
        DAY => vec![p("bar", "Bar, minutes", 18., 15., 45., 1.), p("fast", "Fast average", 23., 5., 60., 1.), p("slow", "Slow average", 30., 10., 100., 1.)],
        STRONG => vec![p("len", "Strength and trend, days", 20., 5., 250., 1.)],
        ROUND => vec![p("buy", "Entry beyond the number, %", 0.25, 0., 2., 0.05), p("stop", "Stop on the other side, %", 1., 0.1, 5., 0.05)],
        _ => return None,
    })
}

/// The bar of date `m`/`d` in every year: the next session when there is none; a `printed` date on a Saturday takes Friday.
fn dated(x: &Ctx, m: u32, d: u32, printed: bool) -> Vec<usize> {
    let n = x.r.len();
    let (y0, y1): (i32, i32) = (x.r[0].date[..4].parse().unwrap_or(0), x.r[n - 1].date[..4].parse().unwrap_or(0));
    (y0..=y1).filter_map(|y| {
        let t = format!("{y:04}-{m:02}-{d:02}");
        if t.as_str() < &x.r[0].date[..10] { return None; }
        let wd = (crate::day_number(&t) + 3).rem_euclid(7); // Monday = 0
        if printed && wd == 5 { x.r.iter().rposition(|r| r.date.as_str() < t.as_str()) } else { x.r.iter().position(|r| r.date.as_str() >= t.as_str()) }
    }).collect()
}
/// Fill of a resting stop (`stop` true) or target for a position of side `d` on bar t.
fn hit(x: &Ctx, t: usize, d: f64, level: f64, stop: bool) -> Option<f64> {
    let below = (d > 0.) == stop;
    if below { (x.l[t] <= level).then(|| x.o[t].min(level)) } else { (x.h[t] >= level).then(|| x.o[t].max(level)) }
}
fn max(v: &[f64]) -> f64 { v.iter().copied().fold(f64::MIN, f64::max) }
fn min(v: &[f64]) -> f64 { v.iter().copied().fold(f64::MAX, f64::min) }

/// Buy at the close of each `ins` bar, out at the close of the next `outs` bar; `w` > 0 adds a stop and target `w` points away.
fn seasonal(x: &Ctx, from: usize, to: usize, ins: &[usize], outs: &[usize], w: f64) -> Vec<Trade> {
    let mut pos = Book::new();
    let (mut stop, mut tgt) = (0., 0.);
    for t in from..=to {
        if pos.side() > 0. {
            if w > 0. {
                if let Some(px) = hit(x, t, 1., stop, true).filter(|_| x.o[t] < tgt) { pos.exit(t, px, "Stop"); }
                else if let Some(px) = hit(x, t, 1., tgt, false) { pos.exit(t, px, "Target"); }
            }
            if outs.contains(&t) { pos.exit(t, x.c[t], "exit date"); }
        }
        if pos.side() == 0. && t < to && ins.contains(&t) { pos.enter(1., t, x.c[t], "close"); stop = x.c[t] - w; tgt = x.c[t] + w; }
    }
    pos.done(to, x.c[to])
}

fn false_break(x: &Ctx, from: usize, to: usize, n: usize, back: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    let (mut stop, mut tgt) = (0., 0.);
    // (break bar, range low, range high) of the latest break on each side: [below, above]
    let mut brk: [Option<(usize, f64, f64)>; 2] = [None, None];
    for t in n..=to {
        if pos.side() != 0. {
            let d = pos.side();
            if let Some(px) = hit(x, t, d, stop, true).filter(|_| d * (x.o[t] - tgt) < 0.) { pos.exit(t, px, "Stop"); }
            else if let Some(px) = hit(x, t, d, tgt, false) { pos.exit(t, px, "Target"); }
        }
        let (lo, hi) = (min(&x.l[t - n..t]), max(&x.h[t - n..t]));
        if x.l[t] < lo && x.c[t - 1] >= lo && brk[0].is_none() { brk[0] = Some((t, lo, hi)); }
        if x.h[t] > hi && x.c[t - 1] <= hi && brk[1].is_none() { brk[1] = Some((t, lo, hi)); }
        for (k, d) in [(0, 1.), (1, -1.)] {
            let Some((b, lo, hi)) = brk[k] else { continue };
            let inside = if d > 0. { x.c[t] > lo } else { x.c[t] < hi };
            if inside && t >= from && t < to && pos.side() == 0. {
                pos.enter(d, t, x.c[t], "close");
                stop = if d > 0. { min(&x.l[b..=t]) } else { max(&x.h[b..=t]) };
                tgt = if d > 0. { hi } else { lo };
            }
            if inside || t + 1 >= b + back { brk[k] = None; }
        }
    }
    pos.done(to, x.c[to])
}

fn third_reversal(x: &Ctx, from: usize, to: usize, n: usize, count: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    let mut stop = 0.;
    // [top reversals, bottom reversals]: (how many so far, extreme of the last one)
    let mut seen = [(0usize, f64::NAN); 2];
    for t in n..=to {
        if pos.side() != 0. {
            let d = pos.side();
            if let Some(px) = hit(x, t, d, stop, true) { pos.exit(t, px, "Stop"); }
        }
        let new_high = x.h[t] > max(&x.h[t - n..t]);
        let new_low = x.l[t] < min(&x.l[t - n..t]);
        if new_low { seen[0] = (0, f64::NAN); }
        if new_high { seen[1] = (0, f64::NAN); }
        for (k, d) in [(0, -1.), (1, 1.)] {
            let rev = if d < 0. { new_high && x.c[t] < x.c[t - 1] } else { new_low && x.c[t] > x.c[t - 1] };
            let ext = if d < 0. { x.h[t] } else { x.l[t] };
            // a further reversal counts only when it exceeds (so has failed) the one before
            if !rev || (seen[k].0 > 0 && d * (ext - seen[k].1) >= 0.) { continue; }
            seen[k] = (seen[k].0 + 1, ext);
            if seen[k].0 == count {
                if t >= from && t < to && pos.side() != d { pos.enter(d, t, x.c[t], "close"); stop = ext; }
                seen[k] = (0, f64::NAN);
            }
        }
        if pos.side() != 0. && pos.entry_bar().is_some_and(|e| e < t) {
            stop = if pos.side() > 0. { f64::max(stop, x.l[t]) } else { f64::min(stop, x.h[t]) };
        }
    }
    pos.done(to, x.c[to])
}

fn oi_trend(x: &Ctx, oi: &[f64], from: usize, to: usize, np: usize, no: usize) -> Vec<Trade> {
    let mut pos = Book::new();
    let mut pend: Option<f64> = None; // side wanted at the next open
    for t in from..=to {
        if let Some(d) = pend.take() {
            if d == 0. { pos.exit_next(t, x.o[t], "open interest stopped rising"); } else { pos.enter(d, t, x.o[t], "open"); }
        }
        if t < np.max(no) || t >= to || !oi[t].is_finite() || !oi[t - no].is_finite() { continue; }
        let ch = x.c[t] - x.c[t - np];
        let want = if oi[t] > oi[t - no] && ch != 0. { ch.signum() } else { 0. };
        if want != pos.side() { pend = Some(want); }
    }
    pos.done(to, x.c[to])
}

fn strong_weak(x: &Ctx, from: usize, to: usize, n: usize) -> Option<Vec<Trade>> {
    let other = match crate::futures::ctx_market(x)?.sym { "&GC" => "&SI", "&SI" => "&GC", _ => return None };
    let (raw, b) = (x.series("RAW.Close")?, x.series(&format!("{other}.Close"))?);
    let b_raw = x.series(&format!("{other}.RAW.Close"))?;
    let a = &x.c[..];
    let mean = |v: &[f64], t: usize| v[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let mut pos = Book::new();
    let mut pend: Option<f64> = None;
    for t in from..=to {
        if let Some(d) = pend.take() {
            if d == 0. { pos.exit(t, a[t], "no longer the stronger or weaker"); } else { pos.enter(d, t, a[t], "close"); }
        }
        if t < n || t >= to { continue; }
        let (mine, theirs) = ((a[t] - a[t - n]) / raw[t - n], (b[t] - b[t - n]) / b_raw[t - n]);
        let (ma, mb) = (mean(a, t), mean(b, t));
        if !(mine.is_finite() && theirs.is_finite() && ma.is_finite() && mb.is_finite()) { continue; }
        let want = if mine > theirs && a[t] > ma { 1. } else if mine < theirs && a[t] < ma { -1. } else { 0. };
        if want != pos.side() { pend = Some(want); }
    }
    Some(pos.done(to, a[to]))
}

/// The nearest round number strictly above (`up`) or below `p`: steps of one tenth of its power of ten.
fn round_level(p: f64, up: bool) -> f64 {
    let step = 10f64.powf(p.log10().floor() - 1.);
    let k = p / step;
    if up { ((k + 1e-9).floor() + 1.) * step } else { ((k - 1e-9).ceil() - 1.) * step }
}
fn round_number(x: &Ctx, from: usize, to: usize, off: f64, stop: f64) -> Vec<Trade> {
    let mut pos = Book::new();
    let mut guard = 0.;
    // futures bars are back-adjusted: the round number is read on the traded (unadjusted) price
    let raw = crate::futures::ctx_market(x).and_then(|_| x.series("RAW.Close"));
    for t in from.max(1)..=to {
        let shift = raw.map_or(0., |r| r[t - 1] - x.c[t - 1]);
        let p = x.c[t - 1] + shift;
        if !(p > 0.) { continue; }
        let (up, dn) = (round_level(p, true), round_level(p, false));
        let (buy, sell) = (up * (1. + off) - shift, dn * (1. - off) - shift);
        let held = pos.side();
        if held != 0. {
            if let Some(px) = hit(x, t, held, guard, true) { pos.exit(t, px, "Stop"); }
        }
        if t == to { break; }
        // the sale first: on a day that reaches both orders the order within the day is unknown
        if x.l[t] <= sell && pos.side() >= 0. && held >= 0. {
            pos.enter(-1., t, x.o[t].min(sell), "stop");
            guard = dn * (1. + stop) - shift;
        } else if x.h[t] >= buy && pos.side() <= 0. && held <= 0. {
            pos.enter(1., t, x.o[t].max(buy), "stop");
            guard = up * (1. - stop) - shift;
        }
    }
    pos.done(to, x.c[to])
}

/// Day cards on N-minute bars; fills walk the 1-minute bars inside each.
fn day_trades(fb: &super::k4x::Fb, from: usize, fast: usize, slow: usize, tick: f64) -> Vec<Trade> {
    let n = fb.c.len();
    let sma = |k: usize, len: usize| (k + 1 >= len).then(|| fb.c[k + 1 - len..=k].iter().sum::<f64>() / len as f64);
    // Wilder RSI, 9 bars
    let mut rsi = vec![f64::NAN; n];
    let (mut up, mut dn) = (0., 0.);
    for k in 1..n {
        let ch = fb.c[k] - fb.c[k - 1];
        let (g, l) = (ch.max(0.), (-ch).max(0.));
        if k <= 9 { up += g / 9.; dn += l / 9.; } else { up += (g - up) / 9.; dn += (l - dn) / 9.; }
        if k >= 9 { rsi[k] = if dn == 0. { 100. } else { 100. - 100. / (1. + up / dn) }; }
    }
    let mut out: Vec<Trade> = vec![];
    let mut side = 0.; // last close beyond both averages
    let mut order: [Option<f64>; 2] = [None, None]; // [buy stop, sell stop] of the set-up bars
    let mut take = [false, false]; // RSI filter of each set-up
    let mut pos: Option<(f64, f64, Option<f64>)> = None; // side, entry price, trailing stop
    for k in 0..n {
        let i = fb.day[k];
        if k == 0 || fb.day[k - 1] != i { order = [None, None]; }
        if i >= from {
            for m in &fb.m[k] {
                if let Some((d, e, trail)) = pos {
                    // the stop: the opposite signal's level, or the trailing stop when nearer
                    let opp = order[if d > 0. { 1 } else { 0 }];
                    let s = match (opp, trail) { (Some(a), Some(b)) => Some(if d > 0. { a.max(b) } else { a.min(b) }), (a, b) => a.or(b) };
                    if let Some(s) = s.filter(|&s| if d > 0. { m.l <= s } else { m.h >= s }) {
                        let px = if d > 0. { m.o.min(s) } else { m.o.max(s) };
                        out.push(day_trade(d, i, e, px, "Stop"));
                        pos = None;
                    }
                }
                if pos.is_none() {
                    for (j, d) in [(0, 1.), (1, -1.)] {
                        let Some(lv) = order[j] else { continue };
                        if !(if d > 0. { m.h >= lv } else { m.l <= lv }) { continue; }
                        order[j] = None;
                        if !take[j] { continue; }
                        let px = if d > 0. { m.o.max(lv) } else { m.o.min(lv) };
                        // the same minute reaching the stop too is taken as stopped (order unknown)
                        match order[1 - j].filter(|&s| if d > 0. { m.l <= s } else { m.h >= s }) {
                            Some(s) => out.push(day_trade(d, i, px, s, "Stop (same minute)")),
                            None => pos = Some((d, px, None)),
                        }
                        break;
                    }
                }
            }
            if fb.last[k] {
                if let Some((d, e, _)) = pos.take() { out.push(day_trade(d, i, e, fb.c[k], "close of day")); }
            } else if let Some((d, _, trail)) = pos.as_mut() {
                if (*d > 0. && rsi[k] > 75.) || (*d < 0. && rsi[k] < 25.) || trail.is_some() {
                    let s = if *d > 0. { fb.l[k] } else { fb.h[k] };
                    *trail = Some(trail.map_or(s, |t| if *d > 0. { t.max(s) } else { t.min(s) }));
                }
            }
        }
        let (Some(a), Some(b)) = (sma(k, fast), sma(k, slow)) else { continue };
        let c = fb.c[k];
        let now = if c > a && c > b { 1. } else if c < a && c < b { -1. } else { continue };
        if side != 0. && now != side {
            let j = if now > 0. { 0 } else { 1 };
            order[j] = Some(if now > 0. { fb.h[k] + tick } else { fb.l[k] - tick });
            take[j] = if now > 0. { rsi[k] < 60. } else { rsi[k] > 40. };
            // a new set-up takes the place of the opposite entry order, which stays as the stop of a held position
            if pos.is_none() { order[1 - j] = None; }
        }
        side = now;
    }
    out
}
fn day_trade(dir: f64, i: usize, e: f64, px: f64, why: &str) -> Trade {
    Trade { dir, legs: vec![crate::connors::Leg { i, px: e, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let defs = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| defs.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    Some(match id {
        CORN => {
            let mut ins = dated(x, 3, 1, true);
            ins.extend(dated(x, 6, 25, true));
            let mut outs = dated(x, 5, 20, true);
            outs.extend(dated(x, 8, 10, true));
            seasonal(x, from, to, &ins, &outs, g("cents").max(0.))
        }
        ENERGY | WHEAT => seasonal(x, from, to, &dated(x, u("in") as u32, 1, false), &dated(x, u("out") as u32, 1, false), 0.),
        FALSE_BREAK => false_break(x, from, to, u("range"), u("back")),
        THIRD => third_reversal(x, from, to, u("move"), u("count")),
        OI => x.series(super::mhnats::FUT_OI).map_or(vec![], |oi| oi_trend(x, oi, from, to, u("price"), u("oi"))),
        STRONG => strong_weak(x, from, to, u("len")).unwrap_or_default(),
        ROUND => round_number(x, from, to, g("buy") / 100., g("stop") / 100.),
        _ => {
            let tick = if x.r[from].ticker.starts_with("NIFTY") { 0.05 } else { 0.01 };
            // bars from the start of the file so that the averages are warm at `from`
            super::k4x::fut_bars_prices(x, from.saturating_sub(10), to, u("bar") as u16).map_or(vec![], |fb| day_trades(&fb, from, u("fast"), u("slow"), tick))
        }
    })
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &StrategyDef| def.book == BOOK && (CASH.contains(&def.id) || def.id == OI),
    label: "Indian application of a US-market rule: the book trades futures; here the price rule runs on the index, fund or stock itself. The open-interest card reads the NSE index futures open interest and trades NIFTY 50 / NIFTYBANK.",
    basis: "George Kleinman, Trading Commodities and Financial Futures (3rd ed.), pages on the cards (R4 #1198). Independent Python reference authors/conv-1123/k6-rowsweep/ref.py.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(px: &[(&str, f64, f64, f64, f64)]) -> Vec<Row> {
        px.iter().map(|&(d, open, high, low, close)| Row { ticker: "T".into(), date: d.into(), open, high, low, close, volume: None }).collect()
    }
    /// 1 March 2025 is a Saturday: corn is bought at Friday's close; the target is 15 points above.
    #[test]
    fn corn_buys_friday_for_a_saturday_date() {
        let r = bars(&[("2025-02-27", 400., 401., 399., 400.), ("2025-02-28", 400., 402., 399., 401.), ("2025-03-03", 401., 405., 400., 404.), ("2025-03-04", 404., 420., 403., 418.), ("2025-03-05", 418., 419., 417., 418.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(CORN, &x, 0, 4, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].signal_i), (1, 1, 401., 3, 416., 3));
    }
    #[test]
    fn round_levels_and_daily_rules_keep_one_position() {
        assert_eq!((round_level(400., true), round_level(399., true), round_level(400., false), round_level(22000., true)), (410., 400., 390., 23000.));
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        for id in [FALSE_BREAK, THIRD, ROUND] {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            for z in &t { assert!(z.signal_i == z.exit_i, "{id}: signal_i is the exit bar"); }
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i, "{id}"); }
        }
        for id in IDS { assert!(family_of(id).is_some() && params(id).is_some(), "{id}"); }
    }
}
