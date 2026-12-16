//! JB Marwood, "How to Beat Wall Street" (The New Minimalist, 2013, updated 2015), ch.6 "Trading systems" (book p.172-200). Book id `htbws`.
//! Source: research share "Joe Marwood System - Document files/How to beat wall street/HTBWS PRINT LATEST.pdf" (text via booktext.py; PDF page = book page).
//! The book tests twenty portfolio systems on S&P 500 stocks (weekly data unless marked, 10 positions, 0.2% commission each way, no stops, ranking by RSI).
//! Coded here: the single-stock signal rules the text defines completely (systems 1, 2, 3, 4, 7, 8, 9, 11, 14). Not coded (reason in the card notes of
//! the catalogue record): 5 (daily slope, weekly entry, contradictory), 6 (dollar cost averaging, no signal), 10 (n and ADX level not given),
//! 12 (TRI not defined), 13 (VPI not defined), 15 (VIX "downtrend" not defined), 16 (TED spread / LIBOR not held), 17 (EMA-gradient filter not given),
//! 18, 19 (COT filter), 20 (ranking rules of a portfolio).
use crate::books::aanwr::week;
use crate::books::chbta2::ema;
use crate::books::lg3k::tr;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "htbws";
const IDS: [&str; 9] = ["htbws_s1_ma_cross", "htbws_s2_four_up", "htbws_s3_noise", "htbws_s4_noise_ls", "htbws_s7_donchian", "htbws_s8_donchian_ema", "htbws_s9_tema", "htbws_s11_rsi", "htbws_s14_gap"];
macro_rules! gen_note { () => { "Book test: S&P 500 stocks 1 Aug 2000 - 1 Aug 2010 (Norgate), a PORTFOLIO of at most 10 equal positions chosen by RSI ranking, 0.2% commission each way, no stops (p.179-180); this card runs the rule on one stock, so the book's portfolio figures are not comparable." } }

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Ch.6 Trading systems", session: 0, dir, status: Status::Live, needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(IDS[0], "System 1: weekly 10/18 moving-average crossover (long only)", "Long", &[
            "E|\"buys a stock when the 10-week moving average crosses over the 18-week moving average\" (p.181)",
            "X|\"sells it when it crosses back under\" (p.181)",
            "F|\"The weekly moving average is calculated using the open price while entries and exits are initiated on the close\" (p.181)"],
            concat!("Book: 281 trades, 49% winners, CAR 13.37% (portfolio). The averages are simple (\"moving average\"). ", gen_note!())),
        d(IDS[1], "System 2: four weeks up in a row (long only)", "Long", &[
            "E|\"enters a position after a stock has opened higher 4 weeks in a row\" (p.182)",
            "X|\"sells when the 10-week EMA crosses under the 15-week EMA\" (p.182)",
            "F|Read (4 declared choices): (1) each of the last 4 weekly opens is above the open before it; (2) entry at that week's close (no time is given); (3) EMAs of the weekly close (no price is given); (4) the exit is the cross event itself, so a position entered while the 10-week EMA is already under the 15-week EMA stays until the next cross-under"],
            concat!("Book: 198 trades, 53% winners, CAR 14.21% (portfolio). ", gen_note!())),
        d(IDS[2], "System 3: trading the noise (long only)", "Long", &[
            "F|\"N = (Low/Open) + (Close/High) + (Open/High) + (Low/Close)\", weekly (p.183)",
            "E|\"A 5-week moving average is then taken of the noise (N) and a position is entered when N is above 3.8\" (p.183)",
            "X|\"A sell order is initiated when N drops back below 3.64\" (p.183)",
            "F|\"Noise is calculated using the previous week's data and positions are entered on the close\" (p.183): read as the signal from the last completed week, filled at the close of the following week"],
            concat!("Book: 29 trades, 51.7% winners, CAR 21.99% (portfolio). The 5-week average is simple. ", gen_note!())),
        d(IDS[3], "System 4: trading the noise plus shorts", "Long/Short", &[
            "E|System 3 plus \"Short positions are entered when the noise drops below 3.64\" (p.184)",
            "X|\"and covered when the noise moves above 3.8\" (p.184)"],
            concat!("Book: 40 trades, 67.5% winners, CAR 23.93% (portfolio). Between 3.64 and 3.8 the position is kept. ", gen_note!())),
        d(IDS[4], "System 7: Donchian-style weekly breakout", "Long/Short", &[
            "E|\"enters a position on the open after a 55-week high\"; \"Shorts are entered after a 75-week low\" (p.187)",
            "X|\"sells on the open after a 20-week low\"; shorts \"covered after a 30-week high\" (p.187)",
            "F|Read: a 55-week high = the week's high is the highest of the last 55 weeks (that week included); the order fills at the next week's open"],
            concat!("Book: 135 trades, 40% winners, CAR 14.97% (portfolio); the book limits shorts to 5 of the 10 positions (a portfolio rule, not coded). ", gen_note!())),
        d(IDS[5], "System 8: weekly breakout with EMA confirmation", "Long/Short", &[
            "E|System 7, \"longs are entered on a breakout but only if the 5-week EMA is above the 20-week EMA. Similarly, shorts are entered only if the 50 week EMA is below the 40 week EMA\" (p.188)",
            "X|Exits as system 7 (20-week low sells, 30-week high covers) (p.188)",
            "F|The short filter is coded as printed (50-week EMA below the 40-week EMA); EMAs of the weekly close"],
            concat!("Book: 124 trades, 41.1% winners, CAR 17.49% (portfolio). ", gen_note!())),
        d(IDS[6], "System 9: weekly 80/95 TEMA crossover", "Long/Short", &[
            "E|\"goes long when the 80-week TEMA crosses over the 95-week TEMA and goes short when the opposite occurs\" (p.189)",
            "X|The opposite cross closes the position and reverses it (p.189)",
            "F|Read: TEMA = 3 EMA - 3 EMA(EMA) + EMA(EMA(EMA)) of the weekly close; always in the market after the first cross; fills at the close of the crossing week; declared warm-up reading (1 of the 2 choices): no signal until the slower TEMA exists (3(95-1)+1 = 283 weeks), so the first trades do not open on the EMA seed"],
            concat!("Book: 81 trades, 53.1% winners, CAR 23.07% (portfolio). ", gen_note!())),
        d(IDS[7], "System 11: daily RSI(14) 70/30 trend rule", "Long/Short", &[
            "E|\"buys when the 14-day RSI crosses 70\" (p.191)",
            "X|\"It exits when the RSI crosses under 30 and the reverse is true for shorts\" (p.191)",
            "F|\"Since RSI is calculated using the closing price, this model trades on the next day's open\" (p.191)",
            "F|Read: a long is exited, and a short entered, on the cross under 30; a short is covered, and a long entered, on the cross over 70 (always in the market after the first cross); Wilder RSI"],
            concat!("Book: 154 trades, 46.1% winners, CAR 18.23% (portfolio, risk doubled, with an equity-curve position-size filter that is not defined and not coded). ", gen_note!())),
        d(IDS[8], "System 14: trading the gap (long only)", "Long", &[
            "E|\"buys a stock when it opens 1% lower than the previous week's low\" (p.194)",
            "X|\"exits the position at the end of the week\" (p.194)"],
            concat!("Book: 231 trades, 51.5% winners, CAR 51.49% (portfolio, risk increased). Weekly bars: bought at the week's open, sold at its close. ", gen_note!())),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    IDS.contains(&id).then_some(("htbws", "How to Beat Wall Street (Marwood)", "Ch.6 single-stock signal rules"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "htbws_s1_ma_cross" => vec![p("fast", "Fast weekly MA (open)", 10., 2., 40., 1.), p("slow", "Slow weekly MA (open)", 18., 3., 80., 1.)],
        "htbws_s2_four_up" => vec![p("weeks", "Weeks up in a row", 4., 2., 8., 1.), p("fast", "Fast EMA", 10., 2., 40., 1.), p("slow", "Slow EMA", 15., 3., 60., 1.)],
        "htbws_s3_noise" | "htbws_s4_noise_ls" => vec![p("avg", "Noise average weeks", 5., 2., 20., 1.), p("hi", "Noise above (smooth)", 3.8, 3., 4., 0.01), p("lo", "Noise below (noisy)", 3.64, 3., 4., 0.01)],
        "htbws_s7_donchian" | "htbws_s8_donchian_ema" => vec![p("lb", "Long breakout weeks", 55., 5., 100., 1.), p("lx", "Long exit weeks", 20., 3., 60., 1.), p("sb", "Short breakout weeks", 75., 5., 120., 1.), p("sx", "Short exit weeks", 30., 3., 60., 1.)],
        "htbws_s9_tema" => vec![p("fast", "Fast TEMA weeks", 80., 5., 120., 1.), p("slow", "Slow TEMA weeks", 95., 6., 150., 1.)],
        "htbws_s11_rsi" => vec![p("n", "RSI days", 14., 2., 30., 1.), p("up", "Upper level", 70., 55., 90., 1.), p("dn", "Lower level", 30., 10., 45., 1.)],
        "htbws_s14_gap" => vec![p("gap", "Open below the previous week's low by (fraction)", 0.01, 0., 0.1, 0.005)],
        _ => return None,
    })
}

struct Wk { first: usize, last: usize, o: f64, h: f64, l: f64, c: f64 }
fn weeks(x: &Ctx, to: usize) -> Vec<Wk> {
    let mut w: Vec<Wk> = vec![];
    let mut cur = i64::MIN;
    for i in 0..=to {
        let k = week(&x.r[i].date);
        if k != cur { w.push(Wk { first: i, last: i, o: x.o[i], h: x.h[i], l: x.l[i], c: x.c[i] }); cur = k; }
        else { let b = w.last_mut().unwrap(); b.last = i; b.h = b.h.max(x.h[i]); b.l = b.l.min(x.l[i]); b.c = x.c[i]; }
    }
    w
}
fn sma(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 >= n { v[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } else { f64::NAN }).collect()
}
fn tema(v: &[f64], n: usize) -> Vec<f64> {
    let (a, b, c) = { let a = ema(v, n); let b = ema(&a, n); let c = ema(&b, n); (a, b, c) };
    // a TEMA needs three chained EMAs: no value before 3(n-1)+1 bars (reviewer REV-1215-K5-cat: no signal on the seed)
    (0..v.len()).map(|i| if i < 3 * (n - 1) { f64::NAN } else { 3. * a[i] - 3. * b[i] + c[i] }).collect()
}
fn hi_n(v: &[f64], w: usize, n: usize) -> f64 { if w + 1 < n { f64::NAN } else { v[w + 1 - n..=w].iter().copied().fold(f64::NEG_INFINITY, f64::max) } }
fn lo_n(v: &[f64], w: usize, n: usize) -> f64 { if w + 1 < n { f64::NAN } else { v[w + 1 - n..=w].iter().copied().fold(f64::INFINITY, f64::min) } }
fn up(a: &[f64], b: &[f64], i: usize) -> bool { i > 0 && a[i] > b[i] && a[i - 1] <= b[i - 1] }
fn dn(a: &[f64], b: &[f64], i: usize) -> bool { i > 0 && a[i] < b[i] && a[i - 1] >= b[i - 1] }

/// Position changes as (daily bar, price, new position, why), from a weekly state machine.
/// `f(w, pos)` is evaluated on the close of completed week w and returns the wanted position (None = keep); `at_open`: filled at the
/// next week's open, else at the close of w. The last loaded week is incomplete and makes no signal. Trading starts at the first week at or after `from`.
fn sim(x: &Ctx, from: usize, to: usize, at_open: bool, f: &dyn Fn(&[Wk], usize, f64) -> Option<f64>) -> Vec<Trade> {
    let wk = weeks(x, to);
    let mut out = vec![];
    let mut pos = 0.0; let mut cur: Option<(f64, usize, f64)> = None;
    for w in 0..wk.len().saturating_sub(1) {
        if wk[w].first < from { continue; }
        let Some(t) = f(&wk, w, pos) else { continue };
        if t == pos { continue; }
        let (i, px) = if at_open { (wk[w + 1].first, wk[w + 1].o) } else { (wk[w].last, wk[w].c) };
        if i > to { continue; }
        if let Some((d, ei, epx)) = cur.take() { out.push(tr(d, ei, epx, i, px, "Exit signal", "close", false)); }
        if t != 0. { cur = Some((t, i, px)); }
        pos = t;
    }
    if let Some((d, ei, epx)) = cur { out.push(tr(d, ei, epx, to, x.c[to], "open", "close", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.c.len() { return None; }
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let u = |k: &str| g(k).round().max(1.) as usize;
    let wk = weeks(x, to);
    let (wo, wh, wl, wc): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = (wk.iter().map(|b| b.o).collect(), wk.iter().map(|b| b.h).collect(), wk.iter().map(|b| b.l).collect(), wk.iter().map(|b| b.c).collect());
    Some(match id {
        "htbws_s1_ma_cross" => {
            let (a, b) = (sma(&wo, u("fast")), sma(&wo, u("slow")));
            sim(x, from, to, false, &|_, w, pos| if up(&a, &b, w) { Some(1.) } else if dn(&a, &b, w) && pos != 0. { Some(0.) } else { None })
        }
        "htbws_s2_four_up" => {
            let (n, a, b) = (u("weeks"), ema(&wc, u("fast")), ema(&wc, u("slow")));
            sim(x, from, to, false, &|_, w, pos| {
                if pos == 0. && w >= n && (w + 1 - n..=w).all(|k| wo[k] > wo[k - 1]) { Some(1.) } else if pos != 0. && dn(&a, &b, w) { Some(0.) } else { None }
            })
        }
        "htbws_s3_noise" | "htbws_s4_noise_ls" => {
            let shorts = id == "htbws_s4_noise_ls";
            let nz: Vec<f64> = wk.iter().map(|b| b.l / b.o + b.c / b.h + b.o / b.h + b.l / b.c).collect();
            let m = sma(&nz, u("avg"));
            let (hi, lo) = (g("hi"), g("lo"));
            // the signal of the last completed week is filled at the close of the following week
            let wk2 = &wk;
            let mut out = vec![];
            let mut cur: Option<(f64, usize, f64)> = None; let mut pos = 0.0;
            for w in 1..wk2.len() {
                if wk2[w].first < from || !m[w - 1].is_finite() { continue; }
                // a completed week w is needed for the close fill
                if w + 1 >= wk2.len() { break; }
                let s = m[w - 1];
                let t = if s > hi { 1. } else if s < lo { if shorts { -1. } else { 0. } } else { pos };
                if t == pos { continue; }
                let (i, px) = (wk2[w].last, wk2[w].c);
                if let Some((d, ei, epx)) = cur.take() { out.push(tr(d, ei, epx, i, px, "Exit signal", "close", false)); }
                if t != 0. { cur = Some((t, i, px)); }
                pos = t;
            }
            if let Some((d, ei, epx)) = cur { out.push(tr(d, ei, epx, to, x.c[to], "open", "close", true)); }
            out
        }
        "htbws_s7_donchian" | "htbws_s8_donchian_ema" => {
            let filt = id == "htbws_s8_donchian_ema";
            let (e5, e20, e50, e40) = (ema(&wc, 5), ema(&wc, 20), ema(&wc, 50), ema(&wc, 40));
            let (lb, lx, sb, sx) = (u("lb"), u("lx"), u("sb"), u("sx"));
            sim(x, from, to, true, &|_, w, pos| {
                let hb = wh[w] >= hi_n(&wh, w, lb) && wh[w].is_finite(); let hx = wh[w] >= hi_n(&wh, w, sx);
                let lbk = wl[w] <= lo_n(&wl, w, sb); let lxit = wl[w] <= lo_n(&wl, w, lx);
                if pos > 0. && lxit { return Some(if lbk && (!filt || e50[w] < e40[w]) { -1. } else { 0. }); }
                if pos < 0. && hx { return Some(if hb && (!filt || e5[w] > e20[w]) { 1. } else { 0. }); }
                if pos == 0. {
                    if hb && (!filt || e5[w] > e20[w]) { return Some(1.); }
                    if lbk && (!filt || e50[w] < e40[w]) { return Some(-1.); }
                }
                None
            })
        }
        "htbws_s9_tema" => {
            let (a, b) = (tema(&wc, u("fast")), tema(&wc, u("slow")));
            sim(x, from, to, false, &|_, w, _| if up(&a, &b, w) { Some(1.) } else if dn(&a, &b, w) { Some(-1.) } else { None })
        }
        "htbws_s11_rsi" => {
            let r = crate::connors::rsi(&x.c, u("n"));
            let (hi, lo) = (g("up"), g("dn"));
            let mut out = vec![]; let mut cur: Option<(f64, usize, f64)> = None; let mut pos = 0.0;
            for i in from.max(1)..to {
                if !r[i].is_finite() || !r[i - 1].is_finite() { continue; }
                let t = if r[i] > hi && r[i - 1] <= hi { 1. } else if r[i] < lo && r[i - 1] >= lo { -1. } else { continue };
                if t == pos { continue; }
                let (j, px) = (i + 1, x.o[i + 1]);
                if let Some((d, ei, epx)) = cur.take() { out.push(tr(d, ei, epx, j, px, "Opposite RSI cross", "open", false)); }
                cur = Some((t, j, px)); pos = t;
            }
            if let Some((d, ei, epx)) = cur { out.push(tr(d, ei, epx, to, x.c[to], "open", "open", true)); }
            out
        }
        "htbws_s14_gap" => {
            let gap = g("gap");
            let mut out = vec![];
            for w in 1..wk.len() {
                if wk[w].first < from { continue; }
                if w + 1 >= wk.len() { break; } // the week must be complete to be sold at its close
                if wk[w].o <= wk[w - 1].l * (1. - gap) { out.push(tr(1., wk[w].first, wk[w].o, wk[w].last, wk[w].c, "End of week", "open", false)); }
            }
            out
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    // 10 weeks of 5 days (2024-01-01 is a Monday); week k open = 100 + 10k unless changed
    fn rows(f: impl Fn(usize) -> (f64, f64, f64, f64)) -> Vec<Row> {
        (0..50).map(|i| { let (o, h, l, c) = f(i); let day = 1 + (i / 5) * 7 + (i % 5);
            let date = if day <= 31 { format!("2024-01-{day:02}") } else if day <= 60 { format!("2024-02-{:02}", day - 31) } else { format!("2024-03-{:02}", day - 60) };
            Row { ticker: "T".into(), date, open: o, high: h, low: l, close: c, volume: None } }).collect()
    }
    #[test]
    fn gap_buys_the_week_open_and_sells_the_week_close() {
        let r = rows(|i| { let w = i / 5; let (o, c) = if w == 3 { (89.0, 91.0) } else { (100.0, 100.0) }; (o, o.max(c) + 1., o.min(c) - 1., c) });
        // week 2 low = 99; week 3 opens 89 <= 99 * 0.99 -> buy at 89, sell at the week-3 close 91
        let x = Ctx::new(&r, &r, &[]);
        let t = run("htbws_s14_gap", &x, 0, 49, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (15, 89., 19, 91.));
    }
    #[test]
    fn every_card_has_params_and_a_family() {
        for d in catalogue() { assert!(params(d.id).is_some() && family_of(d.id).is_some(), "{}", d.id); }
    }
}
