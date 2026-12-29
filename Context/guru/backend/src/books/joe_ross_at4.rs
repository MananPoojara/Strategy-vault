//! Joe Ross, Aktien-Trading Vol. IV (catalogue row D001042), R4 #1057. Daily-bar conventions of `joe_ross_rules`
//! (whose REVIEWED list will admit these ids): orders for bar k come from the bars up to k-1, one position, a stop entry with the open
//! already beyond it is not filled. All cards are chart-example rules with declared readings.
//! Held: a card stays off REVIEWED until it has an independent reference (lead, 29 Dec).
use crate::connors::{atr, sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

/// One book, one key.
pub const AT4: &str = "jr_at4";
/// Cards with an independent reference (authors/conv-1123/jr4-ref); admitted through `joe_ross_rules::reviewed`.
pub const REVIEWED: &[&str] = &["jr4_cci", "jr4_wagon", "jr4_gaprev", "jr4_thrust", "jr4_blowoff", "jr4_trap", "jr4_second", "jr4_toys", "jr4_keltner"];

const HELD: &str = "Held: coded from the book, not yet checked against an independent reference.";

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $book:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: Status::NotTestable(HELD), needs_volume: false,
            needs_vix: false, needs_series: &[], book: $book, rules: $rules, notes: $notes, claim: None }
    };
}

const X: &str = "X|[Not from the book] no complete exit is given, so the user's standard exits are used (p.exit 0 = close after p.hold bars, 1 = 2 x ATR(5) trailing stop, 2 = first up close; shorts: first down close), with the card's initial stop where it has one";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { status: Status::Live, ..def!("jr4_toys", "Seasonal toy makers: buy end of September, sell end of February", "Seasonality · Joe Ross AT IV", "Long", AT4,
            &["F|Toy makers only; not in a downtrend at the end of September (printed pp.78-79, pdf 66-67).", "E|Buy at the close of the last trading day of September.", "X|Sell at the close of the last trading day of February."],
            "[4 counted choices; UNVERIFIED] (1) downtrend = close below its 50-bar average; (2) the company list is chosen TODAY (Hasbro, Mattel: the only toy makers held, data to 2020-09-11; survivorship); (3) entry day = last trading day of September (the page also says to avoid the trade if prices fall after the last week of September; not coded); (4) no stop is stated. D001042.") },
        def!("jr4_rhythm", "Trading the rhythm (cycle low / high)", "Cycles · Joe Ross AT IV", "Long/Short", AT4,
            &["F|Wild sideways market; a 1-2-3 low of 5 to 10 bars; the next low confirmed by a bar with a higher high and higher low gives the cycle length (pp.83-86).",
              "E|At the next expected cycle low (one bar early or late), buy the break of the high of the falling bar. Shorts mirror.", X],
            "[4 counted choices; UNVERIFIED] (1) sideways = 20-bar net change at most half the 20-bar range; (2) points 1 and 3 are one-bar pivots 4 to 9 bars apart (the latest such pair is used); (3) no initial stop is stated; (4) standard exits. The order stands until a newer signal replaces it. The drawn line of p.85 carries no rule and is not coded. Replaces held jr_rhythm_l/s."),
        def!("jr4_gimmee", "Gimmee bar at the Bollinger band", "Mean reversion · Joe Ross AT IV", "Long/Short", AT4,
            &["F|Bollinger 20 / 2 on closes, prices in consolidation (pp.87-91).",
              "E|Upper band: the touching bar or the next one closing below its open after rising prices; sell stop one tick under its low (lower band mirrors).",
              "F|No trade if the bar reaches the middle band or comes very near it, is relatively long, or the next open gaps outside its range.", X],
            "[4 counted choices; UNVERIFIED] (1) very near = within 10% of the half band of the middle; (2) relatively long = more than 1.5 x the previous range; (3) after rising (falling) prices = the previous close above (below) the one before; (4) standard exits. Consolidation = the App. C measuring bar (printed). The order stands until a newer signal replaces it. Replaces held jr_gimmee_l/s."),
        StrategyDef { status: Status::Live, ..def!("jr4_second", "Second time through", "Price action · Joe Ross AT IV", "Long/Short", AT4,
            &["F|Prior trend, a consolidation, its first breakout against the trend, then a breakout with it, then a move back to the consolidation (printed pp.111-114, pdf 92-95).",
              "E|Enter on the second breakout with the trend.", X],
            "[4 counted choices; UNVERIFIED] (1) prior trend = the 20-bar close change before the consolidation; (2) the move back must reach the broken edge; (3) no initial stop is stated; (4) standard exits. No expiry is printed: the order stands until a newer signal replaces it (option). Replaces held jr_second_l/s.") },
        StrategyDef { status: Status::Live, ..def!("jr4_wagon", "High wagon: signal bar above the 40-bar average", "Trend following · Joe Ross AT IV", "Long", AT4,
            &["F|SMA(40) of closes; signal bar wholly above it with the close in the upper half, or at least 80% of its range above it with the close in the upper third (printed pp.115-118, pdf 96-99).",
              "E|Buy the break of the signal bar's high; the order stands until a newer signal bar replaces it.", X],
            "[4 counted choices; UNVERIFIED] (1) 'prices swing around a flat average' = the average not above its value 10 bars ago; (2) the 45-degree limit depends on the chart scale and is not applied; (3) the condition that prices swing clearly above and sometimes below the average (16.2, p.117) is left out; (4) standard exits. Related live cards: jr_camelback.") },
        StrategyDef { status: Status::NotTestable("Withheld: 6 counted unstated choices, more than the 4 allowed (see the notes)."), ..def!("jr4_gapfade", "Opening gap near a consolidation: fade to the prior close", "Mean reversion · Joe Ross AT IV", "Long/Short", AT4,
            &["F|A large opening gap inside or just outside a consolidation (printed pp.120-123, pdf 101-104).", "E|Against the gap at the open.", "X|Target the prior close, the same day."],
            "[6 counted choices; WITHHELD] (1) \"huge\" gap = at least 0.5 x ATR(14); (2) just outside = within 0.25 x ATR(14) of the consolidation (App. C measuring bar); (3) entry at the open (the page gives no fill); (4) target = the prior close itself (the page says the move goes toward it); (5) no stop is stated; (6) out at the close if the target is not reached (the page says the reaction is sometimes a day late). Twins to compare: jr_ambush (gap fade, fixed ticks).") },
        StrategyDef { status: Status::Live, ..def!("jr4_cci", "CCI(30) through all three lines, held until the zero line", "Trend following · Joe Ross AT IV", "Long/Short", AT4,
            &["F|30-bar CCI moves through -100, 0 and +100 (mirror for a downtrend); filtered by a second trend method (pp.106-114).", "E|Buy at the next open after the close that carries the CCI above +100, having been below -100 (mirror short).", "X|Out on the first bar after the CCI touches zero."],
            "[3 counted choices; UNVERIFIED] (1) filter = close beyond the 40-bar average; (2) entry at the next open after the third line; (3) no initial stop.") },
        StrategyDef { status: Status::Live, ..def!("jr4_trap", "Bear trap / bull trap (squeeze)", "Failed breakout · Joe Ross AT IV", "Long/Short", AT4,
            &["F|Consolidation; its first breakout falls back, then a sweep through the other side and a reversal bar (printed pp.135-143, pdf 115-123).",
              "E|Buy the break of the reversal bar's high (bull trap mirrors), tight stop.", X],
            "[3 counted choices; UNVERIFIED] (1) reversal bar = the first bar from the sweep on that closes above its open (the Bollinger band is an aid only); (2) tight stop = one tick under the reversal bar; (3) standard exits. No expiry is printed: the order stands until a newer signal replaces it (option).") },
        StrategyDef { status: Status::Live, ..def!("jr4_blowoff", "Volatility blow-off: reversal bar at the band", "Mean reversion · Joe Ross AT IV", "Long/Short", AT4,
            &["F|A near-vertical (parabolic) move to the 20-bar, 2 SD Bollinger band (p.105; printed p.150).",
              "E|A bar closing against the move, on the bar that touches the band or the next one: enter one tick beyond it (p.106), tight stop.", X],
            "[3 counted choices; UNVERIFIED] (1) parabolic = 10-bar close change of at least 3 x ATR(14); (2) tight stop = one tick beyond the other end of the reversal bar; (3) standard exits. No order lifetime is printed: it stands until reached or replaced. Option strategies of the chapter are not coded, Its caution against trading before holidays is the option p.holiday (off).") },
        def!("jr4_kiss", "KISS trend channel: reversal bar on the trend line", "Trend following · Joe Ross AT IV", "Long/Short", AT4,
            &["F|A 1-2-3 defines the trend, the breakout of the Ross hook establishes it; the line from point 1 to 3 is then redrawn to include point A (printed pp.166-171, pdf 143-148).",
              "E|A bar touching the line, closing above it and above its open: buy the break of its high; stop under the line.",
              "X|Once the trend makes a new high with a bar inside the channel, the stop is moved to the trend line (printed p.169).", X],
            "[3 counted choices; UNVERIFIED] (1) points 1 and 3 = one-bar pivot lows, point A = the low of the Ross-hook correction; (2) the line is dropped on a close beyond it; (3) standard exits. Replaces held jr_channel_reversal_l/s."),
        StrategyDef { status: Status::Live, ..def!("jr4_keltner", "Keltner: pullback to the EMA(9) with a reversal bar", "Trend following · Joe Ross AT IV", "Long/Short", AT4,
            &["F|EMA(9) and 1.9 x the average high-low range; average and bands trend together (printed pp.195-204, pdf 170-179).",
              "F|The correction touches the average and goes at most halfway to the opposite band; it closes with a reversal in the trend direction.",
              "E|Enter the next day, 15 minutes after the open (coded at the open: daily data).",
              "X|Once a low forms above break-even, move the stop just under it, and under each later one, until stopped out (printed p.204).", X],
            "[4 counted choices; UNVERIFIED] (1) trending = average and both bands up (down) on the bar; (2) the entry is the next open (the page says no earlier than 15 minutes after it; daily data); (3) a low = a one-bar pivot low; (4) standard exits until the first such low, then only the printed trail. The book's partial profit has no level or size and is not coded, nor is the move of the stop to break-even that goes with it (printed pp.200, 204). Replaces held jr_keltner_l/s.") },
        StrategyDef { status: Status::Live, ..def!("jr4_thrust", "Thrust bar out of a consolidation", "Momentum · Joe Ross AT IV", "Long/Short", AT4,
            &["F|A bar closing in the top (bottom) 10% of its range, coming out of a consolidation (printed pp.205-208, pdf 180-183).",
              "E|Buy above its high, with no more than four bars between it and the bar that fills.", X],
            "[4 counted choices; UNVERIFIED] (1) out of a consolidation = a measuring-bar consolidation (App. C) ends on the bar before and the thrust bar goes beyond it; (2) the in-trend origin (1-2-3 and Ross hook) is not coded; (3) no initial stop is stated; (4) standard exits (the book's targets carry no numbers). Replaces held jr_thrust_l/s.") },
        StrategyDef { status: Status::Live, ..def!("jr4_gaprev", "Gap after a turn in the closes", "Reversal · Joe Ross AT IV", "Long/Short", AT4,
            &["F|Lowest close, two higher closes, one lower close (printed pp.220-221, pdf 195-196; mirror at a high).", "E|The next bar opens with a gap up: buy at the open.",
              "X|The mirror pattern (highest close, two lower, one higher, a gap down) closes the long at once and goes short; mirror for a short."],
            "[2 counted choices; UNVERIFIED] (1) lowest close = of 20 bars; (2) gap = open above the previous high.") },
        def!("jr4_intragap", "Intraday: gap to a new 3-day high, pullback, breakout of a consolidation", "Day trading · Joe Ross AT IV", "Long/Short", AT4,
            &["F|The day opens above the high of the last three days; the pullback reaches at least the middle of a consolidation of those days (printed pp.226-229, pdf 200-203; mirror below the low).",
              "E|Buy the breakout of the consolidation pulled back into; once one forms today, of the higher one if both are about equally wide, else of the narrower (printed pp.227-229).",
              "X|[Not from the book] stop under that consolidation, out at the close."],
            "[4 counted choices; UNVERIFIED] (1) consolidations (App. C measuring bar) on 5-minute bars; (2) about equally wide = within 10%; (3) the stop under the traded consolidation; (4) exit at the close. The book's exit at the next consolidation area has no rule and is not coded. Needs 1-minute bars (SPY, NIFTY FUT1); no minutes = no trade."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jr4_toys" => ("jr4_toys", "Seasonal toy makers", "Long"),
        "jr4_rhythm" => ("jr_rhythm", "Trading the rhythm", "Long/Short"),
        "jr4_gimmee" => ("jr_gimmee", "Gimmee bars", "Long/Short"),
        "jr4_second" => ("jr_second", "Second time through", "Long/Short"),
        "jr4_wagon" => ("jr4_wagon", "High wagon", "Long"),
        "jr4_gapfade" => ("jr4_gapfade", "Opening gap fade", "Long/Short"),
        "jr4_cci" => ("jr4_cci", "CCI trend", "Long/Short"),
        "jr4_trap" => ("jr4_trap", "Trap / squeeze", "Long/Short"),
        "jr4_blowoff" => ("jr4_blowoff", "Volatility blow-off", "Long/Short"),
        "jr4_kiss" => ("jr_channel_reversal", "Trend-channel reversal", "Long/Short"),
        "jr4_keltner" => ("jr_keltner", "Keltner retracement", "Long/Short"),
        "jr4_thrust" => ("jr_thrust", "Thrust-bar continuation", "Long/Short"),
        "jr4_gaprev" => ("jr4_gaprev", "Gap reversal", "Long/Short"),
        "jr4_intragap" => ("jr4_intragap", "Intraday gap favourite", "Long/Short"),
        _ => return None,
    })
}

/// An order for one bar. `level` NaN = at the open. `stop` / `tgt` NaN = none. `day` = out at the same close.
#[derive(Clone, Copy)]
struct Order { d: f64, level: f64, stop: f64, tgt: f64, day: bool, trail: Trail }
fn ord(d: f64, level: f64, stop: f64) -> Order { Order { d, level, stop, tgt: f64::NAN, day: false, trail: Trail::None } }

/// A printed stop that moves after entry. `Line` values are on the mirrored scale.
#[derive(Clone, Copy)]
enum Trail { None, Pivot(f64), Line { at: usize, y: f64, slope: f64, high: f64 } }

/// An entry signal: order from bar `at`, on the mirrored scale.
#[derive(Clone, Copy)]
struct Sig { at: usize, level: f64, stop: f64, last: usize, trail: Trail }
fn sig(at: usize, level: f64, stop: f64, last: usize) -> Sig { Sig { at, level, stop, last, trail: Trail::None } }

/// No lifetime is printed (R4 #1061): each order stands until it is reached or a newer signal of the card replaces it.
fn standing(out: &mut [Vec<Order>], mut s: Vec<Sig>, h: &[f64], d: f64, to: usize) {
    s.sort_by_key(|a| a.at);
    for (n, a) in s.iter().enumerate() {
        let next = s.get(n + 1).map_or(to + 1, |b| b.at);
        for k in a.at..next.min(a.last.saturating_add(1)).min(to + 1) {
            out[k].push(Order { trail: a.trail, ..ord(d, d * a.level, d * a.stop) });
            if h[k] >= a.level { break; }
        }
    }
}

/// App. C, measuring bar: the 4 bars after bar t-4 each have the open or the close inside its range.
/// Returns the low and high of the five bars.
fn cons(x: &Ctx, t: usize) -> Option<(f64, f64)> {
    if t < 4 { return None; }
    let m = t - 4;
    let inside = |v: f64| v >= x.l[m] && v <= x.h[m];
    (m + 1..=t).all(|j| inside(x.o[j]) || inside(x.c[j])).then(|| (x.l[m..=t].iter().fold(f64::MAX, |a, &b| a.min(b)), x.h[m..=t].iter().fold(f64::MIN, |a, &b| a.max(b))))
}

/// Mirrored view for direction d: (high side, low side) become the plain high / low of the negated prices.
fn mirrored(x: &Ctx, d: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = |v: &[f64]| v.iter().map(|a| d * a).collect::<Vec<_>>();
    if d > 0.0 { (n(&x.o), n(&x.h), n(&x.l), n(&x.c)) } else { (n(&x.o), n(&x.l), n(&x.h), n(&x.c)) }
}

/// Orders per bar for one card in direction d, in real prices.
fn orders(id: &str, x: &Ctx, to: usize, d: f64, tick: &dyn Fn(usize) -> f64, expire: usize, share: f64) -> Vec<Vec<Order>> {
    let (o, h, l, c) = mirrored(x, d);
    let mut out: Vec<Vec<Order>> = vec![Vec::new(); to + 2];
    // `lv`, `st` are on the mirrored scale
    let put = |out: &mut Vec<Vec<Order>>, k: usize, lv: f64, st: f64| if k <= to { out[k].push(ord(d, d * lv, d * st)) };
    let mut sigs: Vec<Sig> = Vec::new();
    let until = |t: usize, n: usize| if expire > 0 { t + n } else { to };
    // consolidation in mirrored prices
    let box_at = |t: usize| cons(x, t).map(|(lo, hi)| if d > 0.0 { (lo, hi) } else { (-hi, -lo) });
    let avg = |v: &[f64], t: usize, n: usize| v[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let sd = |t: usize, n: usize| { let m = avg(&c, t, n); (c[t + 1 - n..=t].iter().map(|v| (v - m) * (v - m)).sum::<f64>() / n as f64).sqrt() };
    let a14 = atr(x.r, 14);
    let pivot = |i: usize| l[i] < l[i - 1] && l[i] <= l[i + 1];
    match id {
        "jr4_rhythm" => for n in 30..to {
            // n = the second cycle low, confirmed by bar n+1
            if !(pivot(n) && h[n + 1] > h[n] && l[n + 1] > l[n]) { continue; }
            let found = (21..n).rev().find(|&i| pivot(i)
                && (i + 4..=(i + 9).min(n - 1)).any(|j| pivot(j) && l[j] > l[i]));
            let Some(i) = found else { continue };
            let range = h[i - 20..=i].iter().fold(f64::MIN, |a, &b| a.max(b)) - l[i - 20..=i].iter().fold(f64::MAX, |a, &b| a.min(b));
            if (c[i] - c[i - 20]).abs() > 0.5 * range { continue; }
            let e = n + (n - i);
            for j in e - 1..=(e + 1).min(to.saturating_sub(1)) {
                if l[j] < l[j - 1] { sigs.push(sig(j + 1, h[j] + tick(j + 1), f64::NAN, to)); }
            }
        },
        "jr4_gimmee" => for i in 20..to {
            // the band a short sells from is the upper one: in the mirrored scale a long buys at the lower band
            let (mid, s) = (avg(&c, i, 20), sd(i, 20));
            let touch = l[i] <= mid - 2.0 * s || l[i - 1] <= avg(&c, i - 1, 20) - 2.0 * sd(i - 1, 20);
            let near = h[i] >= mid - 0.1 * 2.0 * s;
            if !(touch && c[i] > o[i] && c[i - 1] < c[i - 2] && !near && h[i] - l[i] <= 1.5 * (h[i - 1] - l[i - 1]) && box_at(i).is_some()) { continue; }
            if o[i + 1] < l[i] || o[i + 1] > h[i] { continue; }
            sigs.push(sig(i + 1, h[i] + tick(i + 1), f64::NAN, to));
        },
        "jr4_second" => for t in 24..to {
            // long view: uptrend, box, break below, break above, back to the top edge, second break above
            let Some((lo, hi)) = box_at(t) else { continue };
            if c[t - 4] <= c[t - 24] { continue; }
            let mut stage = 0;
            for k in t + 1..=until(t, expire).min(to) {
                match stage {
                    // the box's first breakout must be against the trend (condition 3, printed p.111)
                    0 if h[k] > hi => break,
                    0 if l[k] < lo => stage = 1,
                    1 if h[k] > hi => stage = 2,
                    2 if l[k] <= hi => stage = 3,
                    3 => { sigs.push(sig(k, hi + tick(k), f64::NAN, until(t, expire))); break; }
                    _ => {}
                }
            }
        },
        "jr4_wagon" if d > 0.0 => for i in 49..to {
            // p.116 prints no lifetime (R4 #1182): the order stands until a newer signal bar replaces it
            let (m, r) = (avg(&c, i, 40), h[i] - l[i]);
            let eps = 1e-9 * m.abs(); // exact ties must not be decided by rounding noise
            if m - avg(&c, i - 10, 40) <= eps || r <= 0.0 { continue; }
            let full = l[i] - m > eps && c[i] >= l[i] + r / 2.0 - eps;
            let most = h[i] - m >= share * r - eps && c[i] >= l[i] + r * 2.0 / 3.0 - eps;
            if full || most { sigs.push(sig(i + 1, h[i] + tick(i + 1), f64::NAN, until(i, expire))); }
        },
        "jr4_gapfade" => for k in 15..=to {
            // fade: the long side buys a gap down
            let (gap, a) = (c[k - 1] - o[k], a14[k - 1]);
            let Some((lo, hi)) = box_at(k - 1) else { continue };
            if gap >= 0.5 * a && o[k] >= lo - 0.25 * a && o[k] <= hi + 0.25 * a {
                out[k].push(Order { tgt: d * c[k - 1], day: true, ..ord(d, f64::NAN, f64::NAN) });
            }
        },
        "jr4_cci" => {
            let z = cci(x);
            let mut armed = false;
            for k in 40..to {
                let v = d * z[k];
                if v < -100.0 { armed = true; }
                if armed && v > 100.0 {
                    armed = false;
                    if c[k] > avg(&c, k, 40) { put(&mut out, k + 1, f64::NAN, f64::NAN); }
                }
            }
        }
        "jr4_trap" => for t in 4..to {
            let Some((lo, hi)) = box_at(t) else { continue };
            // long (bear trap): the box's FIRST break is above, then on a later bar a sweep below, then a reversal bar
            let (mut up, mut swept) = (false, false);
            for k in t + 1..=until(t, expire).min(to - 1) {
                if !up {
                    if l[k] < lo { break; }
                    up = h[k] > hi;
                    continue;
                }
                swept |= l[k] < lo;
                if swept && c[k] > o[k] { sigs.push(sig(k + 1, h[k] + tick(k + 1), l[k] - tick(k + 1), until(t, expire + 1))); break; }
            }
        },
        "jr4_blowoff" => for i in 20..to {
            // long view: a collapse into the lower band (p.150), then a bar closing above its open on the
            // touching bar or the one after it (p.106)
            let at_band = |t: usize| c[t - 11] - c[t - 1] >= 3.0 * a14[t - 1] && l[t] <= avg(&c, t, 20) - 2.0 * sd(t, 20);
            if c[i] > o[i] && (at_band(i) || at_band(i - 1)) { sigs.push(sig(i + 1, h[i] + tick(i + 1), l[i] - tick(i + 1), to)); }
        },
        "jr4_kiss" => {
            let mut prev: Option<usize> = None; // point 1
            // (point 1, point 3 or A, point 2, stage, Ross hook, correction low, its bar)
            let mut line: Option<(usize, usize, f64, u8, f64, f64, usize)> = None;
            let mut from_sig = 0; // first signal of the current line
            for k in 2..to {
                // pivot at k-1 is known at the close of k
                if pivot(k - 1) {
                    if let Some(i) = prev {
                        if l[k - 1] > l[i] && line.is_none() {
                            line = Some((i, k - 1, h[i + 1..k - 1].iter().fold(f64::MIN, |a, &b| a.max(b)), 0, 0.0, 0.0, 0));
                            from_sig = sigs.len();
                        }
                    }
                    prev = Some(k - 1);
                }
                let Some((i, mut j, p2, mut stage, mut hook, mut low, mut low_at)) = line else { continue };
                let slope = (l[j] - l[i]) / (j - i) as f64;
                let y = l[i] + slope * (k - i) as f64;
                if c[k] < y { for s in &mut sigs[from_sig..] { s.last = s.last.min(k); } line = None; continue; }
                match stage {
                    0 if h[k] > p2 => stage = 1,
                    1 if h[k] <= h[k - 1] => { hook = h[k - 1]; low = l[k]; low_at = k; stage = 2; }
                    2 => {
                        if l[k] < low { low = l[k]; low_at = k; }
                        if h[k] > hook { if low > l[i] { j = low_at; } stage = 3; }
                    }
                    3 if l[k] <= y && c[k] > o[k] => {
                        let high = h[i..=k].iter().fold(f64::MIN, |a, &b| a.max(b));
                        sigs.push(Sig { trail: Trail::Line { at: i, y: l[i], slope, high }, ..sig(k + 1, h[k] + tick(k + 1), y - tick(k + 1), to) });
                    }
                    _ => {}
                }
                line = Some((i, j, p2, stage, hook, low, low_at));
            }
        }
        "jr4_keltner" => {
            let (mut e, mut r) = (c.clone(), vec![f64::NAN; c.len()]);
            for i in 1..c.len() { e[i] = e[i - 1] + (c[i] - e[i - 1]) * 0.2; }
            let range: Vec<f64> = x.h.iter().zip(&x.l).map(|(a, b)| a - b).collect();
            for i in 8..c.len() { r[i] = avg(&range, i, 9); }
            for i in 10..to {
                let (w, w0) = (1.9 * r[i], 1.9 * r[i - 1]);
                let up = e[i] > e[i - 1] && e[i] + w > e[i - 1] + w0 && e[i] - w > e[i - 1] - w0;
                if up && l[i] <= e[i] && l[i] >= e[i] - w / 2.0 && c[i] > o[i] { out[i + 1].push(Order { trail: Trail::Pivot(tick(i + 1)), ..ord(d, f64::NAN, f64::NAN) }); }
            }
        }
        "jr4_thrust" => for i in 5..to {
            let Some((_, hi)) = box_at(i - 1) else { continue };
            let r = h[i] - l[i];
            let eps = 1e-9 * h[i].abs();
            if r > 0.0 && c[i] >= h[i] - 0.1 * r - eps && h[i] > hi {
                // "never more than four bars between the thrust bar and the bar that fills"
                for k in i + 1..=(i + 5).min(to) {
                    put(&mut out, k, h[i] + tick(k), f64::NAN);
                    if h[k] > h[i] { break; }
                }
            }
        },
        "jr4_gaprev" => for a in 19..to.saturating_sub(3) {
            let low = c[a - 19..=a].iter().all(|&v| v >= c[a]);
            if low && c[a + 1] > c[a] && c[a + 2] > c[a + 1] && c[a + 3] < c[a + 2] && o[a + 4] > h[a + 3] { put(&mut out, a + 4, f64::NAN, f64::NAN); }
        },
        _ => {}
    }
    standing(&mut out, sigs, &h, d, to);
    out
}

/// CCI(30) on the typical price with the mean absolute deviation.
fn cci(x: &Ctx) -> Vec<f64> {
    let tp: Vec<f64> = (0..x.c.len()).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.0).collect();
    let m = sma(&tp, 30);
    (0..tp.len()).map(|i| {
        if i < 29 { return f64::NAN; }
        let md = tp[i - 29..=i].iter().map(|v| (v - m[i]).abs()).sum::<f64>() / 30.0;
        if md > 0.0 { (tp[i] - m[i]) / (0.015 * md) } else { 0.0 }
    }).collect()
}

fn mk(d: f64, e: usize, px: f64, k: usize, xp: f64, kind: &'static str, why: &str, open: bool) -> Trade {
    Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: k, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: e.saturating_sub(1), open, exits: vec![] }
}

/// p.exit / p.hold as in the module's other standard-exit cards; `mode` < 0 = no standard exit (printed exits only).
fn engine(x: &Ctx, from: usize, to: usize, ords: &[Vec<Order>], close_long: &[bool], close_short: &[bool], mode: i64, hold: usize, reverse: bool) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let atr5 = atr(x.r, 5);
    let past = |d: f64, a: f64, b: f64| if d > 0.0 { a <= b } else { a >= b }; // a at or beyond the stop b
    let mut out = Vec::new();
    let mut pos: Option<(Order, usize, f64, f64, f64, f64)> = None; // order, entry bar, price, best, ATR trail, printed stop
    for k in from.max(1)..=to {
        // p.221: the mirror pattern closes at its gap open; the entry below then takes the other side at the same price
        if let Some((q, e, px, ..)) = pos {
            if reverse && ords.get(k).into_iter().flatten().any(|n| n.d != q.d) {
                out.push(mk(q.d, e, px, k, o[k], "open", "mirror pattern", false));
                pos = None;
            }
        }
        if let Some((q, e, px, mut best, mut trail, mut printed)) = pos {
            let d = q.d;
            let (mut stop, mut why) = (q.stop, "initial stop");
            // the mirrored low and high of bar m
            let ml = |m: usize| if d > 0.0 { l[m] } else { -h[m] };
            let mh = |m: usize| if d > 0.0 { h[m] } else { -l[m] };
            let mut pivot_on = false;
            match q.trail {
                Trail::Pivot(t) => {
                    let m = k.saturating_sub(2);
                    if m > e && ml(m) < ml(m - 1) && ml(m) <= ml(m + 1) && ml(m) > d * px {
                        let v = d * (ml(m) - t);
                        if !printed.is_finite() || past(d, printed, v) { printed = v; }
                    }
                    pivot_on = printed.is_finite();
                }
                Trail::Line { at, y, slope, high } => {
                    let line = |m: usize| y + slope * (m - at) as f64;
                    let j = k - 1;
                    if printed.is_finite() || (j > e && ml(j) > line(j) && mh(j) > high) { printed = d * line(k); }
                }
                Trail::None => {}
            }
            if mode == 1 && !pivot_on {
                if k > e + 1 { best = if d > 0.0 { best.max(h[k - 1]) } else { best.min(l[k - 1]) }; }
                let v = best - d * 2.0 * atr5[k - 1];
                if v.is_finite() { trail = if trail.is_finite() { if d > 0.0 { trail.max(v) } else { trail.min(v) } } else { v }; }
                if trail.is_finite() && (!stop.is_finite() || past(d, stop, trail)) { stop = trail; why = "2 x ATR(5) trailing stop"; }
            }
            if printed.is_finite() && (!stop.is_finite() || past(d, stop, printed)) { stop = printed; why = "printed trailing stop"; }
            pos = Some((q, e, px, best, trail, printed));
            let signal = if d > 0.0 { close_long.get(k - 1) } else { close_short.get(k - 1) };
            let done = if signal == Some(&true) { Some((o[k], "CCI touched zero")) }
                else if stop.is_finite() && past(d, o[k], stop) { Some((o[k], why)) }
                else if stop.is_finite() && past(d, if d > 0.0 { l[k] } else { h[k] }, stop) { Some((stop, why)) }
                else if pivot_on { None }
                else if mode == 0 && k >= e + hold { Some((c[k], "bars held")) }
                else if mode == 2 && d * (c[k] - c[k - 1]) > 0.0 { Some((c[k], "first close in favour")) }
                else { None };
            if let Some((xp, why)) = done {
                out.push(mk(d, e, px, k, xp, "stop", why, false));
                pos = None;
            }
            continue;
        }
        // nearest entry to the open first; a level already passed at the open is not filled
        let filled = ords.get(k).into_iter().flatten()
            .filter(|q| q.level.is_nan() || (q.d * (q.level - o[k]) >= 0.0 && (if q.d > 0.0 { h[k] >= q.level } else { l[k] <= q.level })))
            .min_by(|a, b| { let dist = |q: &Order| if q.level.is_nan() { 0.0 } else { (q.level - o[k]).abs() }; dist(a).total_cmp(&dist(b)) });
        let Some(&q) = filled else { continue };
        let (px, kind) = if q.level.is_nan() { (o[k], "open") } else { (q.level, "stop") };
        // after a stop entry only the close proves the stop; after an entry at the open the whole bar is later
        let stop_by = if kind == "open" { if q.d > 0.0 { l[k] } else { h[k] } } else { c[k] };
        if q.stop.is_finite() && past(q.d, stop_by, q.stop) { out.push(mk(q.d, k, px, k, q.stop, kind, "initial stop", false)); continue; }
        if q.tgt.is_finite() && (if q.d > 0.0 { h[k] >= q.tgt } else { l[k] <= q.tgt }) { out.push(mk(q.d, k, px, k, q.tgt, kind, "target", false)); continue; }
        if q.day { out.push(mk(q.d, k, px, k, c[k], kind, "same close", false)); continue; }
        pos = Some((q, k, px, px, f64::NAN, f64::NAN));
    }
    if let Some((q, e, px, ..)) = pos { out.push(mk(q.d, e, px, to, c[to], "stop", "open", true)); }
    out
}

/// Seasonal toy makers: calendar card, stocks of the named list only.
fn toys(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    if !x.r.first().is_some_and(|r| matches!(r.ticker.as_str(), "HAS" | "MAT")) { return Vec::new(); }
    let month = |k: usize| x.r[k].date.get(5..7).unwrap_or("");
    let ma = sma(&x.c, 50);
    let (mut out, mut entry): (Vec<Trade>, Option<usize>) = (Vec::new(), None);
    for k in from.max(49)..=to {
        // the last trading day of a month is known from the calendar; here read from the next row
        let month_end = k + 1 < x.r.len() && month(k + 1) != month(k);
        match entry {
            None if month_end && month(k) == "09" && x.c[k] >= ma[k] => entry = Some(k),
            Some(e) if month_end && month(k) == "02" => { out.push(mk(1.0, e, x.c[e], k, x.c[k], "close", "end of February", false)); entry = None; }
            _ => {}
        }
    }
    if let Some(e) = entry { out.push(mk(1.0, e, x.c[e], to, x.c[to], "close", "open", true)); }
    out
}

/// One day of 1-minute bars: low and high of every 5-minute App. C consolidation, with its last and first minute index.
fn boxes5(m: &[Bar1]) -> Vec<(f64, f64, usize, usize)> {
    let mut b: Vec<(u16, f64, f64, f64, f64, usize)> = Vec::new(); // slot, o, h, l, c, last minute index
    for (n, q) in m.iter().enumerate() {
        let slot = (q.m - m[0].m) / 5;
        match b.last_mut() {
            Some(a) if a.0 == slot => { a.2 = a.2.max(q.h); a.3 = a.3.min(q.l); a.4 = q.c; a.5 = n; }
            _ => b.push((slot, q.o, q.h, q.l, q.c, n)),
        }
    }
    (4..b.len()).filter_map(|t| {
        let ms = b[t - 4];
        let inside = |v: f64| v >= ms.3 && v <= ms.2;
        b[t - 3..=t].iter().all(|a| inside(a.1) || inside(a.4))
            .then(|| (b[t - 4..=t].iter().fold(f64::MAX, |v, a| v.min(a.3)), b[t - 4..=t].iter().fold(f64::MIN, |v, a| v.max(a.2)), b[t].5, if t == 4 { 0 } else { b[t - 5].5 + 1 }))
    }).collect()
}

/// The day trade in direction d on today's minutes `m`, given the earlier days' consolidations: (entry, exit, reason).
fn gap_day(d: f64, m: &[Bar1], prior: &[(f64, f64, usize, usize)], t: f64) -> Option<(f64, f64, &'static str)> {
    type B = (f64, f64, usize, usize);
    let far = |b: &B| if d > 0.0 { b.1 } else { b.0 };
    let near = |b: &B| if d > 0.0 { b.0 } else { b.1 };
    let back = |q: &Bar1, b: &B| if d > 0.0 { q.l <= (b.0 + b.1) / 2.0 } else { q.h >= (b.0 + b.1) / 2.0 };
    let pulled = m.iter().position(|q| prior.iter().any(|b| back(q, b)))?;
    // the consolidation pulled back into that is nearest the three-day high (low)
    let p = *prior.iter().filter(|b| back(&m[pulled], b)).max_by(|a, b| (d * far(a)).total_cmp(&(d * far(b))))?;
    // today's first consolidation that starts after the pullback, and the one of the two to trade (pp.201-203)
    let today = boxes5(m).into_iter().find(|b| b.3 > pulled);
    let pick = today.map(|b| {
        let (wt, wp) = (b.1 - b.0, p.1 - p.0);
        let take_today = if (wt - wp).abs() <= 0.1 * wt.max(wp) { d * far(&b) > d * far(&p) } else { wt < wp };
        (b.2, if take_today { b } else { p })
    });
    for (n, q) in m.iter().enumerate().skip(pulled + 1) {
        let b = match pick { Some((end, b)) if n > end => b, _ => p };
        let (level, stop) = (far(&b) + d * t, near(&b) - d * t);
        if d * (if d > 0.0 { q.h } else { q.l } - level) < 0.0 { continue; }
        if d * (q.o - level) > 0.0 { return None; } // opened beyond the level
        for (j, r) in m.iter().enumerate().skip(n) {
            let worst = if j == n { r.c } else if d > 0.0 { r.l } else { r.h };
            if d * (worst - stop) <= 0.0 { return Some((level, if j > n && d * (r.o - stop) <= 0.0 { r.o } else { stop }, "stop")); }
        }
        return Some((level, m.last()?.c, "square-off"));
    }
    None
}

fn intraday_gap(x: &Ctx, from: usize, to: usize, tick: &dyn Fn(usize) -> f64) -> Vec<Trade> {
    let mut out = Vec::new();
    if x.minutes.is_none() { return out; }
    for i in from.max(3)..=to {
        let d = if x.o[i] > x.h[i - 3..i].iter().fold(f64::MIN, |a, &b| a.max(b)) { 1.0 }
            else if x.o[i] < x.l[i - 3..i].iter().fold(f64::MAX, |a, &b| a.min(b)) { -1.0 }
            else { continue };
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        if m.is_empty() { continue; }
        let prior: Vec<_> = (i - 3..i).filter_map(|k| crate::intraday_w2b::day(x, k)).filter(|v| !v.is_empty()).flat_map(|v| boxes5(&v)).collect();
        if let Some((px, xp, why)) = gap_day(d, &m, &prior, tick(i)) { out.push(day_trade(d, i, px, i, xp, why, "stop", false)); }
    }
    out
}

/// Cards that use the standard exits (the others have printed exits or are day trades).
fn standard_exits(id: &str) -> bool { !matches!(id, "jr4_toys" | "jr4_gapfade" | "jr4_cci" | "jr4_intragap") }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    family_of(id)?;
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let mut v = Vec::new();
    if id == "jr4_gaprev" {
        v.push(p("exit", "Exit: -1 = the mirror pattern closes and reverses (p.221); [Not from the book] 0 = close after hold bars, 1 = 2 x ATR(5) trailing stop, 2 = first close in favour", -1.0, -1.0, 2.0, 1.0));
        v.push(p("hold", "[Not from the book] bars held for exit 0", 5.0, 3.0, 10.0, 1.0));
    } else if standard_exits(id) {
        v.push(p("exit", "[Not from the book] exit: 0 = close after hold bars, 1 = 2 x ATR(5) trailing stop, 2 = first up close (shorts: first down close)", 0.0, 0.0, 2.0, 1.0));
        v.push(p("hold", "[Not from the book] bars held for exit 0", 5.0, 3.0, 10.0, 1.0));
    }
    if matches!(id, "jr4_second" | "jr4_trap") { v.push(p("expire", "[Not from the book] sequence and order lifetime in bars (0 = stands until a newer signal replaces it)", 0.0, 0.0, 60.0, 1.0)); }
    if id == "jr4_blowoff" { v.push(p("holiday", "No entry in this many sessions before Good Friday, Memorial, Independence, Labor, Thanksgiving, Christmas or New Year (the authors' caution, German edition D001042 pdf 124, 130; 0 = off)", 0.0, 0.0, 3.0, 1.0)); }
    if id == "jr4_wagon" {
        v.push(p("expire", "[Not from the book] order lifetime in bars (0 = stands until a newer signal bar replaces it; 1 = next bar only)", 0.0, 0.0, 60.0, 1.0));
        v.push(p("share", "Share of the bar's range above the average for the close-in-the-upper-third form, % (80 printed p.116; p.117 shows a buy with half)", 80.0, 50.0, 80.0, 30.0));
    }
    if id != "jr4_toys" { v.push(p("tick_pct", "1 tick = % of the previous close (-1 = auto: 0.01% on an index/ETF, the real tick on a stock) [declared convention]", -1.0, -1.0, 0.2, 0.01)); }
    Some(v)
}

/// True when a US market holiday falls before the `n`th weekday session after `date`.
fn before_holiday(date: &str, n: i64) -> bool {
    use crate::books::jbcdt2::{days, us_holidays};
    let mut day = days(date);
    let year: i64 = date[0..4].parse().unwrap_or(1970);
    let closed: Vec<i64> = [year, year + 1].iter().flat_map(|&y| us_holidays(y)).map(|h| h.0).collect();
    let mut left = n;
    while left > 0 {
        day += 1;
        if (day + 3).rem_euclid(7) >= 5 { continue; }
        if closed.contains(&day) { return true; }
        left -= 1;
    }
    false
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if family_of(id).is_none() || to >= x.c.len() || from > to { return None; }
    let g = |k: &str, def: f64| p.get(k).copied().unwrap_or(def);
    let tp = g("tick_pct", -1.0);
    let tick = |k: usize| match (tp < 0.0, x.stock_tick()) { (true, Some(t)) => t, (true, None) => x.c[k - 1] * 0.01 / 100.0, (false, _) => x.c[k - 1] * tp / 100.0 };
    let exit = g("exit", if id == "jr4_gaprev" { -1.0 } else { 0.0 }).round() as i64;
    Some(signals(id, x, from.max(1), to, exit, g("hold", 5.0).round().max(1.0) as usize, &tick, g("expire", 0.0).max(0.0) as usize, g("share", 80.0) / 100.0, g("holiday", 0.0).max(0.0) as i64))
}

fn signals(id: &str, x: &Ctx, from: usize, to: usize, mode: i64, hold: usize, tick: &dyn Fn(usize) -> f64, expire: usize, share: f64, holiday: i64) -> Vec<Trade> {
    if id == "jr4_toys" { return toys(x, from, to); }
    if id == "jr4_intragap" { return intraday_gap(x, from, to, tick); }
    let long = orders(id, x, to, 1.0, tick, expire, share);
    let short = if id == "jr4_wagon" { Vec::new() } else { orders(id, x, to, -1.0, tick, expire, share) };
    let mut ords: Vec<Vec<Order>> = long.into_iter().enumerate().map(|(k, mut v)| { if let Some(s) = short.get(k) { v.extend_from_slice(s); } v }).collect();
    // option (p.124, 130): no entry order in the last `holiday` sessions before a US market holiday
    if holiday > 0 { for (k, v) in ords.iter_mut().enumerate().take(to + 1) { if before_holiday(&x.r[k].date, holiday) { v.clear(); } } }
    let (mut close_long, mut close_short, mut mode) = (Vec::new(), Vec::new(), mode);
    if id == "jr4_cci" {
        let z = cci(x);
        close_long = z.iter().map(|&v| v <= 0.0).collect();
        close_short = z.iter().map(|&v| v >= 0.0).collect();
        mode = -1;
    }
    if id == "jr4_gapfade" { mode = -1; }
    engine(x, from, to, &ords, &close_long, &close_short, mode, hold, id == "jr4_gaprev" && mode < 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "SPY".into(), date: format!("2020-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }

    #[test]
    fn the_gap_day_buys_the_break_of_the_box_formed_after_the_pullback() {
        let q = |m: u16, o: f64, h: f64, l: f64, c: f64| Bar1 { m, o, h, l, c };
        let mut v: Vec<Bar1> = vec![q(570, 110.0, 110.0, 101.0, 102.0)]; // pullback into the old box (mid 101)
        v.extend((1..30).map(|n| q(570 + n, 102.0, 103.0, 101.5, 102.0)));
        v.extend([q(600, 102.0, 105.0, 102.0, 104.0), q(601, 104.0, 106.0, 104.0, 106.0)]);
        assert_eq!(gap_day(1.0, &v, &[(100.0, 105.0, 0, 0)], 0.0), Some((103.0, 106.0, "square-off")));
    }

    // p.221: the mirror pattern closes the long at once and reverses; the standard exit is an option
    #[test]
    fn the_mirror_gap_pattern_reverses_the_position() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..20).map(|i| { let c = 130.0 - i as f64; (c, c + 0.5, c - 0.5, c) }).collect();
        v.extend([(112.0, 113.0, 111.5, 112.0), (113.0, 114.0, 112.5, 113.0), (112.0, 113.0, 111.5, 112.0), (114.0, 115.0, 113.5, 114.0)]);
        v.extend((0..16).map(|i| { let c = 116.0 + i as f64; (c, c + 0.5, c - 0.5, c) }));
        v.extend([(130.0, 130.5, 129.5, 130.0), (129.0, 129.5, 128.5, 129.0), (130.0, 130.5, 129.5, 130.0), (126.0, 127.0, 125.0, 126.0)]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let go = |mode| signals("jr4_gaprev", &x, 1, r.len() - 1, mode, 5, &|_| 0.0, 0, 0.8, 0);
        let t = go(-1);
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), [(1.0, 23, 43), (-1.0, 43, 43)]);
        assert_eq!((t[0].exit_px, t[1].legs[0].px), (126.0, 126.0));
        assert_eq!(go(0)[0].exit_i, 28);
    }

    // p.116 prints no lifetime: the buy order still works two bars after the signal bar; expire = 1 is the next bar only
    #[test]
    fn the_wagon_order_stands_until_reached() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..60).map(|i| { let c = 100.0 + i as f64 * 0.1; (c, c + 0.05, c - 0.05, c) }).collect();
        v.extend([(110.0, 112.0, 109.0, 111.5), (106.0, 107.0, 105.0, 105.5), (111.0, 113.0, 110.0, 112.0)]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let go = |expire| signals("jr4_wagon", &x, 60, r.len() - 1, 0, 5, &|_| 0.0, expire, 0.8, 0);
        assert_eq!(go(0).iter().map(|t| (t.legs[0].i, t.legs[0].px)).collect::<Vec<_>>(), [(62, 112.0)]);
        assert!(go(1).is_empty());
    }

    #[test]
    fn a_newer_signal_replaces_the_standing_order() {
        let mut out = vec![Vec::new(); 6];
        standing(&mut out, vec![sig(1, 10.0, 0.0, 5), sig(3, 9.0, 0.0, 5)], &[0.0, 1.0, 1.0, 1.0, 9.0, 1.0], 1.0, 5);
        assert_eq!(out.iter().map(|v| v.first().map(|q| q.level)).collect::<Vec<_>>(), [None, Some(10.0), Some(10.0), Some(9.0), Some(9.0), None]);
    }

    #[test]
    fn a_thrust_bar_out_of_a_consolidation_buys_its_high() {
        let mut v = vec![(100.0, 102.0, 98.0, 100.0); 6];
        v.extend([(100.0, 108.0, 100.0, 108.0), (107.0, 110.0, 106.0, 109.0)]);
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let t = signals("jr4_thrust", &x, 1, r.len() - 1, 0, 5, &|_| 0.0, 0, 0.8, 0);
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1, 1.0, 7, 108.0));
    }
}
