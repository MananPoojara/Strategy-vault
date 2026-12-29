//! Markos Katsanos, *Intermarket Trading Strategies* (Wiley, 2008). Rules = the book's MetaStock code (Appendix A,
//! pp.297-355); where the prose differs, the code wins and the difference is noted. Source + checks: library/mkits/.
//! Intermarket systems run only when the second market is in the vault (here: the S&P 500 benchmark of Chapter 16);
//! every other intermarket system is NeedsData with the exact missing series. No proxies.
use crate::connors::{sma, Claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mkits";
/// Admitted ids (authors/katsanos/admission/SOURCE-CONTRACT.md).
pub const REVIEWED: &[&str] = &["mkits_dax_ma", "mkits_euro_ma", "mkits_rect", "mkits_ci", "mkits_vix_imo"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }
/// Ch.16 relative-strength systems, admitted once the engine feeds SPX_CLOSE (lane K51, EP4, decision #223).
pub const REVIEWED_RS: &[&str] = &["mkits_rs_fut", "mkits_rs_etf"];
const SPX: &[&str] = &["SPX_CLOSE"];

// ---------------------------------------------------------------- MetaStock functions (NaN = not yet defined)

/// Mov(x,n,E): EMA with alpha 2/(n+1). [B] seeded with the SMA of the first n defined values.
pub fn ema(v: &[f64], n: usize) -> Vec<f64> { ema_a(v, n, 2.0 / (n as f64 + 1.0)) }
fn ema_a(v: &[f64], n: usize, a: f64) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    let Some(s) = v.iter().position(|x| x.is_finite()) else { return out };
    if v.len() < s + n || v[s..s + n].iter().any(|x| !x.is_finite()) { return out; }
    let mut prev = v[s..s + n].iter().sum::<f64>() / n as f64;
    out[s + n - 1] = prev;
    for i in s + n..v.len() {
        if v[i].is_finite() { prev += a * (v[i] - prev); out[i] = prev; }
    }
    out
}
/// MACD(): MetaStock = EMA(C) at 15% minus EMA(C) at 7.5% (12/26 bars, fixed percentages; MetaStock TAAZ "MACD").
pub fn macd(c: &[f64]) -> Vec<f64> {
    let (f, s) = (ema_a(c, 12, 0.15), ema_a(c, 26, 0.075));
    f.iter().zip(&s).map(|(a, b)| a - b).collect()
}
fn win(v: &[f64], i: usize, n: usize) -> Option<&[f64]> {
    (i + 1 >= n).then(|| &v[i + 1 - n..=i]).filter(|w| w.iter().all(|x| x.is_finite()))
}
pub fn hhv(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| win(v, i, n).map_or(f64::NAN, |w| w.iter().copied().fold(f64::MIN, f64::max))).collect()
}
pub fn llv(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| win(v, i, n).map_or(f64::NAN, |w| w.iter().copied().fold(f64::MAX, f64::min))).collect()
}
/// Stdev(x,n): [B] population standard deviation (MetaStock "Std Dev").
pub fn stdev(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| win(v, i, n).map_or(f64::NAN, |w| {
        let m = w.iter().sum::<f64>() / n as f64;
        (w.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n as f64).sqrt()
    })).collect()
}
/// ROC(x,n,%) = (x - x[n bars ago]) / x[n bars ago] * 100.
pub fn roc(v: &[f64], n: usize) -> Vec<f64> {
    (0..v.len()).map(|i| if i >= n { (v[i] - v[i - n]) / v[i - n] * 100.0 } else { f64::NAN }).collect()
}
/// LinRegSlope(x,n): least-squares slope of the last n values against bar number.
pub fn lrs(v: &[f64], n: usize) -> Vec<f64> {
    let xm = (n as f64 - 1.0) / 2.0;
    let sxx: f64 = (0..n).map(|k| (k as f64 - xm).powi(2)).sum();
    (0..v.len()).map(|i| win(v, i, n).map_or(f64::NAN, |w| {
        let ym = w.iter().sum::<f64>() / n as f64;
        w.iter().enumerate().map(|(k, y)| (k as f64 - xm) * (y - ym)).sum::<f64>() / sxx
    })).collect()
}
/// Correl(a,b,n,0): Pearson correlation of the last n bars.
pub fn correl(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    (0..a.len()).map(|i| match (win(a, i, n), win(b, i, n)) {
        (Some(x), Some(y)) => {
            let (mx, my) = (x.iter().sum::<f64>() / n as f64, y.iter().sum::<f64>() / n as f64);
            let sxy: f64 = x.iter().zip(y).map(|(p, q)| (p - mx) * (q - my)).sum();
            let sx: f64 = x.iter().map(|p| (p - mx).powi(2)).sum();
            let sy: f64 = y.iter().map(|q| (q - my).powi(2)).sum();
            sxy / (sx * sy).sqrt()
        }
        _ => f64::NAN,
    }).collect()
}
/// Stoch(k,s) = 100 * Sum(C - LLV(L,k), s) / Sum(HHV(H,k) - LLV(L,k), s) (MetaStock slowed %K).
pub fn stoch(x: &Ctx, k: usize, s: usize) -> Vec<f64> {
    let (hh, ll) = (hhv(&x.h, k), llv(&x.l, k));
    let num: Vec<f64> = (0..x.c.len()).map(|i| x.c[i] - ll[i]).collect();
    let den: Vec<f64> = (0..x.c.len()).map(|i| hh[i] - ll[i]).collect();
    let (sn, sd) = (sma(&num, s), sma(&den, s));
    sn.iter().zip(&sd).map(|(a, b)| 100.0 * a / b).collect()
}
/// Congestion Index (book code): ROC(C,n-1,%) / ((HHV(H,n)-LLV(L,n)) / (LLV(L,n)+.01) + .000001).
pub fn ci(x: &Ctx, n: usize) -> Vec<f64> {
    let (r, hh, ll) = (roc(&x.c, n - 1), hhv(&x.h, n), llv(&x.l, n));
    (0..x.c.len()).map(|i| r[i] / ((hh[i] - ll[i]) / (ll[i] + 0.01) + 0.000001)).collect()
}
/// Cross(a,b): a > b today and a <= b yesterday.
fn cross(a: &[f64], b: &[f64], i: usize) -> bool { i > 0 && a[i] > b[i] && a[i - 1] <= b[i - 1] }
/// Wilder Parabolic SAR(step, max). [B] starts long on bar 0 with SAR = low[0]; SAR never inside the
/// prior two bars' range (Wilder); reversal sets SAR to the extreme point.
pub fn sar(h: &[f64], l: &[f64], step: f64, max: f64) -> Vec<f64> {
    let n = h.len();
    let mut out = vec![f64::NAN; n];
    if n < 2 { return out; }
    let (mut long, mut s, mut ep, mut af) = (true, l[0], h[0], step);
    out[0] = s;
    for i in 1..n {
        s += af * (ep - s);
        if long {
            s = s.min(l[i - 1]).min(l[i.saturating_sub(2)]);
            if l[i] < s { long = false; s = ep; ep = l[i]; af = step; }
            else if h[i] > ep { ep = h[i]; af = (af + step).min(max); }
        } else {
            s = s.max(h[i - 1]).max(h[i.saturating_sub(2)]);
            if h[i] > s { long = true; s = ep; ep = h[i]; af = step; }
            else if l[i] < ep { ep = l[i]; af = (af + step).min(max); }
        }
        out[i] = s;
    }
    out
}
/// Katsanos VFI (Appendix A.6, p.336): returns Mov(VFI,3,E) exactly as the formula's last line.
pub fn vfi(x: &Ctx, period: usize, coef: f64, vcoef: f64) -> Vec<f64> {
    let n = x.c.len();
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.filter(|v| *v > 0.0).unwrap_or(f64::NAN)).collect();
    let typ: Vec<f64> = (0..n).map(|i| (x.h[i] + x.l[i] + x.c[i]) / 3.0).collect();
    let inter: Vec<f64> = (0..n).map(|i| if i > 0 { typ[i].ln() - typ[i - 1].ln() } else { f64::NAN }).collect();
    let vinter = stdev(&inter, 30);
    let mv = sma(&v, period);
    let mut raw = vec![f64::NAN; n];
    let term = |j: usize| -> f64 {
        let vave = if j > 0 { mv[j - 1] } else { f64::NAN };
        let vmax = vave * vcoef; // NaN until PERIOD volumes exist (f64::min would silently drop the NaN)
        let vc = if v[j].is_finite() && vmax.is_finite() { v[j].min(vmax) } else { f64::NAN };
        let mf = typ[j] - if j > 0 { typ[j - 1] } else { f64::NAN };
        let cut = coef * vinter[j] * x.c[j];
        if mf > cut { vc } else if mf < -cut { -vc } else if mf.is_finite() && cut.is_finite() && vc.is_finite() { 0.0 } else { f64::NAN }
    };
    let terms: Vec<f64> = (0..n).map(term).collect();
    for i in 0..n {
        let vave = if i > 0 { mv[i - 1] } else { f64::NAN };
        if let Some(w) = win(&terms, i, period) { raw[i] = w.iter().sum::<f64>() / vave; }
    }
    ema(&raw, 3)
}
/// SPX close aligned to this ticker's bars; days without an SPX bar keep the previous close (MetaStock Security()).
fn spx(x: &Ctx) -> Option<Vec<f64>> {
    let s = x.series("SPX_CLOSE")?;
    let mut last = f64::NAN;
    Some(s.iter().map(|v| { if v.is_finite() { last = *v; } last }).collect())
}

// ---------------------------------------------------------------- catalogue

const G11: &str = "Ch.11 Gold systems (GLD/gold)";
const NEED_T2108: &str = "needs T2108 (Worden/Telechart % of NYSE stocks above their 40-day MA) daily; the vault's NYSE breadth (advances/declines/volumes) is not T2108";
const NEED_ES: &str = "needs 15-minute S&P 500 e-mini (ES) bars and 15-minute Euro Stoxx 50 futures (FESX) bars; the vault holds only daily Norgate &ES/&FESX and 1-minute SPX/SPY/NIFTY/BANKNIFTY cash series, no 15-minute futures bars";
const NEED_DAXSTK: &str = "needs the 10 DAX component stocks (ALV, BAS, BAY, DAI, DBK, DTE, EOA, SIE, RWE, SAP) and CAC 40 futures closes; not in the vault";
const NEED_FTSE: &str = "needs the S&P Bank Index (BIX) daily closes, which are not held. The other inputs are held or have a futures stand-in: Amex Oil Index (Norgate $XOI, from 1997), FTSE 100 and CAC 40 futures (&LFT, &FCE). The KBW Bank Index ($BKX) is held but is a different index from BIX";
const NEED_OIL: &str = "needs an oil-stock universe with volume and the XOI index closes, not in the vault (Norgate &CL crude futures and the S&P 500 are held)";
const NEED_GSTK: &str = "needs a gold-stock universe with volume, gold (XGLD) and XAU closes; not in the vault";
const NEED_YEN: &str = "needs spot USD/JPY daily OHLC (spot bid data from May 2000 is held; no FX run has been started); runs on the yen futures as mkits_yen_fut_vol and mkits_yen_fut_reg";
const NN: &str = "not testable: NeuroShell-trained neural network; the trained weights/network are not printed (Appendix B gives only the training procedure), so the model cannot be reproduced exactly";

const DAX_MA_RULES: &[&str] = &[
    "F|CI:=ROC(C,39,%)/((HHV(H,40)-LLV(L,40))/(LLV(L,40)+.01)+.000001)  (40-day Congestion Index, App. A.4 p.329)",
    "E|Long: (CI>30 AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND MOV(C,15,S)>MOV(C,20,S)) OR (ABS(CI)<25 AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND LLV(STOCH(40,3),2)<30) {CONGESTION}",
    "X|Sell: (HHV(CI,3)-CI>40) OR (ABS(CI)<20 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND HHV(STOCH(40,3),4)>85 AND STOCH(40,3)<75) {CONGESTION}",
    "E|Short: (CI<-30 AND ROC(CI,3,%)<0 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND MOV(C,10,S)<MOV(C,20,S) AND MOV(C,2,S)<MOV(C,150,S)) OR (ABS(CI)<25 AND ROC(CI,3,%)<0 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND HHV(STOCH(40,3),2)>70) {CONGESTION}",
    "X|Buy to cover: LLV(CI,3)-CI<-40 OR (CROSS(MACD(),MOV(MACD(),7,E)) AND C>MOV(C,7,E))",
    "X|Time exit: 60 bars (Table 13.2, p.210)",
    "F|Orders: next day at the open (MetaStock trade delay 1, buy/sell price = open, App. A.4 p.327); one contract, points test",
];
const EURO_MA_RULES: &[&str] = &[
    "F|MA = 10-day simple MA of the close; PC:=Log(MOV(C,10,S)/Ref(MOV(C,10,S),-1)); FILT:=Stdev(PC,20)",
    "F|CI:=ROC(C,40-1,%)/((HHV(H,40)-LLV(L,40))/(LLV(L,40)+.01)+.000001); CI:=Mov(CI,7,E)",
    "E|Long: MOV(C,10,S)>LLV(MOV(C,10,S),3)+.7*FILT AND C>SAR(.04,.1) AND ABS(CI)>40 AND CI>LLV(CI,3)+3  (eq. 17.1-17.2 p.281; code p.355 without its CRB/TNX line 17.3)",
    "X|Sell: C<SAR(.04,.1)  (eq. 17.7)",
    "E|Short: MOV(C,10,S)<HHV(MOV(C,10,S),3)-.7*FILT AND C<SAR(.04,.1) AND ABS(CI)>40 AND CI<HHV(CI,3)-3  (eq. 17.4-17.5)",
    "X|Buy to cover: C>SAR(.04,.1)  (eq. 17.8)",
    "F|Orders: signals executed the same day at the close (p.282); one lot",
];
const DAX_IM_RULES: &[&str] = &[
    "F|CI:=ROC(C,39,%)/((HHV(H,40)-LLV(L,40))/(LLV(L,40)+.01)+.000001); SEC2 = Euro Stoxx 50 futures close; DIS = (C-Mov(C,10,S))/Mov(C,10,S)*100 for each; DIV2 = DIS(SEC2)-DIS(DAX)  (App. A.4 pp.329-331)",
    "E|Long: (CI>30 AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND MOV(C,15,S)>MOV(C,20,S)) OR (ABS(CI)<25 AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND LLV(STOCH(40,3),2)<30 AND ROC(SEC2,1,%)>0 AND DIV2>0) {CONGESTION}",
    "X|Sell: (HHV(CI,3)-CI>40) OR (ABS(CI)<20 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND HHV(STOCH(40,3),4)>85 AND STOCH(40,3)<75 AND DIV2<0) {CONGESTION}",
    "E|Short: (CI<-30 AND ROC(CI,3,%)<0 AND DIV2<0 AND ROC(SEC2,2,%)<-.5 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND MOV(C,10,S)<MOV(C,20,S) AND MOV(C,2,S)<MOV(C,150,S)) OR (ABS(CI)<25 AND ROC(CI,3,%)<0 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND HHV(STOCH(40,3),2)>70 AND ROC(SEC2,1,%)<0 AND DIV2<0 AND MOV(SEC2,10,S)<MOV(SEC2,20,S)) {CONGESTION}",
    "X|Buy to cover: LLV(CI,3)-CI<-40 OR (CROSS(MACD(),MOV(MACD(),7,E)) AND C>MOV(C,7,E))",
    "X|Time exit: 60 bars (Table 13.2, p.210)",
    "F|Orders: next day at the open (App. A.4 p.327); one contract, points test",
];
const DAX_IM_NOTE: &str = "Book: DAX futures, out-of-sample 19-Jan-2004..2-Nov-2007. Printed intermarket column (Table 13.2 p.210): 26 trades, 53.8% winners, net EUR 94,759; the book prints no trade list, and its points and euros are not comparable with ours (one contract, no costs). Code of App. A.4 pp.329-331; the second series is Euro Stoxx 50 futures (Norgate &FESX for the code's STXEc1), from March 1999; a day without a Euro Stoxx bar takes its last close. Same base system as mkits_dax_ma, but the signals here read the unadjusted futures prices of both markets (percentage rules, R4 #641) while mkits_dax_ma reads back-adjusted ones by default (R4 #650); basis=1 reads back-adjusted; fills and profit are those of the DAX contract held. A few entries or exits can come from the price step at a contract change. Choices the book leaves open: (1) an opposite signal reverses the position; (2) after an exit, an entry true on the same bar opens at once; (3) long wins if both are true; (4) the 60-bar time exit is read from Table 13.2 and counted from the entry bar's open.";
const EURO_IM_RULES: &[&str] = &[
    "F|MA = 10-day simple MA of the close; PC:=Log(MOV(C,10,S)/Ref(MOV(C,10,S),-1)); FILT:=Stdev(PC,20); CI:=ROC(C,39,%)/((HHV(H,40)-LLV(L,40))/(LLV(L,40)+.01)+.000001); CI:=Mov(CI,7,E)",
    "E|Long: MOV(C,10,S)>LLV(MOV(C,10,S),3)+.7*FILT AND C>SAR(.04,.1) AND CRB>MOV(CRB,35,S) AND TNX<MOV(TNX,5,S) AND ABS(CI)>40 AND CI>LLV(CI,3)+3  (App. A.8 p.355)",
    "X|Sell: C<SAR(.04,.1)",
    "E|Short: MOV(C,10,S)<HHV(MOV(C,10,S),3)-.7*FILT AND C<SAR(.04,.1) AND CRB<MOV(CRB,35,S) AND TNX>MOV(TNX,5,S) AND ABS(CI)>40 AND CI<HHV(CI,3)-3",
    "X|Buy to cover: C>SAR(.04,.1)",
    "F|Orders: signals executed the same day at the close (p.282); one lot",
];
const EURO_IM_NOTE: &str = "Book: EUR/USD, 5 years to January 2008 (Table 17.6 p.284: 38 trades, 58% winners), not reproduced. Adapted: Euro FX futures (6E) in place of spot EUR/USD; the 10-year yield is the FRED DGS10 series (not the CBOE TNX quote), taken from two sessions before, because the day-before print is not yet published at the close the order fills at (R4 #372); rate=1 is the look-ahead reading. CRB = Norgate $CRB index, one source, from 1994 to 11-Sep-2020. Signals read the unadjusted futures price (percentage rules), so an exit can come from the price step at a contract change; fills and profit are those of the contract held; basis=1 reads the back-adjusted series. The book's cost of 1 pip (EUR 10) a trade and the EUR-USD interest carry (pp.282-283) are not included. Choices the book leaves open: (1) the parabolic SAR starts long on the first bar; (2) after a SAR exit an opposite entry may happen on the same close, and a new entry is not exited on its own bar; (3) CRB and the yield are carried over a missing day (at most 5 bars), and days without CRB cannot trade; (4) a value equal to its average is a tie and satisfies neither side.";
const RS_FUT_RULES: &[&str] = &[
    "F|SEC2 = S&P 500 (.SPX) close; RS:=Mov((C/SEC2),150,E)  (App. A.7 p.342)",
    "E|entrytrigger:= RS>Mov(RS,120,E) AND ROC(Mov(C,25,E),2,%)>0 AND LinRegSlope(RS,20)>0 AND Correl(C,SEC2,130,0)<.5 AND Stoch(100,3)<80 AND RS>Ref(HHV(RS,250),-20)",
    "X|EXITTRIGGER:=Cross(Mov(RS,90,E),RS) OR ROC(RS,3,%)<-.5",
    "F|Tradesim: entry and exits delayed one bar, filled at the OPEN; long only; open positions closed on the last bar (p.250)",
];
const RS_ETF_RULES: &[&str] = &[
    "F|SEC2 = S&P 500 (.SPX) close; RS:=Mov((C/SEC2),150,E); VFI:=Fml(\"VFI\") (Katsanos VFI, App. A.6 p.336: period 130, coef .2, vcoef 2.5, returns Mov(VFI,3,E))",
    "E|entrytrigger:=RS>Mov(RS,120,E) AND ROC(Mov(C,25,E),2,%)>0 AND LinRegSlope(RS,20)>0 AND Correl(C,SEC2,130,0)<.5 AND Stoch(100,3)<80 AND Mov(VFI,25,E)>0  (App. A.7 p.345)",
    "X|EXITTRIGGER:=Cross(Mov(RS,90,E),RS) OR ROC(RS,3,%)<-.5 OR Mov(VFI,25,E)<0  (p.346)",
    "F|Tradesim: entry and exits delayed one bar, filled at the OPEN; long only",
];

// ---------------------------------------------------------------- Appendix A.2 gold vs dollar index (lane K1, 20 Nov 2026)
/// Katsanos App. A.2 pp.304-314: gold (GLD, the book's instrument) against the dollar index. DXY cash is not held: Norgate &DX
/// (dollar index futures, unadjusted: R4 #985, a back-adjusted level gives wrong ratios and percentages) is a labelled R4 #340 stand-in partner, DX_RAW.
pub const GOLD_DXY: &[&str] = &["mkits_gold_rs_dxy", "mkits_gold_dis_dxy", "mkits_gold_lrs_dxy", "mkits_gold_z_dxy",
    "mkits_gold_regdiv", "mkits_gold_bb_xau", "mkits_gold_mreg", "mkits_gold_lrs2_slv", "mkits_gold_lrs2_xau", "mkits_gold_reg2",
    "mkits_gold_rsdiv", "mkits_gold_dis_xau", "mkits_gold_lrs_xau", "mkits_gold_z_xau"]; // all GLD-only gold cards
const DX: &[&str] = &["DX_RAW"];
pub const GLD: &str = "GLD";
/// Published on GLD only (the book's instrument and the vault's only gold ETF); other instruments are not gold.
pub fn home(id: &str, ticker: &str) -> Option<String> {
    if id == "mkits_vix_imo" && !matches!(ticker, "SPY" | "SPX") { return Some(format!("Not published on {ticker}: Katsanos reads the VIX against the S&P 500 only (p.82-84); open the card on SPY or SPX.")); }
    (GOLD_DXY.contains(&id) && ticker != GLD).then(|| format!("Not published on {ticker}: this is Katsanos's gold system (App. A.2); the vault's gold series is GLD (open the card on GLD). Running it on another instrument would change the asset class."))
}
macro_rules! adj { () => { "[Adapted: partner = Norgate &DX dollar index futures (unadjusted close, R4 #985; ends 2020-09-11) in place of the DXY cash index, which is not held (R4 #340); aligned to GLD's dates, only &DX bars dated on or before each GLD date (a GLD date without an &DX bar shows the previous &DX bar, as MetaStock Security(); no look-ahead; more than 5% carried bars withholds the run). Instrument = GLD, the book's own; the book spliced gold spot/10 before 18-Nov-2004 (not held), so GLD starts 2004-11-18 and the indicators need 200-700 bars before the first signal. UNVERIFIED.] " }; }
macro_rules! sim { () => { "Orders next day at the open (App. A.2 p.302: delay 1 day, buy/sell price at the open); no stops. Time exit: the book states one (p.180: 50 trading days; Table 11.x) - counted as the open that many bars after the entry bar (unstated detail). ALERT(x,n) = x true on the signal bar or any of the previous n-1 bars (book p.180: Alert(...,4) extends a signal 'for another three days'; glossary p.380). One position at a time. " }; }
const STOCH_RULE: &str = "STOCH(5,3) > MOV(STOCH(5,3),3,S)";
const IM_RULE: &str = "IM:=(Mov(DIVERG-LLV(DIVERG,200),3,S)*100)/Mov(HHV(DIVERG,200)-LLV(DIVERG,200),3,S) (momentum oscillator of the divergence)";
const GOLD_DXY_DEFS: &[(&str, &str, &str, &[&str], &str)] = &[
    ("mkits_gold_rs_dxy", "Gold: Relative Strength vs regression line (DXY)", "pp.304-305", &[
        "F|SEC2 = dollar index close (&DX stand-in); RS:=MOV(C/SEC2,3,E)",
        "E|Buy: ALERT(CROSS(RS,LR1),8) AND RS>(1+3/100)*LR1 AND STOCH(5,3)>MOV(STOCH(5,3),3,S), LR1:=REF(LinearReg(RS,200+15,E,3),-15) (p.304)",
        "X|Sell: ALERT(CROSS(LR1,RS),6) AND RS<(1-3/100)*LR1 AND STOCH(5,3)<MOV(STOCH(5,3),3,S), LR1:=REF(LinearReg(RS,50+6,E,3),-6) (pp.304-305)",
        "X|Time exit: 150 bars (Table 11.3, p.178). Long only: the book prints a buy and a sell and says the system 'was only profitable on the long side' (p.184)",
    ], concat!(adj!(), sim!(), "Book Table 11.3 p.178 (RS, DXY): 9 trades, 78%, +$141,363 on GLD + gold-spot proxy 1 Dec 1995-21 Aug 2007. Unstated detail (counted): LinearReg(RS,N,E,3) has two extra arguments that are not a MetaStock function signature or in the book's glossary; read as the least-squares line's value at the last of N bars (E,3 not applied). Time exit counting is the second unstated detail (2 in all).")),
    ("mkits_gold_dis_dxy", "Gold: Disparity (DXY)", "pp.306-307", &[
        "F|SEC2 = dollar index close; DIS1:=(C-Mov(C,20,S))/Mov(C,20,S)*100, DIS2:=(SEC2-Mov(SEC2,15,S))/Mov(SEC2,15,S)*100, DIV1:=(-1*DIS2-DIS1), DIVERG:=Mov(DIV1,3,E); IM as the book (p.306)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(85,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(SEC2,2,%)>0",
        "X|Sell: DIVERG<0 AND LLV(IM,4)<25 AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)  ({ALERT(CROSS(IM,OPT5),4)} is commented out in the code)",
        "E|Short: DIVERG<-1 AND ALERT(CROSS(IM,25),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(SEC2,2,%)<0",
        "X|Cover: ALERT(DIVERG>0,3) AND HHV(IM,3)>50 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.2 p.177)",
    ], concat!(adj!(), sim!(), "Book Table 11.2 p.177 (Disparity, DXY): 31 trades, 74%, +$323,637. The printed code (buy 85, sell 25, cover 50) and Table 11.2 (80, 30, 60) disagree on three levels; the default follows the printed code (R4 #348), the table's levels are the labelled option (im_buy 80, im_sell 30, im_cover 60). That choice and the time-exit counting are the two unstated details.")),
    ("mkits_gold_lrs_dxy", "Gold: LRS divergence (DXY)", "pp.309-310", &[
        "F|SEC2 = dollar index close; D3:=-STDEV(C,200)/STDEV(SEC2,200); LRSI:=LinRegSlope(SEC2,40)/Abs(Ref(SEC2,-39))*100; LRS:=LinRegSlope(C,30)/Abs(Ref(C,-29))*100; DIV1:=(D3*LRSI-LRS)*100; DIVERG:=Mov(DIV1,3,E); IM as the book (p.309)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(85,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(SEC2,2,%)>0",
        "X|Sell: DIVERG<0 AND LLV(IM,4)<25 AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: DIVERG<-1 AND ALERT(CROSS(IM,25),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(SEC2,2,%)<0",
        "X|Cover: ALERT(DIVERG>0,3) AND HHV(IM,3)>60 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.1 p.176)",
    ], concat!(adj!(), sim!(), "Book Table 11.1 p.176 (LRS, DXY): 21 trades, 90%, +$282,257; the printed code and the table's parameters agree (30/40, IMO 85/25/25/60, 50-bar time exit). One unstated detail: time-exit counting.")),
    ("mkits_gold_z_dxy", "Gold: Z-Score divergence (DXY)", "pp.313-314", &[
        "F|SEC2 = dollar index close; r:=Correl(SEC2,C,500,0); Z1:=(C-Mov(C,500,S))/Stdev(C,500); Z2 likewise; ZDIV:=(Z2*r/Abs(r)-Z1)*Abs(r); diverg:=Mov(ZDIV,3,E); IM as the book (p.313)",
        "E|Buy: ALERT(CROSS(90,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(SEC2,2,%)>0",
        "X|Sell: LLV(IM,4)<50 AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: DIVERG<0 AND ALERT(CROSS(IM,5),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(SEC2,2,%)<0",
        "X|Cover: HHV(IM,3)>50 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.2 p.177)",
    ], concat!(adj!(), sim!(), "Book Table 11.2 p.177 (Z-score, DXY): 24 trades, 71%, +$409,960; printed code and table parameters agree (500, IMO 90/5/50/50, 50-bar time exit). One unstated detail: time-exit counting. Needs about 700 bars before the first signal, so on GLD (from 2004-11-18) the first signals fall after the book window ends.")),
];

// ---------------------------------------------------------------- Appendix A.2 gold vs XAU / silver (lane K2, 24 Dec 2026, R4 #643)
macro_rules! xau { () => { "[Adapted: GLD from 2004-11-18 only (the book appends gold bullion divided by 10 back to 1992, p.176); XAU = Norgate $XAU closes (data end 2020-09-11). Orders at the next day's open, no stops (p.302); long and short, one position at a time. " } }
macro_rules! dxr { () => { "Dollar index = Norgate &DX futures, UNADJUSTED close (R4 #340 stand-in for the cash DXY; R4 #641). " } }
macro_rules! sir { () => { "Silver = Norgate &SI futures, UNADJUSTED close (R4 #340 stand-in: the book joins the World Silver Index x10 to SLV, p.176, neither is held). " } }
// R4 #654: project conventions (labelled, not counted), then the two signal-order choices every card counts
macro_rules! conv { () => { " Project conventions, not printed: Stoch(k,3) is slowed as 3-bar sum(C-LLV)/3-bar sum(HHV-LLV). The momentum oscillator takes the ratio first and multiplies by 100 after, so it is exactly 100 at a window high and IM<REF(IM,-1) is not decided by rounding." } }
macro_rules! order { ($a:literal, $b:literal) => { concat!(" (", $a, ") long is checked before short when both are true on one bar (the printed DIVERG conditions have opposite signs, so this cannot arise); (", $b, ") while a trade is open, and on its exit bar, an opposite or new entry signal is ignored (no reversal, no same-bar re-entry).") } }
const GOLD_XAU_DEFS: &[(&str, &str, &[&str], &str, &[&str])] = &[
    ("mkits_gold_regdiv", "Gold: Regression Divergence (XAU)", &[
        "F|RS1:=ROC(C,12,%), RS2:=ROC(XAU,12,%); 400-day regression of RS1 on RS2; DIVERG:=Mov(PRED-RS1,3,E); IM = 200-day momentum oscillator of DIVERG (pp.302-303)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(60,IM),4) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)>1",
        "X|Sell: DIVERG<0 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND LLV(IM,4)<15 AND IM>REF(IM,-1)",
        "E|Short: DIVERG<-1 AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ALERT(CROSS(IM,8),4) AND ROC(XAU,2,%)<0",
        "X|Cover: ALERT(DIVERG>0,3) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND HHV(IM,4)>80 AND IM<REF(IM,-1); time exit 50 bars (Table 11.1)",
    ], concat!(xau!(), "] Book Table 11.1 p.176 (Regression, XAU, 1 Dec 1995-21 Aug 2007): 31 trades, 81%, +$621,084. Not reproduced: about 617 bars are needed before the first signal (p.177), so on GLD the signals start in 2007.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar; (2) the printed code leaves the cover level as OPT6, read as 80 from Table 11.1;", order!("3","4"), conv!()), XAU_ONLY),
    ("mkits_gold_bb_xau", "Gold: Bollinger Band divergence (XAU)", &[
        "F|BOL(x):=1+(x-Mov(x,100,S)+2*Stdev(x,100))/(4*Stdev(x,100)); DIVERG:=Mov((BOL(XAU)-BOL(C))/BOL(C)*100,3,E); IM = 200-day momentum oscillator of DIVERG (pp.310-312)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(70,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)>0",
        "X|Sell: ((DIVERG<-5 AND DIVERG>REF(DIVERG,-1)) OR (LLV(IM,4)<30 AND IM>REF(IM,-1))) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: DIVERG<-10 AND ALERT(CROSS(IM,5),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)<0",
        "X|Cover: ALERT(DIVERG>0,3) AND HHV(IM,3)>50 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.2)",
    ], concat!(xau!(), "] Book Table 11.2 p.177 (BB, XAU, 1995-2007): 16 trades, 81%, +$179,543. Not reproduced: the window here starts later.", " Stdev is the population standard deviation. Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar;", order!("2","3"), conv!()), XAU_ONLY),
    ("mkits_gold_mreg", "Gold: Multiple Regression Divergence (XAU-SLV-DXY)", &[
        "F|PRED:=.16+.2*ROC(XAU,11)+.175*ROC(SILVER,11)-.5*ROC(DXY,11); DIVERG:=Mov((PRED-ROC(C,11))*10,3,E); IM = 300-day momentum oscillator of DIVERG (pp.314-316)",
        "E|Buy: DIVERG>1 AND ALERT(CROSS(70,IM),4) AND STOCH(5,3)>MOV(STOCH(5,3),3,S)",
        "X|Sell: STOCH(15,3)<MOV(STOCH(15,3),5,S) AND HHV(STOCH(15,3),3)>80 AND LLV(IM,4)<14",
        "E|Short: DIVERG<-4 AND STOCH(5,3)<MOV(STOCH(5,3),5,S) AND ALERT(CROSS(IM,7),4) AND IM>1.2*REF(IM,-2)",
        "X|Cover: ALERT(DIVERG>0,3) AND STOCH(5,3)>MOV(STOCH(5,3),5,S) AND HHV(IM,4)>60 AND IM<REF(IM,-1); time exit 50 bars (Table 11.3)",
    ], concat!(xau!(), sir!(), dxr!(), "] Book Table 11.3 p.178 (multiple regression, 1995-2007): 38 trades, 84%, +$1,263,992. The coefficients are the book's, chosen by optimisation on that period (p.181). Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar; (2) the silver coefficient is .175 as in the printed code (p.315) and Table 11.4, against .21 in Eq. 11.1 (p.183);", order!("3","4"), conv!()), XAU_SI_DX),
    ("mkits_gold_lrs2_slv", "Gold: Double LRS divergence (SLV-DXY)", &[
        "F|SEC1 = silver, SEC2 = dollar index; LRS of each (20, 30) and of gold (20) as % slopes, weighted by 300-day partial correlations and Stdev/Mov; DIVERG:=Mov(d,3,E); IM = 200-day momentum oscillator (pp.316-318)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(70,IM),4) AND STOCH(5,3)>MOV(STOCH(5,3),3,S)",
        "X|Sell: STOCH(15,3)<MOV(STOCH(15,3),5,S) AND HHV(STOCH(15,3),3)>80 AND LLV(IM,4)<7",
        "E|Short: DIVERG<-1 AND STOCH(5,3)<MOV(STOCH(5,3),5,S) AND ALERT(CROSS(IM,5),4) AND IM>REF(IM,-2)",
        "X|Cover: ALERT(DIVERG>0,3) AND STOCH(5,3)>MOV(STOCH(5,3),5,S) AND HHV(IM,4)>55 AND IM<REF(IM,-1); time exit 50 bars (Table 11.3)",
    ], concat!("[Adapted: GLD from 2004-11-18 only (the book appends gold bullion divided by 10 back to 1992, p.176). Orders at the next day's open, no stops (p.302); long and short, one position at a time. ", sir!(), dxr!(), "] Book Table 11.3 p.178 (LRS double, SLV-DXY, 1995-2007): 23 trades, 65%, +$476,181. The table prints a buy level of 75, the code 70; the code is followed. Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar;", order!("2","3"), conv!()), SI_DX),
    ("mkits_gold_lrs2_xau", "Gold: Double LRS divergence (XAU-DXY)", &[
        "F|SEC1 = XAU, SEC2 = dollar index; LRS of each (20, 30) and of gold (20) as % slopes, weighted by 300-day partial correlations and Stdev/Mov; DIVERG:=Mov(d,3,E); IM = 300-day momentum oscillator (pp.318-320)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(70,IM),4) AND STOCH(5,3)>MOV(STOCH(5,3),3,S)",
        "X|Sell: STOCH(15,3)<MOV(STOCH(15,3),5,S) AND HHV(STOCH(15,3),3)>80 AND LLV(IM,4)<10",
        "E|Short: DIVERG<-1 AND STOCH(5,3)<MOV(STOCH(5,3),5,S) AND ALERT(CROSS(IM,15),4) AND IM>REF(IM,-2)",
        "X|Cover: ALERT(DIVERG>0,3) AND STOCH(5,3)>MOV(STOCH(5,3),5,S) AND HHV(IM,4)>70 AND IM<REF(IM,-1); time exit 50 bars (Table 11.3)",
    ], concat!(xau!(), dxr!(), "] Book Table 11.3 p.178 (LRS double, XAU-DXY, 1995-2007): 33 trades, 61%, +$370,418. Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar;", order!("2","3"), conv!()), XAU_DX),
    ("mkits_gold_reg2", "Gold: Double Regression divergence (XAU-DXY)", &[
        "F|500-day two-factor regression of ROC(C,11) on ROC(XAU,11) and ROC(DXY,11) (b2 uses Sqrt as printed); DIVERG:=Mov((PRED-ROC(C,11))*10,3,E); IM = 200-day momentum oscillator of DIVERG (pp.320-323)",
        "E|Buy: DIVERG>1 AND ALERT(CROSS(80,IM),4) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND R2>.46 AND (ADX(18)<28 OR LinRegSlope(ADX(18),5)<0)",
        "X|Sell: (STOCH(15,3)<MOV(STOCH(15,3),5,S) AND LLV(IM,4)<15) OR (DIVERG<-25 AND ALERT(CROSS(MOV(STOCH(15,3),4,S),STOCH(15,3)),3) AND ALERT(CROSS(MOV(STOCH(50,3),4,S),STOCH(50,3)),3) AND HHV(STOCH(50,3),3)>80)",
        "E|Short: DIVERG<-4 AND STOCH(5,3)<MOV(STOCH(5,3),5,S) AND ALERT(CROSS(IM,5),4) AND IM>REF(IM,-2)",
        "X|Cover: ALERT(DIVERG>0,3) AND STOCH(5,3)>MOV(STOCH(5,3),5,S) AND HHV(IM,4)>55 AND IM<REF(IM,-1); time exit 50 bars (p.180)",
    ], concat!(xau!(), dxr!(), "]", " No results printed (R4 #606): the book has the complete code only. Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar; (2) its length is not in a results table, 50 is taken from the general rule (p.180);", order!("3","4"), conv!()), XAU_DX),
    ("mkits_gold_rsdiv", "Gold: Relative Strength divergence (XAU)", &[
        "F|RS:=Mov(C/XAU,3,E); IM = 300-day momentum oscillator of RS (pp.303-304)",
        "E|Buy: LLV(IM,4)<20 AND IM>REF(IM,-1) AND IM>(1+10/100)*LLV(IM,4) AND STOCH(5,3)>MOV(STOCH(5,3),3,S)",
        "X|Sell: HHV(IM,4)>35 AND IM<REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: HHV(IM,4)>85 AND IM<REF(IM,-1) AND IM<(1-10/100)*HHV(IM,4) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "X|Cover: LLV(IM,4)<20 AND IM>REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 40 bars (Table 11.3)",
    ], concat!(xau!(), "] Book Table 11.3 p.178 (RS divergence, XAU, 1995-2007): 17 trades, 82%, +$267,542. Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 40 bars after the entry bar; (2) long is checked before short on one bar (they need the oscillator moving opposite ways, so this cannot arise); (3) while a trade is open, and on its exit bar, an opposite or new entry signal is ignored (no reversal, no same-bar re-entry).", conv!()), XAU_ONLY),
    ("mkits_gold_dis_xau", "Gold: Disparity (XAU)", &[
        "F|DIS1:=(C-Mov(C,15,S))/Mov(C,15,S)*100, DIS2 likewise on XAU; DIVERG:=Mov(DIS2-DIS1,3,E); IM = 200-day momentum oscillator of DIVERG (pp.305-306)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(80,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)>0",
        "X|Sell: DIVERG<0 AND LLV(IM,4)<30 AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: DIVERG<-1 AND ALERT(CROSS(IM,25),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)<0",
        "X|Cover: ALERT(DIVERG>0,3) AND HHV(IM,3)>60 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.2)",
    ], concat!(xau!(), "] Book Table 11.2 p.177 (Disparity, XAU, 1995-2007): 26 trades, 69%, +$290,447. Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar;", order!("2","3"), conv!()), XAU_ONLY),
    ("mkits_gold_lrs_xau", "Gold: LRS divergence (XAU)", &[
        "F|D3:=Stdev(C,200)/Stdev(XAU,200); LRSI:=LinRegSlope(XAU,50)/Abs(Ref(XAU,-49))*100; LRS:=LinRegSlope(C,40)/Abs(Ref(C,-39))*100; DIVERG:=Mov((D3*LRSI-LRS)*100,3,E); IM = 200-day momentum oscillator (pp.307-309)",
        "E|Buy: DIVERG>0 AND ALERT(CROSS(70,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)>0",
        "X|Sell: DIVERG<0 AND LLV(IM,4)<15 AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: DIVERG<-1 AND ALERT(CROSS(IM,5),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)<0",
        "X|Cover: ALERT(DIVERG>0,3) AND HHV(IM,3)>50 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.1)",
    ], concat!(xau!(), "] Book Table 11.1 p.176 (LRS, XAU, 1995-2007): 16 trades, 81%, +$244,097. Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar;", order!("2","3"), conv!()), XAU_ONLY),
    ("mkits_gold_z_xau", "Gold: Z-Score divergence (XAU)", &[
        "F|r:=Correl(XAU,C,100,0); Z1:=(C-Mov(C,100,S))/Stdev(C,100); Z2 likewise on XAU; DIVERG:=Mov((Z2*r/Abs(r)-Z1)*Abs(r),3,E); IM = 200-day momentum oscillator (pp.312-313)",
        "E|Buy: ALERT(CROSS(80,IM),4) AND IM<REF(IM,-1) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)>0",
        "X|Sell: LLV(IM,4)<50 AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S)",
        "E|Short: DIVERG<0 AND ALERT(CROSS(IM,10),3) AND IM>REF(IM,-1) AND STOCH(5,3)<MOV(STOCH(5,3),3,S) AND ROC(XAU,2,%)<0",
        "X|Cover: HHV(IM,3)>40 AND STOCH(5,3)>MOV(STOCH(5,3),3,S); time exit 50 bars (Table 11.2)",
    ], concat!(xau!(), "] Book Table 11.2 p.177 (Z-score, XAU, 1995-2007): 24 trades, 67%, +$307,540. Not reproduced.", " Choices the book leaves open: (1) the time exit is taken at the open 50 bars after the entry bar; (2) long is checked before short on one bar (they need the oscillator moving opposite ways, so this cannot arise); (3) while a trade is open, and on its exit bar, an opposite or new entry signal is ignored (no reversal, no same-bar re-entry).", conv!()), XAU_ONLY),
];
const XAU_ONLY: &[&str] = &["XAU"];
const XAU_DX: &[&str] = &["XAU", "DX_RAW"];
const SI_DX: &[&str] = &["SI_RAW", "DX_RAW"];
const XAU_SI_DX: &[&str] = &["XAU", "SI_RAW", "DX_RAW"];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes, needs_series: &'static [&'static str], needs_volume, claim| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume, needs_vix: false, needs_series, book: BOOK, rules, notes, claim,
    };
    let nd = |id, name, group, dir, why: &'static str, rules| d(id, name, group, dir, Status::NeedsData(why), rules, why, &[], false, None);
    let mut v = vec![
        d("mkits_dax_ma", "DAX MA Crossover System", "Ch.13 DAX futures", "Long/Short", Status::Live, DAX_MA_RULES,
          "Book: DAX futures (FDAX), out-of-sample 19-Jan-2004..2-Nov-2007 (Table 13.2 p.210, column 'MA Cross'). Signals read the joined DAX futures contracts adjusted for rolls; basis=0 reads the prices as traded (DAX future only). The book's Table 13.2 net profit, profit per trade, length and time in the market sit much closer to the adjusted run; its win rate and buy-and-hold figure point the other way, so which prices the book used is open (R4 #650). Single-market system -> run on the vault's indices (instrument swap). Code wins over prose: prose says the 5-day stochastic 'crossed above its 4-day MA' / 'CI dropped by 40 points or more'; code uses Stoch(5,3) > its 3-day SMA (state, not cross) and HHV(CI,3)-CI>40. [B] One position at a time: an opposite signal while in a trade REVERSES the position at the next open (user decision 1 Dec 2026 on the p.203 sentence 'positions wouldn't have been realized because of an active position in the opposite direction'; the previous reading ignored it and is p.reverse=0); an exit signal closes at the next open and a new entry on the same bar may follow at that open; if long and short both fire on one bar the long is taken. [B] Time exit = the open 60 bars after the entry bar. [B] MetaStock Mov(E) seeded with the SMA of the first n values; MACD() = 15%/7.5% EMAs; Stdev population.",
          &[], false, Some(Claim { trades: "51", win: "51.0%", avg: "EUR 1156 / trade (1 FDAX contract)", hold: "16 bars", period: "1/19/04-11/2/07, DAX futures" })),
        d("mkits_euro_ma", "Euro classic MA system (MA + CI + Parabolic)", "Ch.17 Forex", "Long/Short", Status::Live, EURO_MA_RULES,
          "Book: EUR/USD 22-Jan-2003..21-Jan-2008 (Table 17.6 p.284, column 'MA'). The book prints code only for the intermarket-enhanced version (p.355); the classic system is that code without eq. 17.3 (CRB>MA(CRB,35) and TNX<MA(TNX,5)), which the book states is the only intermarket addition (pp.280-281). Code wins over prose: prose eq. 17.2 prints 'ABS(CI) < 40' but the code (both sides) uses ABS(CI)>40 (a trend filter, as the prose explains). FILT is a log-return std-dev compared with price units (literal code; on EUR/USD ~1.3 it is a small threshold, on an index it is negligible). Single-market -> run on the vault's indices. [B] SAR: Wilder parabolic, start long on the first bar, AF 0.04 step/0.10 max; [B] exit then opposite entry may happen on the same close; an entry is not exited on its own bar.",
          &[], false, Some(Claim { trades: "62", win: "45%", avg: "EUR 28,910 net / 62 trades", hold: "18 days", period: "1/22/03-1/21/08, EUR/USD" })),
        d("mkits_rs_fut", "Relative Strength asset-allocation system - Test I (futures/indices, no volume)", "Ch.16 Relative strength", "Long", Status::Live, RS_FUT_RULES,
          "Book: per-security signals on 42 futures/international indices (incl. BSE SENSEX), benchmark S&P 500, $30,000 per trade, 16-Jul-1999..27-Nov-2007 (Table 16.4 p.256, Test I). The vault runs one security at a time against the real S&P 500 close (series SPX_CLOSE, aligned by the engine from its own us_data.csv rows: engine piece EP4, decision #223; a day without an SPX bar keeps the previous close, as MetaStock Security() does, for at most 5 bars, and a period with more than 5% carried bars is withheld). Not run on SPX itself or on SPY, which tracks it (the comparison would be with itself: decisions #223 (7), #225). Code wins over prose: prose says RS 'crossed above its 120-day MA' and 'made a new 250-day high' and the sell needs both the cross AND ROC<-0.5; the code uses RS>Mov(RS,120,E), RS>Ref(HHV(RS,250),-20) and an OR exit. India: not run yet. The India engine holds no S&P 500 rows, and a cross-market pair needs the later cross-market piece (decision #223 (6)), so Indian instruments report the missing SPX_CLOSE series.",
          SPX, false, Some(Claim { trades: "50", win: "74.0%", avg: "$9,613 / trade ($30k per trade, portfolio)", hold: "495 days", period: "8/28/00-11/27/07, 42-futures portfolio" })),
        d("mkits_rs_etf", "Relative Strength asset-allocation system - Test II (ETFs, with VFI)", "Ch.16 Relative strength", "Long", Status::Live, RS_ETF_RULES,
          "Book: 118 ETFs vs the S&P 500 (Table 16.4 p.256, Test II). Needs volume for VFI (the NDX cash-index rows have none -> needs_data there). Same SPX_CLOSE alignment as Test I. Tradesim volume filter (max 20% of traded volume) is a sizing rule and is not modelled.",
          SPX, true, Some(Claim { trades: "139", win: "59.7%", avg: "$4,322 / trade ($30k per trade, portfolio)", hold: "218 days", period: "8/28/00-11/27/07, 118-ETF portfolio" })),
    ];
    for (id, name, pages, rules, notes) in GOLD_DXY_DEFS {
        v.push(d(id, name, G11, if *id == "mkits_gold_rs_dxy" { "Long" } else { "Long/Short" }, Status::Live, rules, notes, DX, false, None));
        let _ = pages;
    }
    for &(id, name, rules, notes, needs) in GOLD_XAU_DEFS {
        v.push(d(id, name, G11, "Long/Short", Status::Live, rules, notes, needs, false, None));
    }
    v.extend([
        nd("mkits_spy_t2108", "SPY Daily Regression System (T2108)", "Ch.12 S&P 500", "Long/Short", NEED_T2108,
           &["E|Long: regression divergence of SPY vs T2108 (400-day regression, 20-day ROC), HHV(DIVERG,2)>1 AND ALERT(CROSS(80,IM),5) AND STOCH(5,3)>MOV(STOCH(5,3),3,S) AND ROC(T2108,3,%)>0 (App. A.3 p.323)",
             "X|Sell: DIVERG<0 AND STOCH(5,3)<MOV(STOCH(5,3),4,S) AND LLV(IM,4)<15 AND IM>REF(IM,-1) AND ROC(T2108,3,%)<0",
             "E|Short: HHV(T2108,9)>72 AND T2108<60 AND STOCH(15,3)<MOV(STOCH(15,3),4,S) AND T2108<MOV(T2108,15,E) AND C<MOV(C,15,E)",
             "X|Cover: T2108-based stochastic/ATR-stop conditions (p.324). Book: SPY 18-Feb-1997..17-Sep-2007, long-only 22 trades 86% win (Table 12.1)"]),
        nd("mkits_es_15m", "S&P 500 E-mini 15-min Intraday System", "Ch.12 S&P 500", "Long/Short", NEED_ES,
           &["E|Divergence / congestion / trending entry conditions on 15-minute ES vs FESX (App. A.3 pp.324-327)"]),
        d("mkits_dax_disparity", "DAX Daily Disparity System (CAC 40)", "Ch.13 DAX futures", "Long/Short", Status::Live,
          &["E|App. A.4 long: divergence (DAX vs CAC 40 10-day disparity, IM > 65 and turning down, stochastic up, CAC 6-day ROC > 0.4%) or congestion (|CI| < 35); next open",
            "E|Short: CI trend reversal with LinRegSlope < 0 and MACD below signal, or congestion (|CI| < 30, 25-day stochastic fell from above 85); an opposite entry reverses",
            "X|Sell / cover: the four printed conditions each (divergence, trend reversal, trend, congestion or intermarket); time exit 80 bars (Table 13.1)"],
          "MetaStock code of App. A.4 pp.327-329, daily DAX futures, fills at the next open (the book's one-day delay); without the book's 0.08-point commission. Signals read the unadjusted DAX and CAC 40 futures prices, which the book's price levels match (its buy-and-hold 3,724 points = unadjusted 3,726, not back-adjusted 3,112); fills and profit are those of the contract held. Derived figures for the book's window: whole-history run, entries counted inside the window, 20 trades, 75% winners and 4,155 points; run started and ended on the window, 20 trades, 80% and 4,374 points; printed 22, 77.3% and about 4,894 (derived from EUR 122,350). The same whole-history trades with the roll gaps counted give 20, 80% and 4,582 (derived); the rest of the gap is not explained; after November 2007 it LOSES: 82 trades, 1,066 points. Choices the page does not state: (1) an opposite signal reverses the position; (2) after an exit, an entry true on the same bar opens at once; (3) long wins if both are true; (4) the 80 bars count from the entry bar's open. Where the book's text differs from its code (divergence above 2, 35-day CI, the third cover rule) the code is used; p.205 says the test starts in March 2003, Table 13.1 says 19 January 2004.",
          &["FCE_CLOSE", "FCE_RAW"], false, Some(Claim { trades: "22", win: "77.3%", avg: "win EUR 7,692, loss EUR 1,682 (profit factor 15.55)", hold: "32 bars", period: "1/19/04-11/2/07, DAX futures" })),
        d("mkits_dax_ma_im", "DAX Intermarket Enhanced MA Crossover System (Euro Stoxx)", "Ch.13 DAX futures", "Long/Short", Status::Live, DAX_IM_RULES, DAX_IM_NOTE,
          &["STX_RAW", "STX_CLOSE"], false, None),
        nd("mkits_dax_stocks", "DAX component stocks disparity system (Tradesim)", "Ch.13 DAX futures", "Long", NEED_DAXSTK,
           &["E|Disparity system on 10 DAX stocks, long only, 50-bar time stop, stop HHV(C,3)-2.2*ATR(10) (App. A.4 pp.331-332)"]),
        nd("mkits_ftse", "FTSE intermarket regression system (CAC, XOI, BIX)", "Ch.14 FTSE", "Long/Short", NEED_FTSE,
           &["E|Predicted FTSE from a CAC/BIX/XOI regression; momentum oscillator and stochastic triggers (App. A.5 pp.332-335)"]),
        nd("mkits_oil_stocks", "Oil stock system (crude oil, S&P 500, XOI)", "Ch.15 Stocks", "Long", NEED_OIL,
           &["E|Exploration + Tradesim code on oil stocks (App. A.6 pp.335-339)"]),
        nd("mkits_gold_stocks", "Gold stock system (gold, XAU)", "Ch.15 Stocks", "Long", NEED_GSTK,
           &["E|Exploration + Tradesim code on gold stocks (App. A.6 pp.339-341)"]),
        nd("mkits_yen_vol", "Yen (USD/JPY) Daily Intermarket Volatility System", "Ch.17 Forex", "Long/Short", NEED_YEN,
           &["E|Regression divergence vs DXY, TNX disparity, SPX ROC, ADX-volatility breakout (App. A.8 pp.348-350)"]),
        d("mkits_yen_fut_vol", "Yen Futures (6J) Daily Intermarket Volatility System", "Ch.17 Forex", "Long/Short", Status::Live,
          &["E|Long: the yen/10-year-yield disparity momentum oscillator turns down from above 70 with the short average above the long, or a low-volatility upper-band breakout, or a disparity reversal with a falling Dollar Index (App. A.8 pp.350-352)",
            "E|Short: the mirror conditions (same pages)",
            "X|Sell / cover: close beyond the opposite 10-day Bollinger band (2.5 standard deviations), or the oscillator turning against the MACD, or the disparity turning"],
          "No results printed (pp.273-274). MetaStock code of App. A.8 pp.350-352, daily yen futures. The run starts 30 December 1985 because the dollar index series starts in November 1985. Signals read the unadjusted yen and dollar index futures prices (percentage rules); fills and profit are those of the contract held. Declared adaptations: the book's Dollar Index (.DXY) is replaced by the Norgate dollar index futures &DX and its 10-year yield (.TNX) by FRED DGS10, used one day late because it is published the next day, the last value carried over bond-market holidays. Choices the page does not state: (1) orders fill at the next open; (2) an opposite signal reverses the position; (3) after an exit, an entry true on the same bar opens at once; (4) long wins if both are true. Table 17.2 is for the spot USD/JPY pair, not this system. No costs.",
          &["DX_CLOSE", "DX_RAW", "SPX_CLOSE", "DGS10_CARRIED"], false, None),
        nd("mkits_yen_reg", "Yen (USD/JPY) Daily Intermarket Regression System", "Ch.17 Forex", "Long/Short", NEED_YEN,
           &["E|Regression divergence vs DXY, TNX disparity (MA period 10, Table 17.2) (App. A.8 pp.353-355)"]),
        d("mkits_yen_fut_reg", "Yen Futures (6J) Daily Intermarket Regression System", "Ch.17 Forex", "Long/Short", Status::Live,
          &["E|Signals on USD/JPY. Buy dollar/yen: the yen / dollar-index regression oscillator fell more than 10 from above 65, the 2-day average above the 15-day for two days, and a positive yen / 10-year-yield disparity or the S&P 500 up over 1.2% (App. A.8 pp.353-355)",
            "E|Sell dollar/yen short: the oscillator rose more than 10 from below 30 with the 2-day average below the 15-day for two days (same pages)",
            "X|Sell / cover: the oscillator turning against the 9-day MACD signal, or the 20-day stochastic leaving its extreme with the disparity turning"],
          "Table 17.2 p.275 prints 28 trades, 71.4% winners, 2001-2007 for spot USD/JPY. MetaStock code of App. A.8 pp.353-355, with the disparity period 10 from Table 17.2. Spot USD/JPY is not held: it is read as 1 / the unadjusted yen futures price (high and low swapped), so a dollar/yen long is a yen futures short; fills and profit are those of the contract held. Declared adaptations: the Dollar Index (.DXY) is the Norgate dollar index futures &DX, the 10-year yield (.TNX) is FRED DGS10 one day late, the last value carried over bond-market holidays. The code and Table 17.2 differ (oscillator level 65 against 70); the code is followed. Choices the page does not state: (1) orders fill at the next open, the book trades at the signal close (p.271); (2) an opposite signal reverses the position; (3) after an exit, an entry true on the same bar opens at once; (4) long dollar/yen wins if both are true. No costs.",
          &["DX_RAW", "SPX_CLOSE", "DGS10_CARRIED"], false, None),
        d("mkits_euro_ma_im", "Euro (EUR/USD) Daily MA-intermarket System (CRB, TNX)", "Ch.17 Forex", "Long/Short", Status::Live, EURO_IM_RULES, EURO_IM_NOTE,
          &["CRB_CARRIED", "DGS10_CARRIED"], false, None),
    ]);
    v.push(d("mkits_rect", "Rectangle breakout exploration (Appendix C)", "App. C Rectangles", "Long", Status::Live, RECT_RULES, RECT_NOTE, &[], true, None));
    v.push(StrategyDef { needs_vix: true, ..d("mkits_vix_imo", "VIX extreme on 2-day bars: trade the S&P turn", "Ch.4 International Indices", "Long/Short", Status::Live,
        &["F|IM = Mov(VIX-LLV(VIX,75),3,S)*100 / Mov(HHV(VIX,75)-LLV(VIX,75),3,S) on 2-day bars (p.82-84; formula p.146-147)",
          "E|Buy: IM rose above 80 and then falls back below 80", "E|Short: IM fell below 30 and then rises back above 30", "X|The opposite signal reverses"],
        "Intermarket Trading Strategies p.82-84. The book counts signals on a chart (May 2006 to February 2008: seven buys, nine sells, most sells early) and prints no system results. Choices: (1) S&P 500 as SPY or SPX; (2) 2-day bars paired on the S&P's trading days from the first VIX day; (3) order at the next open; (4) the opposite signal as exit.",
        &[], false, None) });
    v.push(d("mkits_ci", "Congestion Index trend start (+20 / -20)", "Ch.9 Indicators", "Long/Short", Status::Live,
        &["F|CI = Mov(ROC(C,X-1,%) / ((HHV(H,X)-LLV(L,X))/(LLV(L,X)+.01)+.000001), 3, E) (p.158; MetaStock code in App. A)",
          "E|Buy: CI crosses above +20", "E|Short: CI crosses below -20", "X|The opposite signal reverses; option: CI reverses from beyond +85 / -85"],
        "Intermarket Trading Strategies p.158. The book prints the levels, not a system: X = 28 is the S&P 500 example (p.159; the code's input default is 15, the book's own systems use 35 and 40); orders at the next open and the opposite signal as exit are project choices. No results printed.",
        &[], false, None));
    v.push(d("mkits_ftse_nn", "FTSE neural network systems (5 NeuroShell nets)", "Ch.14 FTSE", "Long/Short", Status::NotTestable(NN),
        &["E|NeuroShell Day Trader prediction of FTSE from CAC/XOI/BIX inputs (Ch.14.5, Appendix B pp.357-366)"], NN, &[], false, None));
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if !id.starts_with("mkits_") { return None; }
    Some(match id {
        "mkits_dax_ma" => ("mkits_dax", "Katsanos DAX systems", "MA crossover (single market)"),
        "mkits_dax_disparity" => ("mkits_dax", "Katsanos DAX systems", "Intermarket disparity (CAC 40)"),
        "mkits_dax_ma_im" => ("mkits_dax", "Katsanos DAX systems", "MA crossover + Euro Stoxx filter"),
        "mkits_dax_stocks" => ("mkits_dax", "Katsanos DAX systems", "Intermarket - data missing"),
        "mkits_euro_ma" => ("mkits_fx", "Katsanos forex systems", "Euro classic MA (single market)"),
        "mkits_euro_ma_im" => ("mkits_fx", "Katsanos forex systems", "Euro MA + CRB and 10-year yield filter"),
        "mkits_rect" => ("mkits_rect", "Katsanos rectangle breakout (App. C)", "Long · causal 5% ZigZag pivots"),
        "mkits_vix_imo" => ("mkits_vix_imo", "Katsanos VIX extremes", "IM oscillator of the VIX, 80 / 30"),
        "mkits_ci" => ("mkits_ci", "Katsanos Congestion Index", "Trend start at +20 / -20"),
        "mkits_rs_fut" => ("mkits_rs", "Katsanos relative strength vs S&P 500", "Test I (no volume)"),
        "mkits_rs_etf" => ("mkits_rs", "Katsanos relative strength vs S&P 500", "Test II (VFI)"),
        x if x.starts_with("mkits_gold_") => ("mkits_gold", "Katsanos gold intermarket systems", "Gold (GLD) vs XAU / dollar index / silver"),
        "mkits_yen_fut_vol" => ("mkits_fx", "Katsanos forex systems", "Daily volatility system (yen futures)"),
        "mkits_yen_fut_reg" => ("mkits_fx", "Katsanos forex systems", "Daily regression system (yen futures)"),
        x if x.starts_with("mkits_yen") => ("mkits_fx", "Katsanos forex systems", "Intermarket - data missing"),
        _ => ("mkits_other", "Katsanos other intermarket systems", "Data missing / not testable"),
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "mkits_yen_fut_reg" => Some(vec![]),
        "mkits_yen_fut_vol" => Some(vec![p("basis", "Signal prices: 0 unadjusted (as the book), 1 back-adjusted", 0., 0., 1., 1.)]),
        "mkits_dax_disparity" => Some(vec![p("hold", "Time exit, bars", 80., 20., 200., 10.), p("basis", "Signal prices: 0 unadjusted (as the book), 1 back-adjusted", 0., 0., 1., 1.)]),
        "mkits_dax_ma" => params("mkits_dax_ma_im").map(|mut v| {
            // R4 #650: same controls as the intermarket card, but adjusted signals by default and the choice listed last
            v.retain(|d| d.key != "basis");
            v.push(p("basis", "Prices used for the signals: 1 = joined contracts adjusted for rolls (default), 0 = prices as traded; matters only on the DAX future", 1., 0., 1., 1.));
            v
        }),
        "mkits_dax_ma_im" => Some(vec![
            p("basis", "Signal prices: 0 unadjusted (as the book), 1 back-adjusted", 0., 0., 1., 1.),
            p("ci_n", "Congestion Index bars", 40., 20., 60., 5.),
            p("ci_trend", "CI trend threshold (long >, short < minus)", 30., 20., 40., 5.),
            p("ci_cong", "CI congestion band for entries", 25., 15., 35., 5.),
            p("ci_cong_exit", "CI congestion band for the long exit", 20., 10., 30., 5.),
            p("ci_rev", "CI 3-day reversal points", 40., 20., 60., 5.),
            p("ma_fast_l", "Long fast MA", 15., 5., 30., 5.),
            p("ma_fast_s", "Short fast MA", 10., 5., 30., 5.),
            p("ma_slow", "Slow MA", 20., 10., 40., 5.),
            p("ma_bear", "Bear-filter MA (2-day MA below it)", 150., 100., 250., 25.),
            p("st_slow", "Slow stochastic bars", 40., 20., 60., 5.),
            p("st_buy", "Slow stochastic oversold", 30., 20., 40., 5.),
            p("st_sell_hi", "Slow stochastic overbought peak (long exit)", 85., 75., 95., 5.),
            p("st_sell", "Slow stochastic fall-back level (long exit)", 75., 65., 85., 5.),
            p("st_short", "Slow stochastic overbought (short entry)", 70., 60., 80., 5.),
            p("time_exit", "Time exit bars (0 = off)", 60., 0., 120., 10.),
            p("reverse", "Opposite entry signal while in a trade: 1 = reverses the position at the next open (default, user decision 1 Dec 2026, p.203); 0 = ignored (old reading)", 1., 0., 1., 1.),
        ]),
        "mkits_euro_ma_im" => params("mkits_euro_ma").map(|mut v| { v.push(p("basis", "Signal prices: 0 unadjusted, 1 back-adjusted", 0., 0., 1., 1.)); v.push(p("rate", "10-year yield used: 2 = the print of two sessions before (default); 1 = the day before (uses a rate published after the fill, looks ahead)", 2., 1., 2., 1.)); v }),
        "mkits_euro_ma" => Some(vec![
            p("ma", "MA bars", 10., 5., 20., 1.),
            p("filt_n", "Filter std-dev bars", 20., 10., 40., 5.),
            p("filt_k", "Filter multiple", 0.7, 0.3, 1.5, 0.1),
            p("ci_n", "CI bars", 40., 20., 60., 5.),
            p("ci_smooth", "CI EMA smoothing", 7., 3., 15., 1.),
            p("ci_min", "|CI| minimum", 40., 20., 60., 5.),
            p("ci_turn", "CI turn points", 3., 1., 10., 1.),
            p("sar_step", "SAR acceleration step", 0.04, 0.02, 0.06, 0.01),
            p("sar_max", "SAR maximum", 0.10, 0.10, 0.30, 0.05),
        ]),
        "mkits_gold_rs_dxy" => Some(vec![
            p("buy_reg", "Buy: regression bars (LinearReg of RS)", 200., 100., 300., 25.),
            p("buy_ref", "Buy: regression line read this many bars ago", 15., 5., 30., 5.),
            p("sell_reg", "Sell: regression bars", 50., 25., 100., 5.),
            p("sell_ref", "Sell: regression line read this many bars ago", 6., 3., 12., 1.),
            p("band", "RS must be this % beyond the line", 3., 1., 5., 1.),
            p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 150., 0., 250., 10.),
        ]),
        "mkits_gold_dis_dxy" => Some(vec![
            p("d1", "Gold disparity MA bars", 20., 10., 30., 5.), p("d2", "Dollar disparity MA bars", 15., 10., 30., 5.),
            p("d3", "Dollar sign (-1 = inverse)", -1., -1., 1., 2.), p("im_n", "Momentum oscillator bars", 200., 100., 300., 50.),
            p("im_buy", "IMO buy (CROSS(level, IM))", 85., 70., 95., 5.), p("im_short", "IMO short (CROSS(IM, level))", 25., 5., 35., 5.),
            p("im_sell", "IMO sell (LLV(IM,4) < level)", 25., 15., 40., 5.), p("im_cover", "IMO cover (HHV(IM,3) > level)", 50., 40., 70., 5.),
            p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.),
        ]),
        "mkits_gold_lrs_dxy" => Some(vec![
            p("d1", "Gold LRS bars", 30., 20., 50., 5.), p("d2", "Dollar LRS bars", 40., 20., 60., 5.), p("im_n", "Momentum oscillator bars", 200., 100., 300., 50.),
            p("im_buy", "IMO buy (CROSS(level, IM))", 85., 70., 95., 5.), p("im_short", "IMO short (CROSS(IM, level))", 25., 5., 35., 5.),
            p("im_sell", "IMO sell (LLV(IM,4) < level)", 25., 15., 40., 5.), p("im_cover", "IMO cover (HHV(IM,3) > level)", 60., 40., 70., 5.),
            p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.),
        ]),
        "mkits_gold_regdiv" => Some(vec![p("d1", "Length D1", 400., 200., 600., 50.), p("d2", "Length D2", 12., 5., 20., 1.), p("im_n", "Momentum oscillator bars", 200., 100., 400., 50.), p("im_buy", "IMO buy level", 60., 50., 95., 5.), p("im_short", "IMO short level", 8., 1., 35., 1.), p("im_sell", "IMO sell level", 15., 1., 60., 1.), p("im_cover", "IMO cover level", 80., 30., 90., 5.), p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_bb_xau" => Some(vec![p("d1", "Length D1", 100., 50., 200., 10.), p("d2", "Length D2", 100., 50., 200., 10.), p("im_n", "Momentum oscillator bars", 200., 100., 400., 50.), p("im_buy", "IMO buy level", 70., 50., 95., 5.), p("im_short", "IMO short level", 5., 1., 35., 1.), p("im_sell", "IMO sell level", 30., 1., 60., 1.), p("im_cover", "IMO cover level", 50., 30., 90., 5.), p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_mreg" => Some(vec![p("d2", "Length D2", 11., 5., 20., 1.), p("im_n", "Momentum oscillator bars", 300., 100., 400., 50.), p("im_buy", "IMO buy level", 70., 50., 95., 5.), p("im_short", "IMO short level", 7., 1., 35., 1.), p("im_sell", "IMO sell level", 14., 1., 60., 1.), p("im_cover", "IMO cover level", 60., 30., 90., 5.), p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_lrs2_slv" => Some(vec![p("d1", "Length D1", 20., 10., 40., 5.), p("d2", "Length D2", 30., 10., 60., 5.), p("d3", "Gold LRS bars", 20., 10., 40., 5.), p("im_n", "Momentum oscillator bars", 200., 100., 400., 50.), p("im_buy", "IMO buy level", 70., 50., 95., 5.), p("im_short", "IMO short level", 5., 1., 35., 1.), p("im_sell", "IMO sell level", 7., 1., 60., 1.), p("im_cover", "IMO cover level", 55., 30., 90., 5.), p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_lrs2_xau" => Some(vec![p("d1", "Length D1", 20., 10., 40., 5.), p("d2", "Length D2", 30., 10., 60., 5.), p("d3", "Gold LRS bars", 20., 10., 40., 5.), p("im_n", "Momentum oscillator bars", 300., 100., 400., 50.), p("im_buy", "IMO buy level", 70., 50., 95., 5.), p("im_short", "IMO short level", 15., 1., 35., 1.), p("im_sell", "IMO sell level", 10., 1., 60., 1.), p("im_cover", "IMO cover level", 70., 30., 90., 5.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_reg2" => Some(vec![p("d1", "Length D1", 500., 200., 600., 50.), p("d2", "Length D2", 11., 5., 20., 1.), p("im_n", "Momentum oscillator bars", 200., 100., 400., 50.), p("im_buy", "IMO buy level", 80., 50., 95., 5.), p("im_short", "IMO short level", 5., 1., 35., 1.), p("im_sell", "IMO sell level", 15., 1., 60., 1.), p("im_cover", "IMO cover level", 55., 30., 90., 5.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_rsdiv" => Some(vec![p("im_n", "Momentum oscillator bars", 300., 100., 400., 50.), p("band", "Oscillator must be this % off its extreme", 10., 0., 30., 5.), p("im_buy", "Buy: LLV(IM,4) below", 20., 5., 40., 5.), p("im_sell", "Sell: HHV(IM,4) above", 35., 10., 60., 5.), p("im_short", "Short: HHV(IM,4) above", 85., 60., 95., 5.), p("im_cover", "Cover: LLV(IM,4) below", 20., 5., 40., 5.), p("time_exit", "Time exit bars (0 = off)", 40., 0., 120., 10.)]),
        "mkits_gold_dis_xau" => Some(vec![p("d1", "Gold disparity MA bars", 15., 10., 30., 5.), p("d2", "XAU disparity MA bars", 15., 10., 30., 5.), p("d3", "XAU sign (1 = same direction)", 1., -1., 1., 2.), p("im_n", "Momentum oscillator bars", 200., 100., 300., 50.), p("im_buy", "IMO buy level", 80., 50., 95., 5.), p("im_short", "IMO short level", 25., 5., 35., 5.), p("im_sell", "IMO sell level", 30., 15., 50., 5.), p("im_cover", "IMO cover level", 60., 40., 70., 5.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_lrs_xau" => Some(vec![p("d1", "Gold LRS bars", 40., 20., 50., 5.), p("d2", "XAU LRS bars", 50., 20., 60., 5.), p("im_n", "Momentum oscillator bars", 200., 100., 300., 50.), p("im_buy", "IMO buy level", 70., 50., 95., 5.), p("im_short", "IMO short level", 5., 5., 35., 5.), p("im_sell", "IMO sell level", 15., 5., 40., 5.), p("im_cover", "IMO cover level", 50., 40., 70., 5.), p("raw_turn", "1 = raw level and turn, at the Ch.9 figure's lengths and levels (opposite signal exits; other settings unused)", 0., 0., 1., 1.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_z_xau" => Some(vec![p("d1", "Z-score and correlation bars", 100., 50., 500., 50.), p("im_n", "Momentum oscillator bars", 200., 100., 300., 50.), p("im_buy", "IMO buy level", 80., 50., 95., 5.), p("im_short", "IMO short level", 10., 5., 35., 5.), p("im_sell", "IMO sell level", 50., 30., 60., 5.), p("im_cover", "IMO cover level", 40., 30., 70., 5.), p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.)]),
        "mkits_gold_z_dxy" => Some(vec![
            p("d1", "Z-score and correlation bars", 500., 100., 600., 50.), p("im_n", "Momentum oscillator bars", 200., 100., 300., 50.),
            p("im_buy", "IMO buy (CROSS(level, IM))", 90., 70., 95., 5.), p("im_short", "IMO short (CROSS(IM, level))", 5., 5., 35., 5.),
            p("im_sell", "IMO sell (LLV(IM,4) < level)", 50., 30., 60., 5.), p("im_cover", "IMO cover (HHV(IM,3) > level)", 50., 40., 70., 5.),
            p("time_exit", "Time exit bars (0 = off)", 50., 0., 120., 10.),
        ]),
        "mkits_vix_imo" => Some(vec![p("n", "Oscillator length in 2-day bars", 75., 30., 150., 5.)]),
        "mkits_ci" => Some(vec![p("n", "Congestion Index length X", 28., 10., 50., 1.), p("exit85", "1 = also exit when the CI reverses from beyond +85 / -85", 0., 0., 1., 1.)]),
        "mkits_rect" => Some(vec![p("zz", "Peak/Trough minimum change (%), the code's A1", 5., 2., 10., 0.5), p("hold", "Inactivity stop (trading days after the entry bar)", 65., 20., 120., 5.),
            p("heights", "Target: this many rectangle heights beyond the edge (0 = the code's target; Pring p.103)", 0., 0., 3., 0.5),
            p("confirm", "1 = needs a close 3% beyond the edge, or two closes beyond it; stop at the other edge (Pring p.104)", 0., 0., 1., 1.),
            p("opposite", "1 = a close beyond the other edge ends the trade", 0., 0., 1., 1.),
            p("short", "1 = also sell the downside breakout (same rectangle and volume tests only)", 0., 0., 1., 1.)]),
        "mkits_rs_fut" | "mkits_rs_etf" => {
            let mut v = vec![
                p("rs_n", "RS smoothing EMA", 150., 50., 250., 10.),
                p("rs_ma", "RS trigger EMA", 120., 60., 200., 10.),
                p("ma_up", "Uptrend EMA", 25., 10., 50., 5.),
                p("lrs_n", "RS slope bars", 20., 10., 40., 5.),
                p("cor_n", "Correlation bars", 130., 60., 250., 10.),
                p("cor_max", "Maximum correlation with SPX", 0.5, 0.2, 0.9, 0.1),
                p("st_n", "Stochastic bars", 100., 50., 150., 10.),
                p("st_max", "Stochastic maximum", 80., 60., 95., 5.),
                p("exit_ma", "Exit EMA of RS", 90., 50., 150., 10.),
                p("exit_roc", "Exit 3-day RS ROC below -%", 0.5, 0.1, 2.0, 0.1),
            ];
            if id == "mkits_rs_fut" {
                v.push(p("hh_n", "RS new-high window", 250., 100., 300., 10.));
                v.push(p("hh_lag", "RS new-high lag", 20., 0., 40., 5.));
            } else {
                v.push(p("vfi_n", "VFI period", 130., 50., 200., 10.));
                v.push(p("vfi_ma", "VFI EMA", 25., 10., 50., 5.));
            }
            Some(v)
        }
        _ => None,
    }
}

pub(crate) fn new_trade(dir: f64, i: usize, px: f64, sig: usize, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1.0 }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: sig, open: false, exits: vec![] }
}
pub(crate) fn close_out(mut t: Trade, i: usize, px: f64, sig: usize, why: &str) -> Trade {
    t.exit_i = i; t.exit_px = px; t.signal_i = sig; t.reason = why.into(); t
}
pub(crate) fn finish(cur: Option<Trade>, x: &Ctx, to: usize, out: &mut Vec<Trade>) {
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
}

/// Next-open engine: entry/exit signals on bar t's close fill at bar t+1's open; one position at a time.
/// `exit(t, dir, entry_i)` returns Some(reason). Time exit = the open `hold` bars after the entry bar (0 = off).
fn next_open(x: &Ctx, from: usize, to: usize, hold: usize,
             entry: impl Fn(usize) -> f64, exit: impl Fn(usize, f64) -> Option<&'static str>) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for t in from..to {
        if let Some(tr) = cur.as_ref() {
            let e = tr.legs[0].i;
            let why = if hold > 0 && t + 1 >= e + hold { Some("time exit") } else { exit(t, tr.dir) };
            if let Some(w) = why { out.push(close_out(cur.take().unwrap(), t + 1, x.o[t + 1], t, w)); }
        } else {
            let d = entry(t);
            if d != 0.0 { cur = Some(new_trade(d, t + 1, x.o[t + 1], t, "open")); }
        }
    }
    finish(cur, x, to, &mut out);
    out
}

/// P11a (user decision 1 Dec 2026, R4 #443): next-open engine where an opposite ENTRY signal on a bar with no exit signal REVERSES the position at the next open
/// (close and open the other way); an exit signal closes it and a fresh entry on the same bar may follow at the same open; the time exit closes without re-entry that bar.
/// Used by the two DAX cards; `next_open` (shared by other cards) is unchanged.
fn next_open_reverse(x: &Ctx, from: usize, to: usize, hold: usize,
                     entry: impl Fn(usize) -> f64, exit: impl Fn(usize, f64) -> Option<&'static str>) -> Vec<Trade> {
    let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
    for t in from..to {
        if let Some(tr) = cur.as_ref() {
            let (e, dir) = (tr.legs[0].i, tr.dir);
            if hold > 0 && t + 1 >= e + hold { out.push(close_out(cur.take().unwrap(), t + 1, x.o[t + 1], t, "time exit")); continue; }
            let why = exit(t, dir);
            let d = entry(t);
            if why.is_none() && d != 0.0 && d != dir {
                out.push(close_out(cur.take().unwrap(), t + 1, x.o[t + 1], t, "opposite signal (reversal)"));
                cur = Some(new_trade(d, t + 1, x.o[t + 1], t, "open"));
            } else if let Some(w) = why {
                out.push(close_out(cur.take().unwrap(), t + 1, x.o[t + 1], t, w));
                if d != 0.0 { cur = Some(new_trade(d, t + 1, x.o[t + 1], t, "open")); }
            }
        } else {
            let d = entry(t);
            if d != 0.0 { cur = Some(new_trade(d, t + 1, x.o[t + 1], t, "open")); }
        }
    }
    finish(cur, x, to, &mut out);
    out
}

/// R4 #641: the unadjusted bars of a futures context, for rules built on percentages (the book's price levels are those
/// of an unadjusted continuous contract). Signals read these; fills stay on the back-adjusted opens, so P&L is the held contract's.
fn unadjusted(x: &Ctx) -> Option<Vec<crate::Row>> {
    let v = ["RAW.Open", "RAW.High", "RAW.Low", "RAW.Close"].map(|k| x.extra.get(k));
    let [Some(o), Some(h), Some(l), Some(c)] = v else { return None };
    Some(x.r.iter().enumerate().map(|(i, r)| crate::Row { open: o[i], high: h[i], low: l[i], close: c[i], ..r.clone() }).collect())
}

/// App. A.8 pp.352-355 "Yen (USD/YEN) Daily Intermarket Regression System" (pp.353-355), MetaStock code term by term, OPT1 = 10 (Table 17.2).
/// USD/JPY is read as 1 / the unadjusted yen futures price; a long USD/JPY signal is a short of the yen futures, so `dir` is flipped.
fn yen_fut_reg(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (Some(spx), Some(dxy), Some(y), Some(mut r)) = (x.extra.get("SPX_CLOSE"), x.extra.get("DX_RAW"), x.extra.get("DGS10_CARRIED"), unadjusted(x)) else { return vec![] };
    for b in &mut r { (b.open, b.high, b.low, b.close) = (1.0 / b.open, 1.0 / b.low, 1.0 / b.high, 1.0 / b.close); }
    let s = Ctx::new(&r, &r, &[]);
    let (c, n) = (&s.c, s.c.len());
    let mut last = f64::NAN;
    let tnx: Vec<f64> = (0..n).map(|i| { if i > 0 && y[i - 1].is_finite() { last = y[i - 1]; } last }).collect();
    let map = |f: &dyn Fn(usize) -> f64| -> Vec<f64> { (0..n).map(f).collect() };
    let (rs1, rs2) = (roc(c, 15), roc(dxy, 15));
    let (cr, s1, s2) = (correl(&rs1, &rs2, 200), stdev(&rs1, 200), stdev(&rs2, 200));
    let (m1, m2) = (sma(&rs1, 200), sma(&rs2, 200));
    let diverg = ema(&map(&|i| { let b = cr[i] * s1[i] / (s2[i] + 0.001); b * rs2[i] + (m1[i] - b * m2[i]) - rs1[i] }), 3);
    let (lo, hi) = (llv(&diverg, 200), hhv(&diverg, 200));
    let (num, den) = (sma(&map(&|i| diverg[i] - lo[i]), 3), sma(&map(&|i| hi[i] - lo[i]), 3));
    let im = map(&|i| num[i] * 100.0 / den[i]);
    // no minus sign on the yield disparity: the printed code is for USD/JPY (p.273: the minus sign is for yen per dollar inverted)
    let dis = { let (e, t) = (ema(c, 10), ema(&tnx, 10)); ema(&map(&|i| (tnx[i] - t[i]) / t[i] * 100.0 - (c[i] - e[i]) / e[i] * 100.0), 3) };
    let (c2, c15) = (sma(c, 2), sma(c, 15));
    let mac = macd(c);
    let mac9 = ema(&mac, 9);
    let k = stoch(&s, 20, 3);
    let km = sma(&k, 4);
    let (lv20, lv80) = (vec![20.0; n], vec![80.0; n]);
    let r_spx = roc(spx, 1);
    let (im_h, im_l, di_h, di_l) = (hhv(&im, 4), llv(&im, 4), hhv(&dis, 2), llv(&dis, 2));
    let alert = |t: usize, f: &dyn Fn(usize) -> bool| (t.saturating_sub(2)..=t).any(|i| f(i));
    // signals on USD/JPY
    let entry = |t: usize| -> f64 {
        if t == 0 { return 0.0; }
        if im_h[t] > 65.0 && im[t] < im_h[t] - 10.0 && c2[t - 1] > c15[t - 1] && c2[t] > c15[t] && (dis[t] > 0.0 || r_spx[t] > 1.2) { return 1.0; }
        if im_l[t] < 30.0 && im[t] > im_l[t] + 10.0 && c2[t - 1] < c15[t - 1] && c2[t] < c15[t] { return -1.0; }
        0.0
    };
    let exit = |t: usize, dir: f64| -> Option<&'static str> {
        if t == 0 { return None; }
        if dir > 0.0 {
            if im_l[t] < 30.0 && im[t] > im_l[t] && mac[t] < mac9[t] { Some("oscillator turned up, MACD below signal") }
            else if alert(t, &|i| cross(&lv80, &k, i)) && k[t] < 78.0 && k[t] < km[t] && di_l[t] < 0.0 && dis[t] > dis[t - 1] { Some("stochastic below 80, disparity turning up") }
            else { None }
        } else if im_h[t] > 65.0 && im[t] < im_h[t] && mac[t] > mac9[t] { Some("oscillator turned down, MACD above signal") }
        else if alert(t, &|i| cross(&k, &lv20, i)) && k[t] > 22.0 && k[t] > km[t] && di_h[t] > 0.0 && dis[t] < dis[t - 1] { Some("stochastic above 20, disparity turning down") }
        else { None }
    };
    next_open_reverse(x, from, to, 0, |t| -entry(t), |t, d| exit(t, -d))
}

/// App. A.8 pp.350-352 "Yen Futures Daily Intermarket Volatility System", the MetaStock code term by term
/// (SEC1 = S&P 500, SEC2 = dollar index, SEC3 = 10-year yield; the yield is the previous bar's print).
fn yen_fut_vol(x: &Ctx, from: usize, to: usize, adjusted: bool) -> Vec<Trade> {
    let (Some(spx), Some(dxy), Some(y)) = (x.extra.get("SPX_CLOSE"), x.extra.get(if adjusted { "DX_CLOSE" } else { "DX_RAW" }), x.extra.get("DGS10_CARRIED")) else { return vec![] };
    let raw = if adjusted { None } else { let Some(r) = unadjusted(x) else { return vec![] }; Some(r) };
    let own = raw.as_ref().map(|r| Ctx::new(r, r, &[]));
    let s = own.as_ref().unwrap_or(x);
    let (c, n) = (&s.c, s.c.len());
    let mut last = f64::NAN;
    let tnx: Vec<f64> = (0..n).map(|i| { if i > 0 && y[i - 1].is_finite() { last = y[i - 1]; } last }).collect();
    let map = |f: &dyn Fn(usize) -> f64| -> Vec<f64> { (0..n).map(f).collect() };
    let (rs1, rs2) = (roc(c, 15), roc(dxy, 15));
    let (cr, s1, s2) = (correl(&rs1, &rs2, 200), stdev(&rs1, 200), stdev(&rs2, 200));
    let (m1, m2) = (sma(&rs1, 200), sma(&rs2, 200));
    let pred_less = map(&|i| { let b = cr[i] * s1[i] / (s2[i] + 0.001); b * rs2[i] + (m1[i] - b * m2[i]) - rs1[i] });
    let diverg = ema(&pred_less, 3);
    let (lo, hi) = (llv(&diverg, 200), hhv(&diverg, 200));
    let (num, den) = (sma(&map(&|i| diverg[i] - lo[i]), 3), sma(&map(&|i| hi[i] - lo[i]), 3));
    let im = map(&|i| num[i] * 100.0 / den[i]);
    let adx = crate::connors::dmi(s.r, 15).1;
    let (sd15, c15) = (stdev(c, 15), sma(c, 15));
    let sdadx = map(&|i| sd15[i] / c15[i] * adx[i]);
    let dis = { let (e, t) = (ema(c, 10), ema(&tnx, 10)); ema(&map(&|i| -(tnx[i] - t[i]) / t[i] * 100.0 - (c[i] - e[i]) / e[i] * 100.0), 3) };
    let (c2, c10, c20, x20) = (sma(c, 2), sma(c, 10), sma(c, 20), sma(dxy, 20));
    let (d10, d20) = (stdev(c, 10), stdev(c, 20));
    let (top10, bot10) = (map(&|i| c10[i] + 2.5 * d10[i]), map(&|i| c10[i] - 2.5 * d10[i]));
    let (top20, bot20) = (map(&|i| c20[i] + 1.8 * d20[i]), map(&|i| c20[i] - 1.8 * d20[i]));
    let mac = macd(c);
    let (mac7, mac9) = (ema(&mac, 7), ema(&mac, 9));
    let (k10, k5) = (stoch(s, 10, 3), stoch(s, 5, 3));
    let k10m = sma(&k10, 4);
    let (lv20, lv80) = (vec![20.0; n], vec![80.0; n]);
    let (r_spx, r_dxy) = (roc(spx, 1), roc(dxy, 4));
    let (im_h, im_l, di_h, di_l, sq) = (hhv(&im, 4), llv(&im, 4), hhv(&dis, 4), llv(&dis, 4), llv(&sdadx, 3));
    // Alert(cond,3): true on any of the last three bars
    let alert = |t: usize, f: &dyn Fn(usize) -> bool| (t.saturating_sub(2)..=t).any(|i| f(i));
    let entry = |t: usize| -> f64 {
        let long = (im_h[t] > 70.0 && im[t] < im_h[t] - 4.0 && c2[t] > c10[t] && (dis[t] > 0.0 || r_spx[t] < -2.0) && c[t] > s.o[t])
            || (sq[t] < 0.11 && cross(c, &top20, t) && dis[t] > 0.0)
            || (di_h[t] > 2.0 && dis[t] < di_h[t] && alert(t, &|i| cross(&k10, &lv20, i)) && k10[t] > k10m[t] && r_dxy[t] < 0.0);
        if long { return 1.0; }
        let short = (im_l[t] < 30.0 && im[t] > im_l[t] + 4.0 && c2[t] < c10[t] && (dis[t] < 0.0 || r_spx[t] > 2.0) && c[t] < s.o[t])
            || (sq[t] < 0.11 && cross(&bot20, c, t) && (dis[t] < 0.0 || dxy[t] < x20[t]))
            || (di_l[t] < -2.0 && dis[t] > di_l[t] && alert(t, &|i| cross(&lv80, &k10, i)) && k10[t] < k10m[t] && r_dxy[t] > 0.0);
        if short { -1.0 } else { 0.0 }
    };
    let exit = |t: usize, dir: f64| -> Option<&'static str> {
        if dir > 0.0 {
            if cross(&bot10, c, t) { Some("close below the 10-day lower band") }
            else if im_l[t] < 30.0 && im[t] > im_l[t] && mac[t] < mac9[t] { Some("oscillator turned up, MACD below signal") }
            else if di_l[t] < -2.0 && dis[t] > di_l[t] && (cross(&lv80, &k5, t) || dxy[t] > x20[t]) { Some("disparity reversal") }
            else { None }
        } else if cross(c, &top10, t) { Some("close above the 10-day upper band") }
        else if im_h[t] > 70.0 && im[t] < im_h[t] && mac[t] > mac7[t] { Some("oscillator turned down, MACD above signal") }
        else if di_h[t] > 2.0 && dis[t] < di_h[t] && cross(c, &c10, t) && (cross(&k5, &lv20, t) || dxy[t] < x20[t]) { Some("disparity reversal") }
        else { None }
    };
    next_open_reverse(x, from, to, 0, entry, exit)
}

/// App. A.4 pp.327-329 "DAX Daily Disparity System", the MetaStock code term by term (SEC2 = CAC 40 futures close).
fn dax_disparity(x: &Ctx, from: usize, to: usize, hold: usize, adjusted: bool) -> Vec<Trade> {
    let Some(sec) = x.extra.get(if adjusted { "FCE_CLOSE" } else { "FCE_RAW" }) else { return vec![] };
    let raw = if adjusted { None } else { let Some(r) = unadjusted(x) else { return vec![] }; Some(r) };
    let own = raw.as_ref().map(|r| Ctx::new(r, r, &[]));
    let s = own.as_ref().unwrap_or(x);
    let (c, n) = (&s.c, s.c.len());
    let at = |v: &[f64], i: usize| if i < n { v[i] } else { f64::NAN }; // Ref(v,-1) on bar 0 is undefined
    let dis = |v: &[f64]| -> Vec<f64> { let m = sma(v, 10); (0..n).map(|i| (v[i] - m[i]) / m[i] * 100.0).collect() };
    let (d1, d2) = (dis(c), dis(sec));
    let div2: Vec<f64> = (0..n).map(|i| d2[i] - d1[i]).collect();
    let diverg = ema(&div2, 3);
    let (lo, hi) = (llv(&diverg, 200), hhv(&diverg, 200));
    let num = sma(&(0..n).map(|i| diverg[i] - lo[i]).collect::<Vec<_>>(), 3);
    let den = sma(&(0..n).map(|i| hi[i] - lo[i]).collect::<Vec<_>>(), 3);
    let im: Vec<f64> = (0..n).map(|i| num[i] * 100.0 / den[i]).collect();
    let slope = |w: usize| -> Vec<f64> { let s = lrs(c, w); (0..n).map(|i| if i + 1 >= w { s[i] / c[i + 1 - w].abs() * 100.0 } else { f64::NAN }).collect() };
    let (lrs20, lrs40) = (slope(20), slope(40));
    let ci = ci(s, 40);
    let (s5, s15, s25) = (stoch(s, 5, 3), stoch(s, 15, 3), stoch(s, 25, 3));
    let (s5m3, s5m4) = (sma(&s5, 3), sma(&s5, 4));
    let mac = macd(c);
    let mac7 = ema(&mac, 7);
    let (c10, c150) = (sma(c, 10), sma(c, 150));
    let (r1, r2, r3, q2, q6) = (roc(c, 1), roc(c, 2), roc(c, 3), roc(sec, 2), roc(sec, 6));
    let (hdiv2, lim4, him4) = (hhv(&diverg, 2), llv(&im, 4), hhv(&im, 4));
    let (hci3, lci3) = (hhv(&ci, 3), llv(&ci, 3));
    let (ls15, ls25, hs25) = (llv(&s15, 4), llv(&s25, 4), hhv(&s25, 4));
    let entry = |t: usize| {
        let down = t > 0 && im[t] < at(&im, t - 1);
        if (hdiv2[t] > 0.0 && im[t] > 65.0 && down && s5[t] > s5m4[t] && q6[t] > 0.4 && r1[t] > 0.0)
            || (ci[t].abs() < 35.0 && lrs20[t] < 0.2 && ls15[t] < 30.0 && s15[t] > 30.0 && s5[t] > s5m4[t]) { return 1.0; }
        if (hci3[t] - ci[t] > 50.0 && lrs40[t] < 0.0 && mac[t] < mac7[t])
            || (ci[t].abs() < 30.0 && lrs20[t] < 0.1 && hs25[t] > 85.0 && s25[t] < 70.0 && s5[t] < s5m4[t]) { return -1.0; }
        0.0
    };
    let exit = |t: usize, dir: f64| {
        let prev = if t > 0 { im[t - 1] } else { f64::NAN };
        if dir > 0.0 {
            if diverg[t] < 0.0 && lim4[t] < 5.0 && im[t] > prev && s5[t] < s5m3[t] { return Some("sell: divergence"); }
            if hci3[t] - ci[t] > 40.0 && div2[t] < 0.0 && r3[t] < -0.1 { return Some("sell: trend reversal"); }
            if c10[t] < c150[t] && cross(&mac7, &mac, t) && div2[t] < 0.0 { return Some("sell: downtrend"); }
            if diverg[t] < -1.0 && s5[t] < s5m3[t] && r2[t] < -0.5 && q2[t] < -0.6 { return Some("sell: intermarket"); }
        } else {
            if diverg[t] > 0.0 && him4[t] > 60.0 && im[t] < prev && s5[t] > s5m3[t] { return Some("cover: divergence"); }
            if lci3[t] - ci[t] < -40.0 { return Some("cover: trend reversal"); }
            if c10[t] > c150[t] && cross(&mac, &mac7, t) { return Some("cover: trend"); }
            if ci[t].abs() < 30.0 && ls25[t] < 30.0 && s25[t] > 40.0 && s5[t] > s5m4[t] { return Some("cover: congestion"); }
        }
        None
    };
    next_open_reverse(x, from, to, hold, entry, exit)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("CI fell 40 ", "CI fell {ci_rev} "), ("SAR(.04,.1)", "SAR({sar_step},{sar_max})")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if from > to || to >= x.c.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let u = |k: &str| g(k).max(0.0) as usize;
    let n = x.c.len();
    match id {
        "mkits_dax_disparity" => Some(dax_disparity(x, from, to, u("hold"), u("basis") == 1)),
        "mkits_yen_fut_reg" => Some(yen_fut_reg(x, from, to)),
        "mkits_yen_fut_vol" => Some(yen_fut_vol(x, from, to, u("basis") == 1)),
        "mkits_dax_ma" | "mkits_dax_ma_im" => {
            // the intermarket card adds Euro Stoxx conditions (App. A.4 pp.329-331) to some of the same terms
            let sec = if id == "mkits_dax_ma_im" { match x.extra.get(if u("basis") == 1 { "STX_CLOSE" } else { "STX_RAW" }) { Some(v) => Some(v), None => return Some(vec![]) } } else { None };
            // basis 0 = signals on the unadjusted futures price where the context has one (default of the intermarket card only, #650)
            let raw = (u("basis") != 1).then(|| unadjusted(x)).flatten();
            let own = raw.as_ref().map(|r| Ctx::new(r, r, &[]));
            let sg = own.as_ref().unwrap_or(x);
            let ci = ci(sg, u("ci_n").max(2));
            let s5 = stoch(sg, 5, 3);
            let s5m = sma(&s5, 3);
            let s40 = stoch(sg, u("st_slow").max(1), 3);
            let (ll_s40_2, hh_s40_4, hh_s40_2) = (llv(&s40, 2), hhv(&s40, 4), hhv(&s40, 2));
            let (hh_ci3, ll_ci3, roc_ci3) = (hhv(&ci, 3), llv(&ci, 3), roc(&ci, 3));
            let (mfl, mfs, ms, mb, m2) = (sma(&sg.c, u("ma_fast_l")), sma(&sg.c, u("ma_fast_s")), sma(&sg.c, u("ma_slow")), sma(&sg.c, u("ma_bear")), sma(&sg.c, 2));
            let mac = macd(&sg.c);
            let mac7 = ema(&mac, 7);
            let c7 = ema(&sg.c, 7);
            let (tr, cg, cge, rv) = (g("ci_trend"), g("ci_cong"), g("ci_cong_exit"), g("ci_rev"));
            let (sb, shi, sl, ss) = (g("st_buy"), g("st_sell_hi"), g("st_sell"), g("st_short"));
            // (ROC1, ROC2, SEC2 10-MA < 20-MA, DIV2) of the second market
            let im = sec.map(|v| {
                let dis = |v: &[f64]| -> Vec<f64> { let m = sma(v, 10); (0..n).map(|i| (v[i] - m[i]) / m[i] * 100.0).collect() };
                let (d1, d2) = (dis(&sg.c), dis(v));
                let (m10, m20) = (sma(v, 10), sma(v, 20));
                (roc(v, 1), roc(v, 2), (0..n).map(|i| m10[i] < m20[i]).collect::<Vec<bool>>(), (0..n).map(|i| d2[i] - d1[i]).collect::<Vec<f64>>())
            });
            let entry = |t: usize| {
                let up = s5[t] > s5m[t];
                let dn = s5[t] < s5m[t];
                if (ci[t] > tr && up && mfl[t] > ms[t]) || (ci[t].abs() < cg && up && ll_s40_2[t] < sb && im.as_ref().map_or(true, |m| m.0[t] > 0.0 && m.3[t] > 0.0)) { return 1.0; }
                if (ci[t] < -tr && roc_ci3[t] < 0.0 && dn && mfs[t] < ms[t] && m2[t] < mb[t] && im.as_ref().map_or(true, |m| m.3[t] < 0.0 && m.1[t] < -0.5))
                    || (ci[t].abs() < cg && roc_ci3[t] < 0.0 && dn && hh_s40_2[t] > ss && im.as_ref().map_or(true, |m| m.0[t] < 0.0 && m.3[t] < 0.0 && m.2[t])) { return -1.0; }
                0.0
            };
            let exit = |t: usize, d: f64| -> Option<&'static str> {
                if d > 0.0 {
                    if hh_ci3[t] - ci[t] > rv { return Some("CI fell 40 (trend reversal)"); }
                    if ci[t].abs() < cge && s5[t] < s5m[t] && hh_s40_4[t] > shi && s40[t] < sl && im.as_ref().map_or(true, |m| m.3[t] < 0.0) { return Some("congestion stochastic sell"); }
                } else {
                    if ll_ci3[t] - ci[t] < -rv { return Some("CI rose 40 (trend reversal)"); }
                    if cross(&mac, &mac7, t) && sg.c[t] > c7[t] { return Some("MACD crossed its 7-day EMA, close > 7-day EMA"); }
                }
                None
            };
            Some(if g("reverse") > 0.5 { next_open_reverse(x, from, to, u("time_exit"), entry, exit) } else { next_open(x, from, to, u("time_exit"), entry, exit) })
        }
        "mkits_euro_ma" | "mkits_euro_ma_im" => {
            let im = id == "mkits_euro_ma_im";
            // the intermarket card: signals on unadjusted prices (percentage rules), CRB and the 10-year yield of two sessions back as filters (R4 #372, #668)
            let raw = (im && u("basis") != 1).then(|| unadjusted(x)).flatten();
            let own = raw.as_ref().map(|r| Ctx::new(r, r, &[]));
            let sg = own.as_ref().unwrap_or(x);
            let gate = if im {
                let (Some(crb), Some(y)) = (x.extra.get("CRB_CARRIED"), x.extra.get("DGS10_CARRIED")) else { return Some(vec![]) };
                let lag = u("rate"); // the order fills at the signal close, when yesterday's print is not yet out
                let tnx: Vec<f64> = (0..n).map(|i| if i >= lag { y[i - lag] } else { f64::NAN }).collect();
                let (cm, tm) = (sma(crb, 35), sma(&tnx, 5));
                // two-decimal inputs: a value equal to its average is a tie, not a rounding-noise signal
                Some((0..n).map(|i| (crb[i] > cm[i] + 1e-9 && tnx[i] < tm[i] - 1e-9, crb[i] < cm[i] - 1e-9 && tnx[i] > tm[i] + 1e-9)).collect::<Vec<_>>())
            } else { None };
            let mn = u("ma").max(1);
            let ma = sma(&sg.c, mn);
            let pc: Vec<f64> = (0..n).map(|i| if i > 0 { (ma[i] / ma[i - 1]).ln() } else { f64::NAN }).collect();
            let filt = stdev(&pc, u("filt_n").max(1));
            let ci = ema(&ci(sg, u("ci_n").max(2)), u("ci_smooth").max(1));
            let (llma, hhma, llci, hhci) = (llv(&ma, 3), hhv(&ma, 3), llv(&ci, 3), hhv(&ci, 3));
            let sr = sar(&sg.h, &sg.l, g("sar_step"), g("sar_max"));
            let (k, cmin, turn) = (g("filt_k"), g("ci_min"), g("ci_turn"));
            let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
            for t in from..=to {
                if let Some(tr) = cur.as_ref() {
                    let stop = if tr.dir > 0.0 { sg.c[t] < sr[t] } else { sg.c[t] > sr[t] };
                    if stop && t > tr.legs[0].i {
                        out.push(close_out(cur.take().unwrap(), t, x.c[t], t, "close crossed Parabolic SAR(.04,.1)"));
                    }
                }
                if cur.is_none() && t < to {
                    let trend = ci[t].abs() > cmin;
                    if ma[t] > llma[t] + k * filt[t] && sg.c[t] > sr[t] && trend && ci[t] > llci[t] + turn && gate.as_ref().map_or(true, |v| v[t].0) {
                        cur = Some(new_trade(1.0, t, x.c[t], t, "close"));
                    } else if ma[t] < hhma[t] - k * filt[t] && sg.c[t] < sr[t] && trend && ci[t] < hhci[t] - turn && gate.as_ref().map_or(true, |v| v[t].1) {
                        cur = Some(new_trade(-1.0, t, x.c[t], t, "close"));
                    }
                }
            }
            finish(cur, x, to, &mut out);
            Some(out)
        }
        "mkits_rs_fut" | "mkits_rs_etf" => {
            let Some(s) = spx(x) else { return Some(vec![]) };
            let ratio: Vec<f64> = (0..n).map(|i| x.c[i] / s[i]).collect();
            let rs = ema(&ratio, u("rs_n").max(1));
            let rsm = ema(&rs, u("rs_ma").max(1));
            let up = roc(&ema(&x.c, u("ma_up").max(1)), 2);
            let sl = lrs(&rs, u("lrs_n").max(2));
            let co = correl(&x.c, &s, u("cor_n").max(2));
            let st = stoch(x, u("st_n").max(1), 3);
            let em = ema(&rs, u("exit_ma").max(1));
            let r3 = roc(&rs, 3);
            let (cmax, smax, xr) = (g("cor_max"), g("st_max"), g("exit_roc"));
            let etf = id == "mkits_rs_etf";
            let extra: Vec<f64> = if etf { ema(&vfi(x, u("vfi_n").max(2), 0.2, 2.5), u("vfi_ma").max(1)) } else {
                let hh = hhv(&rs, u("hh_n").max(1));
                let lag = u("hh_lag");
                (0..n).map(|i| if i >= lag { hh[i - lag] } else { f64::NAN }).collect()
            };
            let entry = |t: usize| {
                let f = if etf { extra[t] > 0.0 } else { rs[t] > extra[t] };
                if rs[t] > rsm[t] && up[t] > 0.0 && sl[t] > 0.0 && co[t] < cmax && st[t] < smax && f { 1.0 } else { 0.0 }
            };
            let exit = |t: usize, _d: f64| -> Option<&'static str> {
                if cross(&em, &rs, t) { return Some("RS crossed below its EMA"); }
                if r3[t] < -xr { return Some("3-day RS ROC < -0.5%"); }
                if etf && extra[t] < 0.0 { return Some("Mov(VFI,25,E) < 0"); }
                None
            };
            Some(next_open(x, from, to, 0, entry, exit))
        }
        id if GOLD_XAU_DEFS.iter().any(|d| d.0 == id) => {
            let need = GOLD_XAU_DEFS.iter().find(|d| d.0 == id)?.4;
            let Some(mut s) = need.iter().map(|n| x.series(n)).collect::<Option<Vec<_>>>() else { return Some(vec![]) };
            let fig = if g("raw_turn") == 1.0 { raw_fig(id) } else { None };
            if fig.is_some() {
                let other = match id { "mkits_gold_bb_xau" => Some("SI_RAW"), "mkits_gold_lrs_xau" => Some("CRB_CARRIED"), _ => None };
                if let Some(k) = other { let Some(v) = x.series(k) else { return Some(vec![]) }; s[0] = v; }
            }
            let u = |k: &str| fig.and_then(|f| f.0.iter().find(|l| l.0 == k)).map_or_else(|| u(k), |l| l.1);
            Some(gold_xau(id, x, &s, from, to, &g, &u))
        }
        id if GOLD_DXY.contains(&id) => {
            let Some(s2) = x.series("DX_RAW") else { return Some(vec![]) };
            let fig = if g("raw_turn") == 1.0 { raw_fig(id) } else { None };
            let u = |k: &str| fig.and_then(|f| f.0.iter().find(|l| l.0 == k)).map_or_else(|| u(k), |l| l.1);
            Some(gold_dxy(id, x, s2, from, to, &g, &u))
        }
        "mkits_vix_imo" => {
            let s = vix_imo_sig(&x.vix.close, u("n").max(3));
            Some(next_open_reverse(x, from, to, 0, |t| s[t], |_, _| None))
        }
        "mkits_ci" => {
            let c = ema(&ci(x, u("n").max(2)), 3);
            let ex = g("exit85") == 1.0;
            Some(next_open_reverse(x, from, to, 0, |t| ci_sig(&c, t),
                |t, d| (ex && turn_sig(&c, t, 85.0, -85.0, false) == d).then_some("CI reversed from an extreme")))
        }
        "mkits_rect" => Some(rect(x, from, to, g("zz") / 100.0, u("hold"), g("heights"), [g("confirm") >= 0.5, g("opposite") >= 0.5, g("short") >= 0.5])),
        _ => None,
    }
}

/// MetaStock LinearReg(x,n): the least-squares line's value on the last of the n bars.
fn linreg_end(v: &[f64], n: usize) -> Vec<f64> {
    let (sl, xm) = (lrs(v, n), (n as f64 - 1.0) / 2.0);
    (0..v.len()).map(|i| win(v, i, n).map_or(f64::NAN, |w| w.iter().sum::<f64>() / n as f64 + sl[i] * (n as f64 - 1.0 - xm))).collect()
}
/// ALERT(x,n): x true on this bar or any of the previous n-1 bars (book p.180).
fn alert(x: &[bool], i: usize, n: usize) -> bool { x[(i + 1).saturating_sub(n)..=i].iter().any(|b| *b) }
/// p.82-84: the IM oscillator of the VIX on 2-day bars (paired from the first VIX day). +1 on the day it falls back below 80, -1 on the day it rises back above 30.
fn vix_imo_sig(vix: &[f64], n: usize) -> Vec<f64> {
    let mut sig = vec![0.0; vix.len()];
    let Some(s) = vix.iter().position(|v| *v > 0.0) else { return sig };
    let (mut last, mut day, mut two) = (vix[s], vec![], vec![]);
    for (i, v) in vix.iter().enumerate().skip(s) {
        if *v > 0.0 { last = *v; } // a day without a VIX print keeps the previous close
        if (i - s) % 2 == 1 { two.push(last); day.push(i); }
    }
    let m = imo(&two, n);
    for k in (n + 2).max(1)..two.len() {
        sig[day[k]] = if m[k - 1] >= 80.0 && m[k] < 80.0 { 1.0 } else if m[k - 1] <= 30.0 && m[k] > 30.0 { -1.0 } else { 0.0 };
    }
    sig
}
/// Momentum oscillator of a divergence series (the book's IM line).
fn imo(dv: &[f64], n: usize) -> Vec<f64> {
    let (ll, hh) = (llv(dv, n), hhv(dv, n));
    let (a, b): (Vec<f64>, Vec<f64>) = (0..dv.len()).map(|i| (dv[i] - ll[i], hh[i] - ll[i])).unzip();
    msma(&a, 3).iter().zip(msma(&b, 3)).map(|(a, b)| a / b * 100.0).collect() // ratio first: exactly 100 at a window high, so IM<REF(IM,-1) is not decided by rounding
}
/// Ruling #1045, D010655 Ch.9 figures: (lengths by param key, buy level, sell level) of the "raw level, turn" option.
/// The figures print SLV (read as Norgate &SI, as in the other cards) for bb_xau and the CRB index for lrs_xau.
fn raw_fig(id: &str) -> Option<(&'static [(&'static str, usize)], f64, f64)> {
    Some(match id {
        "mkits_gold_bb_xau" => (&[("d1", 20), ("d2", 20)], 15.0, -15.0),           // p.143
        "mkits_gold_dis_dxy" => (&[("d1", 30), ("d2", 30)], 3.0, -3.0),            // p.144
        "mkits_gold_lrs_xau" => (&[("d1", 15), ("d2", 15)], 15.0, -30.0),          // p.145
        "mkits_gold_regdiv" => (&[("d1", 300), ("d2", 15)], 3.0, -4.0),            // p.147
        "mkits_gold_lrs2_slv" => (&[("d1", 20), ("d2", 20), ("d3", 20)], 15.0, -20.0), // p.150
        "mkits_gold_mreg" => (&[("d2", 9)], 20.0, -20.0),                          // p.155-156, eq. 9.15
        _ => return None,
    })
}
/// +1 buy / -1 sell at the close of t: a top at or above `hi` that turns down / a bottom at or below `lo` that turns up.
/// `back`: the p.156 wording, the line comes back through the level itself.
fn turn_sig(dv: &[f64], t: usize, hi: f64, lo: f64, back: bool) -> f64 {
    if t < 2 { return 0.0; }
    let (a, b, c) = (dv[t - 2], dv[t - 1], dv[t]);
    if b >= hi && (if back { c < hi } else { b > a && c < b }) { 1.0 }
    else if b <= lo && (if back { c > lo } else { b < a && c > b }) { -1.0 }
    else { 0.0 }
}
/// p.158: +1 when the smoothed CI crosses above +20, -1 when it crosses under -20.
fn ci_sig(c: &[f64], t: usize) -> f64 {
    if t == 0 { 0.0 } else if c[t] > 20.0 && c[t - 1] <= 20.0 { 1.0 } else if c[t] < -20.0 && c[t - 1] >= -20.0 { -1.0 } else { 0.0 }
}
/// Cover: ALERT(DIVERG>0,3) except Z-score, whose printed cover has no divergence term.
fn z_cover_ok(z: bool, dpos: &[bool], t: usize) -> bool { z || alert(dpos, t, 3) }
/// Appendix A.2 gold vs the dollar index (see GOLD_DXY_DEFS). `s2` = the dollar index close on GLD's dates.
fn gold_dxy(id: &str, x: &Ctx, s2: &[f64], from: usize, to: usize, g: &dyn Fn(&str) -> f64, u: &dyn Fn(&str) -> usize) -> Vec<Trade> {
    let n = x.c.len();
    let (k, kma) = { let k = stoch(x, 5, 3); let m = sma(&k, 3); (k, m) };
    let (up, dn) = ((0..n).map(|i| k[i] > kma[i]).collect::<Vec<_>>(), (0..n).map(|i| k[i] < kma[i]).collect::<Vec<_>>());
    let r2 = roc(s2, 2);
    let hold = u("time_exit");
    if id == "mkits_gold_rsdiv" {
        let rs = ema(&(0..n).map(|i| x.c[i] / s2[i]).collect::<Vec<_>>(), 3);
        let im = imo(&rs, u("im_n"));
        let (hh4, ll4) = (hhv(&im, 4), llv(&im, 4));
        let (rise, fall) = (|t: usize| t > 0 && im[t] > im[t - 1], |t: usize| t > 0 && im[t] < im[t - 1]);
        let band = g("band") / 100.0;
        let entry = |t: usize| {
            if ll4[t] < g("im_buy") && rise(t) && im[t] > (1.0 + band) * ll4[t] && up[t] { return 1.0; }
            if hh4[t] > g("im_short") && fall(t) && im[t] < (1.0 - band) * hh4[t] && dn[t] { return -1.0; }
            0.0
        };
        let exit = |t: usize, d: f64| -> Option<&'static str> {
            if d > 0.0 { (hh4[t] > g("im_sell") && fall(t) && dn[t]).then_some("printed sell rule") }
            else { (ll4[t] < g("im_cover") && rise(t) && up[t]).then_some("printed cover rule") }
        };
        return next_open(x, from, to, hold, entry, exit);
    }
    if id == "mkits_gold_rs_dxy" {
        let rs = ema(&(0..n).map(|i| x.c[i] / s2[i]).collect::<Vec<_>>(), 3);
        if g("raw_turn") == 1.0 {
            // p.142: the 200-bar momentum oscillator of the ratio against its 4-day average, below 50 buys, above 80 sells
            let im = imo(&rs, 200);
            let m = sma(&im, 4);
            let entry = |t: usize| if im[t] < 50.0 && cross(&im, &m, t) { 1.0 } else { 0.0 };
            let exit = |t: usize, _d: f64| (im[t] > 80.0 && cross(&m, &im, t)).then_some("oscillator crossed below its 4-day average above 80");
            return next_open(x, from, to, 0, entry, exit);
        }
        let line = |reg: usize, rf: usize| { let l = linreg_end(&rs, reg + rf); (0..n).map(|i| back(&l, i, rf)).collect::<Vec<_>>() };
        let (lb, ls) = (line(u("buy_reg"), u("buy_ref")), line(u("sell_reg"), u("sell_ref")));
        let band = g("band") / 100.0;
        let (xb, xs): (Vec<bool>, Vec<bool>) = (0..n).map(|i| (cross(&rs, &lb, i), cross(&ls, &rs, i))).unzip();
        let entry = |t: usize| if alert(&xb, t, 8) && rs[t] > (1.0 + band) * lb[t] && up[t] { 1.0 } else { 0.0 };
        let exit = |t: usize, _d: f64| (alert(&xs, t, 6) && rs[t] < (1.0 - band) * ls[t] && dn[t]).then_some("RS crossed below its regression line");
        return next_open(x, from, to, hold, entry, exit);
    }
    let dv: Vec<f64> = match id {
        "mkits_gold_dis_dxy" | "mkits_gold_dis_xau" => {
            let (m1, m2) = (msma(&x.c, u("d1")), msma(s2, u("d2")));
            ema(&(0..n).map(|i| g("d3") * ((s2[i] - m2[i]) / m2[i] * 100.0) - (x.c[i] - m1[i]) / m1[i] * 100.0).collect::<Vec<_>>(), 3)
        }
        "mkits_gold_lrs_dxy" | "mkits_gold_lrs_xau" => {
            let (d1, d2) = (u("d1"), u("d2"));
            let (lg, li) = (lrs(&x.c, d1), lrs(s2, d2));
            let d3: Vec<f64> = stdev(&x.c, 200).iter().zip(stdev(s2, 200)).map(|(a, b)| if id == "mkits_gold_lrs_xau" { a / b } else { -a / b }).collect(); // the printed D3 sign
            ema(&(0..n).map(|i| (d3[i] * (li[i] / back(s2, i, d2 - 1).abs() * 100.0) - lg[i] / back(&x.c, i, d1 - 1).abs() * 100.0) * 100.0).collect::<Vec<_>>(), 3)
        }
        _ => {
            let d1 = u("d1");
            let r = correl(s2, &x.c, d1);
            let (m1, m2, s1, sd2) = (msma(&x.c, d1), msma(s2, d1), stdev(&x.c, d1), stdev(s2, d1));
            ema(&(0..n).map(|i| ((s2[i] - m2[i]) / sd2[i] * r[i] / r[i].abs() - (x.c[i] - m1[i]) / s1[i]) * r[i].abs()).collect::<Vec<_>>(), 3)
        }
    };
    if g("raw_turn") == 1.0 {
        if let Some((_, hi, lo)) = raw_fig(id) { return next_open_reverse(x, from, to, 0, |t| turn_sig(&dv, t, hi, lo, false), |_, _| None); }
    }
    let im = imo(&dv, u("im_n"));
    let (hh3, ll4) = (hhv(&im, 3), llv(&im, 4));
    let z = id.starts_with("mkits_gold_z_");
    let (buy, short, sell, cover) = (g("im_buy"), g("im_short"), g("im_sell"), g("im_cover"));
    // CROSS(level, IM): IM falls below the level; CROSS(IM, level): IM rises above it
    let xbuy: Vec<bool> = (0..n).map(|i| i > 0 && buy > im[i] && buy <= im[i - 1]).collect();
    let xshort: Vec<bool> = (0..n).map(|i| i > 0 && im[i] > short && im[i - 1] <= short).collect();
    let dpos: Vec<bool> = dv.iter().map(|v| *v > 0.0).collect();
    let (down, upm) = ((1..n).map(|i| im[i] < im[i - 1]).collect::<Vec<_>>(), (1..n).map(|i| im[i] > im[i - 1]).collect::<Vec<_>>());
    let (down, upm) = (|i: usize| i > 0 && down[i - 1], |i: usize| i > 0 && upm[i - 1]);
    let short_div = if z { 0.0 } else { -1.0 };
    let entry = |t: usize| {
        if (z || dv[t] > 0.0) && alert(&xbuy, t, 4) && down(t) && up[t] && r2[t] > 0.0 { return 1.0; }
        if dv[t] < short_div && alert(&xshort, t, 3) && upm(t) && dn[t] && r2[t] < 0.0 { return -1.0; }
        0.0
    };
    let exit = |t: usize, d: f64| -> Option<&'static str> {
        if d > 0.0 { ((z || dv[t] < 0.0) && ll4[t] < sell && upm(t) && dn[t]).then_some("IM bottomed below the sell level, stochastic down") }
        else { (z_cover_ok(z, &dpos, t) && hh3[t] > cover && up[t]).then_some("IM above the cover level, stochastic up") }
    };
    next_open(x, from, to, hold, entry, exit)
}

/// Appendix A.2 gold vs XAU / silver / dollar (see GOLD_XAU_DEFS). `s` = the second series in the card's needs_series order.
fn gold_xau(id: &str, x: &Ctx, s: &[&[f64]], from: usize, to: usize, g: &dyn Fn(&str) -> f64, u: &dyn Fn(&str) -> usize) -> Vec<Trade> {
    // these four print the same rule shapes as the dollar-index cards, with XAU as the partner
    if matches!(id, "mkits_gold_rsdiv" | "mkits_gold_dis_xau" | "mkits_gold_lrs_xau" | "mkits_gold_z_xau") { return gold_dxy(id, x, s[0], from, to, g, u); }
    let n = x.c.len();
    let map = |f: &dyn Fn(usize) -> f64| (0..n).map(f).collect::<Vec<f64>>();
    let stoch_pair = |k: usize, m: usize| { let v = stoch(x, k, 3); let a = sma(&v, m); (v, a) };
    let ((k3, m3), (k5, m5), (k15, m15)) = (stoch_pair(5, 3), stoch_pair(5, 5), stoch_pair(15, 5));
    let up = |t: usize| k3[t] > m3[t];
    let dn = |t: usize| k3[t] < m3[t];
    let dv: Vec<f64> = match id {
        "mkits_gold_regdiv" => {
            let (d1, rs1, rs2) = (u("d1"), roc(&x.c, u("d2")), roc(s[0], u("d2")));
            let (r, s1, s2, a1, a2) = (correl(&rs1, &rs2, d1), stdev(&rs1, d1), stdev(&rs2, d1), msma(&rs1, d1), msma(&rs2, d1));
            ema(&map(&|i| { let b = r[i] * s1[i] / s2[i]; b * rs2[i] + (a1[i] - b * a2[i]) - rs1[i] }), 3)
        }
        "mkits_gold_bb_xau" => {
            let bol = |v: &[f64], d: usize| { let (m, sd) = (msma(v, d), stdev(v, d)); map(&|i| 1.0 + (v[i] - m[i] + 2.0 * sd[i]) / (4.0 * sd[i])) };
            let (b1, b2) = (bol(&x.c, u("d1")), bol(s[0], u("d2")));
            ema(&map(&|i| (b2[i] - b1[i]) / b1[i] * 100.0), 3)
        }
        "mkits_gold_mreg" => {
            let d = u("d2");
            let (y, a, b, c) = (roc(&x.c, d), roc(s[0], d), roc(s[1], d), roc(s[2], d));
            let k = if g("raw_turn") == 1.0 { [0.07, 0.216, 0.166, 0.43] } else { [0.16, 0.2, 0.175, 0.5] };
            ema(&map(&|i| (k[0] + k[1] * a[i] + k[2] * b[i] - k[3] * c[i] - y[i]) * 10.0), 3)
        }
        "mkits_gold_lrs2_slv" | "mkits_gold_lrs2_xau" => {
            let (d1, d2, d3) = (u("d1"), u("d2"), u("d3"));
            let pct = |v: &[f64], d: usize| { let l = lrs(v, d); map(&|i| l[i] / back(v, i, d - 1).abs() * 100.0) };
            let cv = |v: &[f64]| { let (sd, m) = (stdev(v, 300), msma(v, 300)); map(&|i| sd[i] / m[i]) };
            let (sy, v1, v2) = (cv(&x.c), cv(s[0]), cv(s[1]));
            let (r1, r2, r12) = (correl(s[0], &x.c, 300), correl(s[1], &x.c, 300), correl(s[0], s[1], 300));
            let (l1, l2, l) = (pct(s[0], d1), pct(s[1], d2), pct(&x.c, d3));
            ema(&map(&|i| {
                let q = (1.0 - r12[i] * r12[i]).sqrt();
                let (p1, p2) = ((r1[i] - r2[i] * r12[i]) / q, (r2[i] - r1[i] * r12[i]) / q);
                (p1 * sy[i] / v1[i] * l1[i] + p2 * sy[i] / v2[i] * l2[i] - l[i]) * 100.0
            }), 3)
        }
        _ => vec![],
    };
    // double regression: the fitted value and its R2 come from the same coefficients
    let (dv, r2sq) = if id == "mkits_gold_reg2" {
        let (d1, d2) = (u("d1"), u("d2"));
        let (y, a, b) = (roc(&x.c, d2), roc(s[0], d2), roc(s[1], d2));
        let (sy, s1, s2) = (stdev(&y, d1), stdev(&a, d1), stdev(&b, d1));
        let (r1, r2, r12) = (correl(&a, &y, d1), correl(&b, &y, d1), correl(&a, &b, d1));
        let (my, ma, mb) = (msma(&y, d1), msma(&a, d1), msma(&b, d1));
        let (mut d, mut q) = (vec![f64::NAN; n], vec![f64::NAN; n]);
        for i in 0..n {
            let b1 = (r1[i] - r2[i] * r12[i]) / (1.0 - r12[i] * r12[i]) * (sy[i] / s1[i]);
            let b2 = (r2[i] - r1[i] * r12[i]) / (1.0 - r12[i] * r12[i]).sqrt() * (sy[i] / s2[i]);
            d[i] = (my[i] - b1 * ma[i] - b2 * mb[i] + b1 * a[i] + b2 * b[i] - y[i]) * 10.0;
            q[i] = b1 * s1[i] / sy[i] * r1[i] + b2 * s2[i] / sy[i] * r2[i];
        }
        (ema(&d, 3), q)
    } else { (dv, vec![]) };
    if g("raw_turn") == 1.0 {
        if let Some((_, hi, lo)) = raw_fig(id) {
            return next_open_reverse(x, from, to, 0, |t| turn_sig(&dv, t, hi, lo, id == "mkits_gold_mreg"), |_, _| None);
        }
    }
    let im = imo(&dv, u("im_n"));
    let (hh3, hh4, ll4) = (hhv(&im, 3), hhv(&im, 4), llv(&im, 4));
    let (buy, short, sell, cover) = (g("im_buy"), g("im_short"), g("im_sell"), g("im_cover"));
    let xbuy: Vec<bool> = (0..n).map(|i| i > 0 && buy > im[i] && buy <= im[i - 1]).collect();
    let xshort: Vec<bool> = (0..n).map(|i| i > 0 && im[i] > short && im[i - 1] <= short).collect();
    let dpos: Vec<bool> = dv.iter().map(|v| *v > 0.0).collect();
    let hhk15 = hhv(&k15, 3);
    let reg2 = id == "mkits_gold_reg2";
    let (adx18, slope) = if reg2 { let a = crate::connors::dmi(x.r, 18).1; let l = lrs(&a, 5); (a, l) } else { (vec![], vec![]) };
    let (k50, m50) = if reg2 { stoch_pair(50, 4) } else { (vec![], vec![]) };
    let m154 = sma(&k15, 4);
    let x15: Vec<bool> = if reg2 { (0..n).map(|i| cross(&m154, &k15, i)).collect() } else { vec![] };
    let x50: Vec<bool> = if reg2 { (0..n).map(|i| cross(&m50, &k50, i)).collect() } else { vec![] };
    let hh50 = if reg2 { hhv(&k50, 3) } else { vec![] };
    let roc2 = if matches!(id, "mkits_gold_regdiv" | "mkits_gold_bb_xau") { roc(s[0], 2) } else { vec![] };
    let entry = |t: usize| {
        if t < 2 { return 0.0; }
        let (xb, xs, rising) = (alert(&xbuy, t, 4), |w: usize| alert(&xshort, t, w), im[t] > im[t - 2]);
        let long = xb && up(t) && match id {
            "mkits_gold_regdiv" => dv[t] > 0.0 && roc2[t] > 1.0,
            "mkits_gold_bb_xau" => dv[t] > 0.0 && im[t] < im[t - 1] && roc2[t] > 0.0,
            "mkits_gold_mreg" => dv[t] > 1.0,
            "mkits_gold_reg2" => dv[t] > 1.0 && r2sq[t] > 0.46 && (adx18[t] < 28.0 || slope[t] < 0.0),
            _ => dv[t] > 0.0,
        };
        if long { return 1.0; }
        let sh = match id {
            "mkits_gold_regdiv" => dv[t] < -1.0 && dn(t) && xs(4) && roc2[t] < 0.0,
            "mkits_gold_bb_xau" => dv[t] < -10.0 && xs(3) && im[t] > im[t - 1] && dn(t) && roc2[t] < 0.0,
            "mkits_gold_mreg" => dv[t] < -4.0 && k5[t] < m5[t] && xs(4) && im[t] > 1.2 * im[t - 2],
            "mkits_gold_reg2" => dv[t] < -4.0 && k5[t] < m5[t] && xs(4) && rising,
            _ => dv[t] < -1.0 && k5[t] < m5[t] && xs(4) && rising,
        };
        if sh { -1.0 } else { 0.0 }
    };
    let exit = |t: usize, d: f64| -> Option<&'static str> {
        if t < 1 { return None; }
        let (up1, dn1) = (im[t] > im[t - 1], im[t] < im[t - 1]);
        let out = if d > 0.0 {
            match id {
                "mkits_gold_regdiv" => dv[t] < 0.0 && dn(t) && ll4[t] < sell && up1,
                "mkits_gold_bb_xau" => ((dv[t] < -5.0 && dv[t] > dv[t - 1]) || (ll4[t] < sell && up1)) && dn(t),
                "mkits_gold_reg2" => (k15[t] < m15[t] && ll4[t] < sell)
                    || (dv[t] < -25.0 && alert(&x15, t, 3) && alert(&x50, t, 3) && hh50[t] > 80.0),
                _ => k15[t] < m15[t] && hhk15[t] > 80.0 && ll4[t] < sell,
            }
        } else {
            alert(&dpos, t, 3) && match id {
                "mkits_gold_regdiv" => up(t) && hh4[t] > cover && dn1,
                "mkits_gold_bb_xau" => hh3[t] > cover && up(t),
                _ => k5[t] > m5[t] && hh4[t] > cover && dn1,
            }
        };
        out.then_some(if d > 0.0 { "printed sell rule" } else { "printed cover rule" })
    };
    next_open(x, from, to, u("time_exit"), entry, exit)
}

const RECT_RULES: &[&str] = &[
    "F|A1:=5; PK1:=Peak(1,H,A1); PK2:=Peak(2,H,A1); TR1:=Trough(1,L,A1); TR2:=Trough(2,L,A1); H1:=Max(PK1,PK2); L1:=Min(TR1,TR2) (App. C p.368)",
    "F|CI:=((HHV(C,140)-LLV(C,140))/LLV(C,140))*100; P12:=PK1>.97*PK2 AND PK1<1.03*PK2 AND PeakBars(2,H,A1)<180; T12: the same for the troughs (p.368)",
    "F|FVE(22, coef .1) as printed (p.369): Sum(If(MF>CUTOFF,+V,If(MF<-CUTOFF,-V,0)),22)/(Mov(V,22,S)+1)/22*100",
    "E|Fml(\"FVE\")>8 AND LinRegSlope(Fml(\"FVE\"),22)>.5 AND -.09 < Ref(LinRegSlope(C,100)/Ref(C,-99),-2)*100 < .12 AND Cross(C,H1) AND V>Ref(Mov(V,100,S),-2) AND Ref(CI,-1)/Ref(CI,-181)<1 AND P12 AND T12 (p.368): buy at the next open",
    "X|Profit target: Column B, H1+2.3*Power(H1-L1,.8), or 55% (Column D, 1.55*H1), whichever comes first (p.368, p.370)",
    "X|Stop loss: the price crosses below Column C, H1*.98 (p.368, p.370)",
    "X|Inactivity stop: the target is not reached in 95 calendar days (65 trading days) (p.370)",
];
const RECT_NOTE: &str = "Katsanos's own MetaStock exploration for single stocks; he prints no trade statistics for it (only the target example on p.370: RDS.A h = 8.59, target +12.85). Peak()/Trough()/PeakBars() are MetaStock Zig Zag functions with A1 = 5 as the % minimum change (Equis Formula Primer p.52 and p.102: 'Using the Zig Zag function ... %MINIMUM CHANGE is used by the Zig Zag'; 'the last value is always uncertain'). [Declared adaptation] MetaStock's Zig Zag revises its last leg with later prices (look-ahead in a test), so the vault uses the causal confirmed-reversal version: a high counts as a Peak only once the High series has fallen 5% below it, a low as a Trough once the Low series has risen 5% above it; PeakBars(2) = bars since the second-last confirmed peak. [Readings] Signal at the close, entry and exits at the next open (App. C states no fill; the book's other tests use a next-open delay); H1, L1 and the three exit levels are fixed on the signal bar; stop and target are judged on closes; the 65-day stop is the close 65 bars after the entry bar; one position at a time. The exploration is very selective (a few trades per stock in 30-40 years): small samples. Needs volume.";

/// MetaStock Mov(x,n,S) with every value of the window defined.
fn msma(v: &[f64], n: usize) -> Vec<f64> { (0..v.len()).map(|i| win(v, i, n).map_or(f64::NAN, |w| w.iter().sum::<f64>() / n as f64)).collect() }
fn back(v: &[f64], i: usize, k: usize) -> f64 { if i >= k { v[i - k] } else { f64::NAN } }

/// Causal confirmed-reversal Zig Zag on `x` at `pct`: per bar (last pivot, the pivot before it, bars since that one), using data
/// through the bar only; `peaks` keeps the highs confirmed by a `pct` fall, otherwise the lows confirmed by a `pct` rise.
fn zigzag(x: &[f64], pct: f64, peaks: bool) -> Vec<(f64, f64, f64)> {
    let n = x.len();
    let mut out = vec![(f64::NAN, f64::NAN, f64::NAN); n];
    if n == 0 { return out; }
    let (mut dir, mut ev, mut ei) = (0i8, x[0], 0usize); // ei: the bar of the leg extreme `ev`
    let (mut maxv, mut maxi, mut minv, mut mini) = (x[0], 0usize, x[0], 0usize);
    let mut piv: Vec<(f64, usize)> = vec![];
    for t in 1..n {
        let v = x[t];
        if dir == 0 {
            if v > maxv { maxv = v; maxi = t; }
            if v < minv { minv = v; mini = t; }
            if v <= maxv * (1.0 - pct) { if peaks { piv.push((maxv, maxi)); } dir = -1; ev = v; ei = t; }
            else if v >= minv * (1.0 + pct) { if !peaks { piv.push((minv, mini)); } dir = 1; ev = v; ei = t; }
        } else if dir == 1 {
            if v > ev { ev = v; ei = t; } else if v <= ev * (1.0 - pct) { if peaks { piv.push((ev, ei)); } dir = -1; ev = v; ei = t; }
        } else if v < ev { ev = v; ei = t; } else if v >= ev * (1.0 + pct) { if !peaks { piv.push((ev, ei)); } dir = 1; ev = v; ei = t; }
        let k = piv.len();
        if k >= 2 { out[t] = (piv[k - 1].0, piv[k - 2].0, (t - piv[k - 2].1) as f64); }
    }
    out
}

/// Appendix C rectangle breakout (see RECT_RULES / RECT_NOTE).
fn rect(x: &Ctx, from: usize, to: usize, zz: f64, hold: usize, heights: f64, [confirm, opposite, short]: [bool; 3]) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let typ: Vec<f64> = (0..n).map(|i| (h[i] + l[i] + c[i]) / 3.0).collect();
    let inter: Vec<f64> = (0..n).map(|i| if i > 0 { typ[i].ln() - typ[i - 1].ln() } else { f64::NAN }).collect();
    let intra: Vec<f64> = (0..n).map(|i| h[i].ln() - l[i].ln()).collect();
    let (vinter, vintra) = (stdev(&inter, 22), stdev(&intra, 22));
    let sv: Vec<f64> = (0..n).map(|i| {
        let cut = 0.1 * (vinter[i] + vintra[i]) * c[i];
        let mf = if i > 0 { c[i] - (h[i] + l[i]) / 2.0 + typ[i] - typ[i - 1] } else { f64::NAN };
        if !(cut.is_finite() && mf.is_finite()) { f64::NAN } else if mf > cut { v[i] } else if mf < -cut { -v[i] } else { 0.0 }
    }).collect();
    let ssum: Vec<f64> = (0..n).map(|i| win(&sv, i, 22).map_or(f64::NAN, |w| w.iter().sum::<f64>())).collect();
    let v22 = msma(&v, 22);
    let fve: Vec<f64> = (0..n).map(|i| ssum[i] / (v22[i] + 1.0) / 22.0 * 100.0).collect();
    let fve_s = lrs(&fve, 22);
    let c_s = lrs(c, 100);
    let slope_c: Vec<f64> = (0..n).map(|i| c_s[i] / back(c, i, 99) * 100.0).collect();
    let v100 = msma(&v, 100);
    let ci: Vec<f64> = { let (hh, ll) = (hhv(c, 140), llv(c, 140)); (0..n).map(|i| (hh[i] - ll[i]) / ll[i] * 100.0).collect() };
    let (pk, tr) = (zigzag(h, zz, true), zigzag(l, zz, false));
    let h1: Vec<f64> = (0..n).map(|i| pk[i].0.max(pk[i].1)).collect();
    let l1: Vec<f64> = (0..n).map(|i| tr[i].0.min(tr[i].1)).collect();
    // +1 upside breakout, -1 downside (option), 0 none
    let sig = |t: usize| -> f64 {
        if t < 2 { return 0.0; }
        let p12 = pk[t].0 > 0.97 * pk[t].1 && pk[t].0 < 1.03 * pk[t].1 && pk[t].2 < 180.0;
        let t12 = tr[t].0 > 0.97 * tr[t].1 && tr[t].0 < 1.03 * tr[t].1 && tr[t].2 < 180.0;
        if !(p12 && t12 && v[t] > back(&v100, t, 2)) { return 0.0; }
        // the breakout bar: a close beyond the edge; with `confirm`, 3% beyond it or the second close beyond it
        let broke = |d: f64, e: &[f64]| {
            if !confirm { return d * (c[t] - e[t]) > 0.0 && d * (c[t - 1] - e[t - 1]) <= 0.0; }
            let ok = |i: usize| d * (c[i] - e[i] * (1.0 + 0.03 * d)) > 0.0 || (d * (c[i] - e[i]) > 0.0 && d * (c[i - 1] - e[i - 1]) > 0.0);
            ok(t) && !ok(t - 1)
        };
        let cd = back(&ci, t, 181);
        let s2 = back(&slope_c, t, 2);
        if fve[t] > 8.0 && fve_s[t] > 0.5 && s2 < 0.12 && s2 > -0.09 && cd != 0.0 && back(&ci, t, 1) / cd < 1.0 && broke(1.0, &h1) { 1.0 }
        else if short && broke(-1.0, &l1) { -1.0 } else { 0.0 }
    };
    // (trade, stop, target, the other edge)
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64, f64, f64)>) = (vec![], None);
    for t in from..to {
        if let Some((tr0, stop, tgt, far)) = cur.as_ref() {
            let (e, d) = (tr0.legs[0].i, tr0.dir);
            let why = if d * (c[t] - *stop) < 0.0 { Some("stop") } else if d * (c[t] - *tgt) >= 0.0 { Some("profit target") }
                else if opposite && d * (c[t] - *far) < 0.0 { Some("opposite breakout") }
                else if t - e >= hold { Some("inactivity stop (65 trading days)") } else { None };
            if let Some(w) = why { out.push(close_out(cur.take().unwrap().0, t + 1, o[t + 1], t, w)); }
        } else {
            let d = sig(t);
            if d == 0.0 { continue; }
            let (edge, far) = if d > 0.0 { (h1[t], l1[t]) } else { (l1[t], h1[t]) };
            let h = h1[t] - l1[t];
            let tgt = if heights > 0.0 { edge + d * heights * h } else if d > 0.0 { (h1[t] + 2.3 * h.powf(0.8)).min(1.55 * h1[t]) } else { (l1[t] - 2.3 * h.powf(0.8)).max(0.45 * l1[t]) };
            let stop = if confirm { far } else { edge * (1.0 - 0.02 * d) };
            cur = Some((new_trade(d, t + 1, o[t + 1], t, "open"), stop, tgt, far));
        }
    }
    finish(cur.map(|c| c.0), x, to, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{:04}-01-01", 1900 + i), open: v, high: v + 1.0, low: v - 1.0, close: v, volume: Some(1000.0) }).collect()
    }
    #[test]
    fn metastock_functions_by_hand() {
        assert_eq!(roc(&[100., 110.], 1)[1], 10.0);
        assert!((lrs(&[1., 3., 5.], 3)[2] - 2.0).abs() < 1e-12);
        assert!((stdev(&[1., 3.], 2)[1] - 1.0).abs() < 1e-12); // population
        let e = ema(&[1., 2., 3., 4.], 3);
        assert!(e[1].is_nan() && (e[2] - 2.0).abs() < 1e-12 && (e[3] - 3.0).abs() < 1e-12);
        assert!(cross(&[0., 2.], &[1., 1.], 1) && !cross(&[2., 2.], &[1., 1.], 1));
        let r = rows(&[10., 11., 12.]);
        let x = Ctx::new(&r, &r, &[]);
        // Stoch(2,1) on bar 2: (12 - LLV(L,2)=10) / (HHV(H,2)=13 - 10) = 66.67
        assert!((stoch(&x, 2, 1)[2] - 200.0 / 3.0).abs() < 1e-9);
    }
    #[test]
    fn next_open_fills_and_time_exit() {
        let c: Vec<f64> = (0..20).map(|i| 100.0 + i as f64).collect();
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        let ts = next_open(&x, 0, 19, 5, |t| if t == 2 { 1.0 } else { 0.0 }, |_, _| None);
        assert_eq!(ts.len(), 1);
        assert_eq!((ts[0].legs[0].i, ts[0].legs[0].px), (3, 103.0));
        assert_eq!((ts[0].exit_i, ts[0].exit_px, ts[0].reason.as_str()), (8, 108.0, "time exit"));
    }
    #[test]
    fn vix_extreme_signals() {
        // n=3: VIX on 2-day bars rises to a new high (oscillator 100), then falls to a new low and turns up
        let two = [10., 11., 12., 13., 14., 15., 20., 19., 12., 9., 8., 9., 14.];
        let v: Vec<f64> = two.iter().flat_map(|&c| [c, c]).collect();
        let s = vix_imo_sig(&v, 3);
        assert!(s.contains(&1.0) && s.contains(&-1.0));
        assert!(s.iter().position(|&a| a > 0.0) < s.iter().position(|&a| a < 0.0));
        assert!(s.iter().step_by(2).all(|&a| a == 0.0)); // only on the second day of a pair
    }
    #[test]
    fn next_open_reverse_flips_on_the_opposite_signal_and_reenters_after_an_exit() {
        let c: Vec<f64> = (0..20).map(|i| 100.0 + i as f64).collect();
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        // long signal at t=2, short signal at t=5 (no exit signal): reverse at the open of bar 6; exit signal at t=9 with a long entry on the same bar: close and re-enter at the open of bar 10
        let entry = |t: usize| match t { 2 => 1.0, 5 => -1.0, 9 => 1.0, _ => 0.0 };
        let exit = |t: usize, _d: f64| if t == 9 { Some("exit") } else { None };
        let ts = next_open_reverse(&x, 0, 19, 0, entry, exit);
        let k: Vec<(f64, usize, usize)> = ts.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect();
        assert_eq!(k, vec![(1.0, 3, 6), (-1.0, 6, 10), (1.0, 10, 19)]);
        assert_eq!(ts[0].reason, "opposite signal (reversal)");
        // the old engine ignores the opposite signal while in a trade
        let old = next_open(&x, 0, 19, 0, entry, exit);
        assert_eq!(old.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>(), vec![(1.0, 3, 10)]); // and it does not re-enter on the exit bar
    }
    #[test]
    fn gold_dxy_helpers_and_home() {
        // LinearReg(x,3) of a straight line is the last value; of 1,3,2 the OLS line ends at 2.5 (slope .5, mean 2)
        assert!((linreg_end(&[1., 3., 5.], 3)[2] - 5.0).abs() < 1e-12 && (linreg_end(&[1., 3., 2.], 3)[2] - 2.5).abs() < 1e-12);
        // ALERT(x,4): the signal bar and the three after it (book p.180 'another three days')
        let x = [false, true, false, false, false, false];
        assert_eq!((0..6).map(|i| alert(&x, i, 4)).collect::<Vec<_>>(), [false, true, true, true, true, false]);
        assert!(home("mkits_gold_z_dxy", "GLD").is_none() && home("mkits_gold_z_dxy", "SPY").is_some() && home("mkits_dax_ma", "SPY").is_none());
        // without the partner series nothing runs (needs_data upstream); IM of a ramp is 100 at the top
        let dv: Vec<f64> = (0..20).map(|i| i as f64).collect();
        assert_eq!(imo(&dv, 5)[19], 100.0);
        // the ten XAU/silver gold cards: live, GLD only, all parameters present
        for d in GOLD_XAU_DEFS {
            assert!(catalogue().iter().any(|c| c.id == d.0 && matches!(c.status, Status::Live) && c.needs_series == d.4), "{}", d.0);
            assert!(home(d.0, "GLD").is_none() && home(d.0, "SPY").is_some() && params(d.0).is_some(), "{}", d.0);
        }
        let r = rows(&(0..30).map(|i| 100. + i as f64).collect::<Vec<_>>());
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(run("mkits_gold_lrs_dxy", &x, 0, 29, &Params::new()).map(|t| t.len()), Some(0));
    }
    #[test]
    fn congestion_index_crosses() { // p.158
        let c = [19., 21., 22., 0., -21., -25.];
        assert_eq!((0..6).map(|t| ci_sig(&c, t)).collect::<Vec<_>>(), [0., 1., 0., 0., -1., 0.]);
    }
    #[test]
    fn raw_level_turn_signals() { // #1045
        assert_eq!(turn_sig(&[10., 16., 14.], 2, 15., -15., false), 1.0);
        assert_eq!(turn_sig(&[-10., -16., -12.], 2, 15., -15., false), -1.0);
        assert_eq!(turn_sig(&[10., 14., 12.], 2, 15., -15., false), 0.0); // top below the level
        assert_eq!(turn_sig(&[25., 24., 22.], 2, 20., -20., true), 0.0); // p.156: still above +20
        assert_eq!(turn_sig(&[25., 22., 19.], 2, 20., -20., true), 1.0);
        for id in GOLD_DXY { assert!(raw_fig(id).is_none() || params(id).unwrap().iter().any(|d| d.key == "raw_turn" && d.def == 0.0), "{id}"); }
    }
    #[test]
    fn gold_dxy_cards_read_the_unadjusted_dollar_index() { // R4 #985
        let r = rows(&(0..1500).map(|i| 100. + 12. * (i as f64 / 23.).sin() + 4. * (i as f64 / 5.3).sin()).collect::<Vec<_>>());
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DX_RAW".into(), (0..1500).map(|i| 90. + 6. * (i as f64 / 31.).cos() + 2. * (i as f64 / 7.1).sin()).collect());
        let mut n = 0;
        for id in ["mkits_gold_rs_dxy", "mkits_gold_dis_dxy", "mkits_gold_lrs_dxy", "mkits_gold_z_dxy"] {
            assert!(catalogue().iter().any(|c| c.id == id && c.needs_series == ["DX_RAW"]), "{id}");
            n += run(id, &x, 0, 1499, &Params::new()).map_or(0, |t| t.len());
        }
        assert!(n > 0, "DX_RAW alone must be enough");
    }
    #[test]
    fn dax_disparity_reads_unadjusted_prices_and_fills_on_the_held_series() {
        let px: Vec<f64> = (0..600).map(|i| 5000. + 300. * (i as f64 / 9.).sin() + 90. * (i as f64 / 3.7).sin()).collect();
        let r = rows(&px);
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("FCE_RAW".into(), (0..600).map(|i| 4000. + 200. * (i as f64 / 11.).cos()).collect());
        assert!(dax_disparity(&x, 0, 599, 80, false).is_empty(), "no unadjusted bars, no signals");
        for (k, v) in [("RAW.Open", x.o.clone()), ("RAW.High", x.h.clone()), ("RAW.Low", x.l.clone()), ("RAW.Close", x.c.clone())] { x.extra.insert(k.into(), v); }
        let t = dax_disparity(&x, 0, 599, 5, false);
        assert!(!t.is_empty() && t.iter().all(|t| t.legs[0].px == x.o[t.legs[0].i] && (t.open || t.exit_i - t.legs[0].i <= 5)));
        assert!(t.iter().any(|t| t.reason == "time exit"));
    }
    #[test]
    fn dax_ma_reads_adjusted_prices_unless_asked() {
        let px: Vec<f64> = (0..600).map(|i| 5000. + 300. * (i as f64 / 29.).sin() + 90. * (i as f64 / 3.7).sin()).collect();
        let r = rows(&px);
        let go = |x: &Ctx, p: &Params| run("mkits_dax_ma", x, 0, 599, p).unwrap().iter().map(|t| (t.legs[0].i, t.exit_i, t.legs[0].px)).collect::<Vec<_>>();
        let plain = go(&Ctx::new(&r, &r, &[]), &Params::new());
        let mut x = Ctx::new(&r, &r, &[]);
        for (k, v) in [("RAW.Open", &x.o), ("RAW.High", &x.h), ("RAW.Low", &x.l), ("RAW.Close", &x.c)].map(|(k, v)| (k, v.iter().enumerate().map(|(i, p)| p + 250. * (i as f64 / 7.).sin()).collect::<Vec<_>>())) { x.extra.insert(k.into(), v); }
        assert!(!plain.is_empty() && go(&x, &Params::new()) == plain);
        let as_traded = go(&x, &Params::from([("basis".to_string(), 0.)]));
        assert!(as_traded != plain && as_traded.iter().all(|t| t.2 == x.o[t.0]), "signals move, fills stay on the held series");
    }
    #[test]
    fn catalogue_ids_unique_and_live_count() {
        let cat = catalogue();
        let mut ids: Vec<_> = cat.iter().map(|d| d.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), cat.len());
        assert_eq!(cat.iter().filter(|d| d.status == Status::Live).count(), 26);
        for d in &cat { assert!(family_of(d.id).is_some()); }
    }
}

// Instrument admission: Katsanos 2026-10-25 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/katsanos/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| (def.book=="mkits" && crate::books::mkits::reviewed(def.id)) || (def.book=="mkfve" && crate::books::mkfve::reviewed(def.id)),
    label: "Katsanos tested these rules on DAX futures, EUR/USD and one US stock (XM Satellite Radio); runs on indices, ETFs and other stocks are a declared application.",
    basis: "Intermarket Trading Strategies (Wiley 2008): DAX MA Crossover System (App. A.4, Table 13.2 p.210) and the Euro classic MA system (eq. 17.1-17.8 p.281-282, code p.355 without its CRB/TNX line); Detecting Breakouts (S&C April 2003) FVE divergence with linear-regression slopes (p.29, 36). Book markets: DAX futures, EUR/USD, XMSR stock. Index/ETF/stock runs are a declared application.",
};

// Lane K51 (decision #223): the Ch.16 relative-strength systems, fed with the engine's own S&P 500 close (EP4).
pub const ADMISSION_RS: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "mkits" && REVIEWED_RS.contains(&def.id),
    label: "Katsanos tested the relative-strength systems as portfolios of 42 futures/international indices (Test I) and 118 ETFs (Test II) against the S&P 500; single US indices, ETFs and stocks against the real S&P 500 close are a declared application, not the author's test. Indian instruments wait for a cross-market S&P 500 series (decision #223 (6)).",
    basis: "Intermarket Trading Strategies (Wiley 2008) Ch.16, MetaStock code App. A.7 p.342 (Test I) and p.345-346 (Test II, with the VFI of App. A.6 p.336); results Table 16.4 p.256. Second series = SPX close aligned by the engine (EP4, lane K51, decision #223); independent check authors/titles-1030/K51w/k51_ref.py.",
};

// Lane K1 (20 Nov 2026, R4 #339/#340/#343/#348): Katsanos's gold vs dollar systems on GLD only (home()).
pub const ADMISSION_GOLD_DXY: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "mkits" && GOLD_DXY.contains(&def.id),
    label: "Katsanos tested these systems on GLD (gold spot/10 before 18-Nov-2004), 1995-2007, against the DXY dollar index, the XAU gold share index and silver. They run on GLD, the book's own instrument; XAU is Norgate $XAU, and Norgate &DX and &SI futures are labelled stand-ins for the DXY cash index and the silver series (not held) - declared adaptations; other instruments are not published.",
    basis: "Intermarket Trading Strategies (Wiley 2008) Ch.11 Tables 11.1-11.3 pp.176-178 and Appendix A.2 MetaStock code pp.302-314 (read in full; table numbers checked on the page images); decisions #339, #340, #343, #348, #367; independent pandas reference authors/k1/ref_k1.py (DXY cards) and authors/catalog-1214/K2w/goldxau_ref.py (XAU/silver cards, pp.302-323, R4 #643).",
};
