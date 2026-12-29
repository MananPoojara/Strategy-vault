//! Lane K4 (19 Dec 2026, D046734; lead assignment 01:12): Adam Khoo and Conrad Alvin Lim, "Secrets of Millionaire Investors" (2007), Chapter 5 Momentum Investing, Indicator #1 the 20-day and 50-day SMA
//! (pdf pp.158-160: "whenever the stock's price crosses ABOVE a SMA line ... a 'buy signal' ... crosses BELOW ... a 'sell signal'") with the stop loss "10% below your purchase price" (p.166) and the trailing stop loss of 10% (pp.167-168).
//! Book id `skmi`. Three more cards (R4 #1235, lane K6): S&P 500 P/E timing, sector rotation, the five indicators. Long only, daily bars on indices, ETFs and stocks. Independent reference authors/catalog-1214/k4/skmi_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "skmi";
pub const ID: &str = "skmi_sma_cross_stop";
pub const SPREAD: &str = "skmi_bull_call_spread";
const SPREAD_NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] Source: Khoo and Lim ch.7, Bull Call Spread (pdf pp.217-226). Printed: buy a call and sell a higher strike of the same expiry, strikes at least 5 dollars apart ('usually 10'), maximum return / maximum risk above 1, and on a downtrend below the bought strike with more than 30 days left sell the bought call and let the sold one expire. Choices: (1) entry signal and downtrend are the book's ch.5 indicator: the close crossing over the 50-day average buys, a close under it is the downtrend; (2) strikes: the lowest listed call strike at or above the close, and the lowest listed one at least 'width' dollars higher (5 printed minimum; 10 the authors' usual); (3) expiry: the first monthly expiry at least 60 calendar days away; (4) no profit exit is printed: held to expiry. Declared adaptation: the book trades single-stock options, which are not held; SPY, QQQ and IWM options stand in. One spread at a time, as the book's SMA card; engine conventions, not counted: fills at the 16:00 mid of a traded contract, final settlement at intrinsic value.";

pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "Khoo and Lim, Secrets of Millionaire Investors ch.5 pp.158-168: momentum stocks bought on a cross over the 50-day average with a 10% stop and a 10% trailing stop; run on daily bars of stocks, index ETFs and indices (the screen is stocks; indices and ETFs are a declared application, R4 #340), UNVERIFIED";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (ch.5, pdf pp.158-168): 'whenever the stock's price crosses ABOVE a SMA line, it is an indication that the stock will continue to move up. So this implies a buy signal. Similarly, whenever the stock price crosses BELOW a SMA line ... a sell signal' (the 20-day and 50-day SMA, p.158; the screen of p.168 names stocks that 'have crossed over their 50-day moving average'); 'you can place a Stop Loss 10% below your purchase price' (p.166, CRDN bought at $46, stop $41.40); 'a Trailing Stop Loss is a stop loss order that is set as a percentage below the market price of the stock ... if you place a trailing stop loss of 10%, the moment the stock price drops 10% below the last traded price, your stock is sold' (p.168). The book calls the average cross only one of five indicators and the buy needs six fundamental and chart screens (earnings growth, ratings, ownership, a base breakout on volume) that are not coded. Counted choices: (1) the average is the 50-day simple average of the close (the book names the 20-day and the 50-day on p.158; p.160's summary says a shorter 'SMA (30-day)' crossing a longer '(50 day)', which contradicts the 20-day of the text above it, so the book is inconsistent there and the cross of a shorter over a longer average is not coded; the 20-day is the 'sma' parameter); (2) a cross is the close moving from at or under the average to over it, bought at the next bar's open, and a close crossing back under it is sold at the next open; (3) the 10% stop starts 10% under the entry price and trails 10% under the highest high since entry, using the highs through the previous bar; (4) a stop fills at the stop price, or at the open when the bar opens through it (the entry bar too). Long only (the book teaches long momentum buys). Not counted (R4 #404/#240): a bar that gaps through the stop fills at its open. No book results.";

pub const PE: &str = "skmi_pe10";
pub const ROTATE: &str = "skmi_sector_rotation";
pub const FIVE: &str = "skmi_five_signals";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |d| [PE, ROTATE, FIVE].contains(&d.id),
    label: "Khoo and Lim write of the US market (S&P 500, sector funds, momentum stocks); runs on other instruments are a declared application",
    basis: "Adam Khoo and Conrad Alvin Lim, Secrets of Millionaire Investors (2007) pdf p.65-72 and p.158-168; lane K6, R4 #1235",
};
pub fn catalogue() -> Vec<StrategyDef> {
    let card = |id, name, needs_series, rules, notes| StrategyDef { id, name, group: "Khoo · Secrets of Millionaire Investors", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None };
    let mut v = vec![StrategyDef { id: ID, name: "Khoo momentum: buy when the close crosses over the 50-day average, sell on a cross back under, 10% stop trailing 10% under the high", group: "Khoo · Secrets of Millionaire Investors",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the close crosses over the 50-day simple average (a buy signal, ch.5 p.158)",
            "E|buy at the next open after the cross",
            "X|sell at the next open when the close crosses back under the average (p.158) or when the price falls 10% under its high since entry, the stop starting 10% under the purchase price (pp.166-168)"],
        notes: NOTE, claim: None }];
    v.push(card(PE, "S&P 500 value timing: buy when the index P/E is under 10, sell when it is over 20", &["SHIL_EPS4Q", "SPCOMP_M"],
        &["E|\"If the PE ratio is less than 10, the market is considered under-priced ... you can confidently buy lots of shares\" (PDF p.65)", "X|\"if the PE ratio of the S&P 500 is above 20, the market is deemed to be overpriced\" (p.65)"],
        "[Readings, not from the book; 2 choices] (1) Sell out above 20, the first level the book calls over-priced (it also says 25 to 35 is extreme; option). (2) P/E = the monthly S&P composite price over the last four reported quarters' earnings, each used only from its release. Buy and sell at the close. S&P 500 only. The book prints no results."));
    v.push(card(ROTATE, "Sector rotation: buy a sector fund when it turns up and overtakes the S&P 500", &["SPX_CLOSE"],
        &["E|\"The indication to buy the technology ETF would have been in mid-August when the technology price chart started to reverse upwards and overtake the S&P 500 index price chart\" (PDF p.72)",
          "X|No exit is printed; our reading: sell when the fund's six-month change falls back under the index's"],
        "[Readings, not from the book; 3 choices] (1) Overtake: both charts start at zero six months (126 days) back, as on the book's chart; the fund's change crosses over the index's. (2) Reverse upwards: the fund's close is above its close 20 days earlier. (3) Sell when the fund's six-month change falls back under the index's (no exit printed). Sector funds XLB to XLY only; at the close. The move into defensive sectors when the economy slows has no printed signal and is not coded."));
    v.push(card(FIVE, "Five momentum indicators all on buy, together with a breakout", &[],
        &["E|\"If all five indicators signal a 'buy signal', then you can be over 90% sure that the stock will move up\" ... \"when the stock price broke out of the consolidation pattern\" (PDF p.165)", "X|\"you can place a 'Stop Loss' 10% below your purchase price\" (p.166); trailing stop of 10% (p.167-168)"],
        "[Readings, not from the book; 3 choices] (1) Each indicator counts while it stands on buy: 20-day over 50-day average, MACD (12, 26, 9) over its signal, slow stochastic %K over %D (14, 3, 3), RSI(14) over 50 (for the book's 'RSI reverse' line), close over the parabolic SAR (0.02, 0.2). (2) Breakout = a close above the highest high of the 50 days before. (3) Exit: only the 10% stop, trailing 10% under the high; entry at the next open. The book's company screens are not coded."));
    v.push(StrategyDef { id: SPREAD, name: "Khoo bull call spread after the close crosses over the 50-day average", group: "Khoo · Secrets of Millionaire Investors",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the close crosses over the 50-day simple average (ch.5 p.158)",
            "E|\"BUY a Call Option ... simultaneously ... SELL a Call Option on the same stock at a HIGHER strike price\", same expiry, strikes at least $5 apart (pp.218, 222)",
            "F|\"A trade is only worthwhile if your Maximum return/Maximum Risk is above '1'\" (p.222)",
            "X|on a close under the bought strike and under the average with more than 30 days left, sell the bought call and let the sold call expire (p.226); else hold to expiry"],
        notes: SPREAD_NOTE, claim: None });
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        ID => (ID, "Khoo SMA cross with a 10% stop", "Khoo"),
        PE => (PE, "Khoo S&P 500 P/E timing", "buy under 10, sell over 20"),
        ROTATE => (ROTATE, "Khoo sector rotation", "overtakes the S&P 500"),
        FIVE => (FIVE, "Khoo five indicators", "all on buy and a breakout"),
        SPREAD => (SPREAD, "Khoo bull call spread", "Khoo"),
        _ => return None,
    })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        PE => return Some(vec![p("buy", "Buy under this P/E (printed 10)", 10., 5., 20., 1.), p("sell", "Sell over this P/E (printed: 20 over-priced, 25 to 35 extreme)", 20., 12., 45., 1.)]),
        ROTATE => return Some(vec![p("window", "Days compared (the chart shows six months)", 126., 21., 252., 21.)]),
        FIVE => return Some(vec![p("base", "Breakout: days of the base", 50., 10., 252., 5.), p("stop", "Stop and trailing stop, percent (printed 10)", 10., 3., 25., 1.)]),
        SPREAD => return Some(vec![ParamDef { key: "width", label: "Strike distance in dollars (printed: at least 5; usually 10)", def: 5., min: 5., max: 10., step: 5. }]),
        _ => {}
    }
    (id == ID).then(|| vec![ParamDef { key: "sma", label: "SMA length (the book names the 20-day and the 50-day)", def: 50., min: 10., max: 200., step: 5. }, ParamDef { key: "stop", label: "Stop and trailing stop, percent (printed 10)", def: 10., min: 3., max: 25., step: 1. }])
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if id != SPREAD { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let width = p.get("width").copied().unwrap_or(5.);
    let mut w = opt::Window::new(chain, x, 128);
    let mut out = Vec::new();
    let mut i = from.max(50);
    while i <= to {
        if !(x.c[i] > sma(&x.c, i, 50) && x.c[i - 1] <= sma(&x.c, i - 1, 50)) { i += 1; continue; }
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i);
        let Some(e) = opt::expiries(day).into_iter().find(|&e| opt::day_no(e) - opt::day_no(today) >= 60) else { i += 1; continue };
        let ks = opt::strikes(day, e, false);
        let lowest = |v: f64| ks.iter().copied().filter(|&k| k >= v - 1e-9).min_by(f64::total_cmp);
        let Some(lo) = lowest(x.c[i]) else { i += 1; continue };
        let Some(hi) = lowest(lo + width) else { i += 1; continue };
        let (long, short) = (Contract { expiry: e, put: false, strike: lo }, Contract { expiry: e, put: false, strike: hi });
        let (Some(lp), Some(sp)) = (w.quote(i, long).and_then(|q| q.fill_close()), w.quote(i, short).and_then(|q| q.fill_close())) else { i += 1; continue };
        let debit = lp - sp;
        if !(debit > 0. && hi - lo - debit > debit) { i += 1; continue; }
        let a = opt::follow(&mut w, x, long, 1.0, i, lp, to, &mut |k| {
            (x.c[k] < lo && x.c[k] < sma(&x.c, k, 50) && opt::day_no(e) - opt::day_no(opt::ymd(&x.r[k].date)) > 30)
                .then(|| (Exit::Close, "downtrend under the bought strike: bought call sold".to_string()))
        });
        let b = opt::follow(&mut w, x, short, -1.0, i, sp, to, &mut |_| None);
        let j = a.0.max(b.0);
        let pnl: Vec<f64> = (i..=j).map(|k| a.1[(k - i).min(a.1.len() - 1)] + b.1[(k - i).min(b.1.len() - 1)]).collect();
        let open = a.3 || b.3;
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: opt::traded(&[(lp, 1.0, &a.1), (sp, -1.0, &b.1)]),
            reason: format!("bought {lo} call at {lp:.2}, sold {hi} call at {sp:.2}, exp {e}, on {} (debit {debit:.2}) · bought: {} ({}) · sold: {} ({})",
                x.r[i].date, a.2, a.4.text(), b.2, b.4.text()) });
        if open { break; }
        i = j.max(i + 1);
    }
    Some(Ok(out))
}

fn sma(c: &[f64], i: usize, n: usize) -> f64 { if i + 1 < n { f64::NAN } else { c[i + 1 - n..=i].iter().sum::<f64>() / n as f64 } }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if let Some(r) = option_positions(id, x, from, to, p) { return Some(crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if family_of(id).is_none() || to >= x.c.len() || from > to { return None; }
    if id == PE || id == ROTATE { return Some(state_card(id, x, from, to, p)); }
    if id == FIVE { return Some(five(x, from, to, p)); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, sp) = (g("sma").round() as usize, g("stop") / 100.0);
    let mut out = vec![];
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, highest high before the current bar
    let mut buy_next = false;
    let mut sell_next = false;
    for k in from..=to {
        if sell_next {
            if let Some((ei, ep, _)) = pos.take() { out.push(day_trade(1.0, ei, ep, k, x.o[k], "close under the average", "open", false)); }
            sell_next = false;
        }
        if buy_next && pos.is_none() { pos = Some((k, x.o[k], x.o[k])); }
        buy_next = false;
        if let Some((ei, ep, hh)) = pos {
            let stop = hh.max(ep) * (1.0 - sp);
            if x.l[k] <= stop {
                let px = x.o[k].min(stop);
                out.push(day_trade(1.0, ei, ep, k, px, "stop", "open", false)); pos = None;
            } else {
                pos = Some((ei, ep, hh.max(x.h[k])));
            }
        }
        if k == to { break; }
        if k >= n {
            let (a, b) = (sma(&x.c, k, n), sma(&x.c, k - 1, n));
            let crossed_up = x.c[k] > a && x.c[k - 1] <= b;
            let crossed_dn = x.c[k] < a && x.c[k - 1] >= b;
            if pos.is_none() && crossed_up { buy_next = true; }
            if pos.is_some() && crossed_dn { sell_next = true; }
        }
    }
    if let Some((ei, ep, _)) = pos { out.push(day_trade(1.0, ei, ep, to, x.c[to], "open at the end of the data", "open", true)); }
    Some(out)
}

/// The two cards that are long while a state holds, traded at the close.
fn state_card(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str| super::jb624::getp(id, p, k);
    let n = x.c.len();
    let mut held = 0;
    let want: Vec<i8> = if id == PE {
        let Some(eps) = x.series("SHIL_EPS4Q") else { return vec![] };
        let price = super::full_series("SPCOMP_M");
        let (buy, sell) = (g("buy"), g("sell"));
        x.r.iter().enumerate().map(|(i, r)| {
            // the last month average dated before the bar, at most two months old
            let px = price.and_then(|m| m.range(..r.date.clone()).next_back()).filter(|(d, _)| crate::day_number(&r.date) - crate::day_number(d) <= 62).map_or(f64::NAN, |(_, v)| *v);
            let pe = px / eps[i];
            if eps[i] > 0. && pe < buy { held = 1; } else if eps[i] > 0. && pe > sell { held = 0; }
            held
        }).collect()
    } else {
        let Some(ix) = x.series("SPX_CLOSE") else { return vec![] };
        let w = g("window") as usize;
        let lead = |i: usize| (x.c[i] / x.c[i - w]) - (ix[i] / ix[i - w]);
        (0..n).map(|i| {
            if i > w {
                let (now, before) = (lead(i), lead(i - 1));
                if held == 0 && now > 0. && before <= 0. && x.c[i] > x.c[i - 20] { held = 1; } else if now < 0. { held = 0; }
            }
            held
        }).collect()
    };
    super::rbtie::target_trades(x, &want, from, to, false, "rule signal")
}

fn ema(c: &[f64], k: usize) -> Vec<f64> { let a = 2. / (k as f64 + 1.); let mut e = c.first().copied().unwrap_or(0.); c.iter().map(|&q| { e += a * (q - e); e }).collect() }

fn five(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str| super::jb624::getp(FIVE, p, k);
    let (base, sp) = (g("base").round() as usize, g("stop") / 100.0);
    let n = x.c.len();
    let line: Vec<f64> = ema(&x.c, 12).iter().zip(ema(&x.c, 26)).map(|(a, b)| a - b).collect();
    let sig = ema(&line, 9);
    let raw: Vec<f64> = (0..n).map(|i| if i < 13 { 50. } else {
        let (h, l) = (x.h[i - 13..=i].iter().copied().fold(f64::MIN, f64::max), x.l[i - 13..=i].iter().copied().fold(f64::MAX, f64::min));
        if h > l { 100. * (x.c[i] - l) / (h - l) } else { 50. }
    }).collect();
    let avg3 = |v: &[f64]| (0..v.len()).map(|i| v[i.saturating_sub(2)..=i].iter().sum::<f64>() / v[i.saturating_sub(2)..=i].len() as f64).collect::<Vec<f64>>();
    let k = avg3(&raw);
    let d = avg3(&k);
    let sar = super::mkits::sar(&x.h, &x.l, 0.02, 0.2);
    let (mut up, mut dn) = (0., 0.);
    let rsi: Vec<f64> = (0..n).map(|i| {
        if i > 0 { let z = x.c[i] - x.c[i - 1]; up = (up * 13. + z.max(0.)) / 14.; dn = (dn * 13. + (-z).max(0.)) / 14.; }
        if up + dn > 0. { 100. * up / (up + dn) } else { 50. }
    }).collect();
    let mut out = vec![];
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, highest high before the current bar
    let mut buy_next = false;
    for t in from..=to {
        if buy_next && pos.is_none() { pos = Some((t, x.o[t], x.o[t])); }
        buy_next = false;
        if let Some((ei, ep, hh)) = pos {
            let stop = hh.max(ep) * (1.0 - sp);
            if x.l[t] <= stop { out.push(day_trade(1.0, ei, ep, t, x.o[t].min(stop), "stop", "open", false)); pos = None; }
            else { pos = Some((ei, ep, hh.max(x.h[t]))); }
        } else if t < to && t >= base.max(50) {
            buy_next = x.c[t] > x.h[t - base..t].iter().copied().fold(f64::MIN, f64::max)
                && sma(&x.c, t, 20) > sma(&x.c, t, 50) && line[t] > sig[t] && k[t] > d[t] && rsi[t] > 50. && x.c[t] > sar[t];
        }
    }
    if let Some((ei, ep, _)) = pos { out.push(day_trade(1.0, ei, ep, to, x.c[to], "open at the end of the data", "open", true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn a_cross_buys_at_the_next_open_and_the_ten_percent_trailing_stop_sells() {
        // flat 100 for 60 bars, a jump over the 50-day average on bar 60, a rise to 130, then a drop through 10% under the high
        let mut b: Vec<(f64, f64, f64, f64)> = (0..60).map(|_| (100.0, 100.5, 99.5, 100.0)).collect();
        for i in 60..70 { let c = 105.0 + 2.5 * (i - 60) as f64; b.push((c - 1.0, c + 0.5, c - 1.5, c)); } // closes 105 .. 127.5
        b.push((127.0, 130.0, 126.0, 129.0)); // bar 70: high 130
        b.push((128.0, 128.5, 110.0, 112.0)); // bar 71: low 110 < 117 (130 x 0.9)
        for _ in 72..80 { b.push((112.0, 112.5, 111.5, 112.0)); }
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 79, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        let tr = &t[0];
        assert_eq!(tr.legs[0].i, 61); // the close crossed on bar 60, bought at the open of 61
        assert!((tr.legs[0].px - b[61].0).abs() < 1e-9);
        assert_eq!(tr.exit_i, 71);
        assert!((tr.exit_px - 117.0).abs() < 1e-9, "{}", tr.exit_px); // 10% under the high of 130 (bars to 70), filled at the stop as the open 128 is above it
        assert_eq!(tr.reason, "stop");
        let flat = rows(&vec![(100.0, 100.5, 99.5, 100.0); 200]);
        let xf = Ctx::new(&flat, &flat, &[]);
        assert!(run(ID, &xf, 0, 199, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/skmi_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|sma=20", "sma=20"), ("|stop=15", "stop=15")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
