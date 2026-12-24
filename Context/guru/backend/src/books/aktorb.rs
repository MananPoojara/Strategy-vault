//! Joe Ross and Mark Cherlin, "Aktien-Trading" (German, 4 volumes; research share copy D001042), Band 1 "Elektronisches Day Trading", pdf p.96 (printed 104), rules 1-4, with the Weiss restatement (D056099 p.134):
//! "Regel 1: Falls der zweite 5-Minuten-Stab nach der Handelseroeffnung kein Innenstab ist, dann steigen Sie bei einem Ausbruch durch das Extrem (Hoch oder Tief) des zweiten 5-Minuten-Stabes ein. Regel 2: Falls der zweite 5-Minuten Stab ein Innenstab ist, dann steigen Sie bei einem Ausbruch durch das Extrem des ersten 5-Minuten-Stabes ein. Regel 3: Der Ausstieg erfolgt dann, wenn Sie in einer Serie von Staeben, die sich in die Richtung des Trades bewegen, zwei Umkehrstaebe sehen. [...] Regel 4: Der Ausstieg erfolgt dann, wenn Sie einen 'Durchbruchs'-Stab sehen."
//! Book id `aktorb`. Lane K5 (18 Dec 2026). 5-minute NIFTY 50 / NIFTYBANK futures bars (helper books::k4x) and SPY minutes, a labelled R4 #340 adaptation of a US single-stock rule. Independent reference authors/conv-1214/k5/aktorb/aktorb_ref.py.
use super::k4x::fut_bars;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "aktorb";
pub const ID: &str = "aktorb_orb5";

const NOTE: &str = "[Declared adaptation, R4 #340 (a US stock rule run on the NIFTY 50 and NIFTYBANK futures 5-minute bars and on SPY minutes, SPX cash minutes are not run, R4 #476); unverified; the futures are the unadjusted FUT1 series across contract rolls, labelled] The reference bar is the second 5-minute bar of the session, or the first when the second is an inside bar (high not above and low not below the first). Long when a later bar trades through the reference high (a buy stop at the high), short through the reference low; a bar that opens beyond the level does not trigger it (a gap past the entry price nullifies that side, p.54). Exit: the second reversal bar in the trade's direction (a bar that opens above its close in a long, below its close in a short; the two need not be consecutive) fills at the next bar's open; or a breakthrough bar (a long bar whose low is below the previous bar's low, a short bar whose high is above the previous bar's high) fills at the previous bar's low (high) or at the open when it opens through; else the close of the session's last bar. Printed: no entry on a gap (p.54) and the day trade is closed by the session's last bar (never held overnight, p.48). 4 unstated choices (R4 #339), each a labelled reading: (1) the reversal and breakthrough tests start on the bar after the entry bar; (2) the exit fills, the breakthrough at the previous bar's low (high) or the open when it opens through it, the second reversal bar at the next bar's open (the book p.215 shows that one); (3) a bar that breaks both levels is skipped for entry, one trade a day, the first trigger; (4) the second bar's inside-bar status is known only at its close, so the entry search starts on the third bar, also when the first bar is the reference (an equal high or low counts as inside). The book prints worked examples only, no statistics.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Ross / Cherlin opening breakout: break of the second (or, when it is an inside bar, the first) 5-minute bar, out on the second reversal bar or a breakthrough bar (5-minute NIFTY futures and SPY)", group: "Aktien-Trading · Band 1", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["F|\"Falls der zweite 5-Minuten-Stab nach der Handelseroeffnung kein Innenstab ist ... Ausbruch durch das Extrem des zweiten 5-Minuten-Stabes\" / \"... ein Innenstab ... des ersten 5-Minuten-Stabes\" (Band 1, pdf p.96)",
            "E|\"steigen Sie bei einem Ausbruch durch das Extrem (Hoch oder Tief) ein\"; entries only when price trades through the level, not on a gap (pp.54, 72)",
            "X|\"zwei Umkehrstaebe\" in a series of bars in the trade direction (not necessarily consecutive) or a \"Durchbruchs\"-Stab (a lower low than the previous bar in a rise); never held overnight (pp.48, 96, 215)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Ross opening breakout", "5-minute NIFTY futures / SPY")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("rev", "Exit on this many reversal bars (printed 2)", 2., 1., 4., 1.)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let nrev = p.get("rev").copied().filter(|v| v.is_finite() && *v >= 1.).unwrap_or(2.) as usize;
    let Some(fb) = fut_bars(x, from, to, 5) else { return Some(vec![]) };
    let n = fb.c.len();
    let mut out = vec![];
    let mut s = 0;
    while s < n {
        let mut e = s; while e + 1 < n && fb.day[e + 1] == fb.day[s] { e += 1; }
        let (a, z) = (s, e);
        s = e + 1;
        if z < a + 3 { continue; }
        let r = if fb.h[a + 1] <= fb.h[a] && fb.l[a + 1] >= fb.l[a] { a } else { a + 1 };
        let (up, dn) = (fb.h[r], fb.l[r]);
        // first bar after the reference that trades through a level without opening beyond it
        let Some((j, dir)) = (a + 2..=z).find_map(|k| {
            let (lu, ld) = (fb.h[k] >= up && fb.o[k] < up, fb.l[k] <= dn && fb.o[k] > dn);
            if lu == ld { None } else { Some((k, if lu { 1.0 } else { -1.0 })) }
        }) else { continue };
        let fill = if dir > 0.0 { up } else { dn };
        let (mut xp, mut why, mut cnt) = (fb.c[z], "end of day", 0usize);
        let (mut xk, mut xc) = (z, true);
        for k in j + 1..=z {
            if if dir > 0.0 { fb.l[k] < fb.l[k - 1] } else { fb.h[k] > fb.h[k - 1] } {
                let lv = if dir > 0.0 { fb.l[k - 1] } else { fb.h[k - 1] };
                xp = if dir > 0.0 { fb.o[k].min(lv) } else { fb.o[k].max(lv) }; why = "breakthrough bar"; (xk, xc) = (k, false); break;
            }
            if if dir > 0.0 { fb.o[k] > fb.c[k] } else { fb.o[k] < fb.c[k] } { cnt += 1; }
            if cnt >= nrev && k < z { xp = fb.o[k + 1]; why = "reversal bars"; (xk, xc) = (k + 1, false); break; }
            if cnt >= nrev { xp = fb.c[k]; why = "reversal bars"; xk = k; break; }
        }
        out.push(fb.emit(crate::intraday::day_trade(dir, fb.day[a], fill, fb.day[a], xp, why, "stop", false), j, false, xk, xc));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![2.0]);
        assert!(params("x").is_none());
    }
}
