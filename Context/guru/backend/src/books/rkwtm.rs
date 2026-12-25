//! Roy Kelly, "The Trading Method That Can Make You Rich" (roykelly.info, e-book). Book id `rkwtm`. Source: research share
//! "USB HDD 2/tRADING KNO-2/Roy Kelly - The Trading Method That Can Make You Rich (roykelly.info)/" (OCR text via booktext.py; PDF page = book page + 17).
//! The ABC pattern of ch.6-9 (book p.61-94): Turn Points are price swings filtered by a percentage (ch.7 p.68-72: a swing is confirmed when price
//! reverses by the filter from the extreme). Long: Turn Point A (3.5% filter), B (1.5% filter), then the retracement C stays above A;
//! "Entry Price = C + [(B-A)/4]" (p.77), stop "about two ticks below Turn Point C" (p.81), "Profit Target = (B - A) + C" (p.82).
//! Short: "Entry Price = C-[(A-B) / 4]" (p.89), stop two ticks above C (p.91), "Profit Target = C-(A-B)" (p.92).
use crate::books::lg3k::tr;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "rkwtm";
const LONG: &str = "rkwtm_long_abc";
const SHORT: &str = "rkwtm_short_abc";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules| StrategyDef { id, name, group: "Ch.8-9 ABC entry setups", session: 0, dir, status: Status::Live, needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, claim: None,
        notes: "Book: no results printed for the rule (chart examples only). Declared choices (4): (1) one tick = 0.01% of Turn Point C (a fraction of price, so the two ticks scale with the instrument; the book's tick is the market's own); (2) fills: the entry is a stop order, a gap through it fills at the open; a bar that opens at or beyond the target exits at that open before the stop is looked at (on the entry bar at the entry's own price); otherwise a gap beyond the stop fills at the open, and when the stop and the target both fall inside one bar the stop counts first; (3) after a stop or target a new Turn Point A is looked for from that bar (the ch.13 re-entry technique is not coded); (4) the page's further confirmations (trend line support at C, Fibonacci support, the alternative entry C + C x 0.025) are discretionary and not coded. No look-ahead: the filters are measured from the extremes of the bars before the day, and C is the extreme of the bars before the entry bar (R4 #373, not a choice)" };
    vec![
        d(LONG, "ABC long: entry C + (B-A)/4, stop 2 ticks below C, target C + (B-A)", "Long", &[
            "F|\"We found suspected Turn Point A with a 3.5% filter. From each high after suspected Turn Point A we measured with a one and one-half percent filter until we found suspected Turn Point B\" (p.78)",
            "F|\"Turn Point C needs to be greater than Turn Point A\": the retracement low C stays above A (p.76)",
            "E|\"Entry Price = C + [(B-A)/4]\" (p.77)",
            "X|\"place it about two ticks below Turn Point C\" (p.81); \"Profit Target = (B - A) + C\" (p.82)"]),
        d(SHORT, "ABC short: entry C - (A-B)/4, stop 2 ticks above C, target C - (A-B)", "Short", &[
            "F|The long setup mirrored: A a high (3.5% filter), B a low (1.5% filter), C stays below A (p.87-88)",
            "E|\"Entry Price = C-[(A-B) / 4]\" (p.89)",
            "X|stop \"two ticks above Turn Point C\" (p.91); \"Profit Target = C-(A-B)\" (p.92)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    matches!(id, LONG | SHORT).then_some(("rkwtm_abc", "ABC turn-point entry (Kelly)", "Percent-filter turn points"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    matches!(id, LONG | SHORT).then(|| vec![p("fa", "Turn Point A filter %", 3.5, 1., 10., 0.5), p("fb", "Turn Point B filter %", 1.5, 0.5, 5., 0.5), p("tick", "One tick, % of Turn Point C", 0.01, 0.0, 1., 0.005), p("ticks", "Stop ticks beyond C", 2., 0., 10., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !matches!(id, LONG | SHORT) || from > to || to >= x.c.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (fa, fb, gap) = (g("fa") / 100., g("fb") / 100., g("tick") / 100. * g("ticks")); // gap = fraction of C
    let s = if id == LONG { 1. } else { -1. };
    let fav = |i: usize| if s > 0. { x.h[i] } else { x.l[i] };  // the side the trade profits from
    let adv = |i: usize| if s > 0. { x.l[i] } else { x.h[i] };
    let adv_ext = |a: f64, b: f64| if s > 0. { a.min(b) } else { a.max(b) };
    let fav_ext = |a: f64, b: f64| if s > 0. { a.max(b) } else { a.min(b) };
    let mut out = vec![];
    // phase 0: seeking A; 1: seeking B; 2: waiting for C / the entry; 3: in the trade
    let (mut ph, mut ext, mut a_, mut b_, mut c_) = (0u8, f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    let (mut epx, mut ei, mut stop, mut tgt) = (0., 0usize, 0., 0.);
    for i in from..=to {
        match ph {
            0 => {
                if ext.is_finite() && s * (fav(i) - ext * (1. + s * fa)) >= 0. { a_ = ext; ext = fav(i); ph = 1; }
                else { ext = if ext.is_finite() { adv_ext(ext, adv(i)) } else { adv(i) }; }
            }
            1 => {
                if s * (adv(i) - a_) < 0. { ph = 0; ext = adv(i); }                       // a new adverse extreme beyond A: A is replaced
                else if s * (adv(i) - ext * (1. - s * fb)) <= 0. { b_ = ext; c_ = adv(i); ph = 2; }
                else { ext = fav_ext(ext, fav(i)); }
            }
            2 => {
                if s * (adv(i) - a_) < 0. { ph = 0; ext = adv(i); continue; }              // C would fall beyond A: no setup
                let e = c_ + (b_ - a_) / 4.;
                if s * (fav(i) - e) >= 0. {
                    epx = if s > 0. { x.o[i].max(e) } else { x.o[i].min(e) };
                    ei = i; stop = c_ - s * c_ * gap; tgt = c_ + (b_ - a_);
                    // R4 #903/#906: an open beyond the target resolves first (entry and target both fill at the open)
                    if s * (adv(i) - stop) <= 0. && s * (x.o[i] - tgt) < 0. { out.push(tr(s, i, epx, i, stop, "Stop (same bar as the entry)", "stop", false)); ph = 0; ext = adv(i); }
                    else if s * (fav(i) - tgt) >= 0. { let px = if s > 0. { epx.max(tgt) } else { epx.min(tgt) }; out.push(tr(s, i, epx, i, px, "Profit target (same bar as the entry)", "stop", false)); ph = 0; ext = adv(i); }
                    else { ph = 3; }
                } else { c_ = adv_ext(c_, adv(i)); }
            }
            _ => {
                let hit_stop = s * (adv(i) - stop) <= 0. && s * (x.o[i] - tgt) < 0.; // R4 #906: an open beyond the target exits there
                let hit_tgt = s * (fav(i) - tgt) >= 0.;
                if hit_stop { let px = if s > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }; out.push(tr(s, ei, epx, i, px, "Stop", "stop", false)); ph = 0; ext = adv(i); }
                else if hit_tgt { let px = if s > 0. { x.o[i].max(tgt) } else { x.o[i].min(tgt) }; out.push(tr(s, ei, epx, i, px, "Profit target", "stop", false)); ph = 0; ext = adv(i); }
            }
        }
    }
    if ph == 3 { out.push(tr(s, ei, epx, to, x.c[to], "open", "stop", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("{:04}-01-01", 2000 + i), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn long_abc_entry_stop_and_target() {
        // A low 100 (bar 0), rise >3.5% to B high 110 (bar 2), fall >1.5% to C low 105 (bar 4): entry 105 + (110-100)/4 = 107.5, target 115, stop 104.98
        let r = rows(&[(101., 102., 100., 101.), (102., 105., 101., 104.), (106., 110., 105., 109.), (108., 109., 107., 108.), (106., 107., 105., 106.),
            (106., 108., 106., 107.5), (108., 116., 107.8, 115.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(LONG, &x, 0, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (5, 107.5, 6, 115.));
    }
    #[test]
    fn open_beyond_target_beats_the_stop() {
        // entry bar: opens at 116 (above target 115) and falls to 104 (below stop 104.98): out at 116 (R4 #906)
        let base = [(101., 102., 100., 101.), (102., 105., 101., 104.), (106., 110., 105., 109.), (108., 109., 107., 108.), (106., 107., 105., 106.)];
        let mut v = base.to_vec();
        v.push((116., 117., 104., 105.));
        let r = rows(&v);
        let t = run(LONG, &Ctx::new(&r, &r, &[]), 0, 5, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_px, t[0].reason.as_str()), (116., 116., "Profit target (same bar as the entry)"));
        // a later bar: bought at 107.5, next bar opens at 118 and falls to 104: out at the open, not at the stop
        v.truncate(5);
        v.extend([(106., 108., 106., 107.5), (118., 119., 104., 105.)]);
        let r = rows(&v);
        let t = run(LONG, &Ctx::new(&r, &r, &[]), 0, 6, &Params::new()).unwrap();
        assert_eq!((t[0].exit_i, t[0].exit_px, t[0].reason.as_str()), (6, 118., "Profit target"));
    }
    #[test]
    fn open_beyond_target_exits_at_the_entry_fill() {
        // same setup, bar 5 opens at 116, above the target 115: bought and sold at 116 (R4 #903)
        let r = rows(&[(101., 102., 100., 101.), (102., 105., 101., 104.), (106., 110., 105., 109.), (108., 109., 107., 108.), (106., 107., 105., 106.),
            (116., 117., 115.5, 116.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(LONG, &x, 0, 5, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (116., 5, 116.));
        // mirrored for the short: A high 100, B low 90, C high 95, entry 92.5, target 85; the bar opens at 84
        let r = rows(&[(99., 100., 98., 99.), (98., 99., 95., 96.), (94., 95., 90., 91.), (92., 93., 91., 92.), (94., 95., 93., 94.),
            (84., 84.5, 83., 84.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(SHORT, &x, 0, 5, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (84., 5, 84.));
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "Roy Kelly shows the ABC turn-point entry on intraday index futures and stock charts without results; runs on indices, ETFs and stocks, US and India, are a declared application with the book's example filters (3.5% and 1.5%).",
    basis: "Roy Kelly, The Trading Method That Can Make You Rich, ch.7-9 (book p.68-94): percentage-filter turn points, entry C + (B-A)/4, stop two ticks beyond C, target (B-A) + C.",
};
