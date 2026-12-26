//! alfaranda.com TradeStation systems recovered from RARs (read with the read-only libarchive reader):
//! - Alfanet Basis II: `T:/Alfanet Basis II Trading System for TS (alfaranda.com)/AlfanetBasis2(openCode).rar`
//!   -> `AlfanetBasis2_openCode_.txt` (TradeStation 2000i code);
//! - Gear: `T:/Gear System for TS (alfaranda.com)/Open Code.rar` (catalogued: needs the XAU index as data2).
//! Avanti (`T:/Avanti System for TS (alfaranda.com)/Open Code.rar`) is the Dennis Meyers Polychromatic Momentum system
//! already in the vault as dmst2_polychrom (same code and defaults) and is not repeated.
//! (`T:` = research drive `USB HDD 1/TradeStation Systems & Indicators`.) Book id "alfar". Notes: library/alfar/README.md.
use crate::books::ajmisc::{ord, true_high, true_low, Sim, Ty, K};
use crate::books::mkits::{close_out, finish, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "alfar";
/// Admitted ids (authors/lanea/vendor1/decisions.json).
pub const REVIEWED_LANEA: &[&str] = &["alfar_basis2", "alfar_gear"];
pub fn reviewed_lanea(id: &str) -> bool { REVIEWED_LANEA.contains(&id) }
const AB2: &str = "alfar_basis2";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d(AB2, "Alfanet Basis II (pivot trendline breakout, stop and reverse)", "Alfanet Basis II (openCode)", Status::Live, &[
            "F|Pivot low (STRENGTH 2): \"IF L[R] < LOWEST(TrueLow,R)\" and, after skipping equal lows to the left, \"IF L[R] < LOWEST(TrueLow,R)[R+E]\" -> pushed into a 20-deep list LP with its bars-ago LPBAR; pivot highs mirror with TrueHigh",
            "F|Support line through the latest pivot low LP[0] and the most recent earlier pivot low below it (LPOINT1): USLOPE = (LPOINT2-LPOINT1)/(LPOINT1BAR-LPOINT2BAR); ULINE = LPOINT1 advanced LPOINT1BAR+1 bars (tomorrow's value)",
            "E|\"QSELL = 2*C-TrueHigh > ULINE; IF QSELL AND MARKETPOSITION > -1 AND (C > ULINE OR L > ULINE-SLOPE) THEN SELL(\"Q1 LINE Sell\") ULINE STOP\"",
            "F|Resistance line through the latest pivot high and the most recent earlier higher pivot high: SLOPE, LINE (tomorrow's value)",
            "E|\"QBUY = 2*C-TrueLow < LINE; IF QBUY AND MARKETPOSITION < 1 AND (C < LINE OR H < LINE-SLOPE) THEN BUY(\"Q1 LINE Buy\") LINE STOP\"",
            "X|Stop and reverse (TS2000i: SELL opens a short and closes a long); no other exit in the code."],
            "Code only (no manual in the folder; no bar size or market named): run on daily bars of the cash indices (instrument swap). Literal details kept: the sell test uses 'L > ULINE-SLOPE' with SLOPE, the resistance-line slope left over from the previous bar (the buy test uses the current SLOPE); \
the line is advanced by repeated addition exactly as the FOR loop does; equal-low skipping looks left without limit. TrueLow/TrueHigh include the prior close. Fills: vault TradeStation daily-bar convention (ajmisc.rs header). Card-specific unstated choices (3), each independent: (1) bar size: daily bars (the code names no bar size); (2) the stop order is placed on a bar's close and works on the next bar only; (3) MarketPosition is read after the bar's own fills, so the 'MARKETPOSITION > -1' / '< 1' tests see the position at that bar's close. Honest total: 3 card-specific choices (audit count 5; its item 3 the stop fill at the level or the gap open and its item 5 the warm-up are engine defaults per #404). Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): a stop fills at the level or the gap open; indicators start at the first bar where all lookbacks exist; stop and reverse (one position at a time); no costs; cash indices instead of the unnamed market (instrument swap, declared adaptation). India: instrument swap; index shorts hypothetical."),
        StrategyDef { needs_series: &["XAU"], ..d("alfar_gear", "Gear (XAU gold index momentum against the price's own trend, dated inputs)", "Gear (Open Code)", Status::Live, &[
            "F|XAU state (as printed, joined from two nested ifs): \"if xau < xau[jlagx]*oneminus then position=-2\"; \"if xau > xau[jlagx]*oneplus then position=2\" (the print says only data2; we read xau as the Philadelphia Gold & Silver index, Norgate $XAU); the state is kept until the other test fires",
            "F|Trailing reversal of the traded market's close: in an up leg bopos=-2 when C <= highest prior close*(1+fdn/100); in a down leg bopos=2 when C >= lowest prior close*(1+fup/100)",
            "E|As printed, joined: \"if marketposition <= 0 and position=-2 and bopos=2 then Buy This Bar on close\"",
            "E|As printed, joined: \"if marketposition >= 0 and position=2 and bopos=-2 then Sell Short This Bar on close\"",
            "F|Inputs change by date as printed: seven sets up to 1996-12-31; after it XAU +8% / -2.5% over 20 bars, trail +1.0% / -0.75%",
            "X|Stop and reverse at the close; no other exit in the code."],
            "Code only (GEAR, alfaranda.com, \"Open Code.rar\"; no manual, R4 #606). No results printed. It buys when gold shares have fallen and the traded market turns up, and sells short when gold shares have risen and the market turns down. Orders fill at the close the signal was read from (as printed, \"This Bar on close\"); a real trader cannot know that close in advance. Card-specific unstated choices (4): (1) the code names no traded market (instrument adaptation: the vault's US indices, ETFs and stocks); (2) bar size: daily; (3) start-up: the run starts at the first bar of the run window, bar 51 at the earliest (TradeStation's default maximum bars back of 50), and the program's start-up block (start values, set 1) is run on that bar; read literally, the block sits on bar 1 and would never run, which changes early trades on markets that start before 1991; (4) XAU is the Philadelphia Gold & Silver index (the print has only data2 and the name xau). The 1990-96 inputs are the author's own yearly choices made with those years known (hindsight); results up to 1996-12-31 are not a fair test. After 1996-12-31 the last set is kept unchanged; before 1991-01-01 the first set applies. The last-bar mark-to-market order (input MARK) is left to the vault's open-position marking. XAU data ends 2020-09-11.") },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id { AB2 => ("alfar_basis2", "Alfanet Basis II (alfaranda)", "code"), "alfar_gear" => ("alfar_gear", "Gear (alfaranda)", "code"), _ => return None })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == AB2).then(|| vec![ParamDef { key: "strength", label: "STRENGTH (pivot bars)", def: 2., min: 1., max: 6., step: 1. }])
}

/// One pivot side of the code. `low` = support (pivot lows); returns the list update for bar i.
struct Piv { p: [f64; 20], bar: [i64; 20] }

impl Piv {
    fn step(&mut self, x: &Ctx, tv: &[f64], i: usize, r: usize, low: bool) {
        for z in 0..20 { self.bar[z] += 1; }
        let px = if low { &x.l } else { &x.h };
        let beyond = |a: f64, b: f64| if low { a < b } else { a > b };
        // LOWEST(TrueLow,R)[k] = extreme of tv over bars k..k+R-1 ago
        let ext = |k: usize| -> Option<f64> {
            if i < k + r - 1 { return None; }
            let w = &tv[i + 1 - k - r..=i - k];
            Some(if low { w.iter().copied().fold(f64::MAX, f64::min) } else { w.iter().copied().fold(f64::MIN, f64::max) })
        };
        if i < r { return; }
        let v = px[i - r];
        if let Some(e0) = ext(0) {
            if beyond(v, e0) {
                let mut e = 1;
                while i >= r + e && px[i - r - e] == v { e += 1; }
                if let Some(e1) = ext(r + e) {
                    if beyond(v, e1) {
                        for z in (1..20).rev() { self.p[z] = self.p[z - 1]; self.bar[z] = self.bar[z - 1]; }
                        self.p[0] = v; self.bar[0] = r as i64;
                    }
                }
            }
        }
    }
    /// (point1, bar1, point2, bar2) when a line exists.
    fn line(&self, low: bool, last_bar1: &mut i64) -> Option<(f64, i64, f64, i64)> {
        let (p2, b2) = (self.p[0], self.bar[0]);
        let mut p1 = 0.;
        let mut y = 1;
        while p1 == 0. && y < 20 {
            if if low { self.p[y] < self.p[0] } else { self.p[y] > self.p[0] } { p1 = self.p[y]; *last_bar1 = self.bar[y]; }
            y += 1;
        }
        (p1 > 0. && *last_bar1 > b2).then_some((p1, *last_bar1, p2, b2))
    }
}

fn basis2(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let r = p.get("strength").copied().unwrap_or(2.).max(1.) as usize;
    let (th, tl) = (true_high(x), true_low(x));
    let mut lo = Piv { p: [0.; 20], bar: [0; 20] };
    let mut hi = Piv { p: [0.; 20], bar: [0; 20] };
    let (mut slope, mut b1l, mut b1h) = (0f64, 0i64, 0i64);
    let mut s = Sim::new();
    for i in from.max(1)..to {
        let c = x.c[i];
        let mut q = vec![];
        lo.step(x, &tl, i, r, true);
        if let Some((p1, b1, p2, b2)) = lo.line(true, &mut b1l) {
            let us = (p2 - p1) / (b1 - b2) as f64;
            let mut ul = p1;
            for _ in 0..=b1 { ul += us; }
            let qsell = 2. * c - th[i] > ul;
            if qsell && s.pos > -1 && (c > ul || x.l[i] > ul - slope) { q.push(ord(K::Short, Ty::Stop(ul), "Q1 LINE Sell")); }
        }
        hi.step(x, &th, i, r, false);
        if let Some((p1, b1, p2, b2)) = hi.line(false, &mut b1h) {
            slope = (p2 - p1) / (b1 - b2) as f64;
            let mut line = p1;
            for _ in 0..=b1 { line += slope; }
            let qbuy = 2. * c - tl[i] < line;
            if qbuy && s.pos < 1 && (c < line || x.h[i] < line - slope) { q.push(ord(K::Buy, Ty::Stop(line), "Q1 LINE Buy")); }
        }
        s.bar(x, i + 1, &q);
    }
    s.done(x, to)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    match id {
        AB2 => Some(basis2(x, from, to, p)),
        "alfar_gear" => Some(super::history(x, &["XAU"]).map_or(vec![], |(past, v)| gear(x, past, &v[0], from, to))), // R4 #933
        _ => None,
    }
}

/// The code's dated inputs: (applies after this date, bjmp, sjmp, jlag, fup, fdn).
const GEAR_SETS: [(&str, f64, f64, usize, f64, f64); 8] = [
    ("", 10., -4., 20, 0.9, -0.7), ("1990-12-31", 10., -6., 20, 0.2, -0.3), ("1991-12-31", 6., -4., 10, 0.2, -0.7),
    ("1992-12-31", 4., -6., 20, 0.4, -0.8), ("1993-12-31", 6., -6., 15, 0.6, -0.8), ("1994-12-31", 6., -4., 15, 0.9, -0.8),
    ("1995-12-31", 8., -2.5, 20, 1.0, -0.75), ("1996-12-31", 8., -2.5, 20, 1.0, -0.75),
];

/// `xau` starts `past` rows before bar 0.
fn gear(x: &Ctx, past: usize, xau: &[f64], from: usize, to: usize) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    let first = from.max(50); // TradeStation MaxBarsBack default: bar 51 is the first calculated bar
    if first >= to { return out; }
    let (mut state, mut bopos, mut hi, mut lo) = (0i8, 0i8, x.c[first], x.c[first]);
    // R4 #933: the XAU latch runs from the index's own first date (its dated inputs by that row's date); the price latch is unchanged
    let old: Vec<&str> = super::full_series("XAU").map_or(vec![], |m| m.keys().take(past).map(String::as_str).collect());
    let latch = |state: &mut i8, j: usize| {
        let date = if j < past { old[j] } else { x.r[j - past].date.as_str() };
        let &(_, bj, sj, lag, _, _) = GEAR_SETS.iter().rev().find(|s| date > s.0).unwrap_or(&GEAR_SETS[0]);
        if j < lag { return; }
        let (g, gl) = (xau[j], xau[j - lag]);
        if g < gl && g < gl * (1.0 + sj / 100.0) { *state = -2; }
        if g > gl && g > gl * (1.0 + bj / 100.0) { *state = 2; }
    };
    (0..=past + first).for_each(|j| latch(&mut state, j));
    for i in first + 1..=to {
        let c = x.c[i];
        let &(.., fup, fdn) = GEAR_SETS.iter().rev().find(|s| x.r[i].date.as_str() > s.0).unwrap_or(&GEAR_SETS[0]);
        latch(&mut state, past + i);
        let prev = bopos;
        if prev >= 0 {
            hi = hi.max(x.c[i - 1]);
            if c <= hi * (1.0 + fdn / 100.0) { bopos = -2; lo = c; }
        }
        if prev <= 0 {
            lo = lo.min(x.c[i - 1]);
            if c >= lo * (1.0 + fup / 100.0) { bopos = 2; hi = c; }
        }
        let dir = cur.as_ref().map_or(0.0, |t| t.dir);
        let want = if dir >= 0.0 && state == 2 && bopos == -2 { -1.0 } else if dir <= 0.0 && state == -2 && bopos == 2 { 1.0 } else { continue };
        if want == dir { continue; }
        if let Some(t) = cur.take() { out.push(close_out(t, i, c, i, "reversal")); }
        cur = Some(new_trade(want, i, c, i, "close"));
    }
    finish(cur, x, to, &mut out);
    out
}
