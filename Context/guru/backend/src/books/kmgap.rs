//! Lane K1 (17 Dec 2026, D012954): Chris Kacher and Gil Morales, "In the Trading Cockpit with the O'Neil Disciples" (Wiley 2013), Introduction, buyable gap-ups (printed pp.xxi-xxiv) and the
//! Seven-Week Rule (printed pp.xxv-xxvi). Book id `kmitc`. Daily stock bars with volume. A gap-up whose size is at least 0.75 times the 40-day average true range, on volume at least 1.5 times the
//! 50-day average volume, is bought; the sell guide is the gap-up day's intraday low less 2-3 percent of porosity, and the Seven-Week Rule exit of the sister card kmtldpp_sevenweek (K3).
//! HELD (five counted unstated readings, listed in the note): the code is kept, no result is published. The pocket-pivot buy point of the same book is coded by kmtld.rs; kmitc_seven_week is linked to it.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kmitc";
const ID: &str = "kmitc_buyable_gap_up";

const NOTE: &str = "[Counted unstated choices, 5: HELD, over the limit of four (R4 #404, #495)] (1) The gap is measured from the previous close to the open (the book gives no measure; the 0.75 x 40-day average true range of the sessions before the gap day is the printed test the authors \"previously used\", in practice they \"eyeball\" it). (2) The signal is judged at the gap day's close (the volume is not known earlier) and bought at the next open, though the book allows buying on the gap day itself; the 50-day average volume is that of the 50 sessions before the gap day. (3) Porosity: the sell stop is the gap day's intraday low less 2.5 percent, the middle of the printed 2-3 percent of the Introduction (\"plus 2-3 percent more on the downside\", p.xxiii); the book's later exercises call \"the normal 1-2 percent porosity beyond the low of the gap-up day\", so the percentage is a counted reading between two printed figures. (4) The Seven-Week Rule reading of kmtldpp_sevenweek: the 10-day average is the guide once the close has held above it for 35 sessions in a row since entry, otherwise the 50-day average (the book says \"tendency\", no count); a violation is as printed (first close below the guide sets the trigger at that day's low, a later trade through it sells; a close back above cancels). (5) The context filter (\"leading stock\", a gap from a constructive base or a coherent uptrend, p.xxii-xxiii) is chart judgement and is not applied; every stock with the volume and size signature qualifies. Long only, one position per stock.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Buyable gap-up (0.75 x ATR40, 1.5 x volume), sell guide gap-day low less porosity, Seven-Week Rule", group: "Morales & Kacher · In the Trading Cockpit", session: 0,
        dir: "Long", status: Status::NotTestable("held (R4 #404, #495): five counted unstated choices, over the limit of four: the gap measure, the close-judged next-open entry, the 2.5 percent porosity, the 35-session Seven-Week reading, and the omitted leading-stock context filter; no result is published"),
        needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"while we have previously used a calculation that required the gap-up to be at least 0.75 times the 40-day average true range ... in practice it is enough to be able to 'eyeball' a gap-up move\"; volume \"at least 1.5 times, or 150 percent of the 50-day moving average of daily trading volume\" (printed p.xxii)",
            "X|\"the intraday low of the gap-up day\" is the selling guide, \"the intraday low plus 2-3 percent more on the downside\" as a sell-stop; one \"could buy the stock on the gap-up day or the day after\" (printed pp.xxiii-xxiv)",
            "X|Seven-Week Rule and moving-average violations (printed pp.xxv-xxvi), as coded in kmtldpp_sevenweek"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("kmitc", "In the Trading Cockpit with the O'Neil Disciples", "buyable gap-up, Seven-Week Rule")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "atr_mult", label: "Gap size, multiple of the 40-day average true range (printed 0.75)", def: 0.75, min: 0.25, max: 2., step: 0.25 },
        ParamDef { key: "vol_mult", label: "Gap-day volume, multiple of the 50-day average (printed 1.5)", def: 1.5, min: 1., max: 3., step: 0.25 },
        ParamDef { key: "por", label: "Porosity below the gap-day low, percent (printed 2-3) [labelled]", def: 2.5, min: 0., max: 5., step: 0.5 },
        ParamDef { key: "weeks", label: "Sessions the 10-day line must hold to be the guide (printed seven weeks = 35)", def: 35., min: 10., max: 60., step: 5. },
    ])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { out[i] = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (am, vm, por, hold) = (g("atr_mult", 0.75), g("vol_mult", 1.5), g("por", 2.5) / 100., g("weeks", 35.).max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let (a10, a50) = (sma(c, 10), sma(c, 50));
    let tr: Vec<f64> = (0..n).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let atr = sma(&tr, 40);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let av = sma(&vol, 50);
    let mut out: Vec<Trade> = Vec::new();
    // open position: entry bar, entry px, gap-day low stop, violation trigger (NaN none), closes in a row above the 10-day line
    let mut pos: Option<(usize, f64, f64, f64, usize)> = None;
    let mut pend: Option<f64> = None;
    let close_at = |out: &mut Vec<Trade>, e: usize, px: f64, t: usize, fill: f64, why: &str| {
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: "open", signal_i: e, open: false, exits: vec![] });
    };
    for t in 1..=to {
        if let Some((e, px, stop, trig, _)) = pos {
            if t > e {
                // the stop and the violation trigger can both fill on a bar: the higher level is reached first when falling
                let lv = if trig.is_finite() { stop.max(trig) } else { stop };
                if l[t] <= lv {
                    let fill = if o[t] <= lv { o[t] } else { lv };
                    close_at(&mut out, e, px, t, fill, if lv == stop { "stop below the gap-up day low" } else { "violation of the guide average" });
                    pos = None;
                }
            }
        }
        if pos.is_none() { if let Some(s) = pend { if t > from { pos = Some((t, o[t], s, f64::NAN, 0)); } } }
        pend = None;
        if let Some((e, px, stop, trig, run)) = pos {
            let guide = if run >= hold { a10[t] } else { a50[t] };
            let run2 = if a10[t].is_finite() && c[t] > a10[t] { run + 1 } else { 0 };
            let mut trig2 = trig;
            if guide.is_finite() { if c[t] < guide { if trig.is_nan() { trig2 = l[t]; } } else { trig2 = f64::NAN; } }
            pos = Some((e, px, stop, trig2, run2));
        } else if t >= from && t >= 51 && atr[t - 1].is_finite() && av[t - 1].is_finite() && vol[t].is_finite()
            && o[t] - c[t - 1] >= am * atr[t - 1] && vol[t] >= vm * av[t - 1] {
            pend = Some(l[t] * (1. - por));
        }
    }
    if let Some((e, px, _, _, _)) = pos { out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "open", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kmgap_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
