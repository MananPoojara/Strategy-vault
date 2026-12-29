//! Robert P. Rotella, "The Elements of Successful Trading" (New York Institute of Finance, 1992; book id `rpets`;
//! printed pages, PDF = printed + 43). Reading: claude-continuation-20261020/authors/rrotella (admission/ets_ref.py;
//! OCR authors/day-1030/R1w/rotella.ch13.txt). Live: two of Chapter 13's 'patterns to consider' - the 1% opening gap
//! faded from the open to that day's close (p.270) and three consecutive closes bought or sold on the close and closed
//! out at the close of the fifth day (p.274). Not coded: the inside day, key reversal and island rules (entry only, no
//! exit), the variations named without a full rule (p.270-274). Book: futures; indices, ETFs and US/India stocks here
//! are a declared application.
use super::msws::{sma, stoch, Exec, Sig};
use super::cbpst::weekday;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
/// Admitted ids (authors/rrotella/admission/ets_ref.py (header)).
pub const REVIEWED: &[&str] = &["rpets_gap_fade", "rpets_three_closes", "rpets_weekly_pattern", "rpets_open_pattern", "rpets_ma_4_9_18", "rpets_oscillator", "rpets_stochastic", "rpets_volatility_break", "rpets_price_volume", "rpets_vol_oi"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_G: &str = "[Declared readings] A gap of '1% above the previous close' is read as an open at least 1% above yesterday's close (open >= close x 1.01), and '1% below' as an open at most 99% of it. The fade sells short (gap up) or buys (gap down) at that open and closes the position at the same day's close; no stop is given, so daily bars fully decide every trade (the open always comes before the close). Mode 1 = the trend version the book names (buy the gap up, sell the gap down, p.270). Gaps are measured from the bar before the test window when the window starts.";
const NOTE_C: &str = "[Declared readings] 'Closes higher three days in a row' = three successive closes each above the close before (three lower = each below). Entry market-on-close on the third such close; 'the close of the fifth day' is read as the close of the fifth trading day after the entry day. One position at a time: signals while a position is open are ignored, and a new signal on the exit day may be taken at that same close. The variations the book only names (trade on the fourth day, wait for a down day) are not coded. A position still open on the last bar is marked at its close.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Rotella Elements of Successful Trading", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: id == "rpets_price_volume" || id == "rpets_vol_oi", needs_vix: false,
        needs_series: if id == "rpets_vol_oi" { &[super::mhnats::FUT_OI] } else { &[] }, book: "rpets", rules, notes, claim: None };
    vec![
        d("rpets_gap_fade", "1% opening gap faded from the open to the same day's close", &[
            "E|\"1. Sell if the market gaps open 1% above the previous close, and close out the position at the end of the day. 2. Buy if the market gaps open 1% below the previous close, and close out the position at the end of the day.\" (p.270)",
            "X|Out at the same day's close (p.270); no stop",
            "F|\"For those who prefer trending methods, the rules can always be changed to buy if the market gaps higher and sell if the market gaps lower.\" (p.270): mode 1"], NOTE_G),
        d("rpets_three_closes", "Three consecutive higher (lower) closes, on the close, out at the close of the fifth day", &[
            "E|\"Buy market on close if the market closes higher three days in a row, and close out the position at the close of the fifth day. Sell market on close if the market closes lower three days in a row, and close out the position at the close of the fifth day.\" (p.274)",
            "X|Out at the close of the fifth trading day after the entry (p.274); no stop"], NOTE_C),
        d("rpets_weekly_pattern", "Weekly pattern: Monday to Wednesday closes all up (down), bought (sold) on Thursday's open and closed on Friday", &[
            "E|\"If the market is up on Monday, Tuesday, and Wednesday, buy the open on Thursday and sell the close on Friday\" (PDF p.307)",
            "X|At Friday's close (the last close of that week if Friday is a holiday); no stop"],
            "[1 declared reading, unverified] A week without Monday, Tuesday, Wednesday and Thursday sessions is skipped. 'Up' = close above the previous session's close. Options: signal=1 the Monday-only version (PDF p.307), countertrend=1 and entry=1 (on Wednesday's close) (PDF p.308)."),
        d("rpets_open_pattern", "Daily pattern: a higher open after three higher closes, bought on the open and sold on the close (mirror short)", &[
            "E|\"If the market opens higher after three days of higher prices, buy the open and sell on the close\" (PDF p.301-303)", "X|At the same day's close; no stop"],
            "[1 declared reading, unverified] 'Higher prices' = three successive higher closes; 'opens higher' = above the previous close."),
        d("rpets_ma_4_9_18", "Close above the 4-, 9- and 18-day averages buys, below all three sells and reverses", &[
            "E|\"Buy market on close (MOC) if the market closes above the 4-, 9-, and 18-day moving average\"; \"Sell ... below\" (PDF p.569)",
            "X|Stop and reverse (PDF p.569); option flat=1: \"Exit the position if the 18-day MA turns flat\" (PDF p.572)"],
            "[2 unstated choices, unverified] Simple averages; 'turns flat' = the long average no longer moved in the position's direction that day. Lengths 10 and 40 with no third give the PDF p.243 version."),
        d("rpets_oscillator", "5/10-day average oscillator against the trend: sell overbought, buy oversold", &[
            "E|\"A market is considered oversold when the oscillator value reaches extremely low levels\" (PDF p.249-251)", "X|The opposite signal (stop and reverse)"],
            "[3 unstated choices, unverified] The book says each market needs its own levels (its bond example +108 / -124): 1% of the close is used; exit on the opposite signal; fill on the signal close. Options: osc=1 line oscillator, 2 MACD form (PDF p.253), 3 Williams %R(10) 30/70 (PDF p.258)."),
        d("rpets_stochastic", "Stochastic cross above 70 sells, below 30 buys", &[
            "E|\"Sell when the fast (%K) crosses the slow (%D), and both are pointing down but above the 70% level\" (PDF p.258); buy mirrored below 30", "X|The opposite signal"],
            "[3 unstated choices, unverified] 14-day %K, 3-day simple %D (fast form); fill on the signal close."),
        d("rpets_volatility_break", "Volatility breakout: 5% above or below the previous close", &[
            "E|\"A buy signal is generated if the market moves above 105, and a sell signal occurs, if the market moves below 95\" from 100 (PDF p.262)", "X|The opposite signal (stop and reverse)"],
            "[3 unstated choices, unverified] Reference = the previous close; the orders last one day; exit on the opposite signal. Both levels hit on one day: the one nearer the open counts first."),
        d("rpets_price_volume", "Price and volume: up close on rising volume buys, down close on rising volume sells", &[
            "E|\"buying the market if the price and volume increase, or selling the market if price decreases and volume increases\" (PDF p.304)", "X|The opposite signal"],
            "[3 unstated choices, unverified] One-day changes; exit on the opposite signal; fill on the signal close."),
        d("rpets_vol_oi", "Price, volume and open interest confirmation", &[
            "E|Price, volume and open interest all up is bullish; price up with volume and open interest down is bearish; price down with volume and open interest up is bearish; all three down is bullish (PDF p.265-266)",
            "X|The opposite state"],
            "[3 unstated choices, unverified] One-day changes; combinations the book does not print keep the position; fill on the signal close. Open interest = the NSE futures on the index, all expiries summed (NIFTY 50 and NIFTYBANK only). Option confirm=1: On Balance Volume instead of the table (PDF p.268), price and OBV over 10 days, both up or both down."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "rpets_gap_fade" => Some(("rpets_gap_fade", "Rotella 1% gap fade", "open to close")),
        "rpets_three_closes" => Some(("rpets_three_closes", "Rotella consecutive closes", "3 closes, out day 5")),
        "rpets_weekly_pattern" => Some(("rpets_weekly_pattern", "Rotella weekly pattern", "Thu open to Fri close")),
        "rpets_open_pattern" => Some(("rpets_open_pattern", "Rotella daily open pattern", "open to close")),
        "rpets_ma_4_9_18" => Some(("rpets_ma_4_9_18", "Rotella close vs averages", "4/9/18")),
        "rpets_oscillator" => Some(("rpets_oscillator", "Rotella oscillator", "against the trend")),
        "rpets_stochastic" => Some(("rpets_stochastic", "Rotella stochastic", "70/30 cross")),
        "rpets_volatility_break" => Some(("rpets_volatility_break", "Rotella volatility breakout", "5% band")),
        "rpets_price_volume" => Some(("rpets_price_volume", "Rotella price and volume", "one-day change")),
        "rpets_vol_oi" => Some(("rpets_vol_oi", "Rotella volume and open interest", "one-day change")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "rpets_gap_fade" => Some(vec![p("pct", "Gap, % of the previous close (book 1)", 1., 0.1, 5., 0.1),
            p("mode", "0 = fade the gap (book rules 1-2), 1 = trend version: buy the gap up, sell the gap down (p.270)", 0., 0., 1., 1.)]),
        "rpets_three_closes" => Some(vec![p("n", "Consecutive closes in a row (book 3)", 3., 2., 10., 1.),
            p("hold", "Out at the close of this trading day after the entry (book 5)", 5., 1., 20., 1.)]),
        "rpets_weekly_pattern" => Some(vec![p("signal", "0 = Monday to Wednesday all up or down (book), 1 = Monday only", 0., 0., 1., 1.),
            p("countertrend", "1 = trade against the signal (p.308)", 0., 0., 1., 1.), p("entry", "0 = next day's open (book), 1 = the signal day's close (p.308)", 0., 0., 1., 1.)]),
        "rpets_open_pattern" => Some(vec![p("n", "Higher or lower closes before the open (book 3)", 3., 2., 10., 1.)]),
        "rpets_ma_4_9_18" => Some(vec![p("n1", "First average (book 4)", 4., 2., 100., 1.), p("n2", "Second average (book 9)", 9., 2., 100., 1.),
            p("n3", "Third average (book 18; 0 = none)", 18., 0., 200., 1.), p("flat", "1 = also exit when the longest average stops moving your way (Rule 3)", 0., 0., 1., 1.)]),
        "rpets_oscillator" => Some(vec![p("osc", "0 = 5/10 averages, 1 = line oscillator, 2 = MACD form, 3 = Williams %R(10) 30/70", 0., 0., 3., 1.),
            p("level", "Overbought / oversold, % of the close (choice 1)", 1., 0.1, 10., 0.1)]),
        "rpets_stochastic" => Some(vec![p("k", "%K days (choice 14)", 14., 3., 50., 1.), p("d", "%D days (choice 3)", 3., 2., 20., 1.)]),
        "rpets_volatility_break" => Some(vec![p("pct", "Band, % of the previous close (book 5)", 5., 0.5, 20., 0.5)]),
        "rpets_price_volume" => Some(vec![]),
        "rpets_vol_oi" => Some(vec![p("confirm", "0 = volume and open interest table (PDF p.265-266), 1 = On Balance Volume (PDF p.268)", 0., 0., 1., 1.),
            p("obv_n", "OBV only: days over which price and OBV must rise or fall (our choice)", 10., 2., 100., 1.)]),
        _ => None,
    }
}

fn mk(d: f64, ei: usize, ep: f64, kind: &'static str, xi: usize, xp: f64, why: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: xi, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let (o, c) = (&x.o, &x.c);
    let mut out = vec![];
    if !matches!(id, "rpets_gap_fade" | "rpets_three_closes") { return Some(run2(id, x, from, to, &g, p)); }
    if id == "rpets_gap_fade" {
        let (pct, trend) = (g("pct").max(0.1), g("mode").round() >= 1.);
        for t in from.max(1)..=to {
            let d = if o[t] >= c[t - 1] * (1. + pct / 100.) { -1. } else if o[t] <= c[t - 1] * (1. - pct / 100.) { 1. } else { continue };
            out.push(mk(if trend { -d } else { d }, t, o[t], "open", t, c[t], "day's close", false));
        }
    } else {
        let (n, hold) = (g("n").round().max(1.) as usize, g("hold").round().max(1.) as usize);
        let mut free = 0; // first bar at whose close a new position may open
        for t in from.max(n)..to {
            if t < free { continue; }
            let d = if (0..n).all(|j| c[t - j] > c[t - j - 1]) { 1. } else if (0..n).all(|j| c[t - j] < c[t - j - 1]) { -1. } else { continue };
            let xi = t + hold;
            out.push(if xi <= to { mk(d, t, c[t], "close", xi, c[xi], "time exit", false) } else { mk(d, t, c[t], "close", to, c[to], "open", true) });
            free = xi;
        }
    }
    Some(out)
}

/// PDF p.243-308 and p.569 cards.
fn run2(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64, p: &Params) -> Vec<Trade> {
    let (o, h, l, c, n) = (&x.o, &x.h, &x.l, &x.c, x.c.len());
    let u = |k: &str| g(k).round().max(0.) as usize;
    let mut out = vec![];
    let rev = |el: Vec<bool>, es: Vec<bool>| Sig { xl: es.clone(), xs: el.clone(), el, es };
    let sim = |s: Sig| super::msws::simulate_conv(x, from, to, &s, Exec::default(), super::msws::reverse_on(p));
    match id {
        "rpets_weekly_pattern" => {
            let (monday, counter, on_close) = (u("signal") == 1, u("countertrend") == 1, u("entry") == 1);
            let day: Vec<u32> = x.r.iter().map(|r| weekday(&r.date)).collect();
            let last = if monday { 1 } else { 3 }; // weekday of the signal day
            for t in from.max(1)..=to {
                if day[t] != last { continue; }
                // a file that starts after Monday has no whole week here
                let Some(first) = (t + 1).checked_sub(last as usize) else { continue; };
                if first == 0 || (first..=t).any(|i| day[i] != 1 + (i - first) as u32) { continue; }
                let up = (first..=t).all(|i| c[i] > c[i - 1]);
                if !up && !(first..=t).all(|i| c[i] < c[i - 1]) { continue; }
                let d = if up != counter { 1. } else { -1. };
                if t + 1 > to || day[t + 1] != last + 1 { continue; }
                let (ei, ep, kind) = if on_close { (t, c[t], "close") } else { (t + 1, o[t + 1], "open") };
                let end = if monday { 3 } else { 5 };
                let mut xi = t + 1;
                while xi < to && day[xi] < end && day[xi + 1] > day[xi] && day[xi + 1] <= end { xi += 1; }
                let open = xi == to && day[xi] < end;
                out.push(mk(d, ei, ep, kind, xi, c[xi], if open { "open" } else { "time exit" }, open));
            }
        }
        "rpets_open_pattern" => {
            let k = u("n").max(1);
            for t in from.max(k + 1)..=to {
                let d = if (1..=k).all(|j| c[t - j] > c[t - j - 1]) && o[t] > c[t - 1] { 1. }
                    else if (1..=k).all(|j| c[t - j] < c[t - j - 1]) && o[t] < c[t - 1] { -1. } else { continue };
                out.push(mk(d, t, o[t], "open", t, c[t], "day's close", false));
            }
        }
        "rpets_ma_4_9_18" => {
            let avg: Vec<Vec<f64>> = [u("n1"), u("n2"), u("n3")].iter().filter(|&&k| k > 0).map(|&k| sma(c, k)).collect();
            let longest = &avg[avg.len() - 1];
            let el: Vec<bool> = (0..n).map(|i| avg.iter().all(|a| c[i] > a[i])).collect();
            let es: Vec<bool> = (0..n).map(|i| avg.iter().all(|a| c[i] < a[i])).collect();
            let mut s = rev(el, es);
            if u("flat") == 1 {
                for i in 1..n {
                    s.xl[i] |= longest[i] <= longest[i - 1];
                    s.xs[i] |= longest[i] >= longest[i - 1];
                }
            }
            return sim(s);
        }
        "rpets_oscillator" => {
            let kind = u("osc");
            if kind == 3 {
                let k = stoch(x, 10, 1); // %R read as 0..100 from the low
                return sim(rev(k.iter().map(|&v| v < 30.).collect(), k.iter().map(|&v| v > 70.).collect()));
            }
            let (a, b) = if kind == 2 { (super::msws::ema(c, 5), super::msws::ema(c, 10)) } else { (sma(c, 5), sma(c, 10)) };
            let mut v: Vec<f64> = (0..n).map(|i| a[i] - b[i]).collect();
            if kind == 1 { v = (0..n).map(|i| if i >= 18 { v[i - 9..=i].iter().sum::<f64>() / 10. } else { f64::NAN }).collect(); }
            let lv = g("level") / 100.;
            return sim(rev((0..n).map(|i| i >= 18 && v[i] < -lv * c[i]).collect(), (0..n).map(|i| i >= 18 && v[i] > lv * c[i]).collect()));
        }
        "rpets_stochastic" => {
            let k = stoch(x, u("k").max(1), 1);
            let m = u("d").max(1);
            let dd: Vec<f64> = (0..n).map(|i| if i + 1 >= m { k[i + 1 - m..=i].iter().sum::<f64>() / m as f64 } else { f64::NAN }).collect();
            let el = (0..n).map(|i| i >= 1 && k[i] > dd[i] && k[i - 1] <= dd[i - 1] && k[i] > k[i - 1] && dd[i] > dd[i - 1] && k[i] < 30. && dd[i] < 30.).collect();
            let es = (0..n).map(|i| i >= 1 && k[i] < dd[i] && k[i - 1] >= dd[i - 1] && k[i] < k[i - 1] && dd[i] < dd[i - 1] && k[i] > 70. && dd[i] > 70.).collect();
            return sim(rev(el, es));
        }
        "rpets_volatility_break" => {
            let pct = g("pct") / 100.;
            let mut pos: Option<(f64, usize, f64)> = None;
            for t in from.max(1)..=to {
                let (up, dn) = (c[t - 1] * (1. + pct), c[t - 1] * (1. - pct));
                let mut hits: Vec<(f64, f64)> = vec![];
                if h[t] >= up { hits.push((1., o[t].max(up))); }
                if l[t] <= dn { hits.push((-1., o[t].min(dn))); }
                if hits.len() == 2 && o[t] - dn < up - o[t] { hits.reverse(); }
                for (d, px) in hits {
                    if pos.map_or(false, |z| z.0 == d) { continue; }
                    if let Some((pd, ei, ep)) = pos { out.push(mk(pd, ei, ep, "stop", t, px, "opposite signal", false)); }
                    pos = Some((d, t, px));
                }
            }
            if let Some((d, ei, ep)) = pos { out.push(mk(d, ei, ep, "stop", to, c[to], "open", true)); }
        }
        "rpets_vol_oi" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
            // +1 bullish, -1 bearish, 0 not printed (NaN compares false on both sides)
            let state: Vec<i8> = if u("confirm") == 1 {
                let m = u("obv_n").max(2);
                (0..n).map(|i| {
                    if i < m { return 0; }
                    let obv: f64 = (i + 1 - m..=i).map(|j| if c[j] > c[j - 1] { v[j] } else if c[j] < c[j - 1] { -v[j] } else { 0. }).sum();
                    if c[i] > c[i - m] && obv > 0. { 1 } else if c[i] < c[i - m] && obv < 0. { -1 } else { 0 }
                }).collect()
            } else {
                let Some(oi) = x.series(super::mhnats::FUT_OI) else { return out };
                (0..n).map(|i| {
                    if i < 1 { return 0; }
                    let up = v[i] > v[i - 1] && oi[i] > oi[i - 1];
                    let down = v[i] < v[i - 1] && oi[i] < oi[i - 1];
                    if c[i] > c[i - 1] { if up { 1 } else if down { -1 } else { 0 } }
                    else if c[i] < c[i - 1] { if up { -1 } else if down { 1 } else { 0 } }
                    else { 0 }
                }).collect()
            };
            let el = state.iter().map(|&s| s == 1).collect();
            let es = state.iter().map(|&s| s == -1).collect();
            return sim(rev(el, es));
        }
        _ => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.map_or(f64::NAN, |v| v as f64)).collect();
            let el = (0..n).map(|i| i >= 1 && v[i] > v[i - 1] && c[i] > c[i - 1]).collect();
            let es = (0..n).map(|i| i >= 1 && v[i] > v[i - 1] && c[i] < c[i - 1]).collect();
            return sim(rev(el, es));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(v: &[(f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, c))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: o.max(c), low: o.min(c), close: c, volume: None }).collect()
    }
    #[test]
    fn gap_fade_at_least_one_percent_open_to_close() {
        let r = bars(&[(100., 100.), (101.5, 102.), (101.5, 99.), (98., 98.5), (98., 98.)]);
        // bar 1: 101.5 >= 100 x 1.01 -> short 101.5 -> 102; bar 2: 101.5 vs 102 -> no gap; bar 3: 98 <= 99 x 0.99 -> long
        let x = Ctx::new(&r, &r, &[]);
        let t = run("rpets_gap_fade", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let got: Vec<_> = t.iter().map(|z| (z.dir, z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px)).collect();
        assert_eq!(got, vec![(-1., 1, 101.5, 1, 102.), (1., 3, 98., 3, 98.5)]);
        let p1: Params = [("mode".to_string(), 1.)].into_iter().collect();
        assert_eq!(run("rpets_gap_fade", &x, 0, r.len() - 1, &p1).unwrap().iter().map(|z| z.dir).collect::<Vec<_>>(), vec![1., -1.]);
    }
    #[test]
    fn weekly_pattern_skips_a_week_the_file_starts_inside() {
        let mut r = bars(&[(10., 10.), (11., 11.), (12., 12.)]);
        for (x, d) in r.iter_mut().zip(["2001-01-02", "2001-01-03", "2001-01-04"]) { x.date = d.into(); } // Tue, Wed, Thu
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("rpets_weekly_pattern", &x, 0, 2, &Params::new()).unwrap().is_empty());
    }
    #[test]
    fn three_closes_out_on_the_fifth_day_one_position_at_a_time() {
        let cl = [10., 11., 12., 13., 14., 15., 16., 17., 18., 19., 18., 17.];
        let r = bars(&cl.iter().map(|&c| (c, c)).collect::<Vec<_>>());
        let x = Ctx::new(&r, &r, &[]);
        let t = run("rpets_three_closes", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let got: Vec<_> = t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i, z.open)).collect();
        // buy at bar 3 (3 higher closes), out at bar 8; bar 8 is again the 3rd higher close -> buy, open at the last bar (11)
        assert_eq!(got, vec![(1., 3, 8, false), (1., 8, 11, true)]);
        assert!(run("rpets_x", &x, 0, r.len() - 1, &Params::new()).is_none());
    }
}

// Instrument admission: Robert P. Rotella 2026-10-30 (day lane A3) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/rrotella/admission/ets_ref.py (header)); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="rpets" && crate::books::rpets::reviewed(def.id),
    label: "Robert Rotella states these pattern rules for futures; runs on indices, ETFs and US/India stocks are a declared application, not the author's test.",
    basis: "Robert P. Rotella, The Elements of Successful Trading (1992), p.270 and p.274",
};
