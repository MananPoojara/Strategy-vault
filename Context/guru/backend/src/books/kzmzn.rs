//! "Metastock Zone" (a web collection of MetaStock list posts and Traders' Tips, in the K.A.L.O.S.Z archive folder: research share
//! USB HDD 1/MetaStock/@Systems & Indicators/K.A.L.O.S.Z Archive of Metastock Formulas/Metastock Zone.pdf). Book id `kzmzn`. Four
//! System Tester systems: Key Reversals (Scorpio / Equis), StochRSI (Baude, after Chande), StoRSI (Karnish) and Onno's Binary Wave;
//! lane K9 added seven more (Psychological Index, SectorBets' Coppock signals, Rejczak's WIG 20 system, the Stochastic Simianer
//! test, Ken's DeMark setup test, Estes' Momentum Time, Thamrin's 1-2-3 reversal; section "lane K9 systems" below).
//! Lane K8 (titles loop, 1 Nov 2026); independent check authors/titles-1030/K8w/k8_ref.py (header).
use crate::connors::{rsi, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::mkits::{ema, hhv, llv};
use super::rbtie::{mk, target_trades};
use super::msws::{sma, stoch, Exec, Sig};

/// Admitted ids (authors/titles-1030/K8w/k8_ref.py (header)).
pub const REVIEWED: &[&str] = &["kzmzn_key_rev", "kzmzn_stochrsi", "kzmzn_storsi", "kzmzn_binary_wave"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) || K9.contains(&id) || K52.contains(&id) || K2C.contains(&id) }

macro_rules! common { () => { " Fills at the signal day's close (the MetaStock System Tester default, no delay). MetaStock built-ins as documented: RSI = Wilder's, Mo(n) = 100 x C / C n bars ago, Mov(..,E) = exponential average. A forum/vendor sample with no printed results; ETFs, US/India indices and stocks are a declared application." } }

const KEY: &str = concat!("[Declared readings] Massimiliano Scorpio's key reversal (S&C V19:12, Dec 2001): buy at the close of a day with a lower low, a higher close and a close below its high. Exit (default, the author's): a sell limit at the previous day's high, placed each day from the day after entry ('The long position is exited if, on the following day, the market reaches the previous high or you are stopped out'; 'Exitlong at High Limit'); an open at or above it fills at the open. Parameter exit = 0 is the Equis Traders' Tips code: sell at the close of the first later day whose high is at or above the previous high. Maximum Loss stop 2% below the entry price (the Equis figure; the author used $250 on the S&P contract), filled at the stop or at a lower open; when one bar reaches both the stop and the limit after the open, the stop is taken. With the author's $250 stop on S&P futures (21 Apr 1982 - 25 Jul 2001, back-adjusted, $250 a point, the price nearer the open taken first inside a day) the rule gives 687 trades and 392 winners (57.1 %) against the article's printed 685 and 392 (57.23 %), net $47,607 against $51,907. In 209 of those trades (30 %) one day holds both the stop and the limit, so this checks the reading only and the card stays unverified. The card's own stop is 2 %. As in the author's code, a new buy is allowed at the close of an exit day (exit = 0: not). Long only. [Unstated choices, honest count 4 (R4 #400/#408)] (1) the stop fills at the stop level or at the gap open (stated); (2) exits are tested from the day after entry (stated); (3) long only (stated); (4) the entry fills at the signal close (stated).", common!());
const SRSI: &str = concat!("[Declared readings] StochRSI(n, s) = 100 x Sum(RSI(n) - LLV(RSI(n), n), s) / Sum(HHV(RSI(n), n) - LLV(RSI(n), n), s) for (14,3), (70,15), (252,54). Buy at the close when StochRSI-14 crosses from below 20 to 20 or above, and either StochRSI-70 or StochRSI-252 is at least 70 (rule #1), or StochRSI-70 is at least 50 and its largest one-day rise in the last 21 days is more than 3 points (rule #2, as coded: HHV(ROC(..,1,Points),21) > 3); the English rules require the StochRSI-14 cross in both (the MSW code's operator grouping drops it from rule #2). Sell: the poster's example 'CLOSE > Ref(CLOSE,-3)' under 'Sell Rule: Whatever you decide upon', labelled the author's example exit, tested from the day after entry. Long only. [Unstated choices, honest count 5 (R4 #400/#408)] (1) rule #2 operator grouping (stated); (2) the sell rule is the author's example exit (stated); (3) the exit is tested from the day after entry (stated); (4) long only (stated); (5) the fill is at the signal close (stated).", common!());
const STO: &str = "[Declared readings] StoRSI = Mov((RSI(8) - LLV(RSI(8),8)) / (HHV(RSI(8),8) - LLV(RSI(8),8)), 3, E) x 100, the exponential average starting from the simple average of its first 3 values. Enter long on Cross(17, StoRSI) (falls below 17), enter short on Cross(StoRSI, 83); each entry reverses the other side (no close rules printed). Karnish's suggested 13-day average trend filter is advice, not coded; he says the 'skeleton system' will not trade distant history well. Fills at the next open (PDF p.1076); option fill=1 fills at the signal close, not tradable. MetaStock built-ins as documented: RSI = Wilder's, Mo(n) = 100 x C / C n bars ago, Mov(..,E) = exponential average. A forum/vendor sample with no printed results; ETFs, US/India indices and stocks are a declared application.";
const BIN: &str = concat!("[Declared readings] The binary wave from the list reply: +1 after RSI(14) < 30 or Mo(12) < 90, -1 after RSI(14) > 70 or Mo(12) > 110, otherwise it keeps its value (the nested If favours the buy when both fire); the position follows the wave (stop-and-reverse). The last reply's system test (PDF p.774) has the signs swapped (enter long at -1) and prints no numbers; this card follows the question's ENTER LONG rule and both printed indicator formulas (+1 = buy); option reverse=1 trades the signs of p.774. A short held while the price doubles loses the whole account; the run then ends there.", common!());

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Metastock Zone systems", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "kzmzn", rules, notes, claim: None };
    let mut v = vec![
        d("kzmzn_key_rev", "Key Reversals (Scorpio): lower low, higher close, close below the high; sell limit at yesterday's high, 2% max loss", "Long", &[
            "E|\"Enter Long: L < Ref(L,-1) AND C>Ref(C,-1) AND C < H\"", "X|Sell limit at the previous day's high, working each day after entry (exit = 0: \"Close Long: H >=Ref(H,-1)\" at the close); \"STOPS Maximum Loss: LONG ONLY 2.0 Percent\""], KEY),
        d("kzmzn_stochrsi", "StochRSI system: StochRSI-14 crosses up through 20 with StochRSI-70/252 strength; example exit close above the close 3 days back", "Long", &[
            "F|\"StochRSI-14 (Sum(RSI(14)-LLV(RSI(14),14),3) / Sum(HHV(RSI(14),14) - LLV(RSI(14),14),3))*100\"; likewise 70/15 and 252/54",
            "E|\"BUY Rule #1: EITHER STOCHRSI-70 OR STOCHRSI-252 >= 70.0 AND STOCHRSI-14 CROSSES FROM BELOW 20.0 TO EQUAL OR ABOVE 20.0\"; Rule #2: STOCHRSI-70 >= 50 and has risen by at least 3 points ... during any one of the past 21 trading days",
            "X|\"Sell Rule: Whatever you decide upon. CLOSE > Ref(CLOSE,-3)\""], SRSI),
        d("kzmzn_storsi", "StoRSI (Karnish): long when StoRSI falls below 17, short when it rises above 83, always in", "Long/Short", &[
            "E|\"Enter Long: Cross(17,(Mov((RSI(8)-LLV(RSI(8),8)) / (HHV(RSI(8),8)- (LLV(RSI(8),8))),3,E)*100))\"",
            "X|\"Enter Short: Cross((Mov((RSI(8)-LLV(RSI(8),8)) / (HHV(RSI(8),8)- (LLV(RSI(8),8))),3,E)*100),83)\"",
            "F|\"All trades are initiated on the opening, the day following the signal\" (PDF p.1076)"], STO),
        d("kzmzn_binary_wave", "Onno's Binary Wave: long after RSI(14) < 30 or Mo(12) < 90, short after RSI(14) > 70 or Mo(12) > 110", "Long/Short", &[
            "E|\"ENTER LONG: RSI(14)<30 OR Mo(12)<90\"", "X|\"ENTER SHORT: RSI(14)>70 OR Mo(12)>110\"; \"ValueWhen(1,signal<>0,signal)\""], BIN),
    ];
    v.extend(k9_catalogue());
    v.push(k52_card());
    v.extend(k2_catalogue());
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "kzmzn_key_rev" => Some(("kzmzn_key_rev", "Metastock Zone key reversals", "2% max loss")),
        "kzmzn_stochrsi" => Some(("kzmzn_stochrsi", "Metastock Zone StochRSI", "14/70/252")),
        "kzmzn_storsi" => Some(("kzmzn_storsi", "Metastock Zone StoRSI", "17/83")),
        "kzmzn_binary_wave" => Some(("kzmzn_binary_wave", "Metastock Zone binary wave", "RSI 14, Mo 12")),
        "kzmzn_rs_system1" => Some(("kzmzn_rs_system1", "Metastock Zone RS System No.1", "RS x OBV vs the market")),
        "kzmzn_cci_ema" => Some(("kzmzn_cci_ema", "Metastock Zone CCI cross", "CCI 14, EMA 20")),
        "kzmzn_chandelier" => Some(("kzmzn_chandelier", "Metastock Zone Chandelier exit", "EMA 20 entry, 3 ATR(10)")),
        "kzmzn_timed_exit" => Some(("kzmzn_timed_exit", "Metastock Zone timed exit", "4 bars")),
        "kzmzn_breakout_range2" => Some(("kzmzn_breakout_range2", "Metastock Zone Breakout Range2", "first new high in N bars, out after N bars")),
        "kzmzn_fibfo" => Some(("kzmzn_fibfo", "Metastock Zone FibFO II", "average Forecast Oscillator 3/5/8")),
        "kzmzn_inertia" => Some(("kzmzn_inertia", "Metastock Zone Inertia and its average", "Inertia 9/17, EMA 13")),
        "kzmzn_karnish_fosc" => Some(("kzmzn_karnish_fosc", "Metastock Zone Karnish Forecast Oscillator", "13 bars, -3.4 / +3.4")),
        "kzmzn_hv_nr4_or_ib" => Some(("kzmzn_hv_nr4_or_ib", "Metastock Zone HV 5/99 with NR4 or inside day", "ratio under 0.5")),
        "kzmzn_cci_lambert" => Some(("kzmzn_cci_lambert", "Metastock Zone Lambert CCI rules", "100 / -100")),
        "kzmzn_hefner_po" => Some(("kzmzn_hefner_po", "Metastock Zone Hefner price oscillator", "2% peak/trough")),
        "kzmzn_random_entry" => Some(("kzmzn_random_entry", "Metastock Zone random entry", "volume mod 23/31")),
        "kzmzn_rsi_trough_div" => Some(("kzmzn_rsi_trough_div", "Metastock Zone RSI trough divergence", "last troughs")),
        "kzmzn_three_stoch" => Some(("kzmzn_three_stoch", "Metastock Zone three stochastics", "5/15/25")),
        "kzmzn_bb_hook" => Some(("kzmzn_bb_hook", "Metastock Zone Bollinger hook", "20, 2 sd")),
        "kzmzn_stoch_pvt" => Some(("kzmzn_stoch_pvt", "Metastock Zone stochastic of PVT", "19 bars, 5/3")),
        "kzmzn_adx_di" => Some(("kzmzn_adx_di", "Metastock Zone ADX and DI", "rising ADX")),
        "kzmzn_pldot_hl" => Some(("kzmzn_pldot_hl", "Metastock Zone PLdot H-L", "3 bars")),
        "kzmzn_pldot_mp" => Some(("kzmzn_pldot_mp", "Metastock Zone PLdot MP", "3 bars")),
        "kzmzn_rsi_bband" => Some(("kzmzn_rsi_bband", "Metastock Zone RSI and Bollinger", "RSI 20")),
        "kzmzn_vol_osc" => Some(("kzmzn_vol_osc", "Metastock Zone volume oscillator", "zero cross")),
        "kzmzn_three_ema_highs" => Some(("kzmzn_three_ema_highs", "Metastock Zone Greening three averages", "13/55/144")),
        "kzmzn_llv18_atr_entry" => Some(("kzmzn_llv18_atr_entry", "Metastock Zone 18-day low stop entry", "0.7 ATR(50)")),
        "kzmzn_jkl" => Some(("kzmzn_jkl", "Metastock Zone JKL system", "weighted mid price")),
        "kzmzn_atr_defence_line" => Some(("kzmzn_atr_defence_line", "Metastock Zone ATR defence line", "1.5 ATR(2)")),
        _ => k9_family_of(id),
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "kzmzn_key_rev" => Some(vec![p("stop", "Maximum loss, % (2)", 2., 0.5, 10., 0.5), p("exit", "Exit: 1 = the author's sell limit at yesterday's high (default); 0 = Equis close", 1., 0., 1., 1.)]),
        "kzmzn_storsi" => Some(vec![p("lo", "Buy below (17)", 17., 1., 50., 1.), p("hi", "Sell above (83)", 83., 50., 99., 1.), p("fill", "0 = next day's open (p.1076), 1 = signal close", 0., 0., 1., 1.)]),
        "kzmzn_binary_wave" => Some(vec![p("reverse", "1 = the signs of the system test (p.774): long at -1, short at +1", 0., 0., 1., 1.)]),
        "kzmzn_stochrsi" | "kzmzn_rs_system1" => Some(vec![]),
        "kzmzn_cci_ema" => Some(vec![]),
        "kzmzn_chandelier" => Some(vec![
            p("exit", "Exit: 1 = 3 ATR under the highest high (default); 2 = 2.5 ATR under the highest close; 3 = both, as the code; 4 = fast Chandelier; 5 = variation II; 6 = upper-quarter bar; 7 = Chande volatility stop; 8 = Bose ATR bands; 9 = ATR exit 1; 10 = ATR exit 2; 11 = ATR trailing loss I; 12 = CHL/LLF; 13 = timed; 14 = 3-bar average flip; 15 = Kendall; 16 = 10 % trailing line; 17 = volatility exits by 10/11 EMA slope; 18 = Kase Dev-Stop; 19 = Kase DevStop I (Lucero)", 1., 1., 19., 1.),
            p("line", "Kase line, exit 18 and 19: 0 = mean range; 1, 2, 3 = 1, 2.2, 3.6 standard deviations", 1., 0., 3., 1.),
            p("days", "Exit 13: days after entry (25)", 25., 1., 99., 1.),
            p("mult", "Exit 17: ATR multiple, 2 or 4 (both printed)", 2., 2., 4., 2.),
            p("chl", "Exit 12: which signal exits, 1, 2 or 3 = either", 2., 1., 3., 1.),
            super::msws::REVERSE_PARAM]),
        "kzmzn_timed_exit" => Some(vec![p("delay", "Exit delay in bars (4)", 4., 1., 50., 1.), p("edge", "Delay counted from: 0 = the last signal bar (trailing edge), 1 = the first (leading edge)", 0., 0., 1., 1.)]),
        "kzmzn_breakout_range2" => Some(vec![p("lb", "Look-back and holding bars (opt1; 2 to 20 searched, none printed as the value)", 10., 2., 20., 1.)]),
        "kzmzn_cci_lambert" => Some(vec![p("pring", "Pring p.251: 1 = CCI(20), buy when it rises back through -100, sell when it falls back through +100", 0., 0., 1., 1.)]),
        "kzmzn_fibfo" => Some(vec![p("low", "Buy: the level crosses above the oscillator (opt1)", -0.3, -4., 4., 0.1), p("high", "Sell: the oscillator crosses above (opt2)", 0.3, -4., 4., 0.1)]),
        "kzmzn_inertia" => Some(vec![p("reg", "Inertia regression periods (9)", 9., 2., 50., 1.), p("rvi", "RVI periods (17)", 17., 2., 50., 1.), p("avg", "Average of Inertia, exponential (13)", 13., 2., 50., 1.), p("sd", "Standard deviation length inside the RVI (not printed; Dorsey 1993: 10)", 10., 2., 50., 1.)]),
        "kzmzn_karnish_fosc" => Some(vec![p("n", "Forecast Oscillator periods (13)", 13., 2., 50., 1.), p("low", "Buy: the level crosses above the oscillator (-3.4)", -3.4, -15., 0., 0.1), p("high", "Sell: the oscillator crosses above (3.4)", 3.4, 0., 15., 0.1)]),
        "kzmzn_hv_nr4_or_ib" => { let mut v = Vec::new(); crate::intraday_ep6::add_param(id, &mut v); Some(v) }
        _ => k9_params(id),
    }
}

fn sum_n(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i + 1 >= n && v[i + 1 - n..=i].iter().all(|x| x.is_finite()) { v[i + 1 - n..=i].iter().sum() } else { f64::NAN }).collect()
}

fn stoch_rsi(c: &[f64], n: usize, s: usize) -> Vec<f64> {
    let r = rsi(c, n);
    let (hh, ll) = (hhv(&r, n), llv(&r, n));
    let num: Vec<f64> = (0..c.len()).map(|i| r[i] - ll[i]).collect();
    let den: Vec<f64> = (0..c.len()).map(|i| hh[i] - ll[i]).collect();
    let (sn, sd) = (sum_n(&num, s), sum_n(&den, s));
    sn.iter().zip(&sd).map(|(a, b)| if a.is_finite() && b.is_finite() && *b != 0. { 100. * a / b } else { f64::NAN }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if K9.contains(&id) { return k9_run(id, x, from, to, p); }
    if K52.contains(&id) { return k52_run(x, from, to); }
    if K2C.contains(&id) { return k2_run(id, x, from, to, p); }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let (o, h, l, c, n_) = (&x.o, &x.h, &x.l, &x.c, x.c.len());
    let mut w = vec![0i8; n_];
    match id {
        "kzmzn_storsi" => {
            let r = rsi(c, 8);
            let (hh, ll) = (hhv(&r, 8), llv(&r, 8));
            let raw: Vec<f64> = (0..n_).map(|i| if hh[i].is_finite() && hh[i] != ll[i] { (r[i] - ll[i]) / (hh[i] - ll[i]) } else { f64::NAN }).collect();
            let k: Vec<f64> = ema(&raw, 3).iter().map(|v| v * 100.).collect();
            let (lo, hi) = (g("lo"), g("hi"));
            for i in 1..n_ { w[i] = if k[i] < lo && k[i - 1] >= lo { 1 } else if k[i] > hi && k[i - 1] <= hi { -1 } else { w[i - 1] }; }
            return Some(target_trades(x, &w, from, to, g("fill") < 0.5, "StoRSI crossed"));
        }
        "kzmzn_binary_wave" => {
            let r = rsi(c, 14);
            for i in 1..n_ {
                let mo = if i >= 12 { 100. * c[i] / c[i - 12] } else { f64::NAN };
                w[i] = if r[i] < 30. || mo < 90. { 1 } else if r[i] > 70. || mo > 110. { -1 } else { w[i - 1] };
            }
            if g("reverse") >= 0.5 { w.iter_mut().for_each(|v| *v = -*v); }
            return Some(target_trades(x, &w, from, to, false, "binary wave flipped"));
        }
        _ => {}
    }
    let (s14, s70, s252) = if id == "kzmzn_stochrsi" { (stoch_rsi(c, 14, 3), stoch_rsi(c, 70, 15), stoch_rsi(c, 252, 54)) } else { (vec![], vec![], vec![]) };
    let mx = if id == "kzmzn_stochrsi" { let rise: Vec<f64> = (0..n_).map(|i| if i > 0 { s70[i] - s70[i - 1] } else { f64::NAN }).collect(); hhv(&rise, 21) } else { vec![] };
    let (mut out, mut pos) = (vec![], None::<(usize, f64)>);
    for i in from..=to {
        if let Some((e, ep)) = pos {
            if i > e {
                if id == "kzmzn_key_rev" {
                    let st = ep * (1. - g("stop") / 100.);
                    // R4 #984 (1) / #910: the open first, then the stop before the limit
                    let lim = if g("exit") == 1. { h[i - 1] } else { f64::INFINITY };
                    let done = if o[i] <= st { Some(("open", o[i], "maximum loss")) }
                        else if o[i] >= lim { Some(("open", o[i], "open at or above yesterday's high")) }
                        else if l[i] <= st { Some(("close", st, "maximum loss")) }
                        else if h[i] >= lim { Some(("close", lim, "sell limit at yesterday's high")) }
                        else if g("exit") != 1. && h[i] >= h[i - 1] { Some(("close", c[i], "high at or above yesterday's")) }
                        else { None };
                    // R4 #984 ADD 2: the author's code buys again at the close of an exit day; the Equis exit does not
                    if let Some((kind, px, why)) = done { out.push(mk(1., e, ep, kind, i, px, why, false, i)); pos = None; if g("exit") != 1. { continue; } }
                } else if i >= 3 && c[i] > c[i - 3] { out.push(mk(1., e, ep, "close", i, c[i], "close above the close 3 days back", false, i)); pos = None; continue; }
            }
        }
        if pos.is_none() && i < to && i >= 1 {
            let entry = if id == "kzmzn_key_rev" { l[i] < l[i - 1] && c[i] > c[i - 1] && c[i] < h[i] }
                else { s14[i] >= 20. && s14[i - 1] < 20. && (s70[i] >= 70. || s252[i] >= 70. || (s70[i] >= 50. && mx[i] > 3.)) };
            if entry { pos = Some((i, c[i])); }
        }
    }
    if let Some((e, ep)) = pos { out.push(mk(1., e, ep, "close", to, c[to], "open", true, to)); }
    Some(out)
}

// ===================================================================== lane K9 systems (1 Nov 2026)
// To-code rows 147, 150, 153-155, 157-158 (rule text authors/batch-c/C3w/mszone-tocode.txt); independent check
// authors/titles-1030/K9w/k9_ref.py (header). They run through the MetaStock System Tester simulator of module msws.
pub const K9: &[&str] = &["kzmzn_psych", "kzmzn_coppock", "kzmzn_wig20", "kzmzn_simianer", "kzmzn_seq_setup", "kzmzn_momentum_time", "kzmzn_123_reversal"];

macro_rules! common9 { () => { " Fills at the signal day's close (the MetaStock System Tester default, trade delay 0). One position at a time; MetaStock System Tester reverses on an opposite entry (7.2 manual, Order of Evaluation; Pro 8.0 p.332 Portfolio Bias Single): an opposite entry closes the open position and opens the other side at that close, checked before the close rule (from the day after a close-filled entry); p.reverse = 0 = the earlier reading (the opposite entry is ignored while a position is open). MetaStock built-ins as documented: Mov(..,E) = exponential average (alpha 2/(n+1), started from the simple average of its first n values), Mov(..,S) = simple average, Stoch(k,s) = 100 x Sum(C - LLV(L,k), s) / Sum(HHV(H,k) - LLV(L,k), s), Cross(a,b) = a above b today and at or below it yesterday. A mailing-list sample with no printed test unless noted; indices, ETFs and US/India stocks are a declared application." } }

const K9_PSY: &str = concat!("[Declared readings] Glen Wallace's code for the Futures (June 2000, p.48) Psychological Index: PsychIndex = 100 x (number of up closes in the last LookBack days) / LookBack. Enter long (and close a short) when it is at or below the lower threshold, enter short (and close a long) when it is at or above the upper one: always in after the first signal. LookBack 12, upper 75, lower 25 are 'the standard' settings the article describes (his Input() defaults); the System Tester version uses opt1-opt3, whose printed ranges (1-15) cannot hold 75/25, so the indicator defaults are used. The poster warns it 'will give poor results in a strongly trending market'.", common9!());
const K9_COP: &str = concat!("[Declared readings] SectorBets' Coppock curve CCT = (10 x (ROC14 + ROC11) of today + 9 x (ROC14 + ROC11) of yesterday + ... + 1 x those 9 days back) / 2, ROC in percent. Enter long (close short) when CCT rises and either today's close is above yesterday's open after a black candle yesterday (close below open) or today's close is above yesterday's close after a white candle (close above open); enter short (close long) on the printed mirror with a falling CCT. The printed Enter Short / Close Long and Enter Long / Close Short pairs are the same conditions, so the system is stop and reverse. Black() = close below open, White() = close above open (MetaStock built-ins). Daily bars (the author: 'monthly, weekly, daily, hourly'). [Unstated choices, honest count 5 (R4 #400/#408)] (1) the Coppock weighting reading (stated); (2) the Black and White candle definitions (stated); (3) stop and reverse (stated); (4) the fill at the signal close (stated); (5) daily bars (stated).", common9!());
const K9_WIG: &str = concat!("[Declared readings] Pawel Rejczak's system for WIG 20 futures, as printed: enter long when the close is more than 1% above yesterday's and above its 5-day exponential average; close the long below the 13-day exponential average; shorts are the mirror (close more than 1% below yesterday's and below the 5-day average; cover above the 13-day). Trades at the close, as the author says ('zawieranie transakcji na close'). His test on FW20 continuation futures (16 Jan 1998 - 26 May 2000, 3+3 points commission) is in the gate's book field; the vault holds no WIG 20 futures, so it is not compared.", common9!());
const K9_SIM: &str = concat!("[Declared readings] The 'Stochastic Simianer System Test' from an Equis list reply: Enter long (close short) when Stoch(5,3) crossed above 20 on this or any of the previous 9 days (Alert(..,10)) and today Stoch(5,3) crosses above its 3-day exponential average; enter short (close long) when it crossed below 80 within the last 10 days and today crosses below its average. Printed close and entry pairs are identical, so it is stop and reverse. Simianer's own three-stochastic exploration on the same page is a buy filter only and is not coded.", common9!());
const K9_SEQ: &str = concat!("[Declared readings] Ken's 'SeqSETUP, V day System Test' (DeMark setup): a buy setup is 9 closes in a row each below the close 4 days earlier with the validation day (the close 9 days back above the close 13 days back); a sell setup is the mirror. The page lists the two formulas under 'System Test': here a buy setup enters long (closing a short) and a sell setup enters short (closing a long), stop and reverse. Validation day on (as printed; 'If you don't want validation day, don't use it': off is an option). The code uses a strict '>' on the validation day although Ken's text says '>='; the code is followed. Not the TD Sequential countdown cards.", common9!());
const K9_MOM: &str = concat!("[Declared readings] Richard Estes' Momentum Time = (H - T55 + (L - T55)) / (H - T55 - (L - T55)), T55 = Mov(C,55,T); buy when it crosses above 0 with the close above Mov(C,21,T); sell (close the long) when it crosses below 0. Long only. Mov(..,T) = MetaStock's triangular average: a simple average of a simple average, each over (n+1)/2 days rounded up (28 for 55, 11 for 21), as MetaStock documents it; a day with high = low has no value. Jim Greening's S/C version on the same page is not coded (its exit level is the optimiser variable OPT1, -55 to -13).", common9!());
const K9_REV: &str = concat!("[Declared readings] Yuwono Thamrin's corrected '1-2-3 Reversal System': enter long after two higher closes in a row with Stoch(9,3) rising and its 3-day simple average below 50; enter short after two lower closes with Stoch(9,3) falling and its average above 50. No close rules are printed, so each entry reverses the other side. The poster says 'I don't trade and learn this system': a list example.", common9!());

fn k9_catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Metastock Zone systems", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "kzmzn", rules, notes, claim: None };
    vec![
        d("kzmzn_psych", "Psychological Index: long at 25% up days or fewer in 12, short at 75% or more, always in", "Long/Short", &[
            "F|\"UpDay:= If(CLOSE > Ref(CLOSE,-1), 1, 0); PsychIndex:= Sum(UpDay,LookBack) / LookBack * 100;\"; \"the standard lookback period as 12 bars with a level of 75% or higher being an indication of an overbought market and 25% or lower being an oversold market\"",
            "E|\"Enter Long / Close Short ... PsychIndex <= LThreshold\"", "X|\"Enter Short / Close Long ... PsychIndex >= UThreshold\""], K9_PSY),
        d("kzmzn_coppock", "Coppock curve signals (SectorBets): rising CCT with a candle reversal, stop and reverse", "Long/Short", &[
            "F|\"Coppock Curve - CCT: (ROC( CLOSE,14 ,percent )*10 + ROC(CLOSE,11,percent)*10 + ROC(Ref(CLOSE,-1),14,percent)*9+ROC(Ref(CLOSE,-1),11,percent)*9 + ... + ROC(Ref(CLOSE,-9),14,percent)+ROC(Ref(CLOSE,-9),11,percent))/2\"",
            "E|\"Enter Long: Fml(\"Coppock Curve - CCT\") > Ref(Fml(\"Coppock Curve - CCT\"), -1) AND ((Close > Ref(Open,-1) AND Ref(Black(),-1)) OR (Close > Ref(Close,-1) AND Ref(White(),-1)))\"",
            "X|\"Close Long: Fml(\"Coppock Curve - CCT\") < Ref(Fml(\"Coppock Curve - CCT\"),-1) AND ((Close < Ref(Open,-1) AND Ref(White(),-1)) OR (Close < Ref(Close,-1) AND Ref(Black(),-1)))\"; Enter Short / Close Short are the printed mirrors"], K9_COP),
        d("kzmzn_wig20", "Simple Fut WIG 20 system (Rejczak): 1% up close above the 5-day EMA, out under the 13-day EMA; shorts mirrored", "Long/Short", &[
            "E|\"Enter Long: C>1.01*Ref(C,-1) AND C>Mov(C,5,E)\"", "X|\"Close Long: C<Mov(C,13,E)\"",
            "E|\"Enter Short: C<0.99*Ref(C,-1) AND C<Mov(C,5,E)\"", "X|\"Close Short: C>Mov(C,13,E)\""], K9_WIG),
        d("kzmzn_simianer", "Stochastic Simianer system test: Stoch(5,3) crosses its 3-day EMA within 10 days of a 20/80 cross, stop and reverse", "Long/Short", &[
            "E|\"Enter Long: Alert(Cross(Stoch(5,3),20),10) AND Cross(Stoch(5,3),Mov(Stoch(5,3),3,E))\"",
            "X|\"Close Long: Alert(Cross(80,Stoch(5,3)),10) AND Cross(Mov(Stoch(5,3),3,E),Stoch(5,3))\"; Enter Short = the Close Long rule, Close Short = the Enter Long rule (as printed)"], K9_SIM),
        d("kzmzn_seq_setup", "DeMark 9-day setup test (Ken): long on a buy setup with validation day, short on a sell setup", "Long/Short", &[
            "E|\"{BUY SETUP} C < Ref(C,-4) AND Ref(C,-1) < Ref(C,-5) AND ... AND Ref(C,-8) < Ref(C,-12) AND {Validation Day} Ref(C,-9) > Ref(C,-13)\"",
            "X|\"{SELL SETUP} C > Ref(C,-4) AND Ref(C,-1) > Ref(C,-5) AND ... AND Ref(C,-8) > Ref(C,-12) AND {Validation Day} Ref(C,-9) < Ref(C,-13)\"; \"*System Test* (If you don't want validation day, don't use it.)\""], K9_SEQ),
        d("kzmzn_momentum_time", "Momentum Time (Estes): buy when it crosses above 0 over the 21-day triangular average, sell when it crosses below 0", "Long", &[
            "F|\"Momentum Time (HIGH - Mov(C,55,T)+(LOW - Mov(C,55,T)))/(HIGH - Mov(C,55,T)-(LOW - Mov(C,55,T)))\"",
            "E|\"Buy: Cross(Fml( \"MOMENTUM time\" ),0) and c>mov(c,21,t)\"", "X|\"Sell: Cross(0, Fml( \"MOMENTUM time\" ))\""], K9_MOM),
        d("kzmzn_123_reversal", "1-2-3 Reversal (Thamrin): two higher closes with a rising Stoch(9,3) under 50 buys, the mirror sells, always in", "Long/Short", &[
            "E|\"Enter Long: (Ref(C,-2) < Ref(C,-1)) AND (Ref(C,-1) < C) AND (Ref(Stoch(9,3),-1) < Stoch(9,3)) AND (Mov(Stoch(9,3),3,S) < 50)\"",
            "X|\"Enter Short: (Ref(C,-2) > Ref(C,-1)) AND (Ref(C,-1) > C) AND (Ref(Stoch(9,3),-1) > Stoch(9,3)) AND (Mov(Stoch(9,3),3,S) > 50)\"; no close rules printed"], K9_REV),
    ]
}

fn k9_family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "kzmzn_psych" => ("kzmzn_psych", "Metastock Zone Psychological Index", "12 days, 25/75"),
        "kzmzn_coppock" => ("kzmzn_coppock", "Metastock Zone Coppock signals", "CCT 14/11, candle reversal"),
        "kzmzn_wig20" => ("kzmzn_wig20", "Metastock Zone WIG 20 system", "1%, EMA 5/13"),
        "kzmzn_simianer" => ("kzmzn_simianer", "Metastock Zone Stochastic Simianer test", "Stoch 5/3, alert 10"),
        "kzmzn_seq_setup" => ("kzmzn_seq_setup", "Metastock Zone DeMark setup test", "9-day setup, validation day"),
        "kzmzn_momentum_time" => ("kzmzn_momentum_time", "Metastock Zone Momentum Time", "T55, T21"),
        "kzmzn_123_reversal" => ("kzmzn_123_reversal", "Metastock Zone 1-2-3 reversal", "Stoch 9/3, 50"),
        _ => return None,
    })
}

fn k9_params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    K9.contains(&id).then(|| match id {
        "kzmzn_psych" => vec![p("n", "Lookback days (standard 12)", 12., 2., 100., 1.), p("hi", "Upper threshold % (standard 75)", 75., 50., 100., 1.),
            p("lo", "Lower threshold % (standard 25)", 25., 0., 50., 1.)],
        "kzmzn_simianer" => vec![p("alert", "Alert window days (printed 10)", 10., 1., 30., 1.)],
        "kzmzn_seq_setup" => vec![p("vday", "Validation day: 1 = on (printed), 0 = off", 1., 0., 1., 1.)],
        "kzmzn_wig20" => vec![super::msws::REVERSE_PARAM],
        _ => vec![],
    })
}

fn cross(a: &[f64], b: &[f64], i: usize) -> bool { i >= 1 && a[i] > b[i] && a[i - 1] <= b[i - 1] }
/// MetaStock Mov(v,n,T): simple average of a simple average, each over ceil((n+1)/2) days.
fn tma(v: &[f64], n: usize) -> Vec<f64> { let k = (n + 2) / 2; sma(&sma(v, k), k) }
/// Long/short system whose close rules are the opposite entries (stop and reverse).
fn rev(el: Vec<bool>, es: Vec<bool>) -> Sig { Sig { xl: es.clone(), xs: el.clone(), el, es } }

fn signals(id: &str, x: &Ctx, g: &dyn Fn(&str, f64) -> f64) -> Option<Sig> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let all = |f: &dyn Fn(usize) -> bool| -> Vec<bool> { (0..n).map(f).collect() };
    Some(match id {
        "kzmzn_psych" => {
            let lb = g("n", 12.).round().max(1.) as usize;
            let up: Vec<f64> = (0..n).map(|i| if i == 0 { f64::NAN } else if c[i] > c[i - 1] { 1. } else { 0. }).collect();
            let pi: Vec<f64> = sma(&up, lb).iter().map(|v| v * 100.).collect();
            let (hi, lo) = (g("hi", 75.), g("lo", 25.));
            rev(all(&|i| pi[i] <= lo), all(&|i| pi[i] >= hi))
        }
        "kzmzn_coppock" => {
            let roc = |k: usize| -> Vec<f64> { (0..n).map(|i| if i >= k { (c[i] - c[i - k]) / c[i - k] * 100. } else { f64::NAN }).collect() };
            let (r14, r11) = (roc(14), roc(11));
            let cct: Vec<f64> = (0..n).map(|i| {
                if i < 9 { return f64::NAN; }
                let mut s = 0.;
                for k in 0..10 { let w = (10 - k) as f64; s += r14[i - k] * w; s += r11[i - k] * w; }
                s / 2.
            }).collect();
            let (black, white) = (|i: usize| c[i] < o[i], |i: usize| c[i] > o[i]);
            let up = all(&|i| i >= 1 && cct[i] > cct[i - 1] && ((c[i] > o[i - 1] && black(i - 1)) || (c[i] > c[i - 1] && white(i - 1))));
            let dn = all(&|i| i >= 1 && cct[i] < cct[i - 1] && ((c[i] < o[i - 1] && white(i - 1)) || (c[i] < c[i - 1] && black(i - 1))));
            rev(up, dn)
        }
        "kzmzn_wig20" => {
            let (e5, e13) = (ema(c, 5), ema(c, 13));
            Sig { el: all(&|i| i >= 1 && c[i] > 1.01 * c[i - 1] && c[i] > e5[i]), xl: all(&|i| c[i] < e13[i]),
                  es: all(&|i| i >= 1 && c[i] < 0.99 * c[i - 1] && c[i] < e5[i]), xs: all(&|i| c[i] > e13[i]) }
        }
        "kzmzn_simianer" => {
            let w = g("alert", 10.).round().max(1.) as usize;
            let s = stoch(x, 5, 3);
            let d = ema(&s, 3);
            let (k20, k80) = (vec![20.; n], vec![80.; n]);
            let (cu, cd) = (all(&|i| cross(&s, &k20, i)), all(&|i| cross(&k80, &s, i)));
            let alert = |v: &[bool], i: usize| v[(i + 1).saturating_sub(w)..=i].iter().any(|b| *b);
            rev(all(&|i| alert(&cu, i) && cross(&s, &d, i)), all(&|i| alert(&cd, i) && cross(&d, &s, i)))
        }
        "kzmzn_seq_setup" => {
            let vd = g("vday", 1.) >= 0.5;
            let buy = all(&|i| i >= 13 && (0..9).all(|k| c[i - k] < c[i - k - 4]) && (!vd || c[i - 9] > c[i - 13]));
            let sell = all(&|i| i >= 13 && (0..9).all(|k| c[i - k] > c[i - k - 4]) && (!vd || c[i - 9] < c[i - 13]));
            rev(buy, sell)
        }
        "kzmzn_momentum_time" => {
            let (t55, t21) = (tma(c, 55), tma(c, 21));
            let mt: Vec<f64> = (0..n).map(|i| { let (a, b) = (h[i] - t55[i], l[i] - t55[i]); if a - b == 0. { f64::NAN } else { (a + b) / (a - b) } }).collect();
            let z = vec![0.; n];
            Sig { el: all(&|i| cross(&mt, &z, i) && c[i] > t21[i]), xl: all(&|i| cross(&z, &mt, i)), es: vec![false; n], xs: vec![false; n] }
        }
        "kzmzn_123_reversal" => {
            let s = stoch(x, 9, 3);
            let m = sma(&s, 3);
            rev(all(&|i| i >= 2 && c[i - 2] < c[i - 1] && c[i - 1] < c[i] && s[i - 1] < s[i] && m[i] < 50.),
                all(&|i| i >= 2 && c[i - 2] > c[i - 1] && c[i - 1] > c[i] && s[i - 1] > s[i] && m[i] > 50.))
        }
        _ => return None,
    })
}

fn k9_run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let sig = signals(id, x, &g)?;
    Some(super::msws::simulate_conv(x, from, to, &sig, Exec::default(), super::msws::reverse_on(p)))
}

// ===================================================================== lane K52 system (5 Nov 2026)
// To-code row 156, decisions #27, #223, #226 (EP4 second.rs). Page e-st-RS_System_No1 (Metastock Zone.pdf PDF p.952-953; text
// authors/batch-c/C3w/mszone/e-st-RS_System_No1.txt); independent check authors/titles-1030/K52w/k52_ref.py.
pub const K52: &[&str] = &["kzmzn_rs_system1"];

const K52_RS: &str = concat!("[Declared readings] The page's formula, with the market swapped: RelStr = Typical() / Security(market, Typical()) (0 when Typical() = 0), CalcRelStr = RelStr / Mov(RelStr,5,S) (0 when RelStr = 0), CalcOBV = OBV() / Mov(OBV(),5,S) (0 when OBV() = 0), CalcStr = CalcRelStr x CalcOBV; enter long on Cross(CalcStr, 1), close long on Cross(1, CalcStr). Typical() = (H + L + C) / 3; a division by a zero 5-day average gives no value on that bar. The page compares a Warsaw stock with the WIG 20 index, which the vault does not hold: US instruments use the S&P 500 and Indian ones NIFTY 50 as the market, a labelled benchmark swap (decision #27). Security() pads a date the market lacks with its last valid bar (MetaStock), and runs with more than 5% such bars are withheld (decision #223). OBV() = the vault's MetaStock engine built-in (Cum of +volume on an up close, -volume on a down close, from the second bar of the loaded history). Needs volume on every day. The S&P 500 and SPY (NIFTY 50) are not run against themselves (decision #225). Cash-index check (decisions #177/#178): the rule run with the S&P 500 and with SPY as the market (2010-2020 and 1993-2026, 10 symbols) is not flagged in both windows, so the cash-index typical price is used, with this note. Long only.",
    " Fills at the signal day's close (the MetaStock System Tester default, trade delay 0). A forum/vendor sample with no printed results; indices, ETFs and stocks are a declared application. [Unstated choices, honest count 6 (R4 #400/#408)] (1) Security() pads a missing market date with the last valid bar (stated); (2) runs with more than 5% padded bars are withheld (stated); (3) the OBV engine definition (stated); (4) a zero 5-day average gives no value (stated); (5) the cash-index typical price is used (stated); (6) long only, fill at the close (stated).");

fn k52_card() -> StrategyDef {
    StrategyDef { id: "kzmzn_rs_system1", name: "RS System No.1: relative strength against the market times OBV, each over its 5-day average; long while above 1", group: "Metastock Zone systems",
        session: 0, dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &["BENCH.H", "BENCH.L", "BENCH.C"], book: "kzmzn", rules: &[
            "F|\"RelStr:=If( Typical()=0, 0, ( Typical() / Security(\"WIG20\",Typical()) ) ); AvgRelStr:=( Mov(RelStr,5,S)); CalcRelStr:=If( (RelStr=0),0, (RelStr/AvgRelStr) ); AvgOBV:=( Mov(OBV(),5,S) ); CalcOBV:=If( (OBV()=0),0, (OBV() / AvgOBV) ); CalcStr:=(CalcRelStr * CalcOBV);\" (page e-st-RS_System_No1); market = S&P 500 / NIFTY 50 for WIG20 (decision #27)",
            "E|\"enter long: Cross( Fml( \"RS System No.1\") , 1)\"", "X|\"close long: Cross( 1 , Fml( \"RS System No.1\") )\""],
        notes: K52_RS, claim: None }
}

/// CalcStr of RS System No.1 (market typical price `mt`, NaN where the market has no bar).
pub fn rs1_calcstr(x: &Ctx, mt: &[f64]) -> Vec<f64> {
    let n = x.c.len();
    let tp: Vec<f64> = (0..n).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.).collect();
    let rel: Vec<f64> = (0..n).map(|i| if tp[i] == 0. { 0. } else { tp[i] / mt[i] }).collect();
    let avg = sma(&rel, 5);
    let none = |_: &str| None;
    let obv = super::msws::Eng::new(x, &none).eval_src("OBV()").map(|v| v.to_vec()).unwrap_or_else(|_| vec![f64::NAN; n]);
    let aobv = sma(&obv, 5);
    let div = |a: f64, b: f64| if a == 0. { 0. } else if b == 0. { f64::NAN } else { a / b }; // If(x=0,0,x/avg); x/0 gives no value
    (0..n).map(|i| div(rel[i], avg[i]) * div(obv[i], aobv[i])).collect()
}

fn k52_run(x: &Ctx, from: usize, to: usize) -> Option<Vec<Trade>> {
    let (Some(h), Some(l), Some(c)) = (x.series("BENCH.H"), x.series("BENCH.L"), x.series("BENCH.C")) else { return Some(vec![]) };
    let mt: Vec<f64> = (0..x.c.len()).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
    let cs = rs1_calcstr(x, &mt);
    let n = cs.len();
    let one = vec![1.; n];
    let sig = Sig { el: (0..n).map(|i| cross(&cs, &one, i)).collect(), xl: (0..n).map(|i| cross(&one, &cs, i)).collect(), es: vec![false; n], xs: vec![false; n] };
    Some(super::msws::simulate(x, from, to, &sig, Exec::default()))
}

// ===================================================================== lane K2 (29 Dec 2026)
// To-code rows 1884, 1973, 1980 (R4 #1159, #1163). Pages: D050225 PDF p.290, p.395, p.1140.
pub const K2C: &[&str] = &["kzmzn_cci_ema", "kzmzn_chandelier", "kzmzn_timed_exit", "kzmzn_karnish_fosc", "kzmzn_inertia", "kzmzn_breakout_range2", "kzmzn_fibfo", "kzmzn_hv_nr4_or_ib", "kzmzn_cci_lambert", "kzmzn_hefner_po", "kzmzn_random_entry", "kzmzn_rsi_trough_div", "kzmzn_three_stoch", "kzmzn_bb_hook", "kzmzn_stoch_pvt", "kzmzn_adx_di", "kzmzn_pldot_hl", "kzmzn_pldot_mp", "kzmzn_rsi_bband", "kzmzn_vol_osc", "kzmzn_three_ema_highs", "kzmzn_llv18_atr_entry", "kzmzn_jkl", "kzmzn_atr_defence_line"];

const K2_CCI: &str = concat!("[Declared readings] The list reply's 'CCI System Test' (p.290): buy on Cross(CCI(14), Mov(CCI(14),20,E)), sell on the opposite cross, always in. The p.391 form of the same idea crosses the other way round and is the card mstt_cci_ma_cross. [Unstated choices, honest count 2] (1) the sell also opens the short; (2) fills at the signal close.", common!());
const K2_CH: &str = concat!("[Declared readings] Glen Wallace's MetaStock code of LeBeau's Chandelier exit (p.395) with its printed sample entry: long on Cross(CLOSE, Mov(C,20,E)), short on Cross(Mov(C,20,E), CLOSE). Long exit when the low reaches the highest high since entry minus 3 ATR(10) (mirror for shorts); option exit = 2 uses the highest close minus 2.5 ATR(10), exit = 3 both as the code prints them. The money-management stop is left blank by the source and is not applied. Options exit = 4..19 are other exit tools of the same archive, each on the same printed entry (p.397-399, 456, 118, 124, 126, 132, 341, 969, 1074-1075, 1150, 1262, 1265, 632, 667; Kase's own book D049742 pdf 105-112). A tool that prints only a level is read as a standing stop (the bar reaches the level of the bar before; shorts mirrored where only the long side is printed). Exit 8 takes the lower band for longs and the upper for shorts, as the author says in words. Exit 9 uses the high, the printed default. Exit 6: \"a few ticks\" is read as one tick (strictly under the low). Exit 18 is Kase's definition: trade extreme minus the mean two-bar true range and 0, 1, 2.2 or 3.6 standard deviations, out on the close beyond it; \"a minimum of 30 periods is employed when evaluating the range\" (D049742 pdf 105, said of the Random Walk Index) gives the 30. Exit 19 is the list version with 20. [Unstated choices, honest count 4] (1) the sample entry is the entry; (2) no money stop; (3) exit at the close of the day the stop is reached (the code is a signal, not a stop order); (4) the entry fills at the signal close.", common!());
const K2_TE: &str = concat!("[Declared readings] Roy Larsen's timed exit (p.1140) with the sample entry: MACD() > 0 and the close above each of the three previous highs. Exit on the 4th bar after the last bar of the signal (trailing edge, printed first); option edge = 1 counts from the first bar of the signal. Long only. [Unstated choices, honest count 4] (1) the entry is labelled 'only sample'; (2) trailing edge of the two printed; (3) long only; (4) fills at the signal close.", common!());

const K2_FO: &str = "[Printed system, unverified] Steve Karnish (p.314): Enter long Cross(-3.4, ForecastOsc(C,13)), enter short Cross(ForecastOsc(C,13), 3.4), following day's open, stop and reverse. Cross(level, x) is the oscillator falling through the lower level. The oscillator is the one of the vault's other Forecast Oscillator cards (100 x (C - yesterday's time series forecast) / C). p.508-510 gives the same frame with example values 8 / -2.3 / 0.1 (set them with the parameters). No results printed.";

const K2_IN: &str = "[2 declared readings, unverified] Kamil Jaros (p.766): long while Inertia(9,17) is above its 13-bar exponential average, short while below. Inertia is MetaStock's published definition (MetaStock Professional manual: 'Inertia is simply a smoothed RVI. The smoothing mechanism is a Linear Regression indicator'; inertia(REGRESSION PERIODS, RVI PERIODS); the RVI is the RSI calculation on the standard deviation). Our choices: (1) standard deviation over 10 closes, as Dorsey 1993, the manual gives none; (2) the RVI is taken on closes, not the 1995 average of highs and lows. Signal close fills. No results printed.";

fn inertia_line(c: &[f64], sd: usize, rvi_n: usize, reg: usize) -> Vec<f64> {
    let r = super::b1ind::rvi(c, sd, rvi_n);
    (0..c.len()).map(|i| if i + 1 < reg || !r[i + 1 - reg].is_finite() { f64::NAN } else { super::ddrvi::lin_reg_value(&r, i, reg, 0) }).collect()
}

const K2_BR: &str = "[1 unstated choice, unverified] Mark Vakkur (p.245): buy at the close of a day whose high is above the highest high of the previous N days, if the last such day was at least N days before; the printed inactivity stop (N periods, a 10000 % minimum change that is never reached) closes after N days. Long only. Our choice: N = 10, the printed search runs 2 to 20 and names no value.";
const K2_FF: &str = "[2 unstated choices, unverified] Steve Karnish (p.504): the average of the Forecast Oscillator over 3, 5 and 8 closes; long on Cross(opt1, FibFO), short on Cross(FibFO, opt2), stop and reverse. The two levels are optimiser variables; the page prints semi-optimised values per futures market (p.505). Our choices: (1) buy level -0.3 and (2) sell level 0.3, the pair printed for the British pound.";

fn k2_catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "Metastock Zone systems", session: 0, dir, status: Status::Live,
        needs_volume: matches!(id, "kzmzn_random_entry" | "kzmzn_stoch_pvt" | "kzmzn_vol_osc"), needs_vix: false, needs_series: &[], book: "kzmzn", rules, notes, claim: None };
    vec![
        d("kzmzn_cci_ema", "CCI system test: CCI(14) crossing above its 20-day EMA buys, crossing below sells, always in", "Long/Short", &[
            "E|\"Buy cross(CCI(14),mov(CCI(14),20,E))\" (p.290)", "X|\"Sell cross(mov(CCI(14),20,E),CCI(14))\""], K2_CCI),
        d("kzmzn_chandelier", "Chandelier exit (LeBeau) with the sample entry: close crossing its 20-day EMA, out 3 ATR(10) from the extreme", "Long/Short", &[
            "E|\"LongEntry:= ... Cross(CLOSE, Mov(C,20,E))\"; \"ShortEntry:= ... Cross(Mov(C,20,E), CLOSE)\" (p.395)",
            "X|\"If(LOW <= HighestSince(1,PREV=0, HIGH) - 3 * ATR(10), -PREV\"; short: \"If(HIGH >= LowestSince(1,PREV=0, LOW) + 3 * ATR(10), -PREV\""], K2_CH),
        d("kzmzn_timed_exit", "Timed exit (Larsen): MACD above 0 and a close above three previous highs, out 4 bars after the signal", "Long", &[
            "E|\"Long Entry {only sample} MACD() > 0 AND C > Ref(H,-1) AND C > Ref(H,-2) AND C > Ref(H,-3)\" (p.1140)",
            "X|\"{from trailing edge} ... Pause:=Alert(Signal,Delay); Pause=0 AND Alert(Pause,2);\" with Delay 4"], K2_TE),
        d("kzmzn_breakout_range2", "Breakout Range2: the first new N-day high in N days buys, out after N days", "Long", &[
            "E|\"event:=H > HHV(Ref(H,-1),lb); If(event AND (Ref(BarsSince(event),-1)>=lb),1, 0 )\" (p.245)", "X|\"Inactivity: Minimum Change: 10000; Periods: OPT1\""], K2_BR),
        d("kzmzn_fibfo", "FibFO II: average Forecast Oscillator (3, 5, 8), long at -0.3, short at 0.3", "Long/Short", &[
            "E|\"Enter Long/Close Short: Cross(opt1,Fml(\"FibFO II\"))\" (p.504)", "X|\"Enter Short/Close Long: Cross(Fml(\"FibFO II\"),opt2)\""], K2_FF),
        d("kzmzn_inertia", "Inertia(9,17) against its 13-day exponential average, long and short", "Long/Short", &[
            "E|\"Enter long: Inertia(9 ,17 ) > Mov( Inertia(9 ,17 ) ,13,E)\" (p.766)", "X|\"Enter short: Inertia(9 ,17 ) < Mov( Inertia(9 ,17 ) ,13,E)\""], K2_IN),
        d("kzmzn_karnish_fosc", "Forecast Oscillator (Karnish): 13-bar oscillator at -3.4 buys, at +3.4 sells short, next day's open", "Long/Short", &[
            "E|\"Enter long: Cross(-3.4,ForecastOsc(CLOSE,13))\" (p.314)", "X|\"Enter short: Cross(ForecastOsc(CLOSE,13),3.4)\"; \"I always trade the following day's opening\""], K2_FO),
        d("kzmzn_hv_nr4_or_ib", "Historical volatility 5/99 under 0.5 with an NR4 or inside day (Connors-Raschke exploration): next day's breakout, out on day 3", "Long/Short", &[
            "E|\"Filter: ColA < 0.5 AND (ColB = 1 OR ColC = 1)\"; \"The high and low are displayed ... to determine the entry points\" (p.586)",
            "X|Protective stop at the other extreme of the setup day; out at the close of day 3 (not printed: the choices of the Connors NR4 card)",
            "F|Where one day reaches both levels, the 1-minute bars decide the order (days without minutes: the daily bar path, the extreme nearer the open first). Published on SPY, SPX and NIFTYBANK only (R4 #1157 (3)): other markets have no minute data or stay over 5 % unresolved."],
            "[3 unstated choices, unverified] The page prints only the screen. (1) Stop orders for the next day only, one tick above the high and below the low; (2) protective stop at the opposite one; (3) exit at the close of day 3."),
        d("kzmzn_cci_lambert", "CCI rules (Lambert): above +100 buys, back below sells; below -100 sells short, back above covers", "Long/Short", &[
            "E|\"Buy long when CCI goes above +100%\" (p.292)", "X|\"Sell long when CCI subsequently returns below 100%; cover shorts above -100%\""], "[1 unstated choice, unverified] CCI period 14 (the text names no period for daily bars)."),
        d("kzmzn_hefner_po", "Price Oscillator (Hefner): close minus the last 2% peak or trough, zero crosses", "Long/Short", &[
            "E|\"Cross(Fml(Price Oscillator - Von Hef),0) AND Ref(Fml(...),-2) < Fml(...)\" (p.816)", "X|\"sell on the cross below 0\""], "[1 declared reading, unverified] Peak()/Trough() are read from pivots already confirmed by a 2% reversal (MetaStock repaints them with later bars)."),
        d("kzmzn_random_entry", "Random entry (Nadeau): volume divisible by 23 buys, by 31 sells short", "Long/Short", &[
            "E|\"ENTER LONG Mod(Volume,23)=0\" (p.941)", "X|\"ENTER SHORT Mod(Volume,31)=1; the opposite signal closes\""], "[1 declared reading, unverified] A test harness, not an edge: the source offers it to study exits. Volume as stored (the page says to rescale large volumes)."),
        d("kzmzn_rsi_trough_div", "RSI divergence exploration: RSI above and close below their last troughs buys, the mirror sells short", "Long/Short", &[
            "E|\"Ref(RSI(14),-1)>Trough(1,RSI(14),.8) AND Ref(CLOSE,-1)<Trough(1,CLOSE,.2)\" (p.961)", "X|\"Ref(RSI(14),-1)<Trough(1,RSI(14),.8) AND Ref(CLOSE,-1)>Trough(1,CLOSE,.2)\""], "[2 declared readings, unverified] (1) The printed screens are used as stop-and-reverse entries; (2) Trough() is read from confirmed troughs only. The bearish screen uses Trough, as printed."),
        d("kzmzn_three_stoch", "Three stochastics (Simianer): 5,3 and 15,9 rising with 25,18 above its 3 EMA buys; both falling sells", "Long", &[
            "E|\"buy: Stoch(5,3) > Ref(Stoch(5,3),-1) AND Stoch(15,9) > Ref(Stoch(15,9),-1) AND Stoch(25,18) > Mov(Stoch(25,18),3,E)\" (p.1099)", "X|\"sell: both falling AND Stoch(25,18) > Mov(Stoch(25,18),3,E)\""], "[1 declared reading, unverified] 'sell' closes the long (no short is described). The sell keeps the printed 'above' for the 25,18 line."),
        d("kzmzn_bb_hook", "Bollinger hookup and hookdown (Barone): close back inside the 20-day, 2 deviation band", "Long/Short", &[
            "E|\"LowerBB: C > LowerBB AND Ref(C,-1) < Ref(LowerBB,-1)\" (p.1227)", "X|\"UpperBB: C < UpperBB AND Ref(C,-1) > Ref(UpperBB,-1)\""], "[1 declared reading, unverified] The hooks ('price reversal') are used as stop-and-reverse signals."),
        d("kzmzn_stoch_pvt", "Volume accumulation percent: 19-bar stochastic of PVT, fast 5 SMA against its 3 SMA", "Long/Short", &[
            "E|\"Signals are generated by the fast crossing above the slow line\" (p.1275)", "X|\"or below the slow line\""], "[1 declared reading, unverified] Both directions, stop and reverse."),
        d("kzmzn_adx_di", "ADX and directional lines: +DI above -DI with ADX rising is long, the mirror short", "Long/Short", &[
            "E|\"Open Long: PDI(opt1) > MDI(opt1) AND ADX(opt1) > Ref(ADX(opt1),-1)\" (p.150)", "X|\"Open Short: PDI(opt1) < MDI(opt1) AND ADX(opt1) < Ref(ADX(opt1),-1)\""], "[1 unstated choice, unverified] Period 14 for the optimiser variable opt1."),
        d("kzmzn_pldot_hl", "PLdot H-L: close crossing the average high buys, crossing the average low sells short", "Long/Short", &[
            "E|\"Open Long: Cross(c,mov(h,opt1,s))\" (p.843)", "X|\"Open Short: Cross(mov(l,opt2,s),c)\""], "[1 unstated choice, unverified] opt1 = opt2 = 3 (the PLdot is a three-bar average)."),
        d("kzmzn_pldot_mp", "PLdot MP: close crossing the average median price buys or sells short", "Long/Short", &[
            "E|\"Open Long: Cross(c,mov(mp(),opt1,s))\" (p.845)", "X|\"Open Short: Cross(mov(mp(),opt2,s),c)\""], "[1 unstated choice, unverified] opt1 = opt2 = 3 (the PLdot is a three-bar average)."),
        d("kzmzn_rsi_bband", "RSI and Bollinger (Wasowski): low at the lower band with RSI(20) under 30 buys; RSI over 70 sells short", "Long/Short", &[
            "E|\"Open Long: Low<=BbandBot(c,20,s,2) and rsi(20)<30\" (p.950)", "X|\"Open Short: high>=BbandBot(c,20,s,2) and rsi(20)>70\""], "[1 declared reading, unverified] The short rule names the BOTTOM band, as printed; scevbb's card uses the top band there."),
        d("kzmzn_vol_osc", "Volume oscillator zero cross, stop and reverse", "Long/Short", &[
            "E|\"Enter long: OscV(opt1,opt2,E,%) > 0 AND Ref(OscV(opt1,opt2,E,%),-1) < 0\" (p.1291)", "X|\"Enter short: OscV(...) < 0 AND Ref(OscV(...),-1) > 0\""], "[2 unstated choices, unverified] opt1 = 11 and opt2 = 25 days, inside the printed range 5..40."),
        d("kzmzn_three_ema_highs", "Three averages (Greening): 13, 55 and 144-day EMAs all at a recent high buys, all at a recent low sells short", "Long/Short", &[
            "E|\"Enter Long: HHV(Mov(C,opt1,E),5) = HHV(Mov(C,opt1,E),13) AND ... opt2 AND ... opt3\" (p.1411)", "X|\"Close Long: LLV(..opt1..,5) = LLV(..,13) AND the same for opt2\""], "[1 unstated choice, unverified] Lengths 13, 55 and 144: the first value of each printed optimiser range (13 or 21, from 55, 144 or 233)."),
        d("kzmzn_llv18_atr_entry", "18-day low then a buy stop 0.7 ATR(50) above that bar's high (Taglavore, Nadeau); out on a close under the prior low or on day 3", "Long", &[
            "E|\"SETUP:=L=LLV(L,18); LONGTRIGGER:=H>=(ValueWhen(1,SETUP=1,HIGH)+0.7*(ATR(50)))\" (p.454)", "X|\"My exit has been C<Ref(L,-1)\" and \"the three day in trade rule\" (p.453)"],
            "[2 unstated choices, unverified] (1) A resting buy stop, filled at the level or at a higher open, with the previous day's ATR. (2) The three-day rule read as a hard exit at the close of day 3. Long only: the page's exit is for buys."),
        d("kzmzn_jkl", "JKL system (Kilon): deviation-weighted mid price against its average, stop and reverse", "Long/Short", &[
            "E|\"E Long: Sum(Stdev((C+O)/2,opt2)*(C+O)/2,opt2)/Sum(Stdev((C+O)/2,opt2),opt2) - Mov(same,opt3,SIMPLE) > opt1\" (p.628)", "X|\"C Long: the same < opt1\"; the short rules are its mirror"],
            "[3 unstated choices, unverified] Only optimiser ranges are printed; the midpoints are used: opt1 = 0 (of -15..15), opt2 = 6 (3..10), opt3 = 15 (10..20)."),
        d("kzmzn_atr_defence_line", "ATR defence line (Linia Obrony): 14-day average cross entry, trailing line 1.5 ATR(2) over 6 days", "Long/Short", &[
            "E|\"Open Long: C > Mov(c,14,s)\" (p.709, printed as an example criterion)", "X|\"Close Long: C<HHV(L - (opt4*ATR(opt5))/10,opt6)\"; defaults 15, 2, 6 (p.689)"],
            "[2 unstated choices, unverified] (1) The example entry is used. (2) The exit numbers are the defaults of the indicator printed beside it (long side from Low, short from High)."),
    ]
}

/// Close minus the most recently confirmed 2% peak or trough (p.814), using only pivots known on that bar.
fn hefner_osc(c: &[f64]) -> Vec<f64> {
    let (pk, tr) = super::msws::pivots(c, 2.);
    let mut ev: Vec<(usize, f64)> = pk.into_iter().chain(tr).collect();
    ev.sort_by_key(|e| e.0);
    let mut k = 0;
    (0..c.len()).map(|i| { while k < ev.len() && ev[k].0 <= i { k += 1; } if k == 0 { f64::NAN } else { c[i] - ev[k - 1].1 } }).collect()
}

/// Rolling highest (`max`) or lowest of the last `n` values; NaN until all `n` are there.
fn roll(v: &[f64], n: usize, max: bool) -> Vec<f64> {
    (0..v.len()).map(|i| {
        if i + 1 < n { return f64::NAN; }
        v[i + 1 - n..=i].iter().fold(v[i], |a, &b| if a.is_nan() || b.is_nan() { f64::NAN } else if max { a.max(b) } else { a.min(b) })
    }).collect()
}

/// Mean and population standard deviation of the last `n` values.
fn mean_sd(v: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    (0..v.len()).map(|i| {
        if i + 1 < n { return (f64::NAN, f64::NAN); }
        let w = &v[i + 1 - n..=i];
        let m = w.iter().sum::<f64>() / n as f64;
        (m, (w.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n as f64).sqrt())
    }).unzip()
}

/// Exit tools that do not depend on the position (exit = 7..12, 14..17, 19): (long exit, short exit) per bar.
/// A level tool is a standing stop: the bar's low / high against the level of the bar before.
fn level_exits(x: &Ctx, mode: u8, line: usize, mult: f64, chl: u8, f: &mut dyn FnMut(&str) -> Vec<f64>) -> (Vec<bool>, Vec<bool>) {
    let n = x.c.len();
    let (h, l, c) = (&x.h[..], &x.l[..], &x.c[..]);
    let at = |v: &dyn Fn(usize) -> f64| (0..n).map(v).collect::<Vec<f64>>();
    let touch = |lo: Vec<f64>, hi: Vec<f64>| -> (Vec<bool>, Vec<bool>) { ((0..n).map(|i| i > 0 && l[i] <= lo[i - 1]).collect(), (0..n).map(|i| i > 0 && h[i] >= hi[i - 1]).collect()) };
    let below = |lo: Vec<f64>, hi: Vec<f64>| -> (Vec<bool>, Vec<bool>) { ((0..n).map(|i| c[i] < lo[i]).collect(), (0..n).map(|i| c[i] > hi[i]).collect()) };
    match mode {
        7 => {
            let a = f("ATR(10)");
            let (hh, ll) = (roll(h, 10, true), roll(l, 10, false));
            touch(roll(&at(&|i| hh[i] - 3. * a[i]), 20, true), roll(&at(&|i| ll[i] + 3. * a[i]), 20, false))
        }
        8 => {
            let a = f("ATR(5)");
            let (hh, ll) = (roll(h, 5, true), roll(l, 5, false));
            touch(roll(&at(&|i| hh[i] - a[i]), 10, false), roll(&at(&|i| ll[i] + a[i]), 10, true))
        }
        9 | 11 => {
            let (a, k) = (f("ATR(5)"), if mode == 9 { 3. } else { 2.5 });
            touch(roll(&at(&|i| h[i] - k * a[i]), 10, true), roll(&at(&|i| l[i] + k * a[i]), 10, false))
        }
        10 => {
            // SL = C -+ 2 ATR(8); it moves only when it is the best of the last 8, else the stop before stays
            let a = f("ATR(8)");
            let ratchet = |sl: Vec<f64>, max: bool| {
                let best = roll(&sl, 8, max);
                let mut prev = f64::NAN;
                (0..n).map(|i| {
                    if sl[i].is_finite() && (prev.is_nan() || !(if max { sl[i] < best[i] } else { sl[i] > best[i] })) { prev = sl[i]; }
                    prev
                }).collect::<Vec<f64>>()
            };
            touch(ratchet(at(&|i| c[i] - 2. * a[i]), true), ratchet(at(&|i| c[i] + 2. * a[i]), false))
        }
        12 => {
            // 1 if HHV(L,5) = HHV(L,19), else 2 if today's change of the low is the lowest of 17; shorts mirrored on highs
            let side = |v: &[f64], max: bool| {
                let (a, b) = (roll(v, 5, max), roll(v, 19, max));
                let d = at(&|i| if i == 0 { f64::NAN } else { v[i] - v[i - 1] });
                let e = roll(&d, 17, !max);
                (0..n).map(|i| {
                    let value = if a[i] == b[i] { 1 } else if d[i] == e[i] { 2 } else { 0 };
                    value != 0 && (chl == 3 || chl == value)
                }).collect::<Vec<bool>>()
            };
            (side(l, true), side(h, false))
        }
        14 => {
            let (mh, ml) = (f("Mov(H,3,S)"), f("Mov(L,3,S)"));
            let mut state = 0i8;
            (0..n).map(|i| {
                if i > 0 && c[i] > mh[i - 1] { state = 1 } else if i > 0 && c[i] < ml[i - 1] { state = -1 }
                (state == -1, state == 1)
            }).unzip()
        }
        15 => {
            let a = f("ATR(10)");
            let (hh, ll) = (roll(h, 10, true), roll(l, 10, false));
            touch(at(&|i| ll[i] + a[i]), at(&|i| hh[i] - a[i]))
        }
        16 => {
            // Herman's 10 % line, which flips to the other side of the close when crossed
            let mut prev = 0f64;
            let v: Vec<f64> = (0..n).map(|i| {
                let (now, was) = (c[i], if i == 0 { f64::NAN } else { c[i - 1] });
                prev = if now == prev { prev } else if was < prev && now < prev { prev.min(now * 1.1) }
                       else if was > prev && now > prev { prev.max(now * 0.9) } else if now > prev { now * 0.9 } else { now * 1.1 };
                prev
            }).collect();
            below(v.clone(), v)
        }
        17 => {
            let (a, e10, e11) = (f("ATR(10)"), f("Mov(C,10,E)"), f("Mov(C,11,E)"));
            let (hh, ll) = (roll(h, 5, true), roll(l, 5, false));
            let (up, dn) = (at(&|i| hh[i] - mult * a[i]), at(&|i| ll[i] + mult * a[i]));
            let v = at(&|i| {
                if i == 0 { return f64::NAN; }
                let (d, d1) = (e10[i] - e11[i], e10[i - 1] - e11[i - 1]);
                if d >= 0. { if d1 < 0. { up[i] } else { up[i].max(up[i - 1]) } }
                else if d1 >= 0. { dn[i] } else { dn[i].min(dn[i - 1]) }
            });
            touch(v.clone(), v)
        }
        19 => {
            let (hh, ll) = (roll(h, 2, true), roll(l, 2, false));
            let (avg, sd) = mean_sd(&at(&|i| hh[i] - ll[i]), 20);
            let k = [0., 1., 2.2, 3.6][line.min(3)];
            below(roll(&at(&|i| h[i] - avg[i] - k * sd[i]), 20, true), roll(&at(&|i| l[i] + avg[i] + k * sd[i]), 20, false))
        }
        _ => (vec![false; n], vec![false; n]),
    }
}

/// Chandelier and the other exit tools: the stop hangs from the extreme since the entry bar, so the position is
/// tracked here in the order `msws::simulate_conv` uses (exit from the bar after entry, no same-direction re-entry
/// on the exit bar).
fn chandelier_exits(x: &Ctx, from: usize, to: usize, s: &mut Sig, mode: u8, reverse: bool, p: &Params, f: &mut dyn FnMut(&str) -> Vec<f64>) {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (line, days) = (g("line", 1.) as usize, g("days", 25.) as usize);
    let atr = f("ATR(10)");
    let fixed = level_exits(x, mode, line, g("mult", 2.), g("chl", 2.) as u8, f);
    // Kase: mean and standard deviation of the two-bar true range over 30 bars
    let kase = (mode == 18).then(|| {
        let tr: Vec<f64> = (0..x.c.len()).map(|i| if i < 2 { f64::NAN } else {
            x.h[i].max(x.h[i - 1]).max(x.c[i - 2]) - x.l[i].min(x.l[i - 1]).min(x.c[i - 2])
        }).collect();
        mean_sd(&tr, 30)
    });
    let (mut pos, mut entry, mut hi, mut lo, mut hc, mut lc, mut stop) = (0i8, 0, 0f64, 0f64, 0f64, 0f64, f64::NAN);
    for i in from..=to {
        let mut out = 0i8;
        if pos != 0 && i > entry {
            (hi, lo, hc, lc) = (hi.max(x.h[i]), lo.min(x.l[i]), hc.max(x.c[i]), lc.min(x.c[i]));
            let (a, long) = (atr[i], pos > 0);
            let reached = if long { x.l[i] <= stop } else { x.h[i] >= stop };
            let hit = match mode {
                1..=3 => {
                    let (high, close) = (mode != 2, mode != 1);
                    if long { (high && x.l[i] <= hi - 3. * a) || (close && x.l[i] <= hc - 2.5 * a) }
                    else { (high && x.h[i] >= lo + 3. * a) || (close && x.h[i] >= lc + 2.5 * a) }
                }
                4 => {
                    // fast Chandelier: the stop moves to the extreme's stop only while that stays beyond the close
                    let next = if long { hi - 3. * a } else { lo + 3. * a };
                    let better = if long { next >= stop && next <= x.c[i] } else { next <= stop && next >= x.c[i] };
                    if !reached && better { stop = next; }
                    reached
                }
                5 => {
                    if !reached { stop = if long { stop.max(x.h[i] - 3. * a).max(x.c[i] - 2.5 * a) } else { stop.min(x.l[i] + 3. * a).min(x.c[i] + 2.5 * a) }; }
                    reached
                }
                6 => {
                    // one tick under the last bar that closed in its upper quarter (mirror for shorts)
                    let through = if long { x.l[i] < stop } else { x.h[i] > stop };
                    if let Some(v) = quarter_stop(x, i, long) { stop = v; }
                    through
                }
                13 => i - entry == days,
                18 => kase.as_ref().is_some_and(|(avg, sd)| {
                    let d = avg[i] + [0., 1., 2.2, 3.6][line.min(3)] * sd[i];
                    if long { x.c[i] < hi - d } else { x.c[i] > lo + d }
                }),
                _ => if long { fixed.0[i] } else { fixed.1[i] },
            };
            if hit { if long { s.xl[i] = true } else { s.xs[i] = true } }
            if hit || (reverse && if long { s.es[i] } else { s.el[i] }) { out = pos; pos = 0; }
        }
        if pos == 0 {
            pos = if s.el[i] && out <= 0 { 1 } else if s.es[i] && out >= 0 { -1 } else { 0 };
            if pos != 0 {
                (entry, hi, lo, hc, lc) = (i, x.h[i], x.l[i], x.c[i], x.c[i]);
                let (a, long) = (atr[i], pos > 0);
                stop = match mode {
                    4 => if long { x.h[i] - 3. * a } else { x.l[i] + 3. * a },
                    5 => if long { (x.h[i] - 3. * a).max(x.c[i] - 2.5 * a) } else { (x.l[i] + 3. * a).min(x.c[i] + 2.5 * a) },
                    6 => quarter_stop(x, i, long).unwrap_or(f64::NAN),
                    _ => f64::NAN,
                };
            }
        }
    }
}

/// Glen Wallace (p.456): a bar closing in the upper quarter of its range sets the long stop under it.
fn quarter_stop(x: &Ctx, i: usize, long: bool) -> Option<f64> {
    let q = 0.25 * (x.h[i] - x.l[i]);
    if long { (x.c[i] >= x.h[i] - q).then_some(x.l[i]) } else { (x.c[i] <= x.l[i] + q).then_some(x.h[i]) }
}

/// Exit on the `delay`-th bar after the signal ends (trailing edge) or starts (leading edge), if no newer one came.
fn timed_exits(sig: &[bool], delay: usize, leading: bool) -> Vec<bool> {
    let mark: Vec<bool> = (0..sig.len()).map(|i| sig[i] && !(leading && i > 0 && sig[i - 1])).collect();
    (0..sig.len()).map(|i| i >= delay && mark[i - delay] && !mark[i - delay + 1..=i].iter().any(|b| *b)).collect()
}

/// A new high over the previous `lb` bars whose last one was at least `lb` bars before yesterday.
fn breakout_events(h: &[f64], lb: usize) -> Vec<bool> {
    let mut last = None;
    (0..h.len()).map(|i| {
        let event = i >= lb && h[i] > h[i - lb..i].iter().copied().fold(f64::MIN, f64::max);
        let fresh = event && last.is_some_and(|e| i - 1 - e >= lb);
        if event { last = Some(i); }
        fresh
    }).collect()
}

fn k2_run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = x.c.len();
    let none = |_: &str| None;
    let mut eng = super::msws::Eng::new(x, &none);
    let mut f = |src: &str| eng.eval_src(src).map(|v| v.to_vec()).unwrap_or_else(|_| vec![f64::NAN; n]);
    if id == "kzmzn_hv_nr4_or_ib" {
        let s = f("Std(Log(C/Ref(C,-1)),5)/Std(Log(C/Ref(C,-1)),99)<0.5 AND (H-L<Ref(LLV(H-L,3),-1) OR (H<Ref(H,-1) AND L>Ref(L,-1)))");
        return Some(super::sprfs::nr4_trades_ep6(x, from, to, x.market_tick(), 3, &|t| s[t] == 1., crate::intraday_ep6::on(id, p)));
    }
    if id == "kzmzn_llv18_atr_entry" {
        let (setup, atr) = (f("L=LLV(L,18)"), f("ATR(50)"));
        return Some(stop_after_setup(x, from, to, &setup, &atr, 0.7, 3));
    }
    let flat = vec![false; n];
    let (sig, reverse) = match id {
        "kzmzn_cci_ema" => {
            let (a, b) = (f("CCI(14)"), f("Mov(CCI(14),20,E)"));
            (rev((0..n).map(|i| cross(&a, &b, i)).collect(), (0..n).map(|i| cross(&b, &a, i)).collect()), true)
        }
        "kzmzn_chandelier" => {
            let e = f("Mov(C,20,E)");
            let mut s = Sig { el: (0..n).map(|i| cross(&x.c, &e, i)).collect(), es: (0..n).map(|i| cross(&e, &x.c, i)).collect(), xl: flat.clone(), xs: flat };
            let reverse = super::msws::reverse_on(p);
            chandelier_exits(x, from, to, &mut s, g("exit", 1.) as u8, reverse, p, &mut f);
            (s, reverse)
        }
        "kzmzn_timed_exit" => {
            let m = f("MACD()");
            let el: Vec<bool> = (0..n).map(|i| i >= 3 && m[i] > 0. && (1..=3).all(|k| x.c[i] > x.h[i - k])).collect();
            let xl = timed_exits(&el, g("delay", 4.).round().max(1.) as usize, g("edge", 0.) >= 0.5);
            (Sig { el, xl, es: flat.clone(), xs: flat }, true)
        }
        "kzmzn_breakout_range2" => {
            let lb = g("lb", 10.).round().max(2.) as usize;
            let el = breakout_events(&x.h, lb);
            let xl: Vec<bool> = (0..n).map(|i| i >= lb && el[i - lb]).collect();
            (Sig { el, xl, es: flat.clone(), xs: flat }, true)
        }
        "kzmzn_fibfo" => {
            let f: Vec<Vec<f64>> = [3, 5, 8].iter().map(|&k| super::dgmf::forecast_osc(&x.c, k)).collect();
            let fo: Vec<f64> = (0..n).map(|i| (f[0][i] + f[1][i] + f[2][i]) / 3.).collect();
            let (lo, hi) = (vec![g("low", -0.3); n], vec![g("high", 0.3); n]);
            (rev((0..n).map(|i| cross(&lo, &fo, i)).collect(), (0..n).map(|i| cross(&fo, &hi, i)).collect()), true)
        }
        "kzmzn_inertia" => {
            let u = |k: &str, d: f64| g(k, d).round().max(2.) as usize;
            let a = inertia_line(&x.c, u("sd", 10.), u("rvi", 17.), u("reg", 9.));
            let b = super::msws::ema(&a, u("avg", 13.));
            (rev((0..n).map(|i| a[i] > b[i]).collect(), (0..n).map(|i| a[i] < b[i]).collect()), true)
        }
        "kzmzn_karnish_fosc" => {
            let fo = super::dgmf::forecast_osc(&x.c, g("n", 13.).round().max(2.) as usize);
            let (lo, hi) = (vec![g("low", -3.4); n], vec![g("high", 3.4); n]);
            (rev((0..n).map(|i| cross(&lo, &fo, i)).collect(), (0..n).map(|i| cross(&fo, &hi, i)).collect()), true)
        }
        "kzmzn_cci_lambert" if g("pring", 0.) >= 0.5 => {
            let a = f("CCI(20)");
            let (up, dn) = (vec![100.; n], vec![-100.; n]);
            (rev((0..n).map(|i| cross(&a, &dn, i)).collect(), (0..n).map(|i| cross(&up, &a, i)).collect()), true)
        }
        "kzmzn_cci_lambert" => {
            let a = f("CCI(14)");
            let (up, dn) = (vec![100.; n], vec![-100.; n]);
            (Sig { el: (0..n).map(|i| cross(&a, &up, i)).collect(), xl: (0..n).map(|i| cross(&up, &a, i)).collect(), es: (0..n).map(|i| cross(&dn, &a, i)).collect(), xs: (0..n).map(|i| cross(&a, &dn, i)).collect() }, true)
        }
        "kzmzn_hefner_po" => {
            let osc = hefner_osc(&x.c);
            let zero = vec![0.; n];
            (rev((0..n).map(|i| i >= 2 && cross(&osc, &zero, i) && osc[i - 2] < osc[i]).collect(), (0..n).map(|i| cross(&zero, &osc, i)).collect()), true)
        }
        "kzmzn_random_entry" => {
            let v = f("V");
            (rev((0..n).map(|i| v[i] > 0. && v[i] % 23. == 0.).collect(), (0..n).map(|i| v[i] > 0. && v[i] % 31. == 1.).collect()), true)
        }
        "kzmzn_rsi_trough_div" => {
            let (el, es) = (f("Ref(RSI(14),-1)>Trough(1,RSI(14),.8) AND Ref(C,-1)<Trough(1,C,.2)"), f("Ref(RSI(14),-1)<Trough(1,RSI(14),.8) AND Ref(C,-1)>Trough(1,C,.2)"));
            (rev(el.iter().map(|&v| v == 1.).collect(), es.iter().map(|&v| v == 1.).collect()), true)
        }
        "kzmzn_three_stoch" => {
            let el = f("Stoch(5,3)>Ref(Stoch(5,3),-1) AND Stoch(15,9)>Ref(Stoch(15,9),-1) AND Stoch(25,18)>Mov(Stoch(25,18),3,E)");
            let xl = f("Stoch(5,3)<Ref(Stoch(5,3),-1) AND Stoch(15,9)<Ref(Stoch(15,9),-1) AND Stoch(25,18)>Mov(Stoch(25,18),3,E)");
            (Sig { el: el.iter().map(|&v| v == 1.).collect(), xl: xl.iter().map(|&v| v == 1.).collect(), es: flat.clone(), xs: flat }, true)
        }
        "kzmzn_bb_hook" => {
            let (el, es) = (f("C>Mov(C,20,S)-2*Std(C,20) AND Ref(C,-1)<Ref(Mov(C,20,S)-2*Std(C,20),-1)"), f("C<Mov(C,20,S)+2*Std(C,20) AND Ref(C,-1)>Ref(Mov(C,20,S)+2*Std(C,20),-1)"));
            (rev(el.iter().map(|&v| v == 1.).collect(), es.iter().map(|&v| v == 1.).collect()), true)
        }
        "kzmzn_stoch_pvt" => {
            let k = "Mov((PVT()-LLV(PVT(),19))/(HHV(PVT(),19)-LLV(PVT(),19)),5,S)";
            // the evaluator's Cross, not the native one: flat stochastic lines differ by float noise (R4 #931)
            let (el, es) = (f(&format!("Cross({k},Mov({k},3,S))")), f(&format!("Cross(Mov({k},3,S),{k})")));
            (rev(el.iter().map(|&v| v == 1.).collect(), es.iter().map(|&v| v == 1.).collect()), true)
        }
        "kzmzn_adx_di" | "kzmzn_pldot_hl" | "kzmzn_pldot_mp" | "kzmzn_rsi_bband" | "kzmzn_vol_osc" => {
            let (a, b) = match id {
                "kzmzn_adx_di" => ("PDI(14)>MDI(14) AND ADX(14)>Ref(ADX(14),-1)", "PDI(14)<MDI(14) AND ADX(14)<Ref(ADX(14),-1)"),
                "kzmzn_pldot_hl" => ("Cross(C,Mov(H,3,S))", "Cross(Mov(L,3,S),C)"),
                "kzmzn_pldot_mp" => ("Cross(C,Mov(MP(),3,S))", "Cross(Mov(MP(),3,S),C)"),
                "kzmzn_rsi_bband" => ("L<=Mov(C,20,S)-2*Std(C,20) AND RSI(20)<30", "H>=Mov(C,20,S)-2*Std(C,20) AND RSI(20)>70"),
                _ => ("Mov(V,11,E)-Mov(V,25,E)>0 AND Ref(Mov(V,11,E)-Mov(V,25,E),-1)<0", "Mov(V,11,E)-Mov(V,25,E)<0 AND Ref(Mov(V,11,E)-Mov(V,25,E),-1)>0"),
            };
            let (el, es) = (f(a), f(b));
            (rev(el.iter().map(|&v| v == 1.).collect(), es.iter().map(|&v| v == 1.).collect()), true)
        }
        "kzmzn_jkl" | "kzmzn_atr_defence_line" => {
            let mut b = |src: &str| -> Vec<bool> { f(src).iter().map(|&v| v == 1.).collect() };
            if id == "kzmzn_jkl" {
                let w = "Sum(Std((C+O)/2,6)*(C+O)/2,6)/Sum(Std((C+O)/2,6),6)";
                let osc = format!("{w}-Mov({w},15,S)");
                (rev(b(&format!("{osc}>0")), b(&format!("{osc}<0"))), true)
            } else {
                (Sig { el: b("C>Mov(C,14,S)"), xl: b("C<HHV(L-1.5*ATR(2),6)"), es: b("C<Mov(C,14,S)"), xs: b("C>LLV(H+1.5*ATR(2),6)") }, super::msws::reverse_on(p))
            }
        }
        "kzmzn_three_ema_highs" => {
            let at = |m: &str, k: u32| format!("{m}(Mov(C,{k},E),5)={m}(Mov(C,{k},E),13)");
            let mut all = |m: &str, ks: &[u32]| -> Vec<bool> { f(&ks.iter().map(|&k| at(m, k)).collect::<Vec<_>>().join(" AND ")).iter().map(|&v| v == 1.).collect() };
            (Sig { el: all("HHV", &[13, 55, 144]), xl: all("LLV", &[13, 55]), es: all("LLV", &[13, 55, 144]), xs: all("HHV", &[13, 55]) }, true)
        }
        _ => return None,
    };
    let exec = if id == "kzmzn_karnish_fosc" { super::msws::EXEC_NEXT_OPEN } else { Exec::default() };
    Some(super::msws::simulate_conv(x, from, to, &sig, exec, reverse))
}

/// Buy stop `k` ATR above the high of the latest setup bar (resting, so the previous day's ATR); out on a close under the
/// prior low or at the close of day `hold` (p.453-455). One position at a time; a setup stays usable after an exit (p.455).
fn stop_after_setup(x: &Ctx, from: usize, to: usize, setup: &[f64], atr: &[f64], k: f64, hold: usize) -> Vec<Trade> {
    let (mut out, mut high, mut i) = (vec![], f64::NAN, 0);
    let mut open: Option<Trade> = None;
    while i <= to {
        if open.is_none() && i >= from.max(1) {
            let level = high + k * atr[i - 1];
            if x.h[i] >= level {
                open = Some(Trade { dir: 1., legs: vec![Leg { i, px: x.o[i].max(level), w: 1. }], exit_i: i, exit_px: x.c[i], reason: String::new(),
                    entry_kind: "stop", signal_i: i - 1, open: false, exits: vec![] });
            }
        }
        if let Some(t) = open.as_mut() {
            let under = i >= 1 && x.c[i] < x.l[i - 1];
            let last = i + 1 == t.legs[0].i + hold;
            if under || last || i == to {
                (t.exit_i, t.exit_px, t.signal_i, t.open) = (i, x.c[i], i, !under && !last);
                t.reason = if under { "close under the prior low" } else if last { "day 3 close" } else { "open" }.into();
                out.extend(open.take());
            }
        }
        if setup[i] == 1. { high = x.h[i]; }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn breakout_needs_a_quiet_stretch() {
        let h = [1., 1., 2., 2., 2., 2., 3., 4.];
        let e = breakout_events(&h, 2);
        assert_eq!((0..8).filter(|&i| e[i]).collect::<Vec<_>>(), vec![6]); // bar 2 has no earlier event, bar 7 follows bar 6
    }
    #[test]
    fn timed_exit_edges() {
        let s = [false, true, true, false, false, false, false, false];
        let on = |v: Vec<bool>| (0..v.len()).filter(|&i| v[i]).collect::<Vec<_>>();
        assert_eq!(on(timed_exits(&s, 4, false)), vec![6]); // 4 bars after the last signal bar
        assert_eq!(on(timed_exits(&s, 4, true)), vec![5]); // 4 bars after the first
    }
    #[test]
    fn key_reversal_entry_and_exit() {
        // bar 1: lower low, higher close, close below high -> buy 10.5; bar 2: high 10.8 < 11 -> hold; bar 3: high 11.2 >= 10.8 -> out at 11
        let b = [(10., 11., 9.5, 10.), (10., 10.9, 9., 10.5), (10.5, 10.8, 10.35, 10.6), (10.6, 11.2, 10.4, 11.)];
        let r: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kzmzn_key_rev", &x, 0, 3, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|z| (z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px)).collect::<Vec<_>>(), vec![(1, 10.5, 3, 10.8)]);
        let t = run("kzmzn_key_rev", &x, 0, 3, &Params::from([("exit".to_string(), 0.)])).unwrap();
        assert_eq!((t[0].exit_i, t[0].exit_px), (3, 11.), "Equis option: the close");
    }
    #[test]
    fn key_reversal_limit_open_then_stop_then_limit() {
        // entry at 10.5 on bar 1, stop 10.29, limit on bar 2 = 10.9
        for (bar2, px) in [((11.2, 11.5, 10.2, 11.), 11.2), ((10.2, 11.5, 10., 11.), 10.2), ((10.5, 11.5, 10.2, 11.), 10.29), ((10.5, 11.5, 10.4, 11.), 10.9)] {
            let b = [(10., 11., 9.5, 10.), (10., 10.9, 9., 10.5), bar2];
            let r: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
            let t = run("kzmzn_key_rev", &Ctx::new(&r, &r, &[]), 0, 2, &Params::new()).unwrap();
            assert!(t[0].exit_i == 2 && (t[0].exit_px - px).abs() < 1e-9, "{bar2:?} {}", t[0].exit_px);
        }
    }
    #[test]
    fn key_reversal_buys_again_at_the_close_of_an_exit_day() {
        // bar 1 buys at 10.5; bar 2 reaches the limit 10.9 and is itself a key reversal (lower low, higher close, close below high)
        let b = [(10., 11., 9.5, 10.), (10., 10.9, 9., 10.5), (10.5, 11.2, 8.9, 10.8), (10.8, 10.9, 10.7, 10.8)];
        let r: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let at = |p: &Params| run("kzmzn_key_rev", &x, 0, 3, p).unwrap().iter().map(|z| z.legs[0].i).collect::<Vec<_>>();
        assert_eq!(at(&Params::from([("stop".to_string(), 10.)])), vec![1, 2]);
        assert_eq!(at(&Params::from([("stop".to_string(), 10.), ("exit".to_string(), 0.)])), vec![1], "Equis option: no entry on the exit day");
    }
    #[test]
    fn key_reversal_is_refused_on_single_stocks() {
        let d = catalogue().into_iter().find(|d| d.id == "kzmzn_key_rev").unwrap();
        let p = crate::instrument_policy::policy(&d);
        assert_eq!(p.allowed_types, ["index", "etf"]);
        assert!(p.source_basis.contains("5.7 %") && p.source_basis.contains("7.2 %"));
    }
    #[test]
    fn every_system_trades_and_reverses_as_printed() {
        let r: Vec<Row> = (0..700).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 13.).sin() + 4. * (f / 3.1).cos() + 0.03 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c - 0.6 * (f / 2.3).sin(), high: c + 1.2, low: c - 1.1, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        for id in K9 {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.len() > 3, "{id}");
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i, "{id}"); }
            if *id == "kzmzn_momentum_time" { assert!(t.iter().all(|z| z.dir > 0.)); }
            assert!(t.iter().all(|z| z.legs[0].px == x.c[z.legs[0].i]), "{id}");
        }
        // triangular average of 55 = SMA28 of SMA28
        let v: Vec<f64> = (0..100).map(|i| i as f64).collect();
        assert!((tma(&v, 55)[54] - 27.).abs() < 1e-9 && tma(&v, 55)[53].is_nan());
        assert!(run("kzmzn_x", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn rs_system1_crosses_one_with_rising_relative_strength_and_obv() {
        // the stock rises against a flat market on rising closes (OBV up), then falls back
        let cl = [10., 10., 10., 10., 10., 10., 10., 10., 11., 12., 13., 13., 12., 11., 10., 9., 9., 9.];
        let r: Vec<Row> = cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: c, high: c, low: c, close: c, volume: Some(100.) }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        for k in ["BENCH.H", "BENCH.L", "BENCH.C"] { x.extra.insert(k.into(), vec![100.; r.len()]); }
        let cs = rs1_calcstr(&x, &vec![100.; r.len()]);
        assert!(cs[..8].iter().all(|v| !(*v > 1.)) && cs[8] > 1.); // flat closes: OBV 0 -> CalcStr 0; the first up close crosses 1
        let t = run("kzmzn_rs_system1", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t[0].legs[0].i, 8);
        assert!(t[0].exit_i > 8 && cs[t[0].exit_i] < 1. && cs[t[0].exit_i - 1] >= 1. && t[0].exit_px == x.c[t[0].exit_i]);
    }
}

// Instrument admission: Metastock Zone systems (K.A.L.O.S.Z archive folder) 2026-11-01 (titles lane K8).
// Admission only for the module REVIEWED lists (authors/titles-1030/K8w/k8_ref.py (header)).
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "kzmzn" && crate::books::kzmzn::reviewed(def.id),
    label: "MetaStock list and Traders' Tips systems with no printed results; ETFs, US/India indices and stocks are a declared application.",
    basis: "Metastock Zone.pdf (K.A.L.O.S.Z archive folder) PDF p.665-666, 772-774, 1101-1105; independent check authors/titles-1030/K8w/k8_ref.py. Lane K9 systems: pages e-st-Psychological_Index, Coppock_Curve-Signal_Formulas, Simple_Fut_WIG_20_System, Stochastic_Simianer_System_Test, SeqSETUP_SeqINTERSECTION, 08_Momentum_Time_S_C, 1-2-3_Reversal_System; independent check authors/titles-1030/K9w/k9_ref.py",
};

#[cfg(test)]
mod fill_tests {
    use super::*;
    use crate::Row;
    #[test]
    fn storsi_fills_next_open_and_wave_reverses() {
        let r: Vec<Row> = (0..300).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos();
            Row { ticker: "T".into(), date: format!("{i:05}"), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let go = |id, k: &str, v| run(id, &x, 0, 299, &Params::from([(k.to_string(), v)])).unwrap();
        let (open, close) = (go("kzmzn_storsi", "fill", 0.), go("kzmzn_storsi", "fill", 1.));
        assert_eq!((open[0].legs[0].i, open[0].legs[0].px), (close[0].legs[0].i + 1, x.o[close[0].legs[0].i + 1]));
        let (a, b) = (go("kzmzn_binary_wave", "reverse", 0.), go("kzmzn_binary_wave", "reverse", 1.));
        assert!(!a.is_empty() && a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| a.dir == -b.dir));
    }
    #[test]
    fn every_chandelier_exit_tool_runs_without_overlap() {
        let r: Vec<Row> = (0..300).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 7.).sin() + 4. * (f / 2.1).cos();
            Row { ticker: "T".into(), date: format!("{i:05}"), open: c, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        for mode in 4..=19 {
            let t = run("kzmzn_chandelier", &x, 0, 299, &Params::from([("exit".to_string(), mode as f64)])).unwrap();
            assert!(!t.is_empty() && t.windows(2).all(|w| w[1].legs[0].i >= w[0].exit_i), "exit {mode}");
        }
        let t = run("kzmzn_chandelier", &x, 0, 299, &Params::from([("exit".to_string(), 13.), ("days".to_string(), 1.)])).unwrap();
        assert!(t.iter().filter(|t| !t.open).all(|t| t.exit_i == t.legs[0].i + 1));
    }
}
