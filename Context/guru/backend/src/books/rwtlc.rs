//! Richard L. Weissman, *Trade Like a Casino: Find Your Edge, Manage Risk, and Win Like the House* (Wiley, 2011).
//! Book id `rwtlc`. Source copy: Books/Richard L. Weissman/Richard L. Weissman - Trade Like a Casino (Wiley 2011).pdf.
//! Transcription, testability table and book-vs-ours checks: library/rwtlc/README.md.
//!
//! Conventions (same CQG code style as the author's 2004 book, module `rwmts`): every `[-1]` trigger is evaluated on
//! the CLOSE of bar s = t-1 and filled at the OPEN of bar t; an opposite entry signal reverses. Exits written as a
//! price (`LoLevel(@,3)[-1]`, `MA(@,Sim,20)[-1]`, the dollar stop) are price orders working during bar t (including
//! the entry bar): touch = fill at the level, gap through = fill at the open; stop before target on the same bar.
//! Book results are one-lot futures 2000-2009 (Tables 8.2-8.9, $10 round turn); the ES row is the only one the vault
//! can approach (SPX cash index, instrument swap). The single dollar amount (RSI Extremes $7,500 stop) is converted
//! for ES only (cash S&P 500 x $50 = 150 points) and kept as a labelled point parameter elsewhere (instrument swap).
//! Duplicates of `rwmts` (same code in both books) are not repeated here: Bollinger Band breakout (p.57, p.157 =
//! rwmts_bb_break), MACD crossover (p.56-57 = rwmts_macd), 9/26 SMA crossover (p.31, p.39 = rwmts_ma2x).
use crate::connors::{rsi, sma, true_range, wilder, Claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rwtlc";
/// Admitted ids (authors/weissman/admission/SOURCE-CONTRACT.md). Held: RSI Extremes with volume filter (rsix_vol: fails the
/// #168 book check) and the judgement / intraday models. RSI Extremes (rsix): SPX_PTS.
pub const REVIEWED: &[&str] = &["rwtlc_adx_lowvol_bb", "rwtlc_adx_hivol_ct", "rwtlc_rsi_trend3", "rwtlc_rsi_trend1", "rwtlc_rsi_trend10", "rwtlc_rsi_trend_ext", "rwtlc_rsi_trend3_time", "rwtlc_ichi_x", "rwtlc_ichi_cloud"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }
/// Lane K74 (R4 #277 / #196(2)): the book's $7,500 per contract on the NAMED CME E-mini S&P 500 (Fig 8.9 p.158, $50 per point
/// for the whole 2000-2009 test) = 150 S&P index points, exact. SPX only (gate list), from 2014 (real opens, clamp_open),
/// admitted by ADMISSION_SPX.
pub const SPX_PTS: &[&str] = &["rwtlc_rsix"];

// ------------------------------------------------------------------ indicators

/// Population standard deviation over n bars ending at i (CQG Bollinger, as in rwmts).
fn sd(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() {
        let w = &v[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        out[i] = (w.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n as f64).sqrt();
    }
    out
}
/// ADX as printed on p.85-86: +DI/-DI = smoothed directional movement / smoothed true range x 100 (Wilder sums over
/// n - the book only says "over a specified lookback period"), DX = |+DI - -DI| / (+DI + -DI) x 100, and
/// "ADX = SUM[DX, N] / N" (simple average). `wilder_adx` = true smooths DX with Wilder's average instead (engine's dmi).
fn adx(x: &Ctx, n: usize, wilder_adx: bool) -> Vec<f64> {
    let len = x.r.len();
    let (mut p, mut m, mut tr) = (vec![f64::NAN; len], vec![f64::NAN; len], vec![f64::NAN; len]);
    let trs = true_range(x.r);
    for i in 1..len {
        let up = x.h[i] - x.h[i - 1];
        let dn = x.l[i - 1] - x.l[i];
        p[i] = if crate::connors::dm_gt(up, dn, x.h[i]) && up > 0.0 { up } else { 0.0 };
        m[i] = if crate::connors::dm_gt(dn, up, x.h[i]) && dn > 0.0 { dn } else { 0.0 };
        tr[i] = trs[i];
    }
    let (sp, sm, st) = (wilder(&p, n), wilder(&m, n), wilder(&tr, n));
    let dx: Vec<f64> = (0..len).map(|i| {
        if !(st[i] > 0.0) { return f64::NAN; }
        let (a, b) = (100.0 * sp[i] / st[i], 100.0 * sm[i] / st[i]);
        if a + b > 0.0 { 100.0 * (a - b).abs() / (a + b) } else { 0.0 }
    }).collect();
    if wilder_adx { wilder(&dx, n) } else { sma(&dx, n) }
}
/// Midpoint of the n-bar high/low range ending at i (Ichimoku Tenkan / Kijun / Senkou B before displacement).
fn mid(x: &Ctx, n: usize) -> Vec<f64> {
    (0..x.c.len()).map(|i| if i + 1 < n { f64::NAN } else { (hi_n(x, i, n) + lo_n(x, i, n)) / 2.0 }).collect()
}
fn hi_n(x: &Ctx, i: usize, n: usize) -> f64 { x.h[i + 1 - n..=i].iter().cloned().fold(f64::MIN, f64::max) }
fn lo_n(x: &Ctx, i: usize, n: usize) -> f64 { x.l[i + 1 - n..=i].iter().cloned().fold(f64::MAX, f64::min) }

// ------------------------------------------------------------------ simulator (same engine as rwmts)

#[derive(Clone, Copy)]
struct Pos { dir: f64, ei: usize, epx: f64, od: crate::intraday_ep6::Day } // od: EP6 (lane K62) mark of the position

struct Book { out: Vec<Trade>, pos: Option<Pos> }
impl Book {
    fn new() -> Self { Book { out: vec![], pos: None } }
    fn enter(&mut self, dir: f64, i: usize, px: f64) { self.pos = Some(Pos { dir, ei: i, epx: px, od: crate::intraday_ep6::Day::Plain }); }
    fn exit(&mut self, i: usize, px: f64, reason: &str, sig: usize) {
        if let Some(p) = self.pos.take() {
            let mut t = Trade { dir: p.dir, legs: vec![Leg { i: p.ei, px: p.epx, w: 1.0 }], exit_i: i, exit_px: px,
                reason: reason.into(), entry_kind: "open", signal_i: sig, open: false, exits: vec![] };
            crate::intraday_ep6::mark(&mut t, p.od);
            self.out.push(t);
        }
    }
    fn finish(mut self, x: &Ctx, to: usize) -> Vec<Trade> {
        if self.pos.is_some() { self.exit(to, x.c[to], "open", to); self.out.last_mut().unwrap().open = true; } // the mark: exit()
        self.out
    }
}

/// Stop / target fill on bar t: gap through first (at the open), then stop before target (conservative).
fn level_fill(x: &Ctx, t: usize, dir: f64, stop: Option<f64>, tgt: Option<f64>) -> Option<(f64, &'static str)> {
    let (o, h, l) = crate::intraday::entry_bar(x, t);
    let s_hit = |s: f64| if dir > 0.0 { l <= s } else { h >= s };
    let t_hit = |g: f64| if dir > 0.0 { h >= g } else { l <= g };
    let s_gap = |s: f64| if dir > 0.0 { o <= s } else { o >= s };
    let t_gap = |g: f64| if dir > 0.0 { o >= g } else { o <= g };
    if let Some(s) = stop.filter(|s| s.is_finite()) { if s_gap(s) { return Some((o, "stop (gap at open)")); } }
    if let Some(g) = tgt.filter(|g| g.is_finite()) { if t_gap(g) { return Some((o, "target (gap at open)")); } }
    if let Some(s) = stop.filter(|s| s.is_finite()) { if s_hit(s) { return Some((s, "stop")); } }
    if let Some(g) = tgt.filter(|g| g.is_finite()) { if t_hit(g) { return Some((g, "target")); } }
    None
}

/// CQG-style system: `ent(s)` signal on the close of s (+1/-1/0) filled at the next open (opposite = reverse);
/// `cx(t, p)` = condition exit known before the open of t, filled at that open; `lv(t, p)` = (stop, target) on bar t.
fn sim(x: &Ctx, from: usize, to: usize, ent: &dyn Fn(usize) -> i8, cx: &dyn Fn(usize, &Pos) -> Option<&'static str>,
       lv: &dyn Fn(usize, &Pos) -> (Option<f64>, Option<f64>)) -> Vec<Trade> { sim_ep6(x, from, to, ent, cx, lv, false) }

/// `sim` with EP6 (#243, lane K62): with `on`, a bar on which the stop and the target are both inside the range (the open
/// through neither) is decided on the real 1-minute path (intraday_ep6::stop_target); level_fill (stop first) otherwise.
fn sim_ep6(x: &Ctx, from: usize, to: usize, ent: &dyn Fn(usize) -> i8, cx: &dyn Fn(usize, &Pos) -> Option<&'static str>,
       lv: &dyn Fn(usize, &Pos) -> (Option<f64>, Option<f64>), on: bool) -> Vec<Trade> {
    let mut b = Book::new();
    for t in from + 1..=to {
        let s = t - 1;
        if let Some(p) = b.pos { if let Some(r) = cx(t, &p) { b.exit(t, x.o[t], r, s); } }
        let e = ent(s);
        if e != 0 {
            let d = e as f64;
            match b.pos {
                Some(p) if p.dir == d => {}
                Some(_) => { b.exit(t, x.o[t], "opposite signal (reverse at open)", s); b.enter(d, t, crate::intraday::open_entry(x, t, x.o[t]).0); }
                None => b.enter(d, t, crate::intraday::open_entry(x, t, x.o[t]).0),
            }
        }
        if let Some(p) = b.pos {
            let (st, tg) = lv(t, &p);
            let (fill, day) = crate::intraday_ep6::stop_target(x, t, p.dir, st.unwrap_or(f64::NAN), tg.unwrap_or(f64::NAN), on, ("stop", "target"), || level_fill(x, t, p.dir, st, tg));
            if let Some(q) = b.pos.as_mut() { q.od = q.od.worst(day); }
            if let Some((px, why)) = fill { b.exit(t, px, why, t); }
        }
    }
    b.finish(x, to)
}
fn no_cx(_: usize, _: &Pos) -> Option<&'static str> { None }

// ------------------------------------------------------------------ catalogue

const FUT: &str = "Book: one-lot futures, equalized active daily continuation, 1/1/2000-12/31/2009, $10 round turn (Tables 8.2-8.9 note). The vault runs the same code on the selected index (instrument swap only); shorting a cash index is hypothetical.";
const C4: &str = "Ch.4 · Volatility models";
const C3: &str = "Ch.3/5/8 · RSI Trend";
const C8: &str = "Ch.8 · Trend and mean-reversion systems";
const ORB_NOTE: &str = "UNVERIFIED: the book shows two worked trades (Intel, 29 December 2010, pp.172-173; Altria, p.174) and prints no test result; the Altria trade enters at the open on a gap, which this card does not model. SPY 1-minute bars, 2000-01-03 to 2025-10-21 (labelled adaptation: one liquid US ETF). Four choices: (1) the range is the first 15 minutes (the author's example; left to the trader, p.172); (2) no gap filter, both directions; (3) one trade a day; (4) the start of the trail: here the half not waiting for its target trails the previous 15-minute bar from the bar after the breakout bar (pp.172-173). The other reading, trail only after half is covered (the Altria trade, p.174): 2,470 trades change, 54.8% winners, -62.1% compounded. The half waiting for its target keeps the stop at the other end of the range, and the trail is never looser than that stop; anything left is closed at the session's close (a day trading model, p.170). A trade's exit price is the average of its two halves. Engine conventions: a level touched counts as filled; if the entry minute reaches both stops, the one nearer its open is taken; after an entry at a minute's open (a gap) the stop is live in that minute; if a later minute reaches target and stop, the stop is taken. 6 of 6,446 trades (0.09%) depend on these. 309 trades are on days with more than 5 missing minutes; without them 6,137 trades, 49.5% winners, average -0.010%, -47.9% compounded. Ours: 49.1% winners, average -0.013% a trade before costs, -57.4% compounded.";
const CD: &str = "Not testable · discretionary / intraday";

macro_rules! def {
    ($id:expr, $name:expr, $g:expr, $dir:expr, $st:expr, $vol:expr, $rules:expr, $notes:expr, $claim:expr) => {
        StrategyDef { id: $id, name: $name, group: $g, session: 0, dir: $dir, status: $st, needs_volume: $vol, needs_vix: false,
            needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: $claim }
    };
}
fn es(t: &'static str, w: &'static str, p: &'static str, d: &'static str, tbl: &'static str) -> Option<Claim> {
    Some(Claim { trades: t, win: w, avg: p, hold: d, period: tbl })
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    vec![
        def!("rwtlc_adx_lowvol_bb", "ADX low-volatility Bollinger breakout, 3-day trailing stop", C4, "Long/Short", Live, false,
            &["F|\"we will also define low volatility as times during which the 10-period ADX gives a reading below 20\" (p.90)",
              "E|Long Entry: Close(@)[-1] > BHI(@,Sim,20,2.00)[-1] AND ADX(@,10)[-2] < 20 (p.90)",
              "E|Short Entry: Close(@)[-1] < BLO(@,Sim,20,2.00)[-1] AND ADX(@,10)[-2] < 20 (p.90)",
              "X|Long Exit, set \"Price\" field to: LoLevel(@,3)[-1]; Short Exit: HiLevel(@,3)[-1] (p.90) - \"a trailing stop ... at the lowest low of the previous three trading days\"",
              "X|[Book silent, neutral] ADX = simple N-bar average of DX as printed p.86 (DI smoothing over the same 10 bars, Wilder); param adx_wilder=1 uses Wilder's smoothing of DX instead."],
            "Book result only as a CQG chart (Fig 4.20, ICE sugar continuation 2000-2009, $10 round turn) - an image of a futures result the vault has no data for; not reproduced. Indicator triggers on the prior close, orders at the next open; the trailing stop works from the entry bar.",
            None),
        def!("rwtlc_adx_hivol_ct", "ADX high-volatility countertrend (RSI 9, prior-bar stop, 20-day MA target)", C4, "Long/Short", Live, false,
            &["E|Long Entry: ADX(@,10)[-1] > 50 AND High(@)[-1] > High(@)[-2] AND RSI(@,9)[-1] < 35 (p.92)",
              "X|Long Exit: LoLevel(@,1)[-1] OR MA(@,Sim,20)[-1] (p.92) - \"our stop loss exit is set to the previous bar's low ... exits with profits at the previous bar's 20-period simple moving average\" (p.91)",
              "E|Short Entry: ADX(@,10)[-1] > 50 AND Low(@)[-1] < Low(@)[-2] AND RSI(@,9)[-1] > 65 (p.92)",
              "X|Short Exit: HiLevel(@,1)[-1] OR MA(@,Sim,20)[-1] (p.92)",
              "X|[Book silent, neutral] Both exits are price orders on the bar (stop at prior low, limit at prior SMA20); same-bar touch of both = stop first."],
            "Book result only as a CQG chart (Fig 4.21, cash USD/CHF 2000-2009) - not reproducible. ADX as in rwtlc_adx_lowvol_bb.",
            None),
        def!("rwtlc_rsi_trend3", "RSI Trend, 3-day trailing stop", C3, "Long/Short", Live, false,
            &["E|Long Entry: RSI(@,9)[-1] > 65 (p.58, p.147)", "E|Short Entry: RSI(@,9)[-1] < 35 (p.58, p.147)",
              "X|Long Exit: LoLevel(@,3)[-1]; Short Exit: HiLevel(@,3)[-1] (p.58, p.147) - \"stops at previous three-bar low for long positions and previous three-bar high for short positions\" (p.57)",
              "X|Entries are levels: while flat the system re-enters at the next open whenever RSI is still beyond 65/35 (code as printed)."],
            FUT, es("193", "25.91%", "-$55,105 total (ES, $50/pt)", "6 days", "ES row of Table 8.2, 2000-2009")),
        def!("rwtlc_rsi_trend1", "Short-term RSI Trend, 1-day trailing stop", C3, "Long/Short", Live, false,
            &["E|Long Entry: RSI(@,9)[-1] > 65; Short Entry: RSI(@,9)[-1] < 35 (p.59)",
              "X|Long Exit: LoLevel(@,1)[-1]; Short Exit: HiLevel(@,1)[-1] (p.59) - \"tightening the exit criterion ... to the previous bars' low (or high)\""],
            "Book result: Brent crude only (Table 3.1: P:MD 1.77, 40.55% win, avg 3 days). Not an index; not reproduced.", None),
        def!("rwtlc_rsi_trend10", "RSI Trend, 10-day trailing stop", C3, "Long/Short", Live, false,
            &["E|Long Entry: RSI(@,9)[-1] > 65; Short Entry: RSI(@,9)[-1] < 35 (p.148)",
              "X|Long Exit: LoLevel(@,10)[-1]; Short Exit: HiLevel(@,10)[-1] (p.148)"],
            FUT, es("105", "34.29%", "-$29,800 total (ES, $50/pt)", "17 days", "ES row of Table 8.3, 2000-2009")),
        def!("rwtlc_rsi_trend_ext", "RSI Trend with extreme readings exit", C3, "Long/Short", Live, false,
            &["E|Long Entry: RSI(@,9)[-1] > 65; Short Entry: RSI(@,9)[-1] < 35 (p.150)",
              "X|Long Exit: LoLevel(@,10)[-1] OR RSI(@,9)[-1] > 80 (p.150)", "X|Short Exit: HiLevel(@,10)[-1] OR RSI(@,9)[-1] < 20 (p.150)",
              "X|Code as printed: the entry level (RSI > 65) is still true when the RSI > 80 exit fires, so the system exits and re-enters at the same open (a new trade); the book's higher trade count (ES 117 vs 105) is consistent with that."],
            FUT, es("117", "33.33%", "-$27,382 total (ES, $50/pt)", "14 days", "ES row of Table 8.4, 2000-2009")),
        def!("rwtlc_rsi_trend3_time", "RSI Trend, 3-day stop with time exit", C3, "Long/Short", Live, false,
            &["E|RSI Trend entries: RSI(@,9)[-1] > 65 long, < 35 short (p.102, Fig 5.3-5.4)",
              "X|Long Exit: BarsSinceEntry(@,0,All,ThisTradeOnly) > 1 OR Price field set to: \"LoLevel(@,3)[-1]\" (p.103)",
              "X|Short Exit: BarsSinceEntry(@,0,All,ThisTradeOnly) > 1 OR Price field set to: \"HiLevel(@,3)[-1]\" (p.103) - \"forces an exit after the position has been held for more than one trading day\"",
              "X|Read: BarsSinceEntry carries no [-1], so it is the count at the bar of the order: exit at the open of the first bar with bars-since-entry > 1 (entry bar = 0, so the open of entry+2). Param hold."],
            "Book result: soybean futures only (Fig 5.4: % winners 40.62 -> 56.99, avg win/loss 1.88 -> 1.10). Not reproduced (no soybean data).", None),
        def!("rwtlc_ichi_x", "Ichimoku Tenkan/Kijun crossover", C8, "Long/Short", Live, false,
            &["F|Tenkan = (highest high + lowest low)/2 over 9 bars; Kijun = same over 26 bars (p.150)",
              "E|Long Entry: Imoku1(@,9)[-1] > Imoku2(@,26)[-1] (p.153)", "X|Long Exit: Imoku1(@,9)[-1] < Imoku2(@,26)[-1] (p.153)",
              "E|Short Entry: Imoku1(@,9)[-1] < Imoku2(@,26)[-1] (p.153)", "X|Short Exit: Imoku1(@,9)[-1] > Imoku2(@,26)[-1] (p.153)"],
            FUT, es("105", "33.33%", "-$10,200 total (ES, $50/pt)", "25 days", "ES row of Table 8.5, 2000-2009")),
        def!("rwtlc_ichi_cloud", "Ichimoku clouds crossover", C8, "Long/Short", Live, false,
            &["F|Senkou Span B = (HH + LL)/2 over 52 bars sent 26 ahead; Senkou Span A = (Tenkan + Kijun)/2 sent 26 ahead (p.150)",
              "E|Long Entry: Imoku1(@,9)[-1] > Imoku2(@,26)[-1] AND Close(@)[-1] > Imoku3(@,52)[-27] AND Close(@)[-1] > Imoku4(@,9,26,Sim,1)[-27] (p.154)",
              "X|Long Exit: Imoku1(@,9)[-1] < Imoku2(@,26)[-1] OR Close(@)[-1] < Imoku3(@,52)[-27] OR Close(@)[-1] < Imoku4(@,9,26,Sim,1)[-27] (p.154)",
              "E|Short Entry / Short Exit: the mirror (p.154)",
              "X|Read: [-27] = the span computed 26 bars before the signal bar, i.e. the cloud plotted under that bar. Code (level conditions) wins over the prose's \"crossovers to occur above the clouds\"."],
            FUT, es("106", "28.30%", "$1,302 total (ES, $50/pt)", "19 days", "ES row of Table 8.6, 2000-2009")),
        def!("rwtlc_rsix", "RSI Extremes with 200-day MA, $7,500 stop", C8, "Long/Short", Live, false,
            &["E|Long Entry: RSI(@,9)[-1] < 35 AND Close(@)[-1] > MA(@,Sim,200)[-1] (p.159)",
              "X|Long Exit: RSI(@,9)[-1] > 65 OR OpenPositionAverageEntryPrice(@,ThisTradeOnly) - Dollar2Price(@,7500) / OpenPositionSize(@,ThisTradeOnly) (p.159)",
              "E|Short Entry: RSI(@,9)[-1] > 65 AND Close(@)[-1] < MA(@,Sim,200)[-1] (p.159)",
              "X|Short Exit: RSI(@,9)[-1] < 35 OR the same $7,500 stop (p.159) - \"a fail-safe stop loss exit of $7,500 per contract\" (p.157)",
              "X|$7,500 on one ES contract ($50 per S&P point) = 150 index points (param pts)."],
            "SPX only (lane K74, decisions #196(2), #277): the book tested the CME E-mini S&P 500 (Fig 8.9 p.158), $50 per index point for the whole 2000-2009 test, so the $7,500 stop is exactly 150 points of the S&P 500 index; other instruments would need a conversion the book does not give. Results from 2014 (real SPX opens). Book: one-lot futures, equalized active daily continuation, 1/1/2000-12/31/2009, $10 round turn (Tables 8.2-8.9 note); shorting a cash index is hypothetical.", es("32", "81.25%", "$25,980 total (ES, $50/pt)", "31 days", "ES row of Table 8.8, 2000-2009")),
        def!("rwtlc_rsix_vol", "RSI Extremes with volume filter", C8, "Long/Short", Live, true,
            &["E|Long Entry: RSI(@,9)[-1] < 35 AND Close(@)[-1] > MA(@,Sim,200)[-1] AND Vol(@)[-2] > Vol(@)[-1] (p.159)",
              "E|Short Entry: RSI(@,9)[-1] > 65 AND Close(@)[-1] < MA(@,Sim,200)[-1] AND Vol(@)[-2] > Vol(@)[-1] (p.160)",
              "X|Exits as rwtlc_rsix: RSI(@,9)[-1] > 65 (long) / < 35 (short) OR the $7,500 stop (p.159-160)"],
            "Needs volume (NIFTY 50 cash index has none in the vault; SPX has). Book: futures with exchange volume.",
            es("20", "70%", "$10,100 total (ES, $50/pt)", "32 days", "ES row of Table 8.9, 2000-2009")),
        // ---- not testable
        def!("rwtlc_bb_rsi_ct", "Bollinger Band + RSI countertrend, $1,000 stop (Fig 2.10)", CD, "Long/Short",
            NotTestable("entry thresholds not stated: \"enters when both Bollinger Bands and a relative strength index signal extreme overbought or oversold levels\" gives no band width, RSI period or RSI levels (p.32-33); the chart (QQQ, 1,000 shares) is the only source"), false,
            &["E|\"a countertrend system that enters when both Bollinger Bands and a relative strength index signal extreme overbought or oversold levels\" (p.32)",
              "X|\"Exit occurs with profit if the market returns to the previous day's 20-day simple moving average or a stop loss order is triggered when the asset violates a $1,000 monetary stop loss level\" (p.33)"], "", None),
        def!("rwtlc_rsix_fx", "RSI Extremes, cash GBP/USD with $350 stop (Fig 2.1, 2.11, 3.1)", CD, "Long/Short",
            NotTestable("parameters of this version are not printed (only its $350 stop and results on spot GBP/USD, p.25-36, 54); the coded RSI Extremes is rwtlc_rsix"), false,
            &["E|\"RSI extremes trading system for cash foreign exchange British pound-U.S. dollar used a $350 stop loss\" (p.35)"], "", None),
        def!("rwtlc_regret_min", "Regret minimization: half off at 50% of 10-day ATR, rest to breakeven (Ch.6)", CD, "Long/Short",
            NotTestable("entries are buy/sell stops at \"classical technical horizontal support and resistance levels\" chosen by eye in a low-volatility ATR environment with no ATR threshold (p.107-112); the trailing stop is chosen \"based on our psychological temperament\""), false,
            &["F|low volatility \"as defined by its 10-day average true range\" - no threshold (p.107)", "E|buy stop / sell stop at horizontal resistance / support (p.107)",
              "X|\"significant unrealized profit level ... 50 percent of the market's 10-day average true range\": take 50% at the next open, stop on the rest to breakeven; trail with 1-, 3- or 5-day stop (p.107-108)"], "", None),
        def!("rwtlc_pyramid", "Pyramiding / staggered Fibonacci limit entries (Ch.6)", CD, "Long/Short",
            NotTestable("resistance levels, cycle lows / highs and add-on prices are chart judgement (wheat, T-note, IBM, natural gas examples p.116-123)"), false,
            &["E|buy stop at resistance, adds at higher prices with stops raised to prior entry (p.116-117)", "E|limit entries at 38.2/50/61.8% retracements of a cycle swing (p.120-122)"], "", None),
        def!("rwtlc_timeframe", "Timeframe confirmation / divergence (Ch.7)", CD, "Long/Short",
            NotTestable("intraday bars (2-, 5-, 30-, 60-minute) for the short-term versions; the daily crude-oil version places its stop \"below recent cycle lows according to the longer (weekly) timeframe\" - a judgement level (p.131-141)"), false,
            &["E|daily RSI(9) < 35 while weekly and monthly RSI(9) are bullish (p.139-141)", "X|stop below weekly cycle lows; profit at the high of the bar before the oversold bar (p.141)"], "", None),
        def!("rwtlc_classical", "Fibonacci, divergence and trendline models (Ch.8 nonmechanical)", CD, "Long/Short",
            NotTestable("cycle highs/lows, divergences and trendlines are drawn by eye; the book calls them nonmechanical models (p.162-170)"), false,
            &["E|sell at 38.2/50/61.8% retracement, stop above 61.8%, exit at prior cycle lows (p.163-164)", "E|RSI (and volume) divergence: sell next open, stop at the prior high, 50% at cycle lows, 1-day trailing stop (p.165-167)"], "", None),
        def!("rwtlc_orb_gap", "Opening range breakout, half off past the breakout bar", "Day trading", "Long/Short", Live, false,
            &["E|buy stop one tick above the 15-minute opening range high, stop one tick below its low (p.172)", "X|limit for half one tick beyond the breakout bar, previous-bar low trailing stop on the rest (p.172-173)"], ORB_NOTE, None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    let fam = match id {
        "rwtlc_adx_lowvol_bb" | "rwtlc_adx_hivol_ct" => ("rwtlc_vol", "Weissman · volatility-cycle models"),
        "rwtlc_rsi_trend3" | "rwtlc_rsi_trend1" | "rwtlc_rsi_trend10" | "rwtlc_rsi_trend_ext" | "rwtlc_rsi_trend3_time" => ("rwtlc_rsitrend", "Weissman · RSI Trend"),
        "rwtlc_ichi_x" | "rwtlc_ichi_cloud" => ("rwtlc_ichi", "Weissman · Ichimoku"),
        "rwtlc_rsix" | "rwtlc_rsix_vol" | "rwtlc_rsix_fx" | "rwtlc_bb_rsi_ct" => ("rwtlc_rsix", "Weissman · RSI Extremes (TLAC)"),
        _ => ("rwtlc_disc", "Weissman · discretionary models (TLAC)"),
    };
    Some((fam.0, fam.1, d.name))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let mut v = params_base(id)?;
    crate::intraday_ep6::add_param(id, &mut v); // EP6 (#243)
    Some(v)
}

fn params_base(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let rsi_t = |trail: f64| vec![p("rsi_n", "RSI period", 9., 2., 30., 1.), p("hi", "Long entry RSI above", 65., 50., 90., 1.),
        p("lo", "Short entry RSI below", 35., 10., 50., 1.), p("trail", "Trailing stop bars (LoLevel/HiLevel)", trail, 1., 30., 1.)];
    Some(match id {
        "rwtlc_orb_gap" => vec![p("gap", "1 = only days that open outside yesterday's range (Pring p.196)", 0., 0., 1., 1.)],
        "rwtlc_adx_lowvol_bb" => vec![p("bb_n", "Bollinger days", 20., 10., 50., 1.), p("k", "Standard deviations", 2., 1., 3., 0.25),
            p("adx_n", "ADX period", 10., 5., 30., 1.), p("adx_lt", "ADX below (2 bars back)", 20., 10., 40., 1.),
            p("trail", "Trailing stop bars", 3., 1., 20., 1.), p("adx_wilder", "ADX: 0 book average, 1 Wilder smoothing", 0., 0., 1., 1.)],
        "rwtlc_adx_hivol_ct" => vec![p("adx_n", "ADX period", 10., 5., 30., 1.), p("adx_gt", "ADX above", 50., 30., 70., 1.),
            p("rsi_n", "RSI period", 9., 2., 30., 1.), p("lo", "Long entry RSI below", 35., 10., 50., 1.), p("hi", "Short entry RSI above", 65., 50., 90., 1.),
            p("ma", "Profit target MA days", 20., 5., 50., 1.), p("adx_wilder", "ADX: 0 book average, 1 Wilder smoothing", 0., 0., 1., 1.)],
        "rwtlc_rsi_trend3" => rsi_t(3.),
        "rwtlc_rsi_trend1" => rsi_t(1.),
        "rwtlc_rsi_trend10" => rsi_t(10.),
        "rwtlc_rsi_trend_ext" => { let mut v = rsi_t(10.); v.push(p("xl", "Long exit RSI above", 80., 60., 95., 1.)); v.push(p("xs", "Short exit RSI below", 20., 5., 40., 1.)); v }
        "rwtlc_rsi_trend3_time" => { let mut v = rsi_t(3.); v.push(p("hold", "Exit when bars since entry exceed", 1., 1., 10., 1.)); v }
        "rwtlc_ichi_x" => vec![p("tenkan", "Tenkan bars", 9., 3., 20., 1.), p("kijun", "Kijun bars", 26., 10., 60., 1.)],
        "rwtlc_ichi_cloud" => vec![p("tenkan", "Tenkan bars", 9., 3., 20., 1.), p("kijun", "Kijun bars", 26., 10., 60., 1.),
            p("senkou", "Senkou B bars", 52., 26., 104., 1.), p("shift", "Cloud displacement bars", 26., 10., 52., 1.)],
        "rwtlc_rsix" | "rwtlc_rsix_vol" => vec![p("rsi_n", "RSI period", 9., 2., 30., 1.), p("lo", "Long entry RSI below", 35., 10., 50., 1.),
            p("hi", "Short entry RSI above / long exit", 65., 50., 90., 1.), p("ma", "Trend MA days", 200., 50., 300., 10.),
            p("pts", "Fail-safe stop, index points ($7,500 / $50 ES)", 150., 10., 500., 10.)],
        _ => return None,
    })
}

/// pp.172-173 on 1-minute bars: stop entry a tick beyond the first 15-minute bar, half on a limit a tick beyond the breakout bar, half
/// on a previous-bar trail; prices are signed by direction so one set of comparisons serves long and short.
fn orb(x: &Ctx, from: usize, to: usize, gap_only: bool) -> Vec<Trade> {
    use crate::intraday_ep::Fill;
    const TICK: f64 = 0.01;
    let mut out = Vec::new();
    for i in from..=to {
        // Pring p.196 option: only days that open outside yesterday's range
        if gap_only && !(i > 0 && (x.o[i] > x.h[i - 1] || x.o[i] < x.l[i - 1])) { continue; }
        let Some((open, _, m, v)) = crate::intraday_ep::day_bars(x, i, 15) else { continue };
        if v.len() < 2 || m[v[0].a].m >= open + 15 { continue; }
        let hi_of = |k: usize| m[v[k].a..v[k].b].iter().map(|z| z.h).fold(f64::MIN, f64::max);
        let lo_of = |k: usize| m[v[k].a..v[k].b].iter().map(|z| z.l).fold(f64::MAX, f64::min);
        let (buy, sell) = (hi_of(0) + TICK, lo_of(0) - TICK);
        // (direction, fill price, breakout bar, fill minute)
        let mut pos: Option<(f64, f64, usize, u16, Fill)> = None;
        let mut half: [Option<(f64, u16, Fill, &str)>; 2] = [None, None];
        for k in 1..v.len() {
            for z in &m[v[k].a..v[k].b] {
                if pos.is_none() {
                    let (up, dn) = (z.h >= buy - 1e-9, z.l <= sell + 1e-9);
                    if !up && !dn { continue; }
                    let d = if up && dn { if z.o >= buy { 1.0 } else if z.o <= sell { -1.0 } else if buy - z.o <= z.o - sell { 1.0 } else { -1.0 } } else if up { 1.0 } else { -1.0 };
                    let px = if d > 0.0 { z.o.max(buy) } else { z.o.min(sell) };
                    pos = Some((d, px, k, z.m, Fill::level(z, px)));
                    if px != z.o { continue; } // R4 #914: filled at the open (a gap): the stop is live in this minute
                }
                let Some((d, _, k0, _, _)) = pos else { continue };
                let (o, hi, lo) = if d > 0.0 { (z.o, z.h, z.l) } else { (-z.o, -z.l, -z.h) };
                let stop = if d > 0.0 { sell } else { -buy };
                if half[1].is_none() {
                    let trail = if k > k0 { stop.max(if d > 0.0 { lo_of(k - 1) } else { -hi_of(k - 1) }) } else { stop };
                    if lo <= trail + 1e-9 { let px = d * o.min(trail); half[1] = Some((px, z.m, Fill::level(z, px), "trail")); }
                }
                if half[0].is_none() {
                    let target = (k > k0).then(|| if d > 0.0 { hi_of(k0) + TICK } else { -(lo_of(k0) - TICK) });
                    let at = match target {
                        Some(t) if o >= t => Some((d * o, "target")),
                        _ if lo <= stop + 1e-9 => Some((d * o.min(stop), "stop")),
                        Some(t) if hi >= t - 1e-9 => Some((d * t, "target")),
                        _ => None,
                    };
                    if let Some((px, why)) = at { half[0] = Some((px, z.m, Fill::level(z, px), why)); }
                }
            }
            if half.iter().all(|h| h.is_some()) { break; }
        }
        let Some((d, px, _, em, eh)) = pos else { continue };
        let z = &m[v[v.len() - 1].b - 1];
        let [a, b] = half.map(|h| h.unwrap_or((z.c, z.m, Fill::Close, "close")));
        let last = if b.1 >= a.1 { (b.1, b.2) } else { (a.1, a.2) };
        let t = crate::intraday::day_trade(d, i, px, i, (a.0 + b.0) / 2.0, &format!("half {}, half {}", a.3, b.3), "limit", false);
        out.push(crate::intraday::filled(&x.r[i].ticker, t, (em, eh), last));
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("rwtlc_") { return None; }
    if id == "rwtlc_orb_gap" { return (p.keys().all(|k| k == "gap") && from <= to && to < x.r.len()).then(|| orb(x, from, to, p.get("gap").is_some_and(|v| *v >= 0.5))); }
    let schema = params(id)?;
    if from >= to || to >= x.r.len() { return Some(vec![]); }
    let Some((from, to)) = crate::intraday_ep6::window(id, x, from, to, p) else { return Some(vec![]) }; // EP6 #243 (c)
    let on = crate::intraday_ep6::on(id, p); // EP6 (#243, lane K62)
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let c = &x.c;
    let trail = |n: usize| move |t: usize, q: &Pos| {
        if t < n { return (None, None); }
        (Some(if q.dir > 0.0 { lo_n(x, t - 1, n) } else { hi_n(x, t - 1, n) }), None)
    };
    Some(match id {
        "rwtlc_adx_lowvol_bb" => {
            let (n, k, lt) = (u("bb_n"), g("k"), g("adx_lt"));
            let (m, s, a) = (sma(c, n), sd(c, n), adx(x, u("adx_n"), g("adx_wilder") >= 0.5));
            sim(x, from, to, &|i| {
                if i < 1 || !(a[i - 1] < lt) { return 0; }
                if c[i] > m[i] + k * s[i] { 1 } else if c[i] < m[i] - k * s[i] { -1 } else { 0 }
            }, &no_cx, &trail(u("trail")))
        }
        "rwtlc_adx_hivol_ct" => {
            let (a, r, m) = (adx(x, u("adx_n"), g("adx_wilder") >= 0.5), rsi(c, u("rsi_n")), sma(c, u("ma")));
            let (gt, lo, hi) = (g("adx_gt"), g("lo"), g("hi"));
            sim_ep6(x, from, to, &|i| {
                if i < 1 || !(a[i] > gt) { return 0; }
                if x.h[i] > x.h[i - 1] && r[i] < lo { 1 } else if x.l[i] < x.l[i - 1] && r[i] > hi { -1 } else { 0 }
            }, &no_cx, &|t, q| (Some(if q.dir > 0.0 { x.l[t - 1] } else { x.h[t - 1] }), Some(m[t - 1])), on)
        }
        "rwtlc_rsi_trend3" | "rwtlc_rsi_trend1" | "rwtlc_rsi_trend10" | "rwtlc_rsi_trend_ext" | "rwtlc_rsi_trend3_time" => {
            let r = rsi(c, u("rsi_n"));
            let (hi, lo) = (g("hi"), g("lo"));
            let ent = |i: usize| if r[i] > hi { 1 } else if r[i] < lo { -1 } else { 0 };
            match id {
                "rwtlc_rsi_trend_ext" => {
                    let (xl, xs) = (g("xl"), g("xs"));
                    sim(x, from, to, &ent, &|t, q| {
                        let s = t - 1;
                        if (q.dir > 0.0 && r[s] > xl) || (q.dir < 0.0 && r[s] < xs) { Some("RSI extreme reading exit") } else { None }
                    }, &trail(u("trail")))
                }
                "rwtlc_rsi_trend3_time" => {
                    let hold = u("hold");
                    sim(x, from, to, &ent, &|t, q| if t - q.ei > hold { Some("time exit (bars since entry)") } else { None }, &trail(u("trail")))
                }
                _ => sim(x, from, to, &ent, &no_cx, &trail(u("trail"))),
            }
        }
        "rwtlc_ichi_x" => {
            let (tk, kj) = (mid(x, u("tenkan")), mid(x, u("kijun")));
            sim(x, from, to, &|i| if tk[i] > kj[i] { 1 } else if tk[i] < kj[i] { -1 } else { 0 }, &|t, q| {
                let s = t - 1;
                if (q.dir > 0.0 && tk[s] < kj[s]) || (q.dir < 0.0 && tk[s] > kj[s]) { Some("Tenkan/Kijun cross back") } else { None }
            }, &|_, _| (None, None))
        }
        "rwtlc_ichi_cloud" => {
            let (tk, kj, sb) = (mid(x, u("tenkan")), mid(x, u("kijun")), mid(x, u("senkou")));
            let sh = u("shift");
            let sa: Vec<f64> = tk.iter().zip(&kj).map(|(a, b)| (a + b) / 2.0).collect();
            // cloud under signal bar s = spans computed at s - shift (CQG [-27] with signals on [-1])
            let above = |s: usize| s >= sh && c[s] > sb[s - sh] && c[s] > sa[s - sh];
            let below = |s: usize| s >= sh && c[s] < sb[s - sh] && c[s] < sa[s - sh];
            sim(x, from, to, &|i| if tk[i] > kj[i] && above(i) { 1 } else if tk[i] < kj[i] && below(i) { -1 } else { 0 }, &|t, q| {
                let s = t - 1;
                if s < sh { return None; }
                let out = if q.dir > 0.0 { tk[s] < kj[s] || c[s] < sb[s - sh] || c[s] < sa[s - sh] }
                          else { tk[s] > kj[s] || c[s] > sb[s - sh] || c[s] > sa[s - sh] };
                if out { Some("crossover or cloud condition lost") } else { None }
            }, &|_, _| (None, None))
        }
        "rwtlc_rsix" | "rwtlc_rsix_vol" => {
            let (r, m) = (rsi(c, u("rsi_n")), sma(c, u("ma")));
            let (lo, hi, pts) = (g("lo"), g("hi"), g("pts"));
            let vf = id == "rwtlc_rsix_vol";
            let vol = |i: usize| x.r[i].volume.unwrap_or(f64::NAN);
            sim(x, from, to, &|i| {
                if vf && !(i >= 1 && vol(i - 1) > vol(i)) { return 0; }
                if r[i] < lo && c[i] > m[i] { 1 } else if r[i] > hi && c[i] < m[i] { -1 } else { 0 }
            }, &|t, q| {
                let s = t - 1;
                if (q.dir > 0.0 && r[s] > hi) || (q.dir < 0.0 && r[s] < lo) { Some("RSI exit level") } else { None }
            }, &|_, q| (Some(q.epx - q.dir * pts), None))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn ctx_rows(close: &[f64]) -> Vec<Row> {
        close.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i % 28 + 1),
            open: c, high: c + 1.0, low: c - 1.0, close: c, volume: Some(1.0) }).collect()
    }
    #[test]
    fn rsi_trend3_enters_next_open_and_stops_at_prior_three_bar_low() {
        // 30 rising closes push RSI(9) to 100 (> 65): long at the open after the first signal bar.
        let mut c: Vec<f64> = (0..30).map(|i| 100.0 + i as f64).collect();
        c.extend([110.0, 109.0]); // sharp drop: bar 30 opens/lows below the prior three-bar low
        let rows = ctx_rows(&c);
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run("rwtlc_rsi_trend3", &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        let first = &t[0];
        assert_eq!(first.dir, 1.0);
        assert_eq!(first.legs[0].px, x.o[first.legs[0].i]);
        // bar 30 opens at 110 <= lowest low of bars 27..29 (126) -> gap stop at the open
        assert_eq!(first.exit_i, 30);
        assert_eq!(first.exit_px, 110.0);
        assert!(first.reason.starts_with("stop"));
    }
}

// Lane K74 (11 Nov 2026, R4 #277 / #196(2)): RSI Extremes with the $7,500 E-mini stop, SPX only through the gate list.
pub const ADMISSION_SPX: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && SPX_PTS.contains(&def.id),
    label: "Richard Weissman tested RSI Extremes on the CME E-mini S&P 500 (2000-2009, $50 per index point throughout) with a fail-safe stop of $7,500 per contract = 150 index points. It runs on the S&P 500 index (SPX) only, the 150 points literal, from 2014 (real opens), as a declared application of the futures rule to the cash index. Other instruments would need a conversion the book does not give.",
    basis: "Richard L. Weissman: Trade Like a Casino (Wiley 2011) p.157-159 (RSI Extremes prose and CQG code, the $7,500 fail-safe stop), Fig 8.9 p.158 (CME Group E-mini S&P 500, $10 round turn), Table 8.8 ES row; decisions #196(2), #263, #277; independent check authors/titles-1030/K74w (k74_spx.py, from the K61 Weissman reference rw_ref.py).",
};
