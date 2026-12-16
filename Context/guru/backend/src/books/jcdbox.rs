//! Jimmy S. Cox, 'Nicolas Darvas Trading Secrets Home Study Course' (research share Trading Knowledge I/Jim Cox - Nicolas Darvas Trading Secrets.../Darvas-Manuscript.pdf, 62 pp, PDF page = printed):
//! the Classic Darvas box, pp.32-33 and 37-48: a 12-month high, three lower highs set the top, a low followed by three higher lows sets the bottom,
//! buy on the first trade above the top, stop at the bottom of the last valid box, raised when a new box forms.
//! Book id `jcdbox`. Lane K1 (catalogue-1214, D044558). Independent reference authors/conv-1123/K1/cat1214/jcdbox_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::dgdwb::new_highs;
use super::rbtie::mk;

pub const BOOK: &str = "jcdbox";
const ID: &str = "jcdbox_classic";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pp.32, 37-48): 'a trader will watch a stock for a new high during a given period, generally either six months or a year' (Classic: a rolling 12-month high); three lower highs 'over the next three days' set the top and 'if there is a price equal to or higher than the initial price used to set the top of the box, then the trader simply starts over'; after the top, 'a low price that is followed by three higher lows' (equal or lower low restarts) 'within four consecutive days'; 'the stock is to be purchased as soon as the stock trades above the top of the Darvas box'; the stop is 'the bottom of the first Darvas box', 'lifted' to the bottom of each newer valid box; a trade below the bottom of the box ends the trade (Classic: any trade, not the close); the high that broke out of the top starts the next box. Not applied: Modern Darvas (close signals, next-open fills, one bar as lower high and higher low: its readings are not fixed by the text, the live Guppy card dgdwb_modern is the near twin), Breakout Darvas (trend-line break), buying more on a second breakout, the Dow 'market mood' filter and the stock-selection advice (earnings, volume). Choices: (1) equal highs and lows: the text says both 'equal or higher restarts' (pp.32, 43) and 'equal highs are to be ignored' (p.45); read as printed twice (restart on a high equal to or above the top, a low equal to or below the candidate low), p.45 not applied; (2) a gap through the level fills at the open (buy at the larger of the open and the top, stop at the smaller of the open and the bottom); (3) a bar that both breaks the top and the stop level is read as stopped out (no entry when flat); (4) after a stop-out or a discarded box the next box starts from the next 12-month high. One position, no pyramiding, no costs. UNVERIFIED: the book prints no result.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Classic Darvas box (12-month high, buy the break of the box top, trailing stop at the box bottom)", group: "Cox · Nicolas Darvas Trading Secrets", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|A new high for the rolling 12 months starts the box; three lower highs set the top; a low followed by three higher lows sets the bottom; an equal or higher high (equal or lower low) starts over (pp.32, 37-38, 43)",
            "E|\"The stock is to be purchased as soon as the stock trades above the top of the Darvas box\" (p.44)",
            "X|Stop at the bottom of the last valid Darvas box, lifted when a new box forms; any trade below it sells (pp.33, 39-40, 45)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("jcdbox_classic", "Classic Darvas box", "box breakout, trailing box stop")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("months", "New-high period (calendar months, printed 12)", 12., 3., 24., 3.), p("lower_highs", "Lower highs that set the top (printed 3)", 3., 2., 5., 1.), p("higher_lows", "Higher lows that set the bottom (printed 3)", 3., 2., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round() as i64;
    let (months, nlh, nhl) = (g("months", 12.) as i32, g("lower_highs", 3.), g("higher_lows", 3.));
    let nh = new_highs(x, months);
    let mut top: Option<(f64, i64)> = None; // top candidate and the lower highs counted
    let mut ctop: Option<f64> = None; // confirmed top, bottom search running
    let mut low: Option<(f64, i64)> = None; // bottom candidate and the higher lows counted
    let mut bx: Option<(f64, f64)> = None; // complete box (top, bottom), usable from the next bar
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, stop
    let mut out = Vec::new();
    for i in 0..=to {
        let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
        let mut broke = false;
        if let Some((e, ep, stop)) = pos {
            if i > e && l < stop {
                out.push(mk(1., e, ep, "stop", i, o.min(stop), "trade below the box bottom", false, i));
                pos = None; top = None; ctop = None; low = None; bx = None;
            }
        }
        if let Some((t, b)) = bx {
            if pos.is_none() && l < b { bx = None; }
            else if h > t {
                broke = true;
                if pos.is_none() && i >= from { pos = Some((i, o.max(t), b)); }
            }
        }
        if broke { top = Some((h, 0)); ctop = None; low = None; bx = None; }
        else if bx.is_none() {
            if let Some(t) = ctop {
                if h > t { top = Some((h, 0)); ctop = None; low = None; }
                else {
                    let (lo, k) = match low { None => (l, 0), Some((lo, k)) => if l <= lo { (l, 0) } else { (lo, k + 1) } };
                    if k >= nhl {
                        bx = Some((t, lo)); ctop = None; low = None;
                        if let Some((_, _, s)) = pos.as_mut() { *s = s.max(lo); }
                    } else { low = Some((lo, k)); }
                }
            } else if let Some((t, n)) = top {
                if h >= t { top = Some((h, 0)); }
                else if n + 1 >= nlh { ctop = Some(t); top = None; low = None; }
                else { top = Some((t, n + 1)); }
            } else if nh[i] { top = Some((h, 0)); }
        }
    }
    if let Some((e, ep, _)) = pos { out.push(mk(1., e, ep, "stop", to, x.c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(d: String, h: f64, l: f64) -> Row { Row { ticker: "T".into(), date: d, open: (h + l) / 2., high: h, low: l, close: (h + l) / 2., volume: None } }
    #[test]
    fn box_breakout_and_stop() {
        let mut r: Vec<Row> = (0..300).map(|i| row(format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), 10., 9.)).collect();
        let seq = [(20., 18.), (19., 16.), (19.5, 15.), (18., 16.), (18.5, 15.5), (19., 16.5), (19.2, 17.), (19.4, 17.5), (21., 19.), (22., 20.), (21., 14.)];
        for (k, &(h, l)) in seq.iter().enumerate() { r.push(row(format!("2001-{:02}-{:02}", 1 + k / 28, 1 + k % 28), h, l)); }
        let x = Ctx::new(&r, &r, &[]);
        let ts = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!((ts[0].legs[0].px, ts[0].exit_px), (20., 15.5));
    }
}
