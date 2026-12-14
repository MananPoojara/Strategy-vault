//! Scott Andrews, 'Understanding Gaps: Profiting from the Opening Gap' (research share Trading Knowledge I), baseline gap fade (printed pp.11-12, 17-18; PDF page = printed + 6):
//! fade every opening gap larger than a minimum size at the regular-session open, target the gap fill (the prior day's close), close out at the end of the day if the gap has not filled, no stop.
//! Book id `andgap`. Lane K1 (catalogue-1214, D043482). Independent reference authors/conv-1123/K1/cat1214/andgap_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "andgap";
const ID: &str = "andgap_fade";

const NOTE: &str = "[Declared adaptation (R4 #340) + 2 card-specific unstated choices] The book tests the fade of every opening gap of more than 1 point on the E-mini S&P 500 (1998-2008), 'targeting the gap fill (prior day close) and closing out at the end of the day if the gap has not filled', 'using no stop' (printed profit factor about 1.08; a fixed point stop of 5-7 points lifts it to about 1.15-1.17, Fig. 13). Gap = the regular-session open against the prior session close; a gap down is bought and a gap up is sold. Adaptation: the minimum gap of 1 point on an index near 1,000 is 0.1% of the prior close (parameter, default 0.1%), because the E-mini data and the book's points are not held; run on actual indices (NSE indices, SPX / NDX / DJI). Unstated: (1) entry at the open of the day; (2) with daily bars the gap fill is taken as filled when the day's high (gap down) or low (gap up) reaches the prior close, the fill at the prior close (a gap-fill limit order). The author's own 'Otis' gap-zone system and the per-zone stops and targets are not disclosed and are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Andrews opening-gap fade: fade gaps over 1 point, target the gap fill, otherwise exit at the close, no stop", group: "Andrews · Understanding Gaps", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|Fade every opening gap larger than 1 point at the regular-session open: buy a gap down, sell a gap up (pp.11-12, 17-18)",
            "X|\"targeting the gap fill (prior day close) and closing out at the end of the day if the gap has not filled\"; \"using no stop\" (p.17)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("andgap_fade", "Andrews gap fade", "fade the opening gap")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "gap", label: "Minimum gap, % of the prior close (1 point on ~1,000 = 0.1)", def: 0.1, min: 0., max: 3., step: 0.05 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let min = p.get("gap").copied().unwrap_or(0.1) / 100.;
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let (pc, o) = (x.c[i - 1], x.o[i]);
        if !(pc > 0.) || (o - pc).abs() <= min * pc { continue; }
        let dir = if o < pc { 1.0 } else { -1.0 };
        let filled = if dir > 0. { x.h[i] >= pc } else { x.l[i] <= pc };
        let (px, why) = if filled { (pc, "gap filled") } else { (x.c[i], "end of day") };
        out.push(mk(dir, i, o, "open", i, px, why, false, i));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn fades_a_gap_down_to_the_prior_close() {
        let mk_r = |d: &str, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        let r = vec![mk_r("2000-01-03", 100., 101., 99., 100.), mk_r("2000-01-04", 98., 100.5, 97., 99.), mk_r("2000-01-05", 99.0, 101., 98.5, 100.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 2, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].exit_px), (1.0, 100.0));
    }
}
