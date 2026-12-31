//! Daryl Guppy / guppytraders.com, "Metastock Formula Index" (collection of reader, Equis and
//! TASC Trader's Tips formulas, guppymsformulas.pdf, 15 Apr 2002, 352 pp.; older 2001 edition
//! "DBZ_Guppy Formulas Meta.pdf" is a subset). Only the complete MetaStock system tests with fixed
//! parameters (entry AND exit given in code) are Live. Formulas are coded literally; the MetaStock
//! System Tester defaults (trade price = close, trade delay = 0) apply unless the formula says otherwise.
//! Source, page refs and independent checks: library/dgmf/.
use crate::connors::{true_range, wilder, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dgmf";
/// Admitted ids (authors/guppyf/laneb/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["dgmf_rsi9_divergence", "dgmf_ipi" /* lane PG: NYSE Composite from Norgate */, "dgmf_21d_rev_di", "dgmf_katz_cyclical", "dgmf_roc_ma", "dgmf_stoch_ma", "dgmf_bb7", "dgmf_brow_dmi", "dgmf_cci_spike", "dgmf_ccifp", "dgmf_disp_ema", "dgmf_ema_5_21", "dgmf_evans_ema", "dgmf_fosc_alt", "dgmf_fosc_sys", "dgmf_gapup_5d", "dgmf_gap1", "dgmf_gap2", "dgmf_gap3", "dgmf_karnish_bbh", "dgmf_maas_rsi5", "dgmf_stoch_cross", "dgmf_tezel_ma", "dgmf_tezel_reg", "dgmf_triple_ma", "dgmf_williams_exp", "dgmf_vbo_taylor" /* intraday wave 2b: daily bars decide every trade */,
    // #1057 batches A-D (K2): exact matches with authors/k2-1057/ref_abc.py, ref_d.py only
    "dgmf_mcclellan_sum", "dgmf_barnes_accel", "dgmf_barnes_forecast", "dgmf_bdpl", "dgmf_greening02", "dgmf_widner_sr", "dgmf_greening03", "dgmf_greening05", "dgmf_r2slope", "dgmf_tsf_osc", "dgmf_bianchi", "dgmf_gap_trade", "dgmf_simplex", "dgmf_mick_breakout", "dgmf_buy_trigger", "dgmf_engulf_bear3", "dgmf_stochpvt", "dgmf_bb_hook", "dgmf_ezy_osc_weekly", "dgmf_ergodic_trend", "dgmf_j2l", "dgmf_dblstoch", "dgmf_dz_willr", "dgmf_kst_below0", "dgmf_mma_six", "dgmf_dyn_zones", "dgmf_ma200_pct", "dgmf_bandini", "dgmf_macd_sar", "dgmf_hunt25", "dgmf_rsi30_ema", "dgmf_high60_trail", "dgmf_engulf_roc", "dgmf_debry_week", "dgmf_greening01", "dgmf_consol80", "dgmf_bullfear_dx", "dgmf_zz_double", "dgmf_trix_weekly", "dgmf_rsi3070_wave", "dgmf_rsi3up", "dgmf_ma200_2vol", "dgmf_dsema", "dgmf_barnes_ma", "dgmf_adx_stoch", "dgmf_pfe_macd", "dgmf_hammer2", "dgmf_hammer_cci", "dgmf_greening04", "dgmf_greening_pv", "dgmf_dual_bwave", "dgmf_move20vol", "dgmf_confidence", "dgmf_pv_breakout", "dgmf_swing_expert", "dgmf_tosc", ];
// dgmf_boomers_watch stays off REVIEWED: listed there, its fixed-$ withhold would not refuse it.
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }
const NAN: f64 = f64::NAN;

// ------------------------------------------------------------------ MetaStock-style indicators
fn fin(v: f64) -> bool { v.is_finite() }
/// Mov(x,n,E): alpha 2/(n+1), seeded with the simple mean of the first n consecutive valid values.
pub(crate) fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![NAN; v.len()];
    let a = 2.0 / (n as f64 + 1.0);
    let (mut run, mut prev) = (0usize, NAN);
    for i in 0..v.len() {
        if !fin(v[i]) { if !fin(prev) { run = 0; } continue; }
        if !fin(prev) {
            run += 1;
            if run == n { prev = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; out[i] = prev; }
            continue;
        }
        prev += a * (v[i] - prev);
        out[i] = prev;
    }
    out
}
fn window<F: Fn(&[f64]) -> f64>(v: &[f64], n: usize, f: F) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 < n { NAN } else { let w = &v[i + 1 - n..=i]; if w.iter().all(|x| fin(*x)) { f(w) } else { NAN } }).collect()
}
/// Mov(x,n,W): linearly weighted, newest weight n.
fn wma(v: &[f64], n: usize) -> Vec<f64> {
    let den = (n * (n + 1) / 2) as f64;
    window(v, n, |w| w.iter().enumerate().map(|(k, x)| (k + 1) as f64 * x).sum::<f64>() / den)
}
/// Std(x,n): population standard deviation (MetaStock / Bollinger convention).
fn sd(v: &[f64], n: usize) -> Vec<f64> {
    window(v, n, |w| { let m = w.iter().sum::<f64>() / n as f64; (w.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n as f64).sqrt() })
}
/// Mov(x,n,S) as an exact window mean (no running sum, so equality tests such as C<=Mov(C,5,S) are not
/// flipped by accumulated rounding).
fn sma(v: &[f64], n: usize) -> Vec<f64> { window(v, n, |w| w.iter().sum::<f64>() / n as f64) }
fn hhv(v: &[f64], n: usize) -> Vec<f64> { window(v, n, |w| w.iter().copied().fold(f64::MIN, f64::max)) }
fn llv(v: &[f64], n: usize) -> Vec<f64> { window(v, n, |w| w.iter().copied().fold(f64::MAX, f64::min)) }
fn sum(v: &[f64], n: usize) -> Vec<f64> { window(v, n, |w| w.iter().sum()) }
/// Ref(x,-k)
fn back(v: &[f64], k: usize) -> Vec<f64> { (0..v.len()).map(|i| if i >= k { v[i - k] } else { NAN }).collect() }
fn zip(a: &[f64], b: &[f64], f: impl Fn(f64, f64) -> f64) -> Vec<f64> { a.iter().zip(b).map(|(x, y)| f(*x, *y)).collect() }
/// Cross(a,b): a above b today, a at or below b yesterday.
fn cross(a: &[f64], b: &[f64], i: usize) -> bool {
    i >= 1 && fin(a[i]) && fin(b[i]) && fin(a[i - 1]) && fin(b[i - 1]) && a[i] > b[i] && a[i - 1] <= b[i - 1]
}
fn konst(v: f64, n: usize) -> Vec<f64> { vec![v; n] }
/// Linear regression over the last n bars with x = 1..n: (value at x=n, slope, standard error, correlation with x).
pub(crate) fn linreg(v: &[f64], n: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let len = v.len();
    let (mut val, mut slope, mut ste, mut cor) = (vec![NAN; len], vec![NAN; len], vec![NAN; len], vec![NAN; len]);
    let nf = n as f64;
    let sx = nf * (nf + 1.) / 2.;
    let sxx = nf * (nf + 1.) * (2. * nf + 1.) / 6.;
    for i in n.saturating_sub(1)..len {
        if i + 1 < n { continue; }
        let w = &v[i + 1 - n..=i];
        if !w.iter().all(|x| fin(*x)) { continue; }
        let sy: f64 = w.iter().sum();
        let sxy: f64 = w.iter().enumerate().map(|(k, y)| (k + 1) as f64 * y).sum();
        let syy: f64 = w.iter().map(|y| y * y).sum();
        let b = (nf * sxy - sx * sy) / (nf * sxx - sx * sx);
        let a = (sy - b * sx) / nf;
        val[i] = a + b * nf;
        slope[i] = b;
        let sse: f64 = w.iter().enumerate().map(|(k, y)| { let e = y - (a + b * (k + 1) as f64); e * e }).sum();
        if n > 2 { ste[i] = (sse / (nf - 2.)).sqrt(); }
        let vy = nf * syy - sy * sy;
        let vx = nf * sxx - sx * sx;
        cor[i] = if vy > 0. { (nf * sxy - sx * sy) / (vx * vy).sqrt() } else { NAN };
    }
    (val, slope, ste, cor)
}
/// ForecastOsc(C,n) = 100*(C - Ref(TSF(C,n),-1))/C, TSF = regression value + slope (the formula given in
/// "TSF Optimised Trading System" of the same collection).
pub(crate) fn forecast_osc(c: &[f64], n: usize) -> Vec<f64> {
    let (v, s, _, _) = linreg(c, n);
    let tsf = zip(&v, &s, |a, b| a + b);
    let t1 = back(&tsf, 1);
    zip(c, &t1, |c, t| 100. * (c - t) / c)
}
/// Wilder +DI, -DI, ADX (MetaStock PDI/MDI/ADX).
fn dmi(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let r = x.r; let len = r.len();
    let (mut pdm, mut mdm, mut tr) = (vec![NAN; len], vec![NAN; len], vec![NAN; len]);
    let trs = true_range(r);
    for i in 1..len {
        let up = r[i].high - r[i - 1].high; let dn = r[i - 1].low - r[i].low;
        pdm[i] = if crate::connors::dm_gt(up, dn, r[i].high) && up > 0. { up } else { 0. };
        mdm[i] = if crate::connors::dm_gt(dn, up, r[i].high) && dn > 0. { dn } else { 0. };
        tr[i] = trs[i];
    }
    let (sp, sm, st) = (wilder(&pdm, n), wilder(&mdm, n), wilder(&tr, n));
    let (mut pdi, mut mdi, mut dx) = (vec![NAN; len], vec![NAN; len], vec![NAN; len]);
    for i in 0..len {
        if st[i] > 0. {
            pdi[i] = 100. * sp[i] / st[i]; mdi[i] = 100. * sm[i] / st[i];
            dx[i] = if pdi[i] + mdi[i] > 0. { 100. * (pdi[i] - mdi[i]).abs() / (pdi[i] + mdi[i]) } else { 0. };
        }
    }
    let adx = wilder(&dx, n);
    (pdi, mdi, adx)
}
/// CCI(n) on the typical price with the mean absolute deviation.
fn cci(x: &Ctx, n: usize) -> Vec<f64> {
    let tp: Vec<f64> = (0..x.c.len()).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.).collect();
    (0..tp.len()).map(|i| {
        if i + 1 < n { return NAN; }
        let w = &tp[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        let md = w.iter().map(|v| (v - m).abs()).sum::<f64>() / n as f64;
        if md > 0. { (tp[i] - m) / (0.015 * md) } else { NAN }
    }).collect()
}
/// Stoch(k, slowing) = 100*Sum(C-LLV(L,k),s)/Sum(HHV(H,k)-LLV(L,k),s).
fn stoch(x: &Ctx, k: usize, s: usize) -> Vec<f64> {
    let (hh, ll) = (hhv(&x.h, k), llv(&x.l, k));
    let num = zip(&x.c, &ll, |c, l| c - l);
    let den = zip(&hh, &ll, |h, l| h - l);
    let (sn, sd_) = (sum(&num, s), sum(&den, s));
    zip(&sn, &sd_, |a, b| if b > 0. { 100. * a / b } else { NAN })
}
fn rsi(c: &[f64], n: usize) -> Vec<f64> { crate::connors::rsi(c, n) }
fn roc_pct(v: &[f64], n: usize) -> Vec<f64> { let b = back(v, n); zip(v, &b, |a, b| 100. * (a / b - 1.)) }

// ------------------------------------------------------------------ catalogue
struct S { id: &'static str, name: &'static str, group: &'static str, dir: &'static str, status: Status, vol: bool, rules: &'static [&'static str], notes: &'static str }

const MS: &str = " MetaStock System Tester defaults (trade price = close, trade delay = 0) unless the formula states otherwise; one position at a time; MetaStock System Tester reverses on an opposite entry (7.2 manual, Order of Evaluation; Pro 8.0 p.332 Portfolio Bias Single): an opposite Enter closes the open position and opens the other side at the same fill, checked before the close rule (p.reverse = 0 = the earlier reading: the opposite Enter is ignored while a position is open); after an exit no same-direction re-entry on that bar; final position left open and marked to the last close. Indices replace the stocks/futures of the source.";

fn defs() -> Vec<S> {
    use Status::*;
    vec![
        S { id: "dgmf_swing_expert", name: "Swing expert: rally day after an inside or outside day", group: "Formula 20", dir: "Long", status: Live, vol: false,
            rules: &["E|signal: today a rally day and yesterday an inside or outside day, each measured against the previous rally or reaction day (p.241-242); buy stop just above the signal bar, next bar only", "X|[our choice] stop under the signal bar's low; out at the close of the third session after entry", "F|[our choice] 'just above' = 0.01; the stop also applies on the entry bar"],
            notes: "guppymsformulas.pdf p. 241-242 (Steve Denk; definitions from Ken Hunt's answer). RallyWithVol OR Rally is the rally test alone." },
        S { id: "dgmf_mcclellan_sum", name: "McClellan Summation Index rules (NYSE breadth)", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|buy when the summation index (running total of EMA19 - EMA39 of advances minus declines) falls below -1300; entry = 2: buy when it crosses above +1900 having risen more than 3600 points from its low (p.164-165)", "X|[our choice] exit at the first cross above +1600 (the printed top needs a divergence, not defined); entry = 2 exits when it falls back below +1600", "F|[our choice] the total starts at the first day of the breadth history; the low is the lowest value since the last +1900 cross"],
            notes: "guppymsformulas.pdf p. 163-165. The levels depend on where the running total starts." },
        S { id: "dgmf_barnes_accel", name: "Barnes acceleration state", group: "Formula 9", dir: "Long/Short", status: Live, vol: false,
            rules: &["X|the position closes when the state ends (hold = 1: only at the opposite state)", "E|long while the 20-day EMA of the daily change of a is above 0.0001, short while below -0.0001, flat between (p.166)", "F|[our choice] a = EMA of the 1-day return over 10 days (length not printed)"],
            notes: "guppymsformulas.pdf p. 166." },
        S { id: "dgmf_barnes_forecast", name: "Barnes adaptive forecast state", group: "Formula 9", dir: "Long/Short", status: Live, vol: false,
            rules: &["X|the position closes when the state ends (hold = 1: only at the opposite state)", "E|long while EMA(close) minus its value the day before is above 0.05, short while below -0.05, flat between (p.166)", "F|[our choice] 10-day average; 0.05 taken in price units as printed (option: percent of price)"],
            notes: "guppymsformulas.pdf p. 166." },
        S { id: "dgmf_bdpl", name: "BDPL trend filter (Andy G.)", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|buy when the filter's 21-day change divided by its 21-day range is at or below -1 (p.152)", "X|sell when it is at or above 1", "F|[our reading] 'BUY -1 SELL 1'; SELL as an exit (option: also short)"],
            notes: "guppymsformulas.pdf p. 152." },
        S { id: "dgmf_greening01", name: "Jim Greening test 01: R-squared, Tema slope, Tema MFI(55), VMA(55)", group: "Formula 5", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long: R-squared(21) below 0.15 within 13 days, Tema slope(34) above opt1 and both it and Tema MFI(55) with a 5-day high equal to the 13-day high (p.284-285); short: the mirror below opt2, MFI below 50, VMA(55) making lows", "X|long: MFI below 50, slope below opt1, both making lows; short: VMA(55) making highs and MFI above 50", "F|[our choice] opt1 = -21, opt2 = -38 (middle of the printed ranges); VAR average read as VIDYA with CMO(9)"],
            notes: "guppymsformulas.pdf p. 283-286." },
        S { id: "dgmf_greening02", name: "Jim Greening test 02: Tema binary wave composite, QStick and Demand Index", group: "Formula 19", dir: "Long/Short", status: Live, vol: true,
            rules: &["F|binary wave of Tema(DI,21), Tema(10000*slope34/C,34), Tema(CCI(21),21), Tema(ROC21,21), Tema(MFI(21),21)-50, Tema(CMO(21),21) and a VAR-average test; sum times an R-squared(21) amplifier, Tema 21 (pdf 198-199)", "E|long: the wave crossed above its 8-day average within 21 days, Tema(Qstick 34) 5-day high = 13-day high, VAR(H,21) above VAR(H,55); short: the wave crossed below -opt2 within 8 days, Tema Qstick below -0.1, close below yesterday's low, VAR(L,21) below VAR(L,55) (pdf 200)", "X|long: wave below -opt1, Tema Qstick below 0, VAR(L,21) 5-day low = 13-day low; short: wave above 0 and Tema Qstick above 0.08 (pdf 200-201)", "F|[our choice] opt1 = opt2 = 8, the middle of the printed 3-13; DI() is Murphy's printed Demand Index (Technical Analysis of the Financial Markets, pdf 527) times 100, as printed: when P is below 1 (small moves) its sign runs against the price move; VAR average read as VIDYA with CMO(9)"],
            notes: "K.A.L.O.S.Z Archive of MetaStock Formulas, pdf 198-201 (Jim Greening)." },
        S { id: "dgmf_greening03", name: "Jim Greening test 03: Tema PDI-MDI with ADX", group: "Formula 19", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long: Tema(PDI13 - MDI13) crossed above opt1 within 13 days, MDI - ADX between -2 and 4, ADX 8 to 21; short: crossed below opt2 within 8 days with ADX above 34 (p.290-292)", "X|long: below opt1, MDI above 21, VMA(55) of lows making lows; short: above 13", "F|[our choice] opt1 = -3, opt2 = -13; VAR average read as VIDYA with CMO(9)"],
            notes: "guppymsformulas.pdf p. 290-292." },
        S { id: "dgmf_greening04", name: "Jim Greening test 04: Tema price/volume binary wave with Tema StochRSI(21)", group: "Formula 7", dir: "Long/Short", status: Live, vol: true,
            rules: &["E|long: wave crosses opt1 with StochRSI above 0, or StochRSI crosses 0 with wave above 0; short: wave below opt2 and StochRSI below 0.1 x opt2 (p.295-297)", "X|long: wave below -opt1 and StochRSI below 0; short: both above 0", "F|[our choice] opt1 = 0, opt2 = -5, Tema period 21 (printed default)"],
            notes: "guppymsformulas.pdf p. 292-297." },
        S { id: "dgmf_greening_pv", name: "Jim Greening Tema price/volume binary wave, zero cross", group: "Formula 7", dir: "Long/Short", status: Live, vol: true,
            rules: &["E|long when the wave crosses above 0, short when it crosses below 0 (p.295)", "X|[our choice] the opposite cross reverses"],
            notes: "guppymsformulas.pdf p. 293-295." },
        S { id: "dgmf_greening05", name: "Jim Greening test 05: Tema StochRSI 13 and 55", group: "Formula 19", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long: StochRSI13 crossed opt1 within 21 days with StochRSI55 below 0 and VMA(21) up over 8 days, or StochRSI55 crossed opt1 within 13 days with StochRSI13 above 0; short: StochRSI55 crossed below opt2 within 13 days and VMA(21) down (p.298-300)", "X|no close rule printed: the opposite entry reverses", "F|[our choice] opt1 = opt2 = -0.1; VAR average read as VIDYA with CMO(9)"],
            notes: "guppymsformulas.pdf p. 297-300." },
        S { id: "dgmf_r2slope", name: "Jim Greening R-squared / regression slope tests (p.87-90)", group: "Formula 5", dir: "Long/Short", status: Live, vol: false,
            rules: &["X|each test has its own close rule (test 02: long closes on slope below 0, CMO below 0 and a 5-day low close; short on slope above -0.1, CMO above 0 and a 5-day high close)", "E|R-squared(21) below 0.15 recently and LinRegSlope(34) past opt with confirmation (test 01 MFI + TSF, 02 CMO, 03 QStick, 04 CCI + TSF)", "F|[our choice] test 02 shown first; opt1 = 0, opt2 = -0.1 (price units)"],
            notes: "guppymsformulas.pdf p. 87-90." },
        S { id: "dgmf_tosc", name: "RMTA oscillator system test", group: "Formula 2", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|buy when TOSC = RMTA - EMA(21) crosses above -3, sell short when it crosses below 3 (p.54)", "X|no close rule: the opposite entry reverses", "F|3 points is printed in the code; it does not scale with price"],
            notes: "guppymsformulas.pdf p. 54." },
        S { id: "dgmf_tsf_osc", name: "TSF oscillator system (Steve Karnish)", group: "Formula 8", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long when the percent gap of close over yesterday's TSF falls below opt1, short when it rises above opt2 (p.132-133)", "X|long ends on a rise above opt2, short on a fall below opt1", "F|[our choice] opt1 = -1, opt2 = 1, opt3 = 5 (middle of the printed ranges)"],
            notes: "guppymsformulas.pdf p. 132-133." },
        S { id: "dgmf_bianchi", name: "Bianchi mid-price EMA cross with momentum (Ton Maas)", group: "Formula 11", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long when EMA(Mid, opt1) crosses above EMA(Mid, opt2) while the EMA of momentum is rising; short on the cross down, momentum also rising (p.192)", "X|the opposite entry reverses", "F|[our choice] opt1 = 12, opt2 = 13, opt3 = 10, opt4 = 24"],
            notes: "guppymsformulas.pdf p. 192." },
        S { id: "dgmf_dsema", name: "Double-smoothed EMA 4/8 median-price cross with stop entry (Rakesh Sahgal)", group: "Formula 20", dir: "Long/Short", status: Live, vol: true,
            rules: &["E|signal when EMA4(EMA4(median)) crosses EMA8(EMA8(median)) with volume at least 500,000 and ADX(14) above its 8-day EMA; buy stop at high + 0.05 (sell stop low - 0.05) for 3 days (p.312-314)", "X|[our choice] held until the opposite stop fills", "F|[our reading] 3-day order life from the trigger column"],
            notes: "guppymsformulas.pdf p. 312-314." },
        S { id: "dgmf_barnes_ma", name: "Barnes moving-average signal", group: "Formula 9", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|+1 when the close is more than a band above its EMA, -1 when more than a band below (p.166)", "X|position follows the state, flat at 0 (option: hold until the opposite state); [our choice] 10-day average, band 1 % of price (the page prints neither)"],
            notes: "guppymsformulas.pdf p. 166. Two choices: average length; band." },
        S { id: "dgmf_gap_trade", name: "Trade the 1 % opening gap back", group: "Formula 10 · Bob Anderton", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|gap up 1 % or more: short at the open; gap down 1 % or more: long at the open (p.180-181)", "X|the same day's close"],
            notes: "guppymsformulas.pdf p. 180-181. No open choice." },
        S { id: "dgmf_bullfear_dx", name: "Bull Fear / Bear Fear with DX", group: "Formula 11 · Mike Arnoldi", dir: "Long", status: Live, vol: false,
            rules: &["E|close crosses above the middle of the n-day range of highs, DX(10) above the level (p.196-197)", "X|close below the middle of the n-day range of lows", "F|[our choice] n = 20, DX level = 20 (both optimised on the page); flat, not reversed"],
            notes: "guppymsformulas.pdf p. 196-197. Three choices: n; DX level; flat." },
        S { id: "dgmf_adx_stoch", name: "ADX trend with a stochastic dip", group: "Formula 12", dir: "Long", status: Live, vol: false,
            rules: &["E|ADX(14) above 20, 15-day and 5-day averages above the 30-day, Stochastic(5,3) crosses below 30 (p.199-200)", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 199-200. One choice: the exit." },
        S { id: "dgmf_simplex", name: "SimpleX: weakness in a strong trend", group: "Formula 15", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long: three falling or flat closes with EMA(21) rising; short is the mirror (p.227-228)", "X|[our choice] the opposite signal reverses"],
            notes: "guppymsformulas.pdf p. 227-228. One choice: the exit." },
        S { id: "dgmf_mick_breakout", name: "Mick's breakout", group: "Formula 16", dir: "Long", status: Live, vol: false,
            rules: &["E|close above the four prior closes after three closes that did not rise above earlier ones (p.229)", "X|[our choice] 10 % trailing stop on closes (the page says only 'trailing stop')"],
            notes: "guppymsformulas.pdf p. 229-230. One choice: the trail." },
        S { id: "dgmf_confidence", name: "Excel Confidence %", group: "Formula 17", dir: "Long", status: Live, vol: true,
            rules: &["F|the printed stochastic of the 10-day average of C x 2.5 / sqrt(50 x V), 5-day range, 3-day sums (p.245)", "E|buy at 90 or higher", "X|sell at 10 or lower"],
            notes: "guppymsformulas.pdf p. 245. One choice: long only." },
        S { id: "dgmf_buy_trigger", name: "Buy trigger 5 % with 5 % target", group: "Formula 17", dir: "Long", status: Live, vol: false,
            rules: &["E|(EMA10 - EMA30) / EMA30 above 0.05 (p.270-271)", "X|close at or above the entry close x 1.05"],
            notes: "guppymsformulas.pdf p. 270-271. One choice: the printed example 0.05." },
        S { id: "dgmf_engulf_bear3", name: "Engulfing bear short for three days", group: "Formula 17", dir: "Short", status: Live, vol: false,
            rules: &["E|bearish engulfing bar (p.270)", "X|cover three bars later", "F|[our reading] textbook engulfing (MetaStock built-in)"],
            notes: "guppymsformulas.pdf p. 270. One choice: the engulfing definition." },
        S { id: "dgmf_ergodic_trend", name: "Ergodic cross with the slow TSI trend", group: "Formula 18 · William Blau", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|Ergodic = TSI(close,20,5), signal = its EMA(5); slow trend = TSI(close,64,64) (p.278-280)", "E|Ergodic crosses its signal line while the signal slopes with the trend", "X|the opposite cross", "F|[our choice] r = 20; the trend is the slope of the slow TSI"],
            notes: "guppymsformulas.pdf p. 278-282. Two choices: r; the trend measure." },
        S { id: "dgmf_j2l", name: "J2L: regression slope across a trigger line", group: "Formula 20 · Jean-Louis Lepreux", dir: "Long", status: Live, vol: false,
            rules: &["F|time series forecast minus linear regression, that is the regression slope (p.308)", "E|crosses above zero", "X|crosses below the trigger line", "F|[our choice] period 20, trigger 0 (printed ranges 5-100 and 0-0.05)"],
            notes: "guppymsformulas.pdf p. 308. Two choices: period; trigger." },
        S { id: "dgmf_rsi3up", name: "RSI up three days off a 14-day low", group: "Formula 20", dir: "Long", status: Live, vol: false,
            rules: &["E|RSI(14) up two days running, two days ago above its prior 14-day low, close two days ago under the prior 14-day lowest close (p.309, the printed formula; the page's prose says three days ago)", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 309. Two choices: the printed price line (not the alternative); the exit." },
        S { id: "dgmf_dblstoch", name: "Double stochastic turn", group: "Formula 21", dir: "Long", status: Live, vol: false,
            rules: &["F|10-day stochastic, 3-day EMA, stochastic of that over 10 days, 3-day EMA (p.318-319)", "E|below 40 and just turned up", "X|above 70 and just turned down (the printed sell signal)"],
            notes: "guppymsformulas.pdf p. 318-319. One choice: the sell signal as the exit." },
        S { id: "dgmf_dz_willr", name: "Dynamic Zone Williams %R(19)", group: "Formula 22", dir: "Long", status: Live, vol: false,
            rules: &["F|2-day average of Williams %R(19) + 50; zones = 20-bar average +/- 1.3185 standard deviations (p.327-328)", "E|crosses above the lower zone", "X|[our choice] crosses below the upper zone"],
            notes: "guppymsformulas.pdf p. 327-328. One choice: the exit." },
        S { id: "dgmf_zz_double", name: "Double top and double bottom (10 % Zig Zag)", group: "Formula 4 · Bulkowski", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|10 % Zig Zag on the close; a turn counts only from the bar that confirms it (p.76-77)", "E|long: last two troughs within 4 % of each other, at least 10 bars apart, close crosses above the last peak; short is the mirror for double tops", "X|[our choice] the opposite signal reverses"],
            notes: "guppymsformulas.pdf p. 76-77. Two choices: confirmation-bar Zig Zag (no look-ahead); the exit." },
        S { id: "dgmf_kst_below0", name: "Pring daily KST buy signal from below zero", group: "Formula 6", dir: "Long", status: Live, vol: false,
            rules: &["F|KST = 10-day average of ROC10 + 2 x of ROC15 + 3 x of ROC20 + 4 x 15-day average of ROC30; signal = 10-day average (p.91)", "E|KST above its average and below zero, and yesterday below its average", "X|[our choice] KST back under its average"],
            notes: "guppymsformulas.pdf p. 91. One choice: the exit." },
        S { id: "dgmf_debry_week", name: "DeBry weekday patterns", group: "Formula 7", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|Tuesday reverses Monday; after XXOO Thursday follows Wednesday; after XXXX and XOXXX Friday continues (p.118-119)", "F|X / O = the day's close-to-close direction, Monday to Friday of one week", "X|[our choice] held one day, close to close; [our reading] a same-direction signal the next day keeps the position (the page prints no holding rule)"],
            notes: "guppymsformulas.pdf p. 118-119. Three choices: direction by close change; one-day hold; a same-side signal the next day keeps the position." },
        S { id: "dgmf_engulf_roc", name: "Engulfing bar after a large 60-day move", group: "Formula 7", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|short: bearish engulfing, ROC(60) above 15 % and Stochastic(9,1) above 90, each within 5 bars; long: the mirror, below -15 % and below 10 (p.125)", "F|[our reading] the page heads the bearish-engulfing filter 'Bullish' and the mirror 'Bearish'; the sides follow the candle", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 125. Three choices: textbook engulfing; which side; the exit." },
        S { id: "dgmf_mma_six", name: "Guppy MMA: six averages turn net positive", group: "Formula 8 · 17", dir: "Long", status: Live, vol: false,
            rules: &["E|+1 / -1 for each of EMA 3/30, 5/35, 8/40, 10/45, 12/50, 15/60; the sum crosses above zero (p.129, 265-266)", "X|[our choice] the sum crosses below zero"],
            notes: "guppymsformulas.pdf p. 129, 265-266. One choice: the exit." },
        S { id: "dgmf_trix_weekly", name: "Weekly TRIX with time-series average (Joe Luisi)", group: "Formula 8", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|weekly bars: TRIX(3) and its 8-week time-series average (p.130)", "E|long +1: TRIX under its average, last week over, TRIX between 0 and 2; short -1: the mirror between -2 and 0; otherwise the previous state (as printed)", "X|the opposite state reverses; orders at the week's last close"],
            notes: "guppymsformulas.pdf p. 130. No open choice; the printed sides buy a cross down." },
        S { id: "dgmf_pfe_macd", name: "PFE, MACD 4/35/5, RSI and selling pressure", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|PFE crosses above -80, MACD(4,35) crosses above its 5-bar signal, RSI(9) up one day, selling pressure down one day (p.152)", "F|[our reading] all on the same bar; selling pressure = close - low (the book's own term, p.167)", "X|[our choice] PFE crosses below +80; long only"],
            notes: "guppymsformulas.pdf p. 152. Four choices: same bar; selling pressure; exit; long only." },
        S { id: "dgmf_dyn_zones", name: "Dynamic Zones on RSI(9)", group: "Formula 9 · Zamansky & Stendahl", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|zones = 70-bar average of RSI(9) +/- 1.3185 standard deviations (p.153)", "E|[our choice] long when RSI crosses back above the lower zone, short when it crosses back below the upper zone", "X|the opposite signal reverses"],
            notes: "guppymsformulas.pdf p. 153. Two choices: the trigger; the exit." },
        S { id: "dgmf_hammer2", name: "Two-day hammer", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|yesterday closed in the lowest 30 % of its range, today in the top 30 %; yesterday's true range above ATR(10), today's at least ATR(10) (p.154-155)", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 154-155. One choice: the exit." },
        S { id: "dgmf_hammer_cci", name: "Hammer / hanging man with CCI(11)", group: "Formula 9", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long: hammer and CCI(11) below -50; short: hanging man and CCI(11) above 50 (p.158-159)", "X|long: CCI falls back through 80 or through -80; short: CCI rises back through -80 or falls back through 80 (as printed)", "F|[our reading] hammer: lower shadow at least twice the body, upper shadow no longer than the body"],
            notes: "guppymsformulas.pdf p. 158-159. One choice: the hammer shape." },
        S { id: "dgmf_ma200_pct", name: "200-day average violated by 50 %", group: "Formula 14 · Moving Average Violated", dir: "Short", status: Live, vol: false,
            rules: &["E|\"200 dma violated by 50% enter short c>=(mov(c,200,s)*1.5)\" (p.29); 100 % is the other printed line", "X|[our choice] no exit printed: cover after 10 bars"],
            notes: "guppymsformulas.pdf p. 29. One choice: the exit." },
        S { id: "dgmf_bandini", name: "Trending Bandini", group: "Formula 2", dir: "Long", status: Live, vol: false,
            rules: &["E|ten chained 2-day averages ascending: Mov(C,2,S) > Mov(Mov(C,2,S),2,S) AND ... up to the tenth (p.49-50)", "X|[our choice] exit when the chain breaks"],
            notes: "guppymsformulas.pdf p. 49-50. One choice: the exit." },
        S { id: "dgmf_pv_breakout", name: "Price and volume breakout", group: "Formula 3", dir: "Long", status: Live, vol: true,
            rules: &["E|\"the price increased 5% and the volume is 50% above a 50- day moving average\": ROC(C,1)>=5 AND V>=1.5*Mov(V,50,E) (p.61)", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 61. One choice: the exit." },
        S { id: "dgmf_rsi3070_wave", name: "RSI(10) 30/70 cross binary wave", group: "Formula 3", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|formula 47: +1 when rsi(10) crosses above 30, -1 when it crosses below 70 (p.66)", "X|[our reading] +1 / -1 are positions: the opposite cross reverses"],
            notes: "guppymsformulas.pdf p. 65-66. One choice: the wave read as positions." },
        S { id: "dgmf_dual_bwave", name: "Dual oscillator B-wave", group: "Formula 3", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|Osc1 = mov(C,2,S)-mov(C,10,S); Osc2 = mov((H+L+C)/3,5,S)-mov((H+L+C)/3,20,S) (p.66)", "E|\"+1 buy, -1 sell\": Osc1 crosses above Osc2 buy, below sell (the printed if() bracket is broken; read as the two crosses)", "X|the opposite cross reverses"],
            notes: "guppymsformulas.pdf p. 65-66. One choice: the broken bracket." },
        S { id: "dgmf_macd_sar", name: "MACD with Parabolic SAR states", group: "Formula 3 · collection 59", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|formula 59: macd > trigger and sar(.02,.2) < C = +2 buy long; macd < trigger and sar > C = -2 sell short (p.66)", "X|[our reading] long ends when MACD is under its trigger ('stop longs'), short when over it ('stop shorts')"],
            notes: "guppymsformulas.pdf p. 66. MACD = EMA12 - EMA26, trigger EMA9. One choice: the exit state." },
        S { id: "dgmf_hunt25", name: "John Hunt: first close over the 25-day average", group: "Formula 5", dir: "Long", status: Live, vol: false,
            rules: &["E|C-Mov(C,25,S)>0 AND Ref(..,-1)<=0 AND HHV(Mov(Ref(C-Mov(C,25,S),-1),3,S),19)<=0 AND C<0.8*HHV(C,260) (p.91)", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 91. One choice: the exit." },
        S { id: "dgmf_rsi30_ema", name: "RSI(14) crosses 30 above EMA5 and EMA200", group: "Formula 7", dir: "Long", status: Live, vol: false,
            rules: &["E|C>MOV(C,5,E) AND C>MOV(C,200,E) AND CROSS(RSI(14),30) (p.111)", "X|[our choice] exit after 10 bars"],
            notes: "guppymsformulas.pdf p. 111. One choice: the exit." },
        S { id: "dgmf_move20vol", name: "Up or down 20 % in 5 days on double volume", group: "Formula 8", dir: "Long/Short", status: Live, vol: true,
            rules: &["E|long: ROC(C,5,%)>=20 AND Mov(V,5,S)>=2*Ref(Mov(V,60,S),-5); short: ROC(C,5,%)<=-20 with the same volume (p.125)", "X|[our choice] the opposite signal reverses"],
            notes: "guppymsformulas.pdf p. 125. One choice: the exit." },
        S { id: "dgmf_ma200_2vol", name: "200-day average cross on double volume", group: "Formula 8", dir: "Long/Short", status: Live, vol: true,
            rules: &["E|long: C>Mov(C,200,S) AND Ref(C,-5)<Ref(Mov(C,200,S),-5) AND C>5 AND V>2*Mov(V,200,S); short is the mirror (p.126)", "X|[our choice] the opposite signal reverses"],
            notes: "guppymsformulas.pdf p. 126. One choice: the exit." },
        S { id: "dgmf_consol80", name: "16-week consolidation breakout", group: "Formula 8", dir: "Long/Short", status: Live, vol: true,
            rules: &["F|congestion = (HHV(C,80)-LLV(C,80))/LLV(C,80)*100 (p.126)", "E|congestion 5 bars ago < 10, today >= 10, close beyond the 80-bar high (low) of 5 bars ago, Mov(V,5,S) >= 1.5*Ref(Mov(V,60,S),-5) (p.126-127)", "X|[our choice] the opposite signal reverses"],
            notes: "guppymsformulas.pdf p. 126-127, 150-151. One choice: the exit." },
        S { id: "dgmf_high60_trail", name: "60-day breakout with a 10 % trailing stop", group: "Formula 8", dir: "Long", status: Live, vol: false,
            rules: &["E|C > Ref(HHV(H,59),-1) AND Ref(C,-1) < that level AND H = HHV(H,60) (Ton Maas, p.135-136)", "X|10 % trailing stop (the exit tool printed on these pages), tested on the close"],
            notes: "guppymsformulas.pdf p. 135-136. Two choices: the Maas variant; the trail on closes." },
        S { id: "dgmf_200dma_1pt", name: "200 dma w/i 1 pt", group: "Formula 14 · Moving Average Violated", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|enter long: c>=mov(c,200,s)+1", "X|exit long: ((if ((c<=prev(llv(c,15)-.5, 1)),1,0)) + (if ((c<=.75*hhv(c,10)),1,0)))>=1",
                     "E|enter short: c<=mov(c,200,s)-1", "X|exit short: c>=hhv(llv(c,15), 15)+.5"],
            notes: "guppymsformulas.pdf p. 29. Printed under 'Moving Average Violated By %'. 'prev(x, 1)' is not valid MetaStock; the same collection corrects it to Ref(x,-1) ('Boomers watchsig 2 (Ref not prev)'), which is used. 1 and .5 are price points, applied literally to the index." },
        S { id: "dgmf_200dma_3pt", name: "200 dma w/i 3pts", group: "Formula 14 · Moving Average Violated", dir: "Short", status: Live, vol: false,
            rules: &["E|enter short: c<=mov(c,200,s)-3", "X|exit short: c>=hhv(llv(c,15), 15)+.5"],
            notes: "guppymsformulas.pdf p. 29. Same page as dgmf_200dma_1pt. 3 and .5 are price points, applied literally." },
        S { id: "dgmf_21d_rev_di", name: "21 d reversal w di", group: "Formula 14", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|enter long: c>prev(hhv(c,21),1) and adx(1)>adx(14) and (pdi(9)>mdi(14))", "X|exit long: c<prev(llv(c,21),1) and (pdi(14)<mdi(9))",
                     "E|enter short: c<prev(llv(c,21),1) and adx(1)>adx(14) and (pdi(9)<mdi(14))", "X|exit short: c>prev(hhv(c,21),1) and (pdi(9)>mdi(14))"],
            notes: "guppymsformulas.pdf p. 29. prev(x,1) read as Ref(x,-1) (the collection's own correction). ADX(1) = Wilder DX over 1 bar." },
        S { id: "dgmf_stoch_ma", name: "Stochastic MA System", group: "Formula 14", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|enter long: mov(stoch(55,21),5,w)>ref(mov(stoch(55,21),5,w),-1) and mov(stoch(55,21),5,w)<75 and mov(stoch(55,21),5,w)>20",
                     "X|exit long: (mov(stoch(55,21),5,w)<75 and ref(mov(stoch(55,21),5,w),-1)>75)",
                     "E|enter short: (mov(stoch(55,21),5,w)<70 and ref(mov(stoch(55,21),5,w),-1)>70) and mov(stoch(55,21),5,w)<ref(mov(stoch(55,21),5,w),-1)",
                     "X|exit short: same formula as enter long"],
            notes: "guppymsformulas.pdf p. 30. Stoch(55,21) = MetaStock %K with 55-bar range and 21-bar slowing." },
        S { id: "dgmf_bb7", name: "Bollinger Bands Formula 7 Day", group: "Formula 14", dir: "Long", status: Live, vol: false,
            rules: &["E|enter long: high>(mov(Close,20,S)-std(Close,20,2)) and ref(low,-7)<ref((mov(Close,20,S)-std(Close,20,2)),-7)",
                     "X|exit long: close<(mov(Close,20,S)+std(Close,20,2)) and ref(close,-7)>ref((mov(Close,20,S)+std(Close,20,2)),-7) and Mov((RSI(14)-LLV(RSI(14),14))/(HHV(RSI(14),14)-(LLV(RSI(14),14))),14,E)*100<70 and ref(that,-3)>70 and (mov(Close,20,S)+std(Close,20,2))>(mov(c,89,s)+(.062*(mov(c,89,s))))"],
            notes: "guppymsformulas.pdf p. 30. std(Close,20,2) has an extra argument in the source; read as 2 standard deviations (the Bollinger band the title names), i.e. 2*Std(C,20), population SD. In the rule text 'that' stands for the stochastic-RSI term the print repeats in full (Mov((RSI(14)-LLV(RSI(14),14))/(HHV(RSI(14),14)-LLV(RSI(14),14)),14,E)*100); the code computes the printed term." },
        S { id: "dgmf_ema_5_21", name: "EMA Cross System", group: "Formula 14", dir: "Long", status: Live, vol: false,
            rules: &["E|enter long: mov(c,5,e)>mov(c,21,e) and ref(mov(c,5,e),-1)<=ref(mov(c,21,e),-1)", "X|exit long: mov(c,5,e)<mov(c,21,e) and ref(mov(c,5,e),-1)>=ref(mov(c,21,e),-1)"],
            notes: "guppymsformulas.pdf p. 30. 'avoid using when the market has no clear direction' is advice, not coded." },
        S { id: "dgmf_boomers_buysig", name: "Boomers buysig", group: "Formula 14 · Boomers Trading Signals", dir: "Long", status: Live, vol: false,
            rules: &["E|enter long: ((adx(14)+adx(27))/2)>30 and pdi(27)>mdi(27)", "X|exit long: c<=prev(llv(c,15)-.5, 1) or c<=.75*hhv(c,10)"],
            notes: "guppymsformulas.pdf p. 31. prev(..,1) -> Ref(..,-1) as in the collection's 'watchsig 2 (Ref not prev)'. .5 is a price point." },
        S { id: "dgmf_stochpvt", name: "StochPVT: fast and slow stochastic of Price Volume Trend", group: "Formula 10 · StochPVT", dir: "Long/Short", status: Live, vol: true,
            rules: &["E|long when the fast line crosses above the slow line, short when it crosses below (p.199); fast = 5-day average of the 19-day stochastic of Price Volume Trend, slow = 3-day average of the fast", "X|the opposite cross reverses", "F|[our choice] the cross itself is traded, no level filter (the text gives none)", "F|[our choice] filled at the signal close"],
            notes: "guppymsformulas.pdf p. 199. Two choices: trading the cross, the fill. Needs volume." },
        S { id: "dgmf_boomers_watch", name: "Boomers watchsig: inside day, then a bullish harami", group: "Formula 14 · Boomers Trading Signals", dir: "Long", status: Live, vol: false,
            rules: &["E|yesterday is an inside day (high not above and low not below the day before) and today completes a bullish harami (p.259, the Ref version the page gives as the correction)", "X|exit: c<=ref(llv(c,15)-.5,-1) or c<=.75*hhv(c,10)", "F|[our reading] textbook bullish harami: black body yesterday, white body today inside it"],
            notes: "guppymsformulas.pdf p. 258-259. One choice: the harami definition. .5 is a price point." },
        S { id: "dgmf_bb_hook", name: "Bollinger hook: close back inside the 20-day, 2 deviation band", group: "Formula 16 · Bollinger hook", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|long: C > lower band and yesterday C < yesterday's lower band (hook up); short: C < upper band and yesterday C > yesterday's upper band (hook down); 20-day simple average, 2 standard deviations (p.268-269)", "X|[our choice] the opposite hook reverses"],
            notes: "guppymsformulas.pdf p. 268-269. One choice: the exit. msequis_bb has the same long entry but leaves at the 1-deviation band." },
        S { id: "dgmf_ezy_osc_weekly", name: "Weekly 5/13 price oscillator turns up after two falling weeks", group: "Ezy Analyzer searches", dir: "Long", status: Live, vol: false,
            rules: &["F|weekly closes; price oscillator = 5-week against 13-week simple average (p.16)", "E|the oscillator turns up this week after falling in the two weeks before, bought at the week's last close", "X|[our choice] out at the close of the first week the oscillator falls", "F|[our reading] oscillator in percent of the 13-week average"],
            notes: "guppymsformulas.pdf p. 16 (a search filter for Elder's first screen). Two choices: the exit, percent form." },
        S { id: "dgmf_evans_ema", name: "MACD Crossover System test (EMA 5/13/40)", group: "Formula 2", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter Long: Mov(C,5,E) > Mov(C,13,E) AND Mov(C,13,E) > Mov(C,40,E)", "X|Close Long: Cross(Mov(C,13,E),Mov(C,5,E))",
                     "X|[labelled option, not default] 'change the Close Long to Cross(Mov(C,40,E),Mov(C,5,E))' (p. 'This will keep you in the trade longer')"],
            notes: "guppymsformulas.pdf p. 49. David Evans. Parameter close_ma=13 is the book default; 40 is the book's own named alternative." },
        S { id: "dgmf_tezel_ma", name: "MovAvg Asymmetric Volatility Price Bands (Tezel, TASC Oct 1997)", group: "Formula 4 · TASC Trader's Tips", dir: "Long", status: Live, vol: true,
            rules: &["F|UpperBand := BBandTop(CLOSE,11,S,1.7); LowerBand := BBandBot(CLOSE,11,S,2)",
                     "E|BuySignal1 := Sum(CLOSE > UpperBand,3) = 3; BuySignal2 := CLOSE > UpperBand AND Ref(LOW,-1) > Ref(upperband,-1); BuySignal3 := LOW > UpperBand AND Ref(CLOSE,-1) > Ref(upperband,-1); BuySignal4 := CLOSE > UpperBand AND CLOSE > 1.4 * LLV(LOW,12) AND Mov(VOLUME,3,S) > 2000 {volume in 100's, otherwise use 200000} AND Mov(HIGH,3,S) > UpperBand AND Mov(HIGH - LOW,3,S) > Mov(HIGH - LOW,11,S)",
                     "X|SellSignal1 := Sum(CLOSE < LowerBand,3) = 3; SellSignal2 := CLOSE < (1-.18) * HHV(HIGH,12) AND Sum(CLOSE < LowerBand,2) = 2; SellSignal3 := CLOSE < (1-.18) * HHV(HIGH,12) AND HIGH < LowerBand",
                     "X|STOPS Maximum Loss: LONG ONLY 10.00 Percent", "F|'change the trade delay to 1, then change the Trade Price to Open'"],
            notes: "guppymsformulas.pdf p. 72-73. Fills at the next open. Our volume is in shares, so the book's own alternative 200000 is used. Max-loss stop: intraday at entry*0.90 (gap through = open), checked from the entry bar; a pending signal exit at the open is taken before the stop. The print defines Periods := 11; the rule text shows it folded into its values (11, and Periods + 1 = 12)." },
        S { id: "dgmf_tezel_reg", name: "Regression Asymmetric Volatility Price Bands (Tezel, TASC Oct 1997)", group: "Formula 4 · TASC Trader's Tips", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter Long: UpperBand := STEBandTop(CLOSE,21,1); Sum(CLOSE > UpperBand,3) = 3 AND LinRegSlope(CLOSE,21) > 0 AND ROC(Correl(CLOSE,Cum(1),21,0),2,$) >= .2",
                     "X|Close Long: LowerBand := STEBandBot(CLOSE,21,1.5); SellSignal1 := Sum(CLOSE < LowerBand,3) = 3; SellSignal2 := CLOSE < (1-.18) * HHV(HIGH,22) AND HIGH < LowerBand",
                     "X|STOPS Maximum Loss: LONG ONLY 10.00 Percent", "F|trade delay 1, trade price Open"],
            notes: "guppymsformulas.pdf p. 73. Standard-error band = linear-regression value +/- k * standard error of estimate (SSE/(n-2)), smoothing 1 (the text: '1 for the smoothing periods'). Correl with Cum(1) = correlation with the bar index. The print defines Periods := 21; the rule text shows it folded into its values (21, and Periods + 1 = 22)." },
        S { id: "dgmf_gapup_5d", name: "Gap Up System with Delayed Exit", group: "Formula 8", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter long: GapUp()", "X|Close long: Ref(GapUp(),-5)", "F|Trade price Open, Trade delay 1, Positions Long and short"],
            notes: "guppymsformulas.pdf p. 130. GapUp() = today's low above yesterday's high (same definition as the collection's 'Gap 1 System'). Signals fill at the next open." },
        S { id: "dgmf_roc_ma", name: "ROC Moving Average System Test", group: "Formula 8", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|ENTER LONG: ROC(Mov(C,12,E),1,%)>0 AND ROC(Mov(C,60,E),1,%)>0",
                     "X|EXIT LONG: (ROC(Mov(C,12,E),1,%)<0 AND ROC(Mov(C,60,E),1,%)>0) OR (ROC(Mov(C,12,E),1,%)>0 AND ROC(Mov(C,60,E),1,%)<0)",
                     "E|SHORT: ROC(Mov(C,12,E),1,%)<0 AND ROC(Mov(C,60,E),1,%)<0", "X|EXIT SHORT: same as EXIT LONG"],
            notes: "guppymsformulas.pdf p. 131. Onno Goedknegt. Default (p.reverse = 1): when both slopes turn negative at once, the Enter Short reverses the long on that bar (and the mirror). Only with p.reverse = 0 is the opposite Enter ignored, so a long then waits for a mixed-slope bar (neither mixed case closes it)." },
        S { id: "dgmf_brow_dmi", name: "Working with DMI (Dick Brow)", group: "Formula 7", dir: "Long", status: Live, vol: false,
            rules: &["E|OPEN LONG: close>hhv(low,21)", "X|CLOSE LONG: close<llv(high,21)"],
            notes: "guppymsformulas.pdf p. 112. Printed below the 'Smoothed DMI Index' formula, which the system does not use." },
        S { id: "dgmf_ccifp", name: "CCIF-P Entry/Exit signal (Mike Arnoldi)", group: "Formula 1", dir: "Long", status: Live, vol: false,
            rules: &["F|CCIF-P = (CCI(8)+CCI(13)+CCI(21))/3", "E|buy: Fml(\"CCIF-P\")>Ref(Fml(\"CCIF-P\"),-1) AND Cross(Fml(\"CCIF-P\"),-100) OR Cross(Fml(\"CCIF-P\"),100)",
                     "X|sell: Fml(\"CCIF-P\")<Ref(Fml(\"CCIF-P\"),-1) AND Cross(100,Fml(\"CCIF-P\")) OR Cross(-100,Fml(\"CCIF-P\"))"],
            notes: "guppymsformulas.pdf p. 35-36. buy/sell = MetaStock Buy (enter long) / Sell (close long). AND/OR precedence does not matter: an up-cross implies a rising value." },
        S { id: "dgmf_fosc_alt", name: "Forecast Oscillator System Alternative", group: "Formula 10", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter long: Cross(ForecastOsc(C,21),Mov(ForecastOsc(C,21),3,E)) AND Cross(ForecastOsc(C,21),0)",
                     "X|Exit long: Cross(Mov(ForecastOsc(C,21),3,E),ForecastOsc(C,21)) AND Cross(6,ForecastOsc(C,21))"],
            notes: "guppymsformulas.pdf p. 169. Both crosses must happen on the same bar (the text: 'use alert() ... if you don't require both conditions to fire on the same day')." },
        S { id: "dgmf_fosc_sys", name: "Forecast Oscillator System", group: "Formula 10", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter long: Cross(ForecastOsc(C,21),Mov(C,3,E)) AND Cross(ForecastOsc(C,21),0)", "X|Exit long: Cross(Mov(C,3,E),ForecastOsc(C,21)) AND Cross(6,Mov(C,3,E))"],
            notes: "guppymsformulas.pdf p. 169. Coded literally: it compares the oscillator with a moving average of PRICE, so on index price levels it never fires (0 trades). Kept to show the formula was seen; the 'Alternative' above is the working version." },
        S { id: "dgmf_karnish_bbh", name: "Karnish Bollinger Band Histogram Trading System", group: "Formula 11", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|BBHistogram := (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100",
                     "E|{EnterLong and Close Short} Cross(0,BBHistogram)", "E|{Enter Short and Close Long} Cross(BBHistogram,100)", "X|{Enter Short and Close Long} closes a long; {EnterLong and Close Short} closes a short (same formulas)",
                     "F|'Sell the opening days after ...', 'Buy, when the BB Histo dips below zero (the following morning)', 'close to close'"],
            notes: "guppymsformulas.pdf p. 194-195. Stop-and-reverse at the next open. NOT coded: 'Add to positions if the indicator repenetrates' (no size given; the MetaStock code itself has no adds)." },
        S { id: "dgmf_cci_spike", name: "CCI Spike Trading System (Craig Monroe)", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter long: Ref(CCI(13)/(Mov(CCI(13),3,S)),-1)>1.5 AND Cross(CCI(13),(Mov(CCI(13),3,S))) AND Ref(CCI(13),-1)<-25",
                     "X|Exit long: Cross((Mov(CCI(13),3,S)),CCI(13)) AND Ref(CCI(13),-1)>200"], notes: "guppymsformulas.pdf p. 162. Long only as designed (S&P 500)." },
        S { id: "dgmf_gap1", name: "Gap 1 System", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|{BUY} L>Ref(H,-1) OR Cum(1)=LastValue(Cum(1))", "X|{SELL} H<Ref(L,-1) OR Cum(1)=LastValue(Cum(1))"],
            notes: "guppymsformulas.pdf p. 157. BUY/SELL = enter/close long. 'Cum(1)=LastValue(Cum(1))' only forces a trade on the last loaded bar (a test artefact using future knowledge); dropped - the final position is shown open instead." },
        S { id: "dgmf_gap2", name: "Gap 2 System", group: "Formula 9", dir: "Long", status: Live, vol: false,
            rules: &["E|{BUY} N1:=5; L>Ref(HHV(H,N1),-1)", "X|{SELL} N1:=5; H<Ref(LLV(L,N1),-1)"], notes: "guppymsformulas.pdf p. 157. As Gap 1 (LastValue clause dropped)." },
        S { id: "dgmf_gap3", name: "Gap 3 System", group: "Formula 9", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|{Enter Long} N1:=5; L>Ref(HHV(H,N1),-1)", "X|{Exit Long} N2:=3; C<Ref(LLV(L,N2),-1)", "E|{Enter Short} N1:=5; H<Ref(LLV(L,N1),-1)", "X|{Exit Short} N2:=3; C>Ref(HHV(H,N2),-1)"],
            notes: "guppymsformulas.pdf p. 157-158. Ton Maas. LastValue clause dropped as in Gap 1." },
        S { id: "dgmf_katz_cyclical", name: "Cyclical System (J. O. Katz, TASC Feb 1999, MetaStock by Ton Maas)", group: "Formula 9", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|thresh:=4; k:=3; m:=63; hld:=10; Value1:=Stdev(Mov(C,m,S)-Mov(C,m+k,S),20); Value2:=Mov(C,m,S)-Mov(C,m+k,S); tv1:=thresh*Value1",
                     "E|{Enter Long} Value2>tv1", "X|{Close Long} Ref(Cross(Value2,tv1),-hld)", "E|{Enter Short} Value2<tv1", "X|{Close Short} Ref(Cross(tv1,Value2),-hld)",
                     "F|Trade Delay zero, Positions both"],
            notes: "guppymsformulas.pdf p. 160-161. Coded literally, including 'Enter Short Value2<tv1' (not < -tv1), so the system is short most of the time." },
        S { id: "dgmf_maas_rsi5", name: "Example of a trading system (RSI 5, Ton Maas)", group: "Formula 17", dir: "Long", status: Live, vol: false,
            rules: &["E|Enter Long if 1) today's five-day RSI is greater than yesterday's five-day RSI; and 2) today's close is below the close of five days ago; and 3) today's close is less then or equal to the average of the last five day's closes.",
                     "X|Exit tomorrow at the market if: 1) today's close is higher than the average of the last five days' closes; or 2) you have been in the trade 10 days."],
            notes: "guppymsformulas.pdf p. 251. Entry at the signal close (tester default), exit at the next open. '10 days' = the code's Ref(Long,-10): exit signal on the 10th bar after the entry bar." },
        S { id: "dgmf_disp_ema", name: "Displaced moving average system test (Paul Beattie)", group: "Formula 17", dir: "Long", status: Live, vol: false,
            rules: &["E|Buy: Cross(C,Ref(Mov(C,50,e),-15)) {uses 50ema displaced by 15 days}", "X|Sell: Cross(Ref(Mov(C,50,e),-15),C)"], notes: "guppymsformulas.pdf p. 263. Buy/Sell = enter/close long." },
        S { id: "dgmf_stoch_cross", name: "Stochastic cross trading system", group: "Formula 18", dir: "Long", status: Live, vol: false,
            rules: &["E|Buy: stoch(12,3)<36 and cross(stoch(12,3),mov(stoch(12,3),6,w))", "X|Sell: stoch(12,3)>52 and cross(mov(stoch(12,3),3,w),stoch(12,3)) or mov(stoch(12,3),3,w)>55"],
            notes: "guppymsformulas.pdf p. 277. Sell read as (A and B) or C, matching the question text ('rises above 52 and then falls below its 3 day WMA OR 3 day WMA crosses above 55')." },
        S { id: "dgmf_triple_ma", name: "_Triple MA Crossovers / Positions (25/75/200)", group: "Formula 21", dir: "Long/Short", status: Live, vol: false,
            rules: &["F|ShortMA := Mov(CLOSE,25,S); MediumMA := Mov(CLOSE,75,S); LongMA := Mov(CLOSE,200,S)",
                     "E|LongSignal := Cross(Sma, Mma) AND Lma > Mma; ShortSignal := Cross(Mma, Sma) AND Lma < Mma",
                     "E|Positions: If(BarsSince(Ref(BuyLong,-1)) <= BarsSince(Ref(SellShort,-1)), +1, If(BarsSince(Ref(SellShort,-1)) <= BarsSince(Ref(BuyLong,-1)), -1, 0))",
                     "X|the position switches when the opposite signal of the Positions formula fires (no other exit)", "F|_Triple MA Equity counts OPEN-to-OPEN changes"],
            notes: "guppymsformulas.pdf p. 321-322. Always-in after the first signal; the position changes the bar after a signal, priced at that bar's open (the book's equity uses opens). Its author notes the equity indicator looks wrong; the position rule is used. The print defines ShortTime := 25, MediumTime := 75, LongTime := 200; the rule text shows them folded into their values." },
        S { id: "dgmf_williams_exp", name: "Experimental Williams Trading System", group: "Formula 10", dir: "Long", status: Live, vol: false,
            rules: &["F|Chaos Green BL = Ref(Wilders(MP(),5),-3); Chaos Blue BL = Ref(Wilders(MP(),13),-8) (Alligator Indicators, same collection)",
                     "E|Enter Long: Cross(C,Fml(\"chaos green bl\")) AND Fml(\"chaos green bl\") > Fml(\"chaos blue bl\")", "X|Close Long: Cross(Fml(\"chaos green bl\"),C) AND Fml(\"chaos blue bl\") > Fml(\"chaos green bl\")"],
            notes: "guppymsformulas.pdf p. 174 (Alligator lines p. 83/173). MP() = (H+L)/2. Wilders = Wilder smoothing seeded with a simple mean." },
        S { id: "dgmf_vbo_taylor", name: "Volatility Breakout System (Sean Taylor)", group: "Formula 17", dir: "Long", status: Live, vol: false,
            rules: &["E|Buy:=O+((Ref(H,-1)-Ref(C,-1))*.7); Trade:= O<Ref(C,-1) AND H>Buy AND Ref(C,-1)<Ref(C,-2) AND Ref(C,-2)<Ref(C,-3) AND Ref(C,-3)<Ref(C,-4)",
                     "X|Sell:=C; Stop:=O; HitStop:= If(Trade AND Stop>=Sell,TRUE,FALSE); exit at Stop if HitStop else at Sell"],
            notes: "guppymsformulas.pdf p. 255-256. Same-day trade: buy stop at Buy, out at the close, or at the open price when the close is at/below the open. Commission:=21 / TradeAmt:=10000 not applied (the engine's cost settings apply). The print defines Sell:=C; Stop:=O; with the entry formula; the rule text shows them with the exit." },
        S { id: "dgmf_rsi9_divergence", name: "Divergence Trading System, RSI(9) (Mike Arnoldi)", group: "Formula 22", dir: "Long/Short", status: Live, vol: false,
            rules: &["E|Buy: If(RSI(9) >= HHV(RSI(9),19) AND CLOSE <HHV(CLOSE,19), 1,0) OR If(CLOSE <= LLV(CLOSE,19) AND RSI(9) > LLV(RSI(9),19), 1,0)",
                     "E|Sell: If(CLOSE >= HHV(CLOSE,19) AND RSI(9)<HHV(RSI(9),19),1,0) OR If(RSI(9) <= LLV(RSI(9),19) AND CLOSE > LLV(CLOSE,19),1,0)",
                     "X|Unstated 1 (the page prints no exit): the opposite signal closes a position", "X|Unstated 2: a Sell signal also opens a short, a Buy signal after it opens the long", "X|Unstated 3: fills at the next bar's open; option fill = 1 fills at the signal bar's close (the MetaStock System Tester default, not tradable: the signal uses that close)", "X|Unstated 4: one position at a time; a signal repeated while already in that direction is ignored"],
            notes: "guppymsformulas.pdf p. 326. RSI(9) = Wilder RSI; HHV and LLV include today. The page allows any indicator in place of RSI(9); only the printed RSI(9) is run. The same formulas are reprinted on Civila p.18. A run that starts after the data begins (SPX from 2014) computes RSI, HHV and LLV on the earlier bars too and starts flat." },
        // ---- data gaps
        S { id: "dgmf_ipi", name: "Investor Preference Index system (Cyril Smith, TASC Dec 1997)", group: "Formula 4", dir: "Long", status: Live, vol: false,
            rules: &["F|(Sum(Mov(ROC(Log(C),24,%)-ROC(Log(P),24,%),15,S)-Mov(ROC(Log(C),24,%)-ROC(Log(P),24,%),38,S),54)+1)*100, C=S&P 500, P=NYSE index", "E|Enter Long C=HHV(C,26)", "X|Close Long Fml(\"Investor Preference Index\")<97.6 AND ROC(Fml(\"Investor Preference Index\"),2,$)<=(-.04)"],
            notes: "guppymsformulas.pdf p. 70. Lane PG (14 Nov 2026): P = the NYSE Composite close from Norgate ($NYA, SOURCES norgate-us-indices-20200908-f3; extra series NYSE_COMP, aligned by date). Only closes are read (Norgate's $NYA open/high/low equal the close before 1988-12-07, so close-only is required and holds). C = the selected instrument; the formula names the S&P 500, so it runs on SPX and SPY only. Log = MetaStock's natural logarithm; ROC(..,24,%) = 100 x (x / x 24 bars ago - 1); Mov(..,S) = simple average; ROC(IPI,2,$) = IPI - IPI two bars ago. MetaStock System Tester defaults: trades at the signal bar's close, long only. The source prints no results: UNVERIFIED." },
        S { id: "dgmf_25x25_bond", name: "\"25 x 25\" Bond Trading System", group: "Formula 8", dir: "Long", status: NotTestable("Duplicate of lebtc_25x25 (lane F1B, R4 #293): Guppy reprints LeBeau & Tan's 25 x 25 Bond System v2.0 (guppymsformulas p.138-146: PDI(14) > MDI(14), ADX(14) > 20, RSI(4) < 50, buy stop C + 18/32, stops entry - 2.5, LLV(L,25), LLV(L,2) after 25 days or once profit > 5 x 45-day ATR); the same rule runs as lebtc_25x25 on the Norgate T-bond contract, counted once"), vol: false,
            rules: &["E|setup: PDI(14) > MDI(14) AND ADX(14) > 20 AND RSI(4) < 50; buy stop C + .5625 next day", "X|stops: LLV(L,25); \"After 25 days (count entry day as day 1), change stop #2 from the lowest low of 25 days to the lowest low of 2 days\" (p.138); entry - 2.5; LLV(L,2) once profit > 5*Mov(ATR(1),45)"],
            notes: "guppymsformulas.pdf p. 138-146. Printed with a 1988-1998 bond trade list. Not coded." },
        // ---- not testable (seen, with reason)
        S { id: "dgmf_widner_sr", name: "Automatic Support and Resistance system (Mel Widner, TASC May 1998)", group: "Formula 4", dir: "Long", status: Live, vol: false,
            rules: &["F|support levels = the last 6 lows that were the 9-bar low 4 bars later; WSO = percent of them below the close; WRO the same for the highs", "E|buy when WSO > its 4-day average or the 30-day average of WRO > 95", "X|printed stops: maximum loss 7%; breakeven floor 2%; trailing stop 10% of profit, ignoring 10 periods; trade price = close, delay 0; long only", "F|[our choice] the stops are read on the close and filled there; once the profit has reached 2% the position goes out at a close at or below the entry; the trail measures profit from the highest close older than 10 bars"],
            notes: "guppymsformulas.pdf p. 77-78; K.A.L.O.S.Z archive pdf 702-705." },
        S { id: "dgmf_shark32", name: "Shark-32 (Walter Downs, TASC Oct 1998)", group: "Formula 7", dir: "Long/Short", status: NotTestable("Duplicate of the live card dwshark_32 (same TASC Oct 1998 system): the expert prints a Shark Buy and a Shark Sell (close crosses above the pattern high or below its low within 25 bars), so the opposite signal is the exit."), vol: false,
            rules: &["E|Buy:= Buyok=1 AND Ref(Chk,-1)=0 AND ValidChk=1 (close crosses the pattern high within 25 bars)"], notes: "guppymsformulas.pdf p. 112-114. Not coded." },
        S { id: "dgmf_greening", name: "Jim Greening MetaStock Profit system tests 01-05 (R2/Regress Slope, Tema Binary Wave, Tema PDI-MDI, Tema PV Binary Wave, Tema StochRSI)", group: "Formulas 5, 7, 19", dir: "Long/Short", status: NotTestable("Coded as dgmf_greening01 / 03 / 04 / 05, dgmf_greening_pv and dgmf_r2slope (R4 #1057, middle of each printed range). Test 02 is dgmf_greening02, with Murphy's Demand Index (R4 #1236)."), vol: false,
            rules: &["E|e.g. Open Long: Alert(Cross(Fml(\"Tema PDI - MDI\"),opt1),13) AND ...; Opt1: Min = -1 Max = -5 Step = 2"], notes: "Not coded." },
        S { id: "dgmf_optimised", name: "Optimisation-only systems (Forecast Oscillator basic, TSF Optimised, RMTA/TOSC, Bianchi, Bull/Bear Fear with DX, J2L, Linear Regression (Ledermann))", group: "Formulas 2, 5, 8, 11, 17, 20", dir: "Long/Short", status: NotTestable("Coded one by one: dgmf_fosc_sys rule 2, dgmf_tsf_osc, dgmf_tosc, dgmf_bianchi, dgmf_j2l (R4 #1057, labelled values)."), vol: false,
            rules: &["E|e.g. Enter Long: Cross(opt1,ForecastOsc(CLOSE,opt3)); Close Long: Cross(ForecastOsc(CLOSE,opt3),opt2)"], notes: "Not coded." },
        S { id: "dgmf_builtin_patterns", name: "Systems on MetaStock built-in candle patterns (Boomers watchsig, Hammer/Hanging Man + CCI, Three-day EngulfingBear short)", group: "Formulas 9, 14, 17", dir: "Long/Short", status: NotTestable("Use BullHarami(), EngulfingBear() or an undefined Fml(\"Candle - Hammer\"); the collection never gives their definitions."), vol: false,
            rules: &["E|e.g. ENTER SHORT Engulfingbear(); EXIT SHORT Ref(Engulfingbear, -3)"], notes: "Not coded." },
        S { id: "dgmf_no_exit", name: "Entry-only systems and explorations (200 dma violated 50%/100%, Jeff Cooper 180s/Lizards/Slingshots/Whoops/1234s/Boomers/Expansion Pivots/Gilligan's, Connors-Raschke HV exploration, SimpleX, Buy trigger, Double stochastics expert, DeMark Sequential experts, Ergodic rules, Weekly TRIX test, SAR/KST/MACD explorations)", group: "various", dir: "Long/Short", status: NotTestable("No exit is given (or the close rule is missing from the printed text); an exit is never added. Cooper and Connors-Raschke items also duplicate vault modules."), vol: false,
            rules: &["E|e.g. 200 dma violated by 50%: enter short c>=(mov(c,200,s)*1.5) - no exit printed"], notes: "Not coded." },
        S { id: "dgmf_exit_tools", name: "Exit-only tools (Chandelier exits, Channel exit with stop loss, ATR / trailing stop-loss indicators, Trading the Trend, Countback line)", group: "various", dir: "Long/Short", status: NotTestable("Exits without an entry rule."), vol: false,
            rules: &["X|e.g. Chandelier: highest high since entry minus 3 ATR"], notes: "Not coded." },
        S { id: "dgmf_dbs_dup", name: "DBS-System (Pruitt / Stridsman dynamic breakout)", group: "Formula 9", dir: "Long/Short", status: NotTestable("Duplicate of strtw_dbs1a (the vault's Dynamic Break Out modules: strtw_dbs1a/1b/2a/2b and pbwts_dbs2); the collection's adaptive LookBack also relies on PREV/LastValue."), vol: false,
            rules: &["E|Enter Long: H > Ref(Fml(\"BuyBreak\"), -1)", "X|Close Long: L < Ref(Fml(\"BuyExit\"), -1)"], notes: "Skipped as duplicate." },
        S { id: "dgmf_misc_nt", name: "DMTF Trading System (Krausz), Anti Trigger (Raschke)", group: "Formulas 10, 8", dir: "Long/Short", status: NotTestable("DMTF: its author says 'the close is not defined' and it calls unprinted Equis formulas; Anti Trigger: a state indicator whose stop lines are commented out."), vol: false,
            rules: &["E|e.g. DMTF Enter Long: Fml(\"dynamic balance\")>Fml(\"dynamik balance point steps\") AND ..."], notes: "Not coded." },
        S { id: "dgmf_gmma", name: "Guppy Multiple Moving Average (GMMA) trading - Guppy's own method", group: "GMMA indicators/exploration; 'Better Trading with the GMMA' workbook", dir: "Long/Short", status: NotTestable("Guppy's GMMA rules are chart reading: 'compression', 'separation', 'bubble', 'enter when shortest of averages begin to turn up', 'stop on lower long term group' - no thresholds or formulas."), vol: false,
            rules: &["F|short group EMA 3,5,8,10,12,15; long group EMA 30,35,40,45,50,60", "E|'Conclusion: Enter when shortest of averages begin to turn up' (workbook slide 'GMMA Analysis steps')"], notes: "Not coded." },
        S { id: "dgmf_indicators", name: "All remaining formulas (about 450 indicators, explorations, experts and how-to notes)", group: "whole collection", dir: "Long/Short", status: NotTestable("Indicators, explorations, expert highlights or MetaStock how-to text with no entry and exit rules."), vol: false,
            rules: &["F|see library/dgmf/README.md for the inventory"], notes: "Seen; nothing to test." },
    ]
}

pub fn catalogue() -> Vec<StrategyDef> {
    defs().into_iter().map(|s| StrategyDef {
        id: s.id, name: s.name, group: s.group, session: 0, dir: s.dir, status: s.status, needs_volume: s.vol, needs_vix: false,
        needs_series: match s.id { "dgmf_ipi" => &["NYSE_COMP"], "dgmf_mcclellan_sum" => &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"], _ => &[] }, book: BOOK, rules: s.rules, notes: if s.status == Status::Live { leak(format!("{}{}", s.notes, MS)) } else { s.notes }, claim: None,
    }).collect()
}
fn leak(s: String) -> &'static str { Box::leak(s.into_boxed_str()) }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = defs();
    let s = d.iter().find(|s| s.id == id)?;
    let fam = match id {
        "dgmf_200dma_1pt" | "dgmf_200dma_3pt" => ("dgmf_200dma", "200-day MA violated (Formula 14)"),
        "dgmf_tezel_ma" | "dgmf_tezel_reg" => ("dgmf_tezel", "Tezel asymmetric volatility bands"),
        "dgmf_gap1" | "dgmf_gap2" | "dgmf_gap3" | "dgmf_gapup_5d" => ("dgmf_gap", "Gap systems"),
        "dgmf_fosc_alt" | "dgmf_fosc_sys" => ("dgmf_fosc", "Forecast Oscillator systems"),
        _ => (s.id, s.name),
    };
    let variant = match s.status { Status::Live => "MetaStock code, literal", Status::NeedsData(_) => "data missing", Status::NotTestable(_) => "not testable" };
    Some((fam.0, fam.1, variant))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let mut v = match id {
        "dgmf_200dma_1pt" => vec![p("ma", "MA length", 200., 100., 300., 20.), p("pts", "Points beyond MA", 1., 0., 10., 1.), p("llv", "Exit LLV length", 15., 5., 30., 5.), p("off", "Exit offset (points)", 0.5, 0., 5., 0.5), p("hhv", "Exit HHV length", 10., 5., 30., 5.), p("frac", "Give-back fraction of HHV", 0.75, 0.5, 0.95, 0.05)],
        "dgmf_200dma_3pt" => vec![p("ma", "MA length", 200., 100., 300., 20.), p("pts", "Points beyond MA", 3., 0., 10., 1.), p("llv", "Exit LLV/HHV length", 15., 5., 30., 5.), p("off", "Exit offset (points)", 0.5, 0., 5., 0.5)],
        "dgmf_21d_rev_di" => vec![p("n", "Breakout length", 21., 10., 40., 1.)],
        "dgmf_stoch_ma" => vec![p("k", "Stoch range", 55., 20., 80., 5.), p("s", "Stoch slowing", 21., 3., 30., 1.), p("w", "WMA", 5., 3., 10., 1.), p("hi", "Upper level", 75., 60., 90., 5.), p("lo", "Lower level", 20., 10., 40., 5.), p("sh", "Short level", 70., 60., 90., 5.)],
        "dgmf_bb7" => vec![p("n", "Band length", 20., 10., 40., 1.), p("k", "Band SDs", 2., 1., 3., 0.5), p("lag", "Lookback bars", 7., 3., 15., 1.)],
        "dgmf_ema_5_21" => vec![p("fast", "Fast EMA", 5., 2., 20., 1.), p("slow", "Slow EMA", 21., 10., 60., 1.)],
        "dgmf_boomers_watch" => vec![p("llv", "Exit LLV length", 15., 5., 30., 5.), p("frac", "Give-back fraction", 0.75, 0.5, 0.95, 0.05)],
        "dgmf_stochpvt" | "dgmf_bb_hook" | "dgmf_ezy_osc_weekly" => vec![],
        "dgmf_boomers_buysig" => vec![p("adx", "ADX threshold", 30., 20., 40., 5.), p("llv", "Exit LLV length", 15., 5., 30., 5.), p("frac", "Give-back fraction", 0.75, 0.5, 0.95, 0.05)],
        "dgmf_evans_ema" => vec![p("close_ma", "Close-long EMA (13 book, 40 book alternative)", 13., 13., 40., 27.)],
        "dgmf_tezel_ma" => vec![p("n", "Band length", 11., 5., 30., 1.), p("up", "Upper SDs", 1.7, 1., 3., 0.1), p("dn", "Lower SDs", 2., 1., 3., 0.1), p("stop", "Max loss %", 10., 5., 20., 1.), p("vol_min", "Min 3-day avg volume (shares)", 200000., 0., 1e6, 1e5)],
        "dgmf_tezel_reg" => vec![p("n", "Regression length", 21., 10., 40., 1.), p("dn", "Lower std errors", 1.5, 1., 3., 0.1), p("corr", "Correlation rise", 0.2, 0.05, 0.5, 0.05), p("stop", "Max loss %", 10., 5., 20., 1.)],
        "dgmf_gapup_5d" => vec![p("hold", "Bars after gap", 5., 1., 20., 1.)],
        "dgmf_roc_ma" => vec![p("fast", "Fast EMA", 12., 5., 30., 1.), p("slow", "Slow EMA", 60., 30., 120., 5.)],
        "dgmf_brow_dmi" => vec![p("n", "Channel length", 21., 10., 50., 1.)],
        "dgmf_ccifp" => vec![p("lvl", "CCI level", 100., 50., 200., 25.)],
        "dgmf_fosc_alt" | "dgmf_fosc_sys" => vec![p("n", "Forecast length", 21., 5., 50., 1.), p("sig", "Signal EMA", 3., 2., 10., 1.), p("exit_lvl", "Exit level", 6., 0., 10., 1.)]
            .into_iter().chain((id == "dgmf_fosc_sys").then(|| [p("rule", "1 = this system; 2 = basic system p.81, long and short (buy when the oscillator falls below lo, sell when it rises above hi)", 1., 1., 2., 1.),
                p("bn", "Rule 2: forecast length", 5., 3., 10., 1.), p("lo", "Rule 2: lower level", -1., -3., 0., 0.5), p("hi", "Rule 2: upper level", 1., 0., 3., 0.5)]).into_iter().flatten()).collect(),
        "dgmf_karnish_bbh" => vec![p("n", "Band length", 20., 10., 40., 1.)],
        "dgmf_cci_spike" => vec![p("n", "CCI length", 13., 5., 30., 1.), p("ratio", "Spike ratio", 1.5, 1., 3., 0.25), p("lo", "Entry CCI below", -25., -100., 0., 25.), p("hi", "Exit CCI above", 200., 100., 300., 25.)],
        "dgmf_gap2" | "dgmf_gap3" => vec![p("n1", "Gap lookback", 5., 1., 20., 1.), p("n2", "Exit lookback (Gap 3)", 3., 1., 20., 1.)],
        "dgmf_katz_cyclical" => vec![p("m", "Cycle period", 63., 20., 120., 1.), p("k", "ROC comparison period", 3., 1., 10., 1.), p("thresh", "Threshold multiple", 4., 0., 6., 0.5), p("hld", "Holding bars", 10., 1., 30., 1.)],
        "dgmf_maas_rsi5" => vec![p("rsi", "RSI length", 5., 2., 14., 1.), p("hold", "Max bars", 10., 3., 20., 1.)],
        "dgmf_disp_ema" => vec![p("n", "EMA length", 50., 10., 100., 5.), p("disp", "Displacement", 15., 0., 30., 1.)],
        "dgmf_stoch_cross" => vec![p("buy", "Buy below", 36., 20., 50., 2.), p("sell", "Sell above", 52., 40., 70., 2.), p("w3", "Exit WMA level", 55., 40., 80., 5.)],
        "dgmf_rsi9_divergence" => vec![p("rsi", "RSI length", 9., 5., 21., 2.), p("n", "Lookback bars", 19., 10., 40., 1.), crate::books::msws::FILL_PARAM,
            p("def", "1 = RSI(9) 19-bar extremes (this card); 2 = p.158 exploration: RSI(14) against its last trough (0.8%), close against its last trough (0.2%), mirrored to sell", 1., 1., 2., 1.)],
        "dgmf_triple_ma" => vec![p("s", "Short MA", 25., 10., 50., 5.), p("m", "Medium MA", 75., 50., 150., 5.), p("l", "Long MA", 200., 100., 300., 10.), p("early", "1 = also leave when the short average crosses back over the medium one (D050225 p.1174)", 0., 0., 1., 1.)],
        "dgmf_williams_exp" => vec![],
        "dgmf_vbo_taylor" => vec![p("mult", "Range fraction", 0.7, 0.3, 1., 0.1)],
        "dgmf_ma200_pct" => vec![p("pct", "Percent above the average (50 or 100)", 50., 50., 100., 50.), HOLD],
        "dgmf_bandini" | "dgmf_rsi3070_wave" | "dgmf_dual_bwave" | "dgmf_macd_sar" => vec![],
        "dgmf_pv_breakout" | "dgmf_hunt25" | "dgmf_rsi30_ema" => vec![HOLD],
        "dgmf_move20vol" => vec![p("move", "5-day move %", 20., 10., 40., 5.)],
        "dgmf_ma200_2vol" => vec![p("ma", "MA length", 200., 100., 300., 20.)],
        "dgmf_consol80" => vec![p("n", "Consolidation bars", 80., 40., 160., 10.), p("width", "Max width %", 10., 5., 25., 5.)],
        "dgmf_high60_trail" => vec![p("n", "Breakout length", 60., 20., 120., 10.), p("trail", "Trailing stop %", 10., 5., 25., 5.), p("prior", "1 = close above the prior n-day high, Ref(HHV(H,n),-1), as in Rajat Bose's exploration (D050225 p.983)", 0., 0., 1., 1.), p("filt", "1 = Jim Thorley's Uptrender filters: prior n-day high, MACD(12,26) above 0 and rising, close above the 13- and 34-day weighted averages, volume x close above 250,000 (D050225 p.624)", 0., 0., 1., 1.)],
        "dgmf_zz_double" => vec![p("pct", "Zig Zag %", 10., 5., 20., 1.), p("tol", "Two extremes within %", 4., 1., 10., 1.)],
        "dgmf_kst_below0" | "dgmf_debry_week" | "dgmf_mma_six" | "dgmf_dyn_zones" | "dgmf_hammer_cci" => vec![],
        "dgmf_trix_weekly" => vec![p("short_only", "1 = the short side only, as in A.J. Maas's filter (D050225 p.1348)", 0., 0., 1., 1.)],
        "dgmf_engulf_roc" | "dgmf_hammer2" => vec![HOLD],
        "dgmf_pfe_macd" => vec![p("level", "PFE level", 80., 50., 90., 5.)],
        "dgmf_barnes_ma" => vec![p("n", "Average length", 10., 5., 50., 5.), p("pct", "Band % of price", 1., 0., 5., 0.5), p("hold", "0 = flat in the 0 state (printed state, default); 1 = hold until the opposite state", 0., 0., 1., 1.)],
        "dgmf_gap_trade" => vec![p("gap", "Gap %", 1., 0.5, 3., 0.5)],
        "dgmf_bullfear_dx" => vec![p("n", "Range length", 20., 10., 50., 5.), p("dx", "DX level", 20., 5., 30., 5.)],
        "dgmf_adx_stoch" | "dgmf_rsi3up" => vec![HOLD],
        "dgmf_simplex" | "dgmf_confidence" | "dgmf_engulf_bear3" | "dgmf_ergodic_trend" | "dgmf_dblstoch" | "dgmf_dz_willr" => vec![],
        "dgmf_mick_breakout" => vec![p("trail", "Trailing stop %", 10., 5., 25., 5.)],
        "dgmf_buy_trigger" => vec![p("trig", "Trigger", 0.05, 0.02, 0.1, 0.01), p("target", "1 = sell at entry x (1 + today's EMA spread), as the MetaStock formula prints it (D050225 p.249)", 0., 0., 1., 1.)],
        "dgmf_j2l" => vec![p("n", "Regression length", 20., 5., 100., 5.), p("line", "Trigger line", 0., 0., 0.05, 0.01)],
        "dgmf_mcclellan_sum" => vec![p("entry", "1 = buy below -1300 (default); 2 = buy the +1900 bull-market start", 1., 1., 2., 1.)],
        "dgmf_barnes_accel" => vec![p("days", "Return average days", 10., 5., 30., 5.), p("hold", "0 = flat in the 0 state (printed state, default); 1 = hold until the opposite state", 0., 0., 1., 1.)],
        "dgmf_barnes_forecast" => vec![p("days", "Average days", 10., 5., 30., 5.), p("unit", "0 = 0.05 in price units (printed); 1 = 0.05 % of price", 0., 0., 1., 1.), p("hold", "0 = flat in the 0 state (printed state, default); 1 = hold until the opposite state", 0., 0., 1., 1.)],
        "dgmf_bdpl" => vec![p("short", "1 = the SELL level also sells short", 0., 0., 1., 1.)],
        "dgmf_greening01" => vec![p("o1", "opt1", -21., -34., -8., 13.), p("o2", "opt2", -38., -55., -21., 17.)],
        "dgmf_widner_sr" => vec![],
        "dgmf_greening02" => vec![p("o1", "opt1", 8., 3., 13., 5.), p("o2", "opt2", 8., 3., 13., 5.)],
        "dgmf_greening03" => vec![p("o1", "opt1", -3., -5., -1., 2.), p("o2", "opt2", -13., -21., -5., 8.)],
        "dgmf_greening04" => vec![p("o1", "opt1", 0., -5., 5., 5.), p("o2", "opt2", -5., -8., -2., 3.), p("tema", "Wave Tema period", 21., 8., 55., 1.)],
        "dgmf_greening_pv" => vec![p("tema", "Wave Tema period", 21., 8., 55., 1.)],
        "dgmf_greening05" => vec![p("o1", "opt1", -0.1, -0.3, 0., 0.1), p("o2", "opt2", -0.1, -0.3, 0., 0.1)],
        "dgmf_r2slope" => vec![p("test", "Printed test: 1 MFI+TSF, 2 CMO, 3 QStick, 4 CCI+TSF", 2., 1., 4., 1.), p("o1", "opt1", 0., -0.1, 0., 0.1), p("o2", "opt2", -0.1, -0.2, 0., 0.1)],
        "dgmf_tosc" => vec![p("n", "Look-back", 21., 3., 30., 1.), p("ent", "Entry value", 3., 0., 5., 1.)],
        "dgmf_tsf_osc" => vec![p("o1", "opt1", -1., -2., 0., 0.1), p("o2", "opt2", 1., 0., 2., 0.1), p("n", "TSF length", 5., 2., 8., 1.)],
        "dgmf_bianchi" => vec![p("o1", "opt1", 12., 5., 20., 1.), p("o2", "opt2", 13., 10., 16., 1.), p("o3", "opt3", 10., 5., 15., 1.), p("o4", "opt4", 24., 20., 29., 1.)],
        "dgmf_dsema" => vec![p("vol", "Minimum volume", 500000., 0., 1000000., 100000.)],
        "dgmf_swing_expert" => vec![p("tick", "Entry above the signal high", 0.01, 0., 1., 0.01), p("days", "Sessions held", 3., 1., 10., 1.)],
        "dgmf_gap1" => vec![],
        "dgmf_ipi" => vec![],
        _ => return None,
    };
    // dgmf_rsi9_divergence has no Close formula: ignoring the opposite signal would never exit
    if id != "dgmf_rsi9_divergence" && defs().iter().any(|s| s.id == id && s.dir == "Long/Short") { v.push(crate::books::msws::REVERSE_PARAM); }
    Some(v)
}

const HOLD: ParamDef = ParamDef { key: "hold", label: "Bars held (our choice: the book prints no exit)", def: 10., min: 1., max: 60., step: 1. };

// ------------------------------------------------------------------ simulator
struct Sig { el: Vec<bool>, xl: Vec<bool>, es: Vec<bool>, xs: Vec<bool> }
#[derive(Clone, Copy, Default)]
struct Exec { entry_open: bool, exit_open: bool, max_loss: Option<f64>, hold: Option<usize> }

/// A printed +1 / -1 / 0 state as a position: flat in the 0 state, or held until the opposite state (`hold`).
fn state_sig(up: Vec<bool>, dn: Vec<bool>, hold: bool) -> Sig {
    let not = |v: &[bool]| v.iter().map(|x| !x).collect::<Vec<bool>>();
    Sig { xl: if hold { dn.clone() } else { not(&up) }, xs: if hold { up.clone() } else { not(&dn) }, el: up, es: dn }
}
/// MetaStock Alert(cond, k): true on any of the last k bars.
fn within(cond: &[bool], k: usize) -> Vec<bool> { (0..cond.len()).map(|i| cond[i.saturating_sub(k - 1)..=i].iter().any(|x| *x)).collect() }
/// HHV(v,5) = HHV(v,13) / LLV(v,5) = LLV(v,13).
fn at_high(v: &[f64]) -> Vec<bool> { hhv(v, 5).iter().zip(hhv(v, 13)).map(|(a, b)| *a == b).collect() }
fn at_low(v: &[f64]) -> Vec<bool> { llv(v, 5).iter().zip(llv(v, 13)).map(|(a, b)| *a == b).collect() }
fn tema(v: &[f64], n: usize) -> Vec<f64> {
    let a = ema(v, n); let b = ema(&a, n); let d = ema(&b, n);
    (0..v.len()).map(|i| 3. * a[i] - 3. * b[i] + d[i]).collect()
}
/// MetaStock Mov(v,n,VAR), read as VIDYA on CMO(9).
fn vma(v: &[f64], n: usize) -> Vec<f64> { crate::books::chntt::vidya(v, 9, 2. / (n as f64 + 1.)) }
/// Greening's Tema StochRSI(n) - 0.5; `eps` is the 0.0001 printed in test 05.
fn tema_stoch_rsi(c: &[f64], n: usize, eps: f64) -> Vec<f64> {
    let r = rsi(c, n);
    let (hh, ll) = (hhv(&r, n), llv(&r, n));
    tema(&(0..c.len()).map(|i| (r[i] - ll[i]) / (eps + hh[i] - ll[i]) - 0.5).collect::<Vec<_>>(), n)
}
/// Widner's WSO (`lows`) or WRO: percent of the last 6 confirmed levels below the close.
fn widner_osc(x: &Ctx, lows: bool) -> Vec<f64> {
    let v = if lows { &x.l } else { &x.h };
    let ext = if lows { llv(v, 9) } else { hhv(v, 9) };
    let mut levels: Vec<f64> = vec![];
    (0..v.len()).map(|i| {
        // the printed PREVIOUS chain shifts only when the level value changes
        if i >= 8 && v[i - 4] == ext[i] && levels.last() != Some(&v[i - 4]) { levels.push(v[i - 4]); }
        if levels.len() < 6 { return NAN; }
        100. * levels[levels.len() - 6..].iter().filter(|&&l| l < x.c[i]).count() as f64 / 6.
    }).collect()
}
/// Widner's long system with the printed MetaStock stops, everything on the close.
fn widner(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (wso, wro) = (widner_osc(x, true), widner_osc(x, false));
    let (a, b) = (sma(&wso, 4), sma(&wro, 30));
    let c = &x.c;
    let (mut out, mut cur, mut reached) = (vec![], None::<(usize, f64)>, false);
    for i in from..=to {
        match cur {
            Some((e, px)) => {
                reached |= c[i] >= 1.02 * px;
                let peak = if i >= e + 10 { c[e..=i - 10].iter().copied().fold(px, f64::max) } else { px };
                let why = if c[i] <= 0.93 * px { "maximum loss 7%" } else if peak > px && c[i] <= px + 0.9 * (peak - px) { "trailing stop" } else if reached && c[i] <= px { "breakeven stop" } else { continue };
                out.push(crate::books::rbtie::mk(1., e, px, "close", i, c[i], why, false, i));
                cur = None;
            }
            // values are sixths: an exact tie is not "above"
            None => if wso[i] > a[i] + 1e-9 || b[i] > 95. + 1e-9 { cur = Some((i, c[i])); reached = false; },
        }
    }
    if let Some((e, px)) = cur { out.push(crate::books::rbtie::mk(1., e, px, "close", to, c[to], "open", true, to)); }
    out
}
/// Greening's price/volume binary wave PVBW01-04 (p.293-295), Tema smoothed.
fn pv_wave(x: &Ctx, period: usize) -> Vec<f64> {
    let (c, h, l) = (&x.c, &x.h, &x.l);
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(NAN)).collect();
    let (v2, v3, v21) = (sma(&v, 2), sma(&v, 3), sma(&v, 21));
    let spans = [8, 21, 55, 233];
    let ex = |s: &[f64], hi: bool| spans.map(|k| if hi { hhv(s, k) } else { llv(s, k) });
    let (hl, hh, lh, ll) = (ex(l, true), ex(h, true), ex(h, false), ex(l, false));
    let raw: Vec<f64> = (0..c.len()).map(|i| {
        if i < 233 || !fin(v21[i]) { return NAN; }
        let mut s = 0.;
        for (k, w) in [2., 2., 1.].into_iter().enumerate() {
            for (m, sign) in [(&hl, 1.), (&hh, 1.), (&lh, -1.), (&ll, -1.)] { if m[k][i] == m[k + 1][i] { s += sign * w; } }
        }
        if v3[i] > 1.02 * v21[i] && c[i] > h[i - 1] { s += 2.; }
        if v2[i] > 1.02 * v21[i] {
            if c[i] < l[i - 1] { s -= 2.; }
            if h[i] >= hh[3][i] { s += 3.; }
            if l[i] <= ll[3][i] { s -= 3.; }
        }
        s + (2. * (c[i] - c[i - 21]) + 2. * (c[i] - c[i - 55]) + (c[i] - c[i - 233])) / c[i]
    }).collect();
    tema(&raw, period)
}
fn new_trade(dir: f64, i: usize, px: f64, sig: usize, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: sig, open: false, exits: vec![] }
}

/// MetaStock System Tester, 7.2 manual "Order of Evaluation": while in a position an opposite Enter (when `reverse`)
/// closes it and the entry step below opens the other side on the same bar; then the Close rule. The max-loss stop is an
/// intraday price and is checked first (the systems that use it are long only).
fn simulate(x: &Ctx, from: usize, to: usize, s: &Sig, e: Exec, reverse: bool) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    let mut entry_sig = 0usize; // bar of the entry signal
    let mut pend_exit = false;
    let mut pend_why = "Close rule";
    let mut pend_entry: Option<(f64, usize)> = None;
    for i in from..=to {
        // 1. orders at the open
        if pend_exit {
            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = x.o[i]; t.signal_i = i - 1; t.reason = format!("{pend_why} · next open"); out.push(t); }
            pend_exit = false;
        }
        if let Some((d, sg)) = pend_entry.take() { cur = Some(new_trade(d, i, x.o[i], sg, "open")); entry_sig = sg; }
        // 2. intraday max-loss stop
        let mut exited_dir = 0.;
        if let (Some(ml), Some(t)) = (e.max_loss, cur.as_ref()) {
            let ep = t.legs[0].px;
            let (hit, px) = if t.dir > 0. { let st = ep * (1. - ml); (x.l[i] <= st, x.o[i].min(st)) } else { let st = ep * (1. + ml); (x.h[i] >= st, x.o[i].max(st)) };
            if hit && !(t.entry_kind == "close" && t.legs[0].i == i) {
                let mut t = cur.take().unwrap();
                t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = "Maximum loss stop".into(); exited_dir = t.dir; out.push(t);
            }
        }
        // 3. close-of-bar rules
        if let Some(t) = cur.as_ref() {
            let live = if t.entry_kind == "close" { i > t.legs[0].i } else { i >= t.legs[0].i };
            let rule = if t.dir > 0. { s.xl[i] } else { s.xs[i] };
            let opp = reverse && if t.dir > 0. { s.es[i] } else { s.el[i] };
            let timed = e.hold.is_some_and(|h| i >= entry_sig + h);
            if live && (rule || opp || timed) {
                let why = if rule { "Close rule" } else if opp { "reversed by the opposite Enter" } else { "Bars in trade" };
                if e.exit_open {
                    if i < to { pend_exit = true; pend_why = why; exited_dir = t.dir; }
                } else {
                    let mut t = cur.take().unwrap();
                    t.exit_i = i; t.exit_px = x.c[i]; t.signal_i = i; t.reason = format!("{why} · close"); exited_dir = t.dir; out.push(t);
                }
            }
        }
        // 4. entries (flat, or exiting; never the same direction on the exit bar)
        if (cur.is_none() || pend_exit) && pend_entry.is_none() {
            let want = if s.el[i] && exited_dir <= 0. { 1. } else if s.es[i] && exited_dir >= 0. { -1. } else { 0. };
            if want != 0. {
                if e.entry_open {
                    if i < to { pend_entry = Some((want, i)); }
                } else if cur.is_none() {
                    cur = Some(new_trade(want, i, x.c[i], i, "close")); entry_sig = i;
                }
            }
        }
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

fn bools(n: usize, f: impl Fn(usize) -> bool) -> Vec<bool> { (0..n).map(f).collect() }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from >= to || to >= x.r.len() { return None; }
    if defs().iter().find(|s| s.id == id).map(|s| s.status) != Some(Status::Live) { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(NAN, |d| d.def));
    let u = |k: &str| g(k).round().max(1.) as usize;
    let n = x.c.len();
    let (c, h, l, o) = (&x.c, &x.h, &x.l, &x.o);
    if id == "dgmf_widner_sr" { return Some(widner(x, from, to)); }
    let close = Exec::default();
    let no = vec![false; n];
    let (sig, ex): (Sig, Exec) = match id {
        "dgmf_200dma_1pt" | "dgmf_200dma_3pt" => {
            let ma = sma(c, u("ma")); let pts = g("pts"); let off = g("off");
            let llv15 = llv(c, u("llv"));
            let hh_ll = hhv(&llv15, u("llv"));
            let el = if id == "dgmf_200dma_1pt" { bools(n, |i| fin(ma[i]) && c[i] >= ma[i] + x.dollars(i, pts)) } else { no.clone() };
            let xl = if id == "dgmf_200dma_1pt" {
                let hh = hhv(c, u("hhv")); let fr = g("frac");
                bools(n, |i| i >= 1 && ((fin(llv15[i - 1]) && c[i] <= llv15[i - 1] - off) || (fin(hh[i]) && c[i] <= fr * hh[i])))
            } else { no.clone() };
            let es = bools(n, |i| fin(ma[i]) && c[i] <= ma[i] - x.dollars(i, pts));
            let xs = bools(n, |i| fin(hh_ll[i]) && c[i] >= hh_ll[i] + off);
            (Sig { el, xl, es, xs }, close)
        }
        "dgmf_ma200_pct" => {
            let ma = sma(c, 200); let k = 1. + g("pct") / 100.;
            (Sig { el: no.clone(), xl: no.clone(), es: bools(n, |i| fin(ma[i]) && c[i] >= ma[i] * k), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_bandini" => {
            let mut m = vec![sma(c, 2)];
            for _ in 1..10 { let nx = sma(&m[m.len() - 1], 2); m.push(nx); }
            let up = |i: usize| m.windows(2).all(|w| w[0][i] > w[1][i]);
            (Sig { el: bools(n, up), xl: bools(n, |i| fin(m[9][i]) && !up(i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_pv_breakout" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(NAN)).collect(); let va = ema(&v, 50);
            (Sig { el: bools(n, |i| i >= 1 && c[i] >= 1.05 * c[i - 1] && v[i] >= 1.5 * va[i]), xl: no.clone(), es: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_rsi3070_wave" => {
            let r = rsi(c, 10); let (lo, hi) = (konst(30., n), konst(70., n));
            let el = bools(n, |i| cross(&r, &lo, i)); let es = bools(n, |i| cross(&hi, &r, i));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_dual_bwave" => {
            let tp: Vec<f64> = (0..n).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
            let a = zip(&sma(c, 2), &sma(c, 10), |a, b| a - b); let b = zip(&sma(&tp, 5), &sma(&tp, 20), |a, b| a - b);
            // Equal oscillators differ only by rounding: snap them together (R4 #920), so no false cross.
            let b: Vec<f64> = (0..n).map(|i| if (a[i] - b[i]).abs() <= 1e-9 * c[i] { a[i] } else { b[i] }).collect();
            let el = bools(n, |i| cross(&a, &b, i)); let es = bools(n, |i| cross(&b, &a, i));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_macd_sar" => {
            let m = zip(&ema(c, 12), &ema(c, 26), |a, b| a - b); let t = ema(&m, 9); let s = crate::books::msws::sar(x, 0.02, 0.2);
            let ok = |i: usize| fin(m[i]) && fin(t[i]) && fin(s[i]);
            (Sig { el: bools(n, |i| ok(i) && m[i] > t[i] && s[i] < c[i]), xl: bools(n, |i| ok(i) && m[i] < t[i]),
                   es: bools(n, |i| ok(i) && m[i] < t[i] && s[i] > c[i]), xs: bools(n, |i| ok(i) && m[i] > t[i]) }, close)
        }
        "dgmf_hunt25" => {
            let ma = sma(c, 25); let d = zip(c, &ma, |a, b| a - b); let w = hhv(&sma(&back(&d, 1), 3), 19); let top = hhv(c, 260);
            (Sig { el: bools(n, |i| i >= 1 && d[i] > 0. && d[i - 1] <= 0. && w[i] <= 0. && c[i] < 0.8 * top[i]), xl: no.clone(), es: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_rsi30_ema" => {
            let (a, b, r) = (ema(c, 5), ema(c, 200), rsi(c, 14)); let lv = konst(30., n);
            (Sig { el: bools(n, |i| c[i] > a[i] && c[i] > b[i] && cross(&r, &lv, i)), xl: no.clone(), es: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_move20vol" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(NAN)).collect();
            let (v5, v60) = (sma(&v, 5), back(&sma(&v, 60), 5)); let r = roc_pct(c, 5); let m = g("move");
            let el = bools(n, |i| r[i] >= m && v5[i] >= 2. * v60[i]); let es = bools(n, |i| r[i] <= -m && v5[i] >= 2. * v60[i]);
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_ma200_2vol" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(NAN)).collect();
            let ma = sma(c, u("ma")); let va = sma(&v, u("ma"));
            let ok = |i: usize| i >= 5 && fin(ma[i - 5]) && x.printed(i, c[i]) > 5. && v[i] > 2. * va[i];
            let el = bools(n, |i| ok(i) && c[i] > ma[i] && c[i - 5] < ma[i - 5]); let es = bools(n, |i| ok(i) && c[i] < ma[i] && c[i - 5] > ma[i - 5]);
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_consol80" => {
            let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(NAN)).collect();
            let (v5, v60) = (sma(&v, 5), back(&sma(&v, 60), 5));
            let (hh, ll) = (hhv(c, u("n")), llv(c, u("n"))); let cong = zip(&hh, &ll, |a, b| 100. * (a - b) / b); let w = g("width");
            let base = |i: usize| i >= 5 && cong[i - 5] < w && cong[i] >= w && v5[i] >= 1.5 * v60[i];
            let el = bools(n, |i| base(i) && c[i] > hh[i - 5]); let es = bools(n, |i| base(i) && c[i] < ll[i - 5]);
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_high60_trail" => {
            let k = u("n"); let filt = g("filt") >= 0.5; let prev = back(&hhv(h, if filt || g("prior") >= 0.5 { k } else { k - 1 }), 1); let top = hhv(h, k); let tr = 1. - g("trail") / 100.;
            let (fa, sl, w13, w34) = (ema(c, 12), ema(c, 26), wma(c, 13), wma(c, 34));
            let ok = |i: usize| { let y = fa[i] - sl[i]; y > 0. && y > fa[i - 1] - sl[i - 1] && c[i] > w13[i] && c[i] > w34[i] && x.r[i].volume.map_or(false, |v| v * x.printed(i, c[i]) > 250_000.) };
            let el = bools(n, |i| i >= 1 && c[i] > prev[i] && c[i - 1] < prev[i] && h[i] == top[i] && (!filt || ok(i)));
            let mut xl = vec![false; n]; let mut peak = NAN;
            // the trail follows the highest close since the entry bar (p.135 tool works off closes)
            for i in from..=to {
                if !fin(peak) { if el[i] { peak = c[i]; } continue; }
                if c[i] <= tr * peak { xl[i] = true; peak = NAN; continue; }
                peak = peak.max(c[i]);
            }
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_zz_double" => {
            // confirmed turns only: (price, bar) lists grow as closes move pct away from the running extreme
            let k = g("pct") / 100.; let tol = g("tol") / 100.;
            let (mut el, mut es) = (no.clone(), no.clone());
            let (mut pk, mut tr): (Vec<(f64, usize)>, Vec<(f64, usize)>) = (vec![], vec![]);
            let (mut dir, mut hi, mut lo) = (0i8, (c[0], 0usize), (c[0], 0usize));
            for i in 1..n {
                if c[i] > hi.0 { hi = (c[i], i); }
                if c[i] < lo.0 { lo = (c[i], i); }
                if dir >= 0 && c[i] <= hi.0 * (1. - k) { pk.push(hi); dir = -1; lo = (c[i], i); }
                else if dir <= 0 && c[i] >= lo.0 * (1. + k) { tr.push(lo); dir = 1; hi = (c[i], i); }
                let twin = |v: &[(f64, usize)]| v.len() >= 2 && { let (a, b) = (v[v.len() - 1], v[v.len() - 2]); (a.0 / b.0 - 1.).abs() < tol && a.1 >= b.1 + 10 };
                if let Some(&(p1, _)) = pk.last() { el[i] = twin(&tr) && c[i] > p1 && c[i - 1] <= p1; }
                if let Some(&(t1, _)) = tr.last() { es[i] = twin(&pk) && c[i] < t1 && c[i - 1] >= t1; }
            }
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_kst_below0" => {
            let (a, b, d, e) = (sma(&roc_pct(c, 10), 10), sma(&roc_pct(c, 15), 10), sma(&roc_pct(c, 20), 10), sma(&roc_pct(c, 30), 15));
            let kst: Vec<f64> = (0..n).map(|i| a[i] + 2. * b[i] + 3. * d[i] + 4. * e[i]).collect(); let m = sma(&kst, 10);
            (Sig { el: bools(n, |i| i >= 1 && kst[i] > m[i] && kst[i] < 0. && kst[i - 1] < m[i - 1]), xl: bools(n, |i| cross(&m, &kst, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_debry_week" => {
            let wd: Vec<u32> = x.r.iter().map(|r| crate::books::cbpst::weekday(&r.date)).collect();
            // +1 / -1: the position to hold over the next bar
            let want: Vec<f64> = (0..n).map(|i| {
                let k = wd[i] as usize; // 1 = Monday
                if !(1..=4).contains(&k) || i < k { return 0.; }
                if (0..k).any(|j| wd[i - j] as usize != k - j) { return 0.; }
                let d: Vec<f64> = (0..k).rev().map(|j| (c[i - j] - c[i - j - 1]).signum() * if c[i - j] == c[i - j - 1] { 0. } else { 1. }).collect();
                if d.iter().any(|v| *v == 0.) { return 0.; }
                match k {
                    1 => -d[0],
                    3 if d[1] == d[0] && d[2] != d[0] => d[2],
                    4 if d.iter().all(|v| *v == d[0]) => d[0],
                    4 if d[1] != d[0] && d[2] == d[0] && d[3] == d[0] => d[2],
                    _ => 0.,
                }
            }).collect();
            (Sig { el: bools(n, |i| want[i] > 0.), es: bools(n, |i| want[i] < 0.), xl: bools(n, |i| want[i] <= 0.), xs: bools(n, |i| want[i] >= 0.) }, close)
        }
        "dgmf_engulf_roc" => {
            let o = &x.o; let roc = roc_pct(c, 60); let st = stoch(x, 9, 1);
            let within = |f: &dyn Fn(usize) -> bool, i: usize| (i.saturating_sub(5)..=i).any(f);
            let bear = |j: usize| j >= 1 && c[j - 1] > o[j - 1] && c[j] < o[j] && o[j] >= c[j - 1] && c[j] <= o[j - 1];
            let bull = |j: usize| j >= 1 && c[j - 1] < o[j - 1] && c[j] > o[j] && o[j] <= c[j - 1] && c[j] >= o[j - 1];
            let es = bools(n, |i| within(&bear, i) && within(&|j| roc[j] > 15., i) && within(&|j| st[j] > 90., i));
            let el = bools(n, |i| within(&bull, i) && within(&|j| roc[j] < -15., i) && within(&|j| st[j] < 10., i));
            (Sig { el, es, xl: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_mma_six" => {
            let pairs = [(3, 30), (5, 35), (8, 40), (10, 45), (12, 50), (15, 60)];
            let mut tot = vec![0.; n];
            for (a, b) in pairs {
                let (f, sl) = (ema(c, a), ema(c, b));
                for i in 0..n { tot[i] += if !fin(sl[i]) { NAN } else if f[i] > sl[i] { 1. } else { -1. }; }
            }
            let zero = konst(0., n);
            (Sig { el: bools(n, |i| cross(&tot, &zero, i)), xl: bools(n, |i| cross(&zero, &tot, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_trix_weekly" => {
            // weekly closes at each week's last bar (known from the calendar), orders on that bar
            let wk: Vec<i64> = x.r.iter().map(|r| (crate::books::cbpst::day_number(&r.date) + 3).div_euclid(7)).collect();
            let ends: Vec<usize> = (0..n).filter(|&i| if i + 1 < n { wk[i + 1] != wk[i] } else { crate::books::cbpst::weekday(&x.r[i].date) == 5 }).collect();
            let w: Vec<f64> = ends.iter().map(|&i| c[i]).collect();
            let t3 = ema(&ema(&ema(&w, 3), 3), 3);
            let trix: Vec<f64> = (0..w.len()).map(|k| if k >= 1 { 100. * (t3[k] / t3[k - 1] - 1.) } else { NAN }).collect();
            let avg = linreg(&trix, 8).0;
            let (mut el, mut es) = (no.clone(), no.clone());
            for k in 1..w.len() {
                let (a, b, m, pm) = (trix[k], trix[k - 1], avg[k], avg[k - 1]);
                el[ends[k]] = a < m && b > pm && a > 0. && a < 2.;
                es[ends[k]] = a > m && b < pm && a < 0. && a > -2.;
            }
            let (xl, xs) = (es.clone(), el.clone());
            if g("short_only") >= 0.5 { el = no.clone(); }
            (Sig { xl, xs, el, es }, close)
        }
        "dgmf_pfe_macd" => {
            let step: Vec<f64> = (0..n).map(|i| if i >= 1 { ((c[i] - c[i - 1]).powi(2) + 1.).sqrt() } else { NAN }).collect();
            let path = sum(&step, 9);
            let raw: Vec<f64> = (0..n).map(|i| if i >= 9 { let d = c[i] - c[i - 9]; 100. * if d > 0. { 1. } else { -1. } * (d * d + 100.).sqrt() / path[i] } else { NAN }).collect();
            let pfe = ema(&raw, 5);
            let macd = zip(&ema(c, 4), &ema(c, 35), |a, b| a - b); let sig = ema(&macd, 5); let r = rsi(c, 9);
            let (lo, hi) = (konst(-g("level"), n), konst(g("level"), n));
            let el = bools(n, |i| cross(&pfe, &lo, i) && cross(&macd, &sig, i) && r[i] > r[i - 1] && c[i] - x.l[i] < c[i - 1] - x.l[i - 1]);
            (Sig { el, xl: bools(n, |i| cross(&hi, &pfe, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_dyn_zones" => {
            let r = rsi(c, 9); let (m, d) = (sma(&r, 70), sd(&r, 70));
            let (lo, up) = (zip(&m, &d, |m, d| m - 1.3185 * d), zip(&m, &d, |m, d| m + 1.3185 * d));
            let (el, es) = (bools(n, |i| cross(&r, &lo, i)), bools(n, |i| cross(&up, &r, i)));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_hammer2" => {
            let tr: Vec<f64> = true_range(x.r); let atr = wilder(&tr, 10);
            let pos = |i: usize| (c[i] - x.l[i]) / (h[i] - x.l[i]);
            let el = bools(n, |i| i >= 1 && pos(i - 1) <= 0.30 && pos(i) >= 0.70 && tr[i - 1] > atr[i] && tr[i] >= atr[i]);
            (Sig { el, xl: no.clone(), es: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_hammer_cci" => {
            let k = cci(x, 11); let o = &x.o;
            let ham = |i: usize| { let body = (c[i] - o[i]).abs(); h[i] > x.l[i] && o[i].min(c[i]) - x.l[i] >= 2. * body && h[i] - o[i].max(c[i]) <= body };
            let down = |i: usize, v: f64| i >= 1 && k[i] < v && k[i - 1] > v;
            let up = |i: usize, v: f64| i >= 1 && k[i] > v && k[i - 1] < v;
            (Sig { el: bools(n, |i| ham(i) && k[i] < -50.), xl: bools(n, |i| down(i, 80.) || down(i, -80.)),
                   es: bools(n, |i| ham(i) && k[i] > 50.), xs: bools(n, |i| up(i, -80.) || down(i, 80.)) }, close)
        }
        "dgmf_mcclellan_sum" => {
            let Some((past, ad)) = super::history(x, &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"]) else { return Some(vec![]) };
            let net = zip(&ad[0], &ad[1], |a, d| a - d);
            let (a, b) = (ema(&net, 19), ema(&net, 39));
            let mut run = 0.;
            let all: Vec<f64> = zip(&a, &b, |a, b| a - b).iter().map(|v| if fin(*v) { run += v; run } else { NAN }).collect();
            let start = g("entry") == 2.;
            let (mut low, mut bull) = (f64::INFINITY, vec![false; all.len()]);
            for i in 1..all.len() {
                if all[i] < low { low = all[i]; }
                if all[i - 1] <= 1900. && all[i] > 1900. { bull[i] = all[i] - low > 3600.; low = all[i]; }
            }
            let s = &all[past..];
            let (lo, hi) = (konst(-1300., n), konst(1600., n));
            let el = if start { bull[past..].to_vec() } else { bools(n, |i| cross(&lo, s, i)) };
            let xl = if start { bools(n, |i| cross(&hi, s, i)) } else { bools(n, |i| cross(s, &hi, i)) };
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_barnes_accel" => {
            let r = zip(c, &back(c, 1), |a, b| a / b - 1.);
            let a = ema(&r, u("days"));
            let d = ema(&zip(&a, &back(&a, 1), |a, b| a - b), 20);
            (state_sig(bools(n, |i| d[i] > 0.0001), bools(n, |i| d[i] < -0.0001), g("hold") == 1.), close)
        }
        "dgmf_barnes_forecast" => {
            let m = ema(c, u("days"));
            let pct = g("unit") == 1.;
            let f: Vec<f64> = (0..n).map(|i| if i == 0 { NAN } else if pct { (m[i] - m[i - 1]) / c[i] * 100. } else { m[i] - m[i - 1] }).collect();
            (state_sig(bools(n, |i| f[i] > 0.05), bools(n, |i| f[i] < -0.05), g("hold") == 1.), close)
        }
        "dgmf_bdpl" => {
            let d = zip(c, &back(c, 1), |a, b| a - b);
            let (md, ms) = (sma(&d, 21), sma(&zip(&d, &d, |a, b| a * b), 21));
            let mut run = 0.;
            let f: Vec<f64> = (0..n).map(|i| if !fin(ms[i]) { NAN } else {
                run += if md[i] > 0. { 1. } else { -1. } * (ms[i] + 1.).sqrt() + (d[i] * d[i] + 1.).sqrt() * if d[i] > 0. { 1. } else { -1. };
                run }).collect();
            let (hh, ll, old) = (hhv(&f, 21), llv(&f, 21), back(&f, 21));
            let v: Vec<f64> = (0..n).map(|i| (f[i] - old[i]) / (hh[i] - ll[i])).collect();
            let (el, out) = (bools(n, |i| v[i] <= -1.), bools(n, |i| v[i] >= 1.));
            let es = if g("short") == 1. { out.clone() } else { no.clone() };
            (Sig { xs: el.clone(), el, es, xl: out }, close)
        }
        "dgmf_greening01" => {
            let lr = linreg(c, 34).1;
            let sc = tema(&zip(&lr, c, |s, c| 10000. * s / c), 34);
            let tm = tema(&crate::books::atm03::mfi(x, 55), 55);
            let cor = linreg(c, 21).3;
            let flat = within(&bools(n, |i| cor[i] * cor[i] < 0.15), 13);
            let (su, sd, tu, td) = (at_high(&sc), at_low(&sc), at_high(&tm), at_low(&tm));
            let vma = vma(c, 55);
            let (vu, vd) = (at_high(&vma), at_low(&vma));
            let (o1, o2) = (g("o1"), g("o2"));
            (Sig { el: bools(n, |i| flat[i] && sc[i] > o1 && su[i] && tu[i]),
                   xl: bools(n, |i| tm[i] < 50. && sc[i] < o1 && sd[i] && td[i]),
                   es: bools(n, |i| flat[i] && sc[i] < o2 && sd[i] && td[i] && tm[i] < 50. && vd[i]),
                   xs: bools(n, |i| vu[i] && tm[i] > 50.) }, close)
        }
        "dgmf_greening02" => {
            let terms = [
                (tema(&super::murphy::demand_index(x).iter().map(|v| 100. * v).collect::<Vec<_>>(), 21), 5., -13.),
                (tema(&zip(&linreg(c, 34).1, c, |s, c| 10000. * s / c), 34), 5., -13.),
                (tema(&cci(x, 21), 21), 5., -13.),
                (tema(&roc_pct(c, 21), 21), 2., -2.),
                (tema(&crate::books::atm03::mfi(x, 21), 21).iter().map(|v| v - 50.).collect(), 5., -5.),
                (tema(&crate::books::atm03::cmo(c, 21), 21), 5., -5.),
            ];
            let (m21, m55, m233) = (vma(c, 21), vma(c, 55), vma(c, 233));
            let (mu, md) = (at_high(&m233), at_low(&m233));
            let cor = linreg(c, 21).3;
            let raw: Vec<f64> = (0..n).map(|i| {
                if !fin(cor[i]) || !fin(m233[i]) || terms.iter().any(|t| !fin(t.0[i])) { return NAN; }
                let mut s: f64 = terms.iter().map(|(v, up, dn)| if v[i] > *up { 1. } else if v[i] < *dn { -1. } else { 0. }).sum();
                if m21[i] > m55[i] && mu[i] { s += 1. } else if m21[i] < m55[i] && md[i] { s -= 1. }
                let r2 = cor[i] * cor[i];
                s * if r2 > 0.8 { 5. } else if r2 > 0.6 { 3. } else if r2 > 0.4 { 2. } else if r2 > 0.2 { 1. } else { 0.5 }
            }).collect();
            let w = tema(&raw, 21);
            let q = tema(&sma(&zip(c, o, |c, o| c - o), 34), 34);
            let (h21, h55, l21, l55) = (vma(h, 21), vma(h, 55), vma(l, 21), vma(l, 55));
            let (o1, o2) = (g("o1"), g("o2"));
            let (avg, low) = (sma(&w, 8), konst(-o2, n));
            let up = within(&bools(n, |i| cross(&w, &avg, i)), 21);
            let dn = within(&bools(n, |i| cross(&low, &w, i)), 8);
            let (qu, lu) = (at_high(&q), at_low(&l21));
            (Sig { el: bools(n, |i| up[i] && qu[i] && h21[i] > h55[i]),
                   xl: bools(n, |i| w[i] < -o1 && q[i] < 0. && lu[i]),
                   es: bools(n, |i| i > 0 && dn[i] && q[i] < -0.1 && c[i] < l[i - 1] && l21[i] < l55[i]),
                   xs: bools(n, |i| w[i] > 0. && q[i] > 0.08) }, close)
        }
        "dgmf_greening03" => {
            let (pdi, mdi, adx) = dmi(x, 13);
            let w = tema(&zip(&pdi, &mdi, |a, b| a - b), 13);
            let (o1, o2) = (konst(g("o1"), n), konst(g("o2"), n));
            let up = within(&bools(n, |i| cross(&w, &o1, i)), 13);
            let dn = within(&bools(n, |i| cross(&o2, &w, i)), 8);
            let vd = at_low(&vma(l, 55));
            (Sig { el: bools(n, |i| up[i] && (-2. ..=4.).contains(&(mdi[i] - adx[i])) && (8. ..=21.).contains(&adx[i])),
                   xl: bools(n, |i| w[i] < o1[i] && mdi[i] > 21. && vd[i]),
                   es: bools(n, |i| dn[i] && adx[i] > 34.),
                   xs: bools(n, |i| w[i] > 13.) }, close)
        }
        "dgmf_greening04" => {
            let w = pv_wave(x, u("tema"));
            let st = tema_stoch_rsi(c, 21, 0.);
            let (o1, o2, z) = (g("o1"), g("o2"), konst(0., n));
            let l1 = konst(o1, n);
            (Sig { el: bools(n, |i| (cross(&w, &l1, i) && st[i] > 0.) || (cross(&st, &z, i) && w[i] > 0.)),
                   xl: bools(n, |i| w[i] < -o1 && st[i] < 0.),
                   es: bools(n, |i| w[i] < o2 && st[i] < 0.1 * o2),
                   xs: bools(n, |i| w[i] > 0. && st[i] > 0.) }, close)
        }
        "dgmf_greening_pv" => {
            let w = pv_wave(x, u("tema")); let z = konst(0., n);
            let (el, es) = (bools(n, |i| cross(&w, &z, i)), bools(n, |i| cross(&z, &w, i)));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_greening05" => {
            let (s, lg) = (tema_stoch_rsi(c, 13, 0.0001), tema_stoch_rsi(c, 55, 0.0001));
            let (o1, o2) = (konst(g("o1"), n), konst(g("o2"), n));
            let a = within(&bools(n, |i| cross(&s, &o1, i)), 21);
            let b = within(&bools(n, |i| cross(&lg, &o1, i)), 13);
            let d = within(&bools(n, |i| cross(&o2, &lg, i)), 13);
            let v = vma(c, 21);
            let old = back(&v, 8);
            (Sig { el: bools(n, |i| (a[i] && lg[i] < 0. && v[i] > old[i]) || (b[i] && s[i] > 0.)),
                   es: bools(n, |i| d[i] && v[i] < old[i]), xl: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_r2slope" => {
            let test = u("test");
            let lr = linreg(c, 34).1;
            let cor = linreg(c, 21).3;
            let low = bools(n, |i| cor[i] * cor[i] < 0.15);
            let (f21, f13) = (within(&low, 21), within(&low, 13));
            let (o1, o2) = (g("o1"), g("o2"));
            let (su, sd) = (at_high(&lr), at_low(&lr));
            let tsf = |len| { let (v, s, _, _) = linreg(c, len); zip(&v, &s, |v, s| v + s) };
            let (t55, t144) = (tsf(55), tsf(144));
            let (a55, b55, a144, b144) = (at_high(&t55), at_low(&t55), at_high(&t144), at_low(&t144));
            let (top, bot) = { let (h5, l5) = (hhv(c, 5), llv(c, 5)); (bools(n, |i| c[i] >= h5[i]), bools(n, |i| c[i] <= l5[i])) };
            let k = match test { 1 => crate::books::atm03::mfi(x, 55), 2 => crate::books::atm03::cmo(c, 55), 3 => sma(&zip(c, o, |c, o| c - o), 55), _ => cci(x, 55) };
            let (ku, kd) = (at_high(&k), at_low(&k));
            let el = bools(n, |i| f21[i] && lr[i] > o1 && su[i] && match test {
                1 => ku[i] && a55[i], 2 => k[i] > 0. && top[i], 3 => k[i] > o1 && ku[i] && top[i], _ => ku[i] && k[i] > 0. && a55[i] && top[i] });
            let xl = bools(n, |i| lr[i] < o1 && match test {
                1 => b55[i], 2 => k[i] < 0. && bot[i], 3 => k[i] < o1 && bot[i], _ => b55[i] && k[i] < 0. && bot[i] });
            let es = bools(n, |i| f13[i] && lr[i] < o2 && sd[i] && match test {
                1 => kd[i] && b144[i], 2 => k[i] < 0. && bot[i], 3 => k[i] < o2 && kd[i] && bot[i], _ => kd[i] && b144[i] && bot[i] });
            let xs = bools(n, |i| match test {
                1 => a144[i], 2 => lr[i] > o2 && k[i] > 0. && top[i], 3 => lr[i] > o2 && k[i] > o2 && top[i], _ => a144[i] && top[i] });
            (Sig { el, xl, es, xs }, close)
        }
        "dgmf_tosc" => {
            let len = u("n"); let a = 2. / (len as f64 + 1.);
            let (mut bot, mut r) = (vec![0.; n], vec![0.; n]);
            for i in 0..n {
                // PREV inside each line is that line's own last value; before bar `len` it is the close
                let pb = if i + 1 < len || i == 0 { c[i] } else { bot[i - 1] };
                bot[i] = (1. - a) * pb + c[i];
                let pr = if i + 1 < len || i == 0 { c[i] } else { r[i - 1] };
                r[i] = (1. - a) * pr + a * (c[i] + bot[i] - if i > 0 { bot[i - 1] } else { bot[i] }).abs();
            }
            let t = zip(&r, &ema(c, len), |r, m| r - m);
            let (dn, up) = (konst(-g("ent"), n), konst(g("ent"), n));
            let (el, es) = (bools(n, |i| i >= 3 * len && cross(&t, &dn, i)), bools(n, |i| i >= 3 * len && cross(&up, &t, i)));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_tsf_osc" => {
            let (v, s, _, _) = linreg(c, u("n"));
            let prev = back(&zip(&v, &s, |v, s| v + s), 1);
            let q = zip(c, &prev, |c, t| (c - t) / c * 100.);
            let (a, b) = (konst(g("o1"), n), konst(g("o2"), n));
            let (dn, up) = (bools(n, |i| cross(&a, &q, i)), bools(n, |i| cross(&q, &b, i)));
            (Sig { el: dn.clone(), xl: up.clone(), es: up, xs: dn }, close)
        }
        "dgmf_bianchi" => {
            let mid = zip(&hhv(c, u("o1")), &llv(c, u("o1")), |a, b| (a + b) / 2.);
            let (a, b) = (ema(&mid, u("o1")), ema(&mid, u("o2")));
            let mo = ema(&zip(c, &back(c, u("o3")), |c, p| (100. * c / p).abs()), u("o4"));
            let rising = |i: usize| i > 0 && mo[i] > mo[i - 1];
            let (el, es) = (bools(n, |i| cross(&a, &b, i) && rising(i)), bools(n, |i| cross(&b, &a, i) && rising(i)));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_dsema" => {
            let mp = zip(h, l, |h, l| (h + l) / 2.);
            let (a, b) = (ema(&ema(&mp, 4), 4), ema(&ema(&mp, 8), 8));
            let adx = dmi(x, 14).2; let avg = ema(&adx, 8);
            let minv = g("vol");
            let mut out = vec![];
            let mut cur: Option<Trade> = None;
            let mut pend: Option<(usize, f64, f64)> = None; // signal bar, side, stop level
            for i in from..=to {
                if let Some((k, d, px)) = pend {
                    if i > k + 3 { pend = None; }
                    else if (d > 0. && h[i] >= px) || (d < 0. && l[i] <= px) {
                        let fill = if d > 0. { o[i].max(px) } else { o[i].min(px) };
                        if cur.as_ref().map_or(true, |t| t.dir != d) {
                            if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = fill; t.reason = "Opposite stop filled".into(); out.push(t); }
                            cur = Some(new_trade(d, i, fill, k, "stop"));
                        }
                        pend = None;
                    }
                }
                let ok = x.r[i].volume.map_or(false, |v| v >= minv) && adx[i] > avg[i];
                if ok && cross(&a, &b, i) { pend = Some((i, 1., h[i] + 0.05)); }
                else if ok && cross(&b, &a, i) { pend = Some((i, -1., l[i] - 0.05)); }
            }
            if let Some(mut t) = cur { t.exit_i = to; t.exit_px = c[to]; t.open = true; out.push(t); }
            return Some(out);
        }
        "dgmf_swing_expert" => {
            // (high, low) of the previous rally or reaction day; other days leave it standing
            let (mut rh, mut rl) = (h[0], l[0]);
            let (mut rally, mut in_out) = (vec![false; n], vec![false; n]);
            for i in 1..n {
                rally[i] = h[i] > rh && l[i] >= rl;
                let reaction = h[i] <= rh && l[i] < rl;
                in_out[i] = (h[i] <= rh && l[i] >= rl) || (h[i] > rh && l[i] < rl);
                if rally[i] || reaction { rh = h[i]; rl = l[i]; }
            }
            let (tick, days) = (g("tick"), u("days"));
            let mut out: Vec<Trade> = vec![];
            let mut cur: Option<(Trade, f64)> = None; // trade, stop
            for i in from..=to {
                if cur.is_none() && i > from && i >= 2 && rally[i - 1] && in_out[i - 2] && h[i] >= h[i - 1] + tick {
                    cur = Some((new_trade(1., i, o[i].max(h[i - 1] + tick), i - 1, "stop"), l[i - 1]));
                }
                if let Some((mut t, stop)) = cur.take() {
                    let e = t.legs[0].i;
                    let done = if l[i] <= stop { Some((if i > e { o[i].min(stop) } else { stop }, "Stop under the signal bar")) }
                        else if i >= e + days { Some((c[i], "Sessions held")) } else { None };
                    match done {
                        Some((px, why)) => { t.exit_i = i; t.exit_px = px; t.reason = why.into(); out.push(t); }
                        None => cur = Some((t, stop)),
                    }
                }
            }
            if let Some((mut t, _)) = cur { t.exit_i = to; t.exit_px = c[to]; t.open = true; out.push(t); }
            return Some(out);
        }
        "dgmf_barnes_ma" => {
            let m = ema(c, u("n")); let k = g("pct") / 100.;
            let el = bools(n, |i| fin(m[i]) && c[i] - m[i] > k * c[i]);
            let es = bools(n, |i| fin(m[i]) && m[i] - c[i] > k * c[i]);
            (state_sig(el, es, g("hold") == 1.), close)
        }
        "dgmf_gap_trade" => {
            let k = g("gap") / 100.;
            let mut out = vec![];
            for i in from.max(1)..=to {
                let gap = o[i] / c[i - 1] - 1.;
                let d = if gap >= k - 1e-9 { -1. } else if gap <= -k + 1e-9 { 1. } else { continue };
                let mut t = new_trade(d, i, o[i], i, "open");
                t.exit_px = c[i]; t.exit_i = i; t.signal_i = i; t.reason = "Same day's close".into();
                out.push(t);
            }
            return Some(out);
        }
        "dgmf_bullfear_dx" => {
            let k = u("n"); let (pdi, mdi, _) = dmi(x, 10);
            let mid = |v: &[f64]| zip(&hhv(v, k), &llv(v, k), |a, b| (a - b) / 2. + b);
            let (bull, bear) = (mid(h), mid(l));
            let dx = |i: usize| 100. * (pdi[i] - mdi[i]).abs() / (pdi[i] + mdi[i]);
            (Sig { el: bools(n, |i| cross(c, &bull, i) && dx(i) > g("dx")), xl: bools(n, |i| c[i] < bear[i]), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_adx_stoch" => {
            let (_, _, adx) = dmi(x, 14); let (a, b, d) = (sma(c, 15), sma(c, 30), sma(c, 5)); let st = stoch(x, 5, 3);
            let el = bools(n, |i| i >= 1 && adx[i] > 20. && a[i] > b[i] && d[i] > b[i] && st[i] < 30. && st[i - 1] >= 30.);
            (Sig { el, xl: no.clone(), es: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_simplex" => {
            let m = ema(c, 21);
            let el = bools(n, |i| i >= 3 && (0..3).all(|j| c[i - j] <= c[i - j - 1]) && m[i] > m[i - 1]);
            let es = bools(n, |i| i >= 3 && (0..3).all(|j| c[i - j] >= c[i - j - 1]) && m[i] < m[i - 1]);
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_mick_breakout" => {
            let el = bools(n, |i| i >= 4 && (1..=4).all(|j| c[i] > c[i - j]) && (1..=3).all(|a| (a + 1..=4).all(|b| c[i - a] <= c[i - b])));
            let tr = 1. - g("trail") / 100.;
            let mut xl = vec![false; n]; let mut peak = NAN;
            for i in from..=to {
                if !fin(peak) { if el[i] { peak = c[i]; } continue; }
                peak = peak.max(c[i]);
                if c[i] <= tr * peak { xl[i] = true; peak = NAN; }
            }
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_confidence" => {
            let raw: Vec<f64> = (0..n).map(|i| x.r[i].volume.filter(|v| *v > 0.).map_or(NAN, |v| c[i] * 2.5 / (50. * v).sqrt())).collect();
            let m = sma(&raw, 10); let (hh, ll) = (hhv(&m, 5), llv(&m, 5));
            let (num, den) = (sum(&zip(&m, &ll, |a, b| a - b), 3), sum(&zip(&hh, &ll, |a, b| a - b), 3));
            let k = zip(&num, &den, |a, b| if b > 0. { 100. * a / b } else { NAN });
            (Sig { el: bools(n, |i| k[i] >= 90.), xl: bools(n, |i| k[i] <= 10.), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_buy_trigger" => {
            let (f, sl) = (ema(c, 10), ema(c, 30)); let t = g("trig");
            let el = bools(n, |i| (f[i] - sl[i]) / sl[i] > t);
            let mut xl = vec![false; n]; let mut entry = NAN;
            for i in from..=to {
                if !fin(entry) { if el[i] { entry = c[i]; } continue; }
                let gain = if g("target") >= 0.5 { (f[i] - sl[i]) / sl[i] } else { t };
                if c[i] >= entry * (1. + gain) { xl[i] = true; entry = NAN; }
            }
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_engulf_bear3" => {
            let es = bools(n, |j| j >= 1 && c[j - 1] > o[j - 1] && c[j] < o[j] && o[j] >= c[j - 1] && c[j] <= o[j - 1]);
            (Sig { el: no.clone(), xl: no.clone(), es, xs: no.clone() }, Exec { hold: Some(3), ..close })
        }
        "dgmf_ergodic_trend" => {
            let mom: Vec<f64> = (0..n).map(|i| if i >= 1 { c[i] - c[i - 1] } else { NAN }).collect();
            let am: Vec<f64> = mom.iter().map(|v| v.abs()).collect();
            let tsi = |a: usize, b: usize| zip(&ema(&ema(&mom, a), b), &ema(&ema(&am, a), b), |x, y| 100. * x / y);
            let e = tsi(20, 5); let sg = ema(&e, 5); let slow = tsi(64, 64);
            let el = bools(n, |i| cross(&e, &sg, i) && sg[i] > sg[i - 1] && slow[i] > slow[i - 1]);
            let es = bools(n, |i| cross(&sg, &e, i) && sg[i] < sg[i - 1] && slow[i] < slow[i - 1]);
            (Sig { el, es, xl: bools(n, |i| cross(&sg, &e, i)), xs: bools(n, |i| cross(&e, &sg, i)) }, close)
        }
        "dgmf_j2l" => {
            let slope = linreg(c, u("n")).1;
            let (zero, line) = (konst(0., n), konst(g("line"), n));
            (Sig { el: bools(n, |i| cross(&slope, &zero, i)), xl: bools(n, |i| cross(&line, &slope, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_rsi3up" => {
            let r = rsi(c, 14); let (rl, cl) = (llv(&r, 14), llv(c, 14));
            let el = bools(n, |i| i >= 3 && r[i] > r[i - 1] && r[i - 1] > r[i - 2] && r[i - 2] > rl[i - 3] && c[i - 2] < cl[i - 3]);
            (Sig { el, xl: no.clone(), es: no.clone(), xs: no.clone() }, Exec { hold: Some(u("hold")), ..close })
        }
        "dgmf_dblstoch" => {
            let p1 = ema(&stoch(x, 10, 1), 3); let (hh, ll) = (hhv(&p1, 10), llv(&p1, 10));
            let raw: Vec<f64> = (0..n).map(|i| if hh[i] > ll[i] { 100. * (p1[i] - ll[i]) / (hh[i] - ll[i]) } else { NAN }).collect();
            let d = ema(&raw, 3);
            let el = bools(n, |i| i >= 2 && d[i] < 40. && d[i] > d[i - 1] && d[i - 1] < d[i - 2]);
            let xl = bools(n, |i| i >= 2 && d[i] > 70. && d[i] < d[i - 1] && d[i - 1] > d[i - 2]);
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_dz_willr" => {
            let (hh, ll) = (hhv(h, 19), llv(l, 19));
            let w: Vec<f64> = (0..n).map(|i| -100. * (hh[i] - c[i]) / (hh[i] - ll[i])).collect();
            let d: Vec<f64> = sma(&w, 2).iter().map(|v| v + 50.).collect();
            let (m, sdv) = (sma(&d, 20), sd(&d, 20));
            let (lo, up) = (zip(&m, &sdv, |m, s| m - 1.3185 * s), zip(&m, &sdv, |m, s| m + 1.3185 * s));
            (Sig { el: bools(n, |i| cross(&d, &lo, i)), xl: bools(n, |i| cross(&up, &d, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_21d_rev_di" => {
            let k = u("n");
            let (hh, ll) = (back(&hhv(c, k), 1), back(&llv(c, k), 1));
            let (_, _, adx1) = dmi(x, 1); let (_, _, adx14) = dmi(x, 14);
            let (pdi9, mdi9, _) = dmi(x, 9); let (pdi14, mdi14, _) = dmi(x, 14);
            let up = |i: usize| fin(hh[i]) && c[i] > hh[i]; let dn = |i: usize| fin(ll[i]) && c[i] < ll[i];
            (Sig { el: bools(n, |i| up(i) && adx1[i] > adx14[i] && pdi9[i] > mdi14[i]), xl: bools(n, |i| dn(i) && pdi14[i] < mdi9[i]),
                   es: bools(n, |i| dn(i) && adx1[i] > adx14[i] && pdi9[i] < mdi14[i]), xs: bools(n, |i| up(i) && pdi9[i] > mdi14[i]) }, close)
        }
        "dgmf_stoch_ma" => {
            let s = wma(&stoch(x, u("k"), u("s")), u("w")); let (hi, lo, sh) = (g("hi"), g("lo"), g("sh"));
            let ok = |i: usize| i >= 1 && fin(s[i]) && fin(s[i - 1]);
            let el = bools(n, |i| ok(i) && s[i] > s[i - 1] && s[i] < hi && s[i] > lo);
            (Sig { xl: bools(n, |i| ok(i) && s[i] < hi && s[i - 1] > hi), es: bools(n, |i| ok(i) && s[i] < sh && s[i - 1] > sh && s[i] < s[i - 1]), xs: el.clone(), el }, close)
        }
        "dgmf_bb7" => {
            let (m, sdv, k, lag) = (sma(c, u("n")), sd(c, u("n")), g("k"), u("lag"));
            let lower = zip(&m, &sdv, |a, b| a - k * b); let upper = zip(&m, &sdv, |a, b| a + k * b);
            let r = rsi(c, 14); let (rh, rl) = (hhv(&r, 14), llv(&r, 14));
            let raw: Vec<f64> = (0..n).map(|i| { let d = rh[i] - rl[i]; if fin(d) && d > 0. { (r[i] - rl[i]) / d } else { NAN } }).collect();
            let srsi: Vec<f64> = ema(&raw, 14).iter().map(|v| v * 100.).collect();
            let m89 = sma(c, 89);
            let el = bools(n, |i| i >= lag && fin(lower[i]) && fin(lower[i - lag]) && h[i] > lower[i] && l[i - lag] < lower[i - lag]);
            let xl = bools(n, |i| i >= lag.max(3) && fin(upper[i]) && fin(upper[i - lag]) && fin(srsi[i]) && fin(srsi[i - 3]) && fin(m89[i])
                && c[i] < upper[i] && c[i - lag] > upper[i - lag] && srsi[i] < 70. && srsi[i - 3] > 70. && upper[i] > m89[i] + 0.062 * m89[i]);
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_ema_5_21" => {
            let (f, s) = (ema(c, u("fast")), ema(c, u("slow")));
            (Sig { el: bools(n, |i| cross(&f, &s, i)), xl: bools(n, |i| i >= 1 && fin(f[i - 1]) && f[i] < s[i] && f[i - 1] >= s[i - 1]), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_boomers_watch" => {
            let el = bools(n, |i| i >= 2 && h[i - 1] <= h[i - 2] && l[i - 1] >= l[i - 2] && c[i - 1] < o[i - 1] && c[i] > o[i] && o[i] >= c[i - 1] && c[i] <= o[i - 1]);
            let ll = llv(c, u("llv")); let hh = hhv(c, 10); let fr = g("frac");
            (Sig { el, xl: bools(n, |i| i >= 1 && ((fin(ll[i - 1]) && c[i] <= ll[i - 1] - 0.5) || (fin(hh[i]) && c[i] <= fr * hh[i]))), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_stochpvt" => {
            let mut sum = 0.;
            let pvt: Vec<f64> = (0..n).map(|i| { if i >= 1 { if let Some(v) = x.r[i].volume { sum += v * (c[i] / c[i - 1] - 1.); } } sum }).collect();
            let (ll, hh) = (llv(&pvt, 19), hhv(&pvt, 19));
            let k: Vec<f64> = (0..n).map(|i| if hh[i] > ll[i] { (pvt[i] - ll[i]) / (hh[i] - ll[i]) } else { NAN }).collect();
            let fast = sma(&k, 5); let slow = sma(&fast, 3);
            // flat lines are equal; without the rounding, last-digit noise makes crosses
            let r = |v: &[f64]| v.iter().map(|x| (x * 1e12).round() / 1e12).collect::<Vec<f64>>();
            let (fast, slow) = (r(&fast), r(&slow));
            let (el, es) = (bools(n, |i| cross(&fast, &slow, i)), bools(n, |i| cross(&slow, &fast, i)));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_bb_hook" => {
            let (m, d) = (sma(c, 20), sd(c, 20));
            let (lo, up) = (zip(&m, &d, |m, d| m - 2. * d), zip(&m, &d, |m, d| m + 2. * d));
            let el = bools(n, |i| i >= 1 && c[i] > lo[i] && c[i - 1] < lo[i - 1]);
            let es = bools(n, |i| i >= 1 && c[i] < up[i] && c[i - 1] > up[i - 1]);
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, close)
        }
        "dgmf_ezy_osc_weekly" => {
            // weekly closes as dgmf_trix_weekly builds them
            let wk: Vec<i64> = x.r.iter().map(|r| (crate::books::cbpst::day_number(&r.date) + 3).div_euclid(7)).collect();
            let ends: Vec<usize> = (0..n).filter(|&i| if i + 1 < n { wk[i + 1] != wk[i] } else { crate::books::cbpst::weekday(&x.r[i].date) == 5 }).collect();
            let w: Vec<f64> = ends.iter().map(|&i| c[i]).collect();
            let osc = zip(&sma(&w, 5), &sma(&w, 13), |a, b| 100. * (a / b - 1.));
            let (mut el, mut xl) = (no.clone(), no.clone());
            for k in 1..w.len() {
                el[ends[k]] = k >= 3 && osc[k] > osc[k - 1] && osc[k - 1] < osc[k - 2] && osc[k - 2] < osc[k - 3];
                xl[ends[k]] = osc[k] < osc[k - 1];
            }
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_boomers_buysig" => {
            let (_, _, a14) = dmi(x, 14); let (p27, m27, a27) = dmi(x, 27);
            let ll = llv(c, u("llv")); let hh = hhv(c, 10); let fr = g("frac"); let th = g("adx");
            (Sig { el: bools(n, |i| fin(a14[i]) && fin(a27[i]) && (a14[i] + a27[i]) / 2. > th && p27[i] > m27[i]),
                   xl: bools(n, |i| i >= 1 && ((fin(ll[i - 1]) && c[i] <= ll[i - 1] - 0.5) || (fin(hh[i]) && c[i] <= fr * hh[i]))), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_evans_ema" => {
            let (e5, e13, e40) = (ema(c, 5), ema(c, 13), ema(c, 40)); let ec = ema(c, u("close_ma"));
            (Sig { el: bools(n, |i| fin(e40[i]) && e5[i] > e13[i] && e13[i] > e40[i]), xl: bools(n, |i| cross(&ec, &e5, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_tezel_ma" => {
            let k = u("n"); let (m, sdv) = (sma(c, k), sd(c, k));
            let ub = zip(&m, &sdv, |a, b| a + g("up") * b); let lb = zip(&m, &sdv, |a, b| a - g("dn") * b);
            let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(NAN)).collect();
            let (v3, h3) = (sma(&vol, 3), sma(h, 3)); let rng: Vec<f64> = (0..n).map(|i| h[i] - l[i]).collect();
            let (r3, rk) = (sma(&rng, 3), sma(&rng, k)); let ll = llv(l, k + 1); let hh = hhv(h, k + 1);
            let above: Vec<f64> = (0..n).map(|i| if fin(ub[i]) { (c[i] > ub[i]) as u8 as f64 } else { NAN }).collect();
            let below: Vec<f64> = (0..n).map(|i| if fin(lb[i]) { (c[i] < lb[i]) as u8 as f64 } else { NAN }).collect();
            let (a3, b3, b2) = (sum(&above, 3), sum(&below, 3), sum(&below, 2));
            let vm = g("vol_min");
            let el = bools(n, |i| i >= 1 && fin(ub[i]) && fin(ub[i - 1]) && (a3[i] == 3.
                || (c[i] > ub[i] && l[i - 1] > ub[i - 1]) || (l[i] > ub[i] && c[i - 1] > ub[i - 1])
                || (c[i] > ub[i] && c[i] > 1.4 * ll[i] && v3[i] > vm && h3[i] > ub[i] && r3[i] > rk[i])));
            let xl = bools(n, |i| fin(lb[i]) && (b3[i] == 3. || (c[i] < 0.82 * hh[i] && b2[i] == 2.) || (c[i] < 0.82 * hh[i] && h[i] < lb[i])));
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, Exec { entry_open: true, exit_open: true, max_loss: Some(g("stop") / 100.), hold: None })
        }
        "dgmf_tezel_reg" => {
            let k = u("n"); let (v, sl, se, cor) = linreg(c, k);
            let ub = zip(&v, &se, |a, b| a + b); let lb = zip(&v, &se, |a, b| a - g("dn") * b); let hh = hhv(h, k + 1);
            let above: Vec<f64> = (0..n).map(|i| if fin(ub[i]) { (c[i] > ub[i]) as u8 as f64 } else { NAN }).collect();
            let below: Vec<f64> = (0..n).map(|i| if fin(lb[i]) { (c[i] < lb[i]) as u8 as f64 } else { NAN }).collect();
            let (a3, b3) = (sum(&above, 3), sum(&below, 3));
            let el = bools(n, |i| i >= 2 && a3[i] == 3. && sl[i] > 0. && fin(cor[i]) && fin(cor[i - 2]) && cor[i] - cor[i - 2] >= g("corr"));
            let xl = bools(n, |i| fin(lb[i]) && (b3[i] == 3. || (c[i] < 0.82 * hh[i] && h[i] < lb[i])));
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, Exec { entry_open: true, exit_open: true, max_loss: Some(g("stop") / 100.), hold: None })
        }
        "dgmf_gapup_5d" => {
            let gap = |i: usize| i >= 1 && l[i] > h[i - 1]; let hd = u("hold");
            (Sig { el: bools(n, gap), xl: bools(n, |i| i >= hd && gap(i - hd)), es: no.clone(), xs: no.clone() }, Exec { entry_open: true, exit_open: true, ..close })
        }
        "dgmf_roc_ma" => {
            let (a, b) = (roc_pct(&ema(c, u("fast")), 1), roc_pct(&ema(c, u("slow")), 1));
            let ok = |i: usize| fin(a[i]) && fin(b[i]);
            let mixed = bools(n, |i| ok(i) && ((a[i] < 0. && b[i] > 0.) || (a[i] > 0. && b[i] < 0.)));
            (Sig { el: bools(n, |i| ok(i) && a[i] > 0. && b[i] > 0.), es: bools(n, |i| ok(i) && a[i] < 0. && b[i] < 0.), xl: mixed.clone(), xs: mixed }, close)
        }
        "dgmf_brow_dmi" => {
            let (hl, lh) = (hhv(l, u("n")), llv(h, u("n")));
            (Sig { el: bools(n, |i| fin(hl[i]) && c[i] > hl[i]), xl: bools(n, |i| fin(lh[i]) && c[i] < lh[i]), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_ccifp" => {
            let (a, b, d) = (cci(x, 8), cci(x, 13), cci(x, 21));
            let f: Vec<f64> = (0..n).map(|i| (a[i] + b[i] + d[i]) / 3.).collect();
            let lv = g("lvl"); let (pl, ml) = (konst(lv, n), konst(-lv, n));
            let rising = |i: usize| i >= 1 && f[i] > f[i - 1];
            (Sig { el: bools(n, |i| (rising(i) && cross(&f, &ml, i)) || cross(&f, &pl, i)),
                   xl: bools(n, |i| (i >= 1 && f[i] < f[i - 1] && cross(&pl, &f, i)) || cross(&ml, &f, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_fosc_sys" if g("rule") == 2. => {
            let fo = forecast_osc(c, u("bn"));
            let (lo, hi) = (konst(g("lo"), n), konst(g("hi"), n));
            let (dn, up) = (bools(n, |i| cross(&lo, &fo, i)), bools(n, |i| cross(&fo, &hi, i)));
            (Sig { el: dn.clone(), xl: up.clone(), es: up, xs: dn }, close)
        }
        "dgmf_fosc_alt" | "dgmf_fosc_sys" => {
            let fo = forecast_osc(c, u("n"));
            let ref_line = if id == "dgmf_fosc_alt" { ema(&fo, u("sig")) } else { ema(c, u("sig")) };
            let (zero, lvl) = (konst(0., n), konst(g("exit_lvl"), n));
            let xl = if id == "dgmf_fosc_alt" { bools(n, |i| cross(&ref_line, &fo, i) && cross(&lvl, &fo, i)) } else { bools(n, |i| cross(&ref_line, &fo, i) && cross(&lvl, &ref_line, i)) };
            (Sig { el: bools(n, |i| cross(&fo, &ref_line, i) && cross(&fo, &zero, i)), xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_karnish_bbh" => {
            let k = u("n"); let (m, sdv) = (sma(c, k), sd(c, k));
            let bbh: Vec<f64> = (0..n).map(|i| if fin(sdv[i]) && sdv[i] > 0. { (c[i] + 2. * sdv[i] - m[i]) / (4. * sdv[i]) * 100. } else { NAN }).collect();
            let (zero, hund) = (konst(0., n), konst(100., n));
            let el = bools(n, |i| cross(&zero, &bbh, i)); let es = bools(n, |i| cross(&bbh, &hund, i));
            (Sig { xl: es.clone(), xs: el.clone(), el, es }, Exec { entry_open: true, exit_open: true, ..close })
        }
        "dgmf_cci_spike" => {
            let k = cci(x, u("n")); let m = sma(&k, 3);
            (Sig { el: bools(n, |i| i >= 1 && fin(m[i - 1]) && k[i - 1] / m[i - 1] > g("ratio") && cross(&k, &m, i) && k[i - 1] < g("lo")),
                   xl: bools(n, |i| cross(&m, &k, i) && k[i - 1] > g("hi")), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_gap1" => (Sig { el: bools(n, |i| i >= 1 && l[i] > h[i - 1]), xl: bools(n, |i| i >= 1 && h[i] < l[i - 1]), es: no.clone(), xs: no.clone() }, close),
        "dgmf_gap2" | "dgmf_gap3" => {
            let (hh5, ll5) = (back(&hhv(h, u("n1")), 1), back(&llv(l, u("n1")), 1));
            let up = bools(n, |i| fin(hh5[i]) && l[i] > hh5[i]); let dn = bools(n, |i| fin(ll5[i]) && h[i] < ll5[i]);
            if id == "dgmf_gap2" { (Sig { el: up, xl: dn, es: no.clone(), xs: no.clone() }, close) } else {
                let (hh3, ll3) = (back(&hhv(h, u("n2")), 1), back(&llv(l, u("n2")), 1));
                (Sig { el: up, es: dn, xl: bools(n, |i| fin(ll3[i]) && c[i] < ll3[i]), xs: bools(n, |i| fin(hh3[i]) && c[i] > hh3[i]) }, close)
            }
        }
        "dgmf_katz_cyclical" => {
            let (m, k) = (u("m"), g("k").round().max(0.) as usize);
            let v2 = zip(&sma(c, m), &sma(c, m + k), |a, b| a - b); let v1 = sd(&v2, 20);
            let tv: Vec<f64> = v1.iter().map(|v| g("thresh") * v).collect(); let hd = u("hld");
            (Sig { el: bools(n, |i| fin(tv[i]) && v2[i] > tv[i]), es: bools(n, |i| fin(tv[i]) && v2[i] < tv[i]),
                   xl: bools(n, |i| i >= hd && cross(&v2, &tv, i - hd)), xs: bools(n, |i| i >= hd && cross(&tv, &v2, i - hd)) }, close)
        }
        "dgmf_maas_rsi5" => {
            let r = rsi(c, u("rsi")); let m5 = sma(c, 5);
            (Sig { el: bools(n, |i| i >= 5 && fin(r[i - 1]) && fin(m5[i]) && r[i] > r[i - 1] && c[i] < c[i - 5] && c[i] <= m5[i]),
                   xl: bools(n, |i| fin(m5[i]) && c[i] > m5[i]), es: no.clone(), xs: no.clone() }, Exec { exit_open: true, hold: Some(u("hold")), ..close })
        }
        "dgmf_disp_ema" => {
            let d = back(&ema(c, u("n")), g("disp").round().max(0.) as usize);
            (Sig { el: bools(n, |i| cross(c, &d, i)), xl: bools(n, |i| cross(&d, c, i)), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_stoch_cross" => {
            let s = stoch(x, 12, 3); let (w6, w3) = (wma(&s, 6), wma(&s, 3));
            (Sig { el: bools(n, |i| fin(s[i]) && s[i] < g("buy") && cross(&s, &w6, i)),
                   xl: bools(n, |i| (fin(s[i]) && s[i] > g("sell") && cross(&w3, &s, i)) || (fin(w3[i]) && w3[i] > g("w3"))), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_ipi" => {
            // guppymsformulas.pdf p.70: IPI = (Sum(Mov(X,15,S) - Mov(X,38,S), 54) + 1) * 100, X = ROC(Log(C),24,%) - ROC(Log(P),24,%)
            let nan = vec![NAN; n];
            let p_: &[f64] = x.series("NYSE_COMP").unwrap_or(&nan[..]); // readiness refuses a context without it (needs_series); no signals here
            let lc: Vec<f64> = c.iter().map(|v| v.ln()).collect();
            let lp: Vec<f64> = p_.iter().map(|v| v.ln()).collect();
            let (rc, rp) = (roc_pct(&lc, 24), roc_pct(&lp, 24));
            let xv: Vec<f64> = rc.iter().zip(&rp).map(|(a, b)| a - b).collect();
            let (m15, m38) = (sma(&xv, 15), sma(&xv, 38));
            let d: Vec<f64> = m15.iter().zip(&m38).map(|(a, b)| a - b).collect();
            let ipi: Vec<f64> = sum(&d, 54).iter().map(|v| (v + 1.) * 100.).collect();
            let hh = hhv(c, 26);
            let el = bools(n, |i| fin(hh[i]) && c[i] == hh[i]);
            let xl = bools(n, |i| i >= 2 && fin(ipi[i]) && fin(ipi[i - 2]) && ipi[i] < 97.6 && ipi[i] - ipi[i - 2] <= -0.04);
            (Sig { el, xl, es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_rsi9_divergence" if g("def") == 2. => {
            // Trough/Peak(1, x, pct): the last CONFIRMED zig-zag turn (MetaStock's own repaints)
            let last = |v: &[f64], pct: f64| {
                let (mut pk, mut tr) = (vec![f64::NAN; n], vec![f64::NAN; n]);
                let (mut p, mut t, mut dir, mut hi, mut lo) = (f64::NAN, f64::NAN, 0i8, f64::NAN, f64::NAN);
                for i in 0..n {
                    if !fin(v[i]) { continue; }
                    if !(v[i] <= hi) { hi = v[i]; }
                    if !(v[i] >= lo) { lo = v[i]; }
                    if dir >= 0 && v[i] <= hi * (1. - pct) { p = hi; dir = -1; lo = v[i]; }
                    else if dir <= 0 && v[i] >= lo * (1. + pct) { t = lo; dir = 1; hi = v[i]; }
                    (pk[i], tr[i]) = (p, t);
                }
                (pk, tr)
            };
            let r = rsi(c, 14);
            let ((rp, rt), (cp, ct)) = (last(&r, 0.008), last(c, 0.002));
            let el = bools(n, |i| i > 0 && r[i - 1] > rt[i] && c[i - 1] < ct[i]);
            let es = bools(n, |i| i > 0 && r[i - 1] < rp[i] && c[i - 1] > cp[i]);
            (Sig { xl: no.clone(), xs: no.clone(), el, es }, { let nx = g("fill") != 1.; Exec { entry_open: nx, exit_open: nx, ..close } })
        }
        "dgmf_rsi9_divergence" => {
            let (r, k) = (rsi(c, u("rsi")), u("n"));
            let (rh, rl, ch, cl) = (hhv(&r, k), llv(&r, k), hhv(c, k), llv(c, k));
            let ok = |i: usize| fin(rh[i]) && fin(ch[i]);
            let el = bools(n, |i| ok(i) && ((r[i] >= rh[i] && c[i] < ch[i]) || (c[i] <= cl[i] && r[i] > rl[i])));
            let es = bools(n, |i| ok(i) && ((c[i] >= ch[i] && r[i] < rh[i]) || (r[i] <= rl[i] && c[i] > cl[i])));
            (Sig { xl: no.clone(), xs: no.clone(), el, es }, { let nx = g("fill") != 1.; Exec { entry_open: nx, exit_open: nx, ..close } })
        }
        "dgmf_triple_ma" => {
            let (s, m, lg) = (sma(c, u("s")), sma(c, u("m")), sma(c, u("l")));
            let el = bools(n, |i| cross(&s, &m, i) && fin(lg[i]) && lg[i] > m[i]);
            let es = bools(n, |i| cross(&m, &s, i) && fin(lg[i]) && lg[i] < m[i]);
            let (mut xl, mut xs) = (es.clone(), el.clone());
            if g("early") >= 0.5 { for i in 0..n { xl[i] |= cross(&m, &s, i); xs[i] |= cross(&s, &m, i); } }
            (Sig { xl, xs, el, es }, Exec { entry_open: true, exit_open: true, ..close })
        }
        "dgmf_williams_exp" => {
            let mp: Vec<f64> = (0..n).map(|i| (h[i] + l[i]) / 2.).collect();
            let (gr, bl) = (back(&wilder(&mp, 5), 3), back(&wilder(&mp, 13), 8));
            (Sig { el: bools(n, |i| cross(c, &gr, i) && gr[i] > bl[i]), xl: bools(n, |i| cross(&gr, c, i) && fin(bl[i]) && bl[i] > gr[i]), es: no.clone(), xs: no.clone() }, close)
        }
        "dgmf_vbo_taylor" => {
            let mult = g("mult");
            let mut out = vec![];
            for i in from.max(4)..=to {
                let buy = o[i] + (h[i - 1] - c[i - 1]) * mult;
                if o[i] < c[i - 1] && h[i] > buy && c[i - 1] < c[i - 2] && c[i - 2] < c[i - 3] && c[i - 3] < c[i - 4] {
                    let mut t = new_trade(1., i, buy, i, "stop");
                    let stopped = o[i] >= c[i];
                    t.exit_px = if stopped { o[i] } else { c[i] }; t.exit_i = i; t.signal_i = i;
                    t.reason = if stopped { "Stop at the open price" } else { "Sell at the close" }.into();
                    out.push(t);
                }
            }
            return Some(out);
        }
        _ => return None,
    };
    Some(simulate(x, from, to, &sig, ex, crate::books::msws::reverse_on(p)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 300, 1 + (i / 25) % 12, 1 + i % 25), open: v, high: v + 1., low: v - 1., close: v, volume: Some(1e6) }).collect()
    }
    #[test]
    fn indicators_match_hand_values() {
        let e = ema(&[1., 2., 3., 4., 5.], 3); assert!(e[1].is_nan()); assert_eq!(e[2], 2.); assert_eq!(e[3], 3.); assert_eq!(e[4], 4.);
        let w = wma(&[1., 2., 3.], 3); assert!((w[2] - 14. / 6.).abs() < 1e-12);
        let (v, s, se, co) = linreg(&[1., 2., 3., 4.], 4); assert!((v[3] - 4.).abs() < 1e-12 && (s[3] - 1.).abs() < 1e-12 && se[3].abs() < 1e-9 && (co[3] - 1.).abs() < 1e-12);
        assert!(cross(&[0., 2.], &[1., 1.], 1) && !cross(&[2., 2.], &[1., 1.], 1));
    }
    #[test]
    fn ema_cross_enters_and_exits_on_closes() {
        let mut c = vec![100.; 40]; c.extend((0..15).map(|k| 101. + k as f64)); c.extend((0..15).map(|k| 110. - 3. * k as f64));
        let r = rows(&c); let x = Ctx::new(&r, &r, &[]);
        let t = run("dgmf_ema_5_21", &x, 25, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t[0].legs[0].i, 40); assert_eq!(t[0].legs[0].px, 101.); assert!(t[0].exit_i > 55 && !t[0].open);
    }
    #[test]
    fn next_open_reversal_and_stop() {
        let r = rows(&[100., 100., 100., 100.]); let x = Ctx::new(&r, &r, &[]);
        let s = Sig { el: vec![true, false, false, false], xl: vec![false, true, false, false], es: vec![false, true, false, false], xs: vec![false; 4] };
        let t = simulate(&x, 0, 3, &s, Exec { entry_open: true, exit_open: true, ..Default::default() }, true);
        assert_eq!(t.len(), 2); assert_eq!((t[0].legs[0].i, t[0].exit_i), (1, 2)); assert_eq!((t[1].dir, t[1].legs[0].i), (-1., 2)); assert!(t[1].open);
        let mut r = rows(&[100., 100., 100., 100.]); r[2].low = 80.; r[2].open = 95.; let x = Ctx::new(&r, &r, &[]);
        let s = Sig { el: vec![true, false, false, false], xl: vec![false; 4], es: vec![false; 4], xs: vec![false; 4] };
        let t = simulate(&x, 0, 3, &s, Exec { entry_open: true, exit_open: true, max_loss: Some(0.1), hold: None }, true);
        assert_eq!((t[0].exit_i, t[0].exit_px), (2, 90.));
    }
    #[test]
    fn rsi9_divergence_signals_and_fills_next_open() {
        // rise (Sell from bar 27, the first full window), crash, rally, lower close with a higher RSI (Buy at bar 42)
        let mut c: Vec<f64> = (0..40).map(|i| 100. + i as f64).collect(); c.extend([100., 110., 99., 99.]);
        let mut r = rows(&c); r[28].open = 128.5; r[43].open = 98.5; let x = Ctx::new(&r, &r, &[]);
        let t = run("dgmf_rsi9_divergence", &x, 0, 43, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 28, 128.5, 43, 98.5));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px), (1., 43, 98.5));
        let mut p = Params::new(); p.insert("fill".into(), 1.);
        let t = run("dgmf_rsi9_divergence", &x, 0, 43, &p).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[1].legs[0].i), (27, 127., 42));
    }
    #[test]
    fn bb_hook_buys_the_close_back_above_the_lower_band_and_watchsig_needs_the_inside_day() {
        let mut c: Vec<f64> = (0..30).map(|i| 100. + (i % 2) as f64).collect(); c.extend([90., 99., 99.]);
        let r = rows(&c); let x = Ctx::new(&r, &r, &[]);
        let t = run("dgmf_bb_hook", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (1., 31, 99.));
        let mut r = rows(&[100.; 20]);
        // bar 17 wide, bar 18 inside it with a black body, bar 19 a white body inside that
        for (i, o, h, l, c) in [(17, 100., 110., 90., 100.), (18, 102., 104., 96., 97.), (19, 98., 101., 97., 100.)] { r[i].open = o; r[i].high = h; r[i].low = l; r[i].close = c; }
        let x = Ctx::new(&r, &r, &[]);
        let t = run("dgmf_boomers_watch", &x, 0, 19, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (19, 100.));
    }
    #[test]
    fn every_live_strategy_runs_and_non_live_do_not() {
        let c: Vec<f64> = (0..600).map(|i| 100. + 10. * ((i as f64) / 17.).sin() + (i as f64) * 0.05).collect();
        let r = rows(&c); let x = Ctx::new(&r, &r, &[]);
        for s in defs() {
            let res = run(s.id, &x, 250, 599, &Params::new());
            assert_eq!(res.is_some(), s.status == Status::Live, "{}", s.id);
            for t in res.unwrap_or_default() { assert!(t.legs[0].i >= 250 && t.exit_i <= 599 && t.exit_i >= t.legs[0].i, "{}", s.id); }
        }
    }
}

// Instrument admission: Guppy MetaStock Formula Index 2026-10-26 (lane B) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/guppyf/laneb/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="dgmf" && crate::books::dgmf::reviewed(def.id),
    label: "MetaStock System Tester code with no per-market test the vault can compare; runs on indices, ETFs and single stocks (US and India) are a declared application, one unit per trade, fills as stated on the card.",
    basis: "Daryl Guppy / guppytraders.com, MetaStock Formula Index (2002)",
};
