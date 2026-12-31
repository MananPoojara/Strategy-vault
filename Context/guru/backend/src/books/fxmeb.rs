//! James Dicks, "FOREX Made Easy: 6 Ways to Trade the Dollar" (McGraw-Hill 2004), chapter 9, Figure 9-9 "10- and 25-day exponential moving averages
//! for buy and sell signals with an 89-day moving average for long-term confirmation" (pdf pp.145-148); research share USB HDD 2/tRADING KNO-2/James Dicks - Forex Made Easy;
//! catalogue book D056183, audit report authors/catalog-1214/audit-reads/reports/D056183.md. Book id `fxmeb`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/fxmeb_ref.py. Daily FX rule run on the Norgate currency futures (back-adjusted), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["fxmeb_ema1025", "fxmeb_ma_openclose"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const OC_NOTE: &str = "Run on the currency futures. Unstated (counted 3): (1) the average length is not printed: 25 days, the length of the book's example chart (Figure 9-7); (2) the type is not printed: simple; (3) no fill is printed: next open (0 = the signal bar's close). The opposite signal reverses; a bar that opens on one side and closes on the other changes nothing. No performance figures are printed.";
const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The 89-day confirmation line is a simple average of the close (the book says only '89-day moving average'). (2) 'The cross occurs above the line' = the close of the cross bar is above the 89-day average (below it for a short); the exponential averages use a = 2/(n+1) seeded with the first close. (3) Fill = the close of the cross bar (the figure labels the signal at the cross; fill = 1 gives the next open). (4) The book says 'always use stops and limits' with no numbers: none are coded, the opposite 10/25 cross is the exit, as in the figure. A cross against the open trade closes it whether or not the 89-day line confirms a new one: a long closes at the next downward cross and a short is opened only when that cross is below the 89-day line (mirrored for shorts), so the card is flat between a cross and the next confirmed one.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fxmeb_ema1025", name: "Dicks 10/25 EMA crossover with an 89-day average as the trend filter: long only above and short only below it, closed at the opposite cross", group: "FOREX Made Easy (Fig. 9-9, 10/25 EMA with the 89-day line)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "fxmeb", rules: &[
            "F|\"Figure 9-9 shows how to use 10- and 25-day exponential moving averages for buy and sell signals with an 89-day moving average for long-term confirmation\" (pdf p.145)",
            "E|\"It is important to enter these trends at the cross only when the long-term moving average confirms the trend ... only entering a long trade (buy) when the cross occurs above the line and a short trade (sell) below the confirmation line.\" (p.145)",
            "X|Figure 9-9 labels 'CLOSE LONG SIGNAL' at the next downward 10/25 cross and 'CLOSE SHORT SIGNAL' at the next upward cross (pdf pp.147-148)"],
        notes: NOTE, claim: None },
    StrategyDef { id: "fxmeb_ma_openclose", name: "Dicks: a bar that opens and closes above its average buys, below it sells", group: "Moving averages (ch.8, pdf p.130)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "fxmeb", rules: &[
            "E|\"Generally speaking, a buy signal is generated when price opens and closes above its moving average ... a sell signal is generated when the price opens and closes below its moving average\" (pdf p.130)",
            "X|No exit is printed; vault reading: the opposite signal reverses"],
        notes: OC_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "fxmeb_ema1025" => Some(("fxmeb_ema1025", "Dicks 10/25 EMA cross with 89-day filter", "EMA 10/25, SMA 89")),
        "fxmeb_ma_openclose" => Some(("fxmeb_ma_openclose", "Dicks open and close beyond the average", "Bar opens and closes beyond SMA 25")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == "fxmeb_ma_openclose" { return Some(vec![p("len", "Simple average days (book example 25)", 25., 5., 250., 1.), p("fill", "0 = fill at the signal bar's close, 1 = next open", 1., 0., 1., 1.)]); }
    reviewed(id).then(|| vec![p("fast", "Fast EMA days (10)", 10., 2., 50., 1.), p("slow", "Slow EMA days (25)", 25., 5., 100., 1.), p("filter", "Confirmation average days (89)", 89., 20., 250., 1.),
        p("fill", "0 = fill at the cross bar's close, 1 = next open", 0., 0., 1., 1.),
        p("slope", "1 = confirm by the slow average moving the same way, instead of the 89-day line (p.141)", 0., 0., 1., 1.)])
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut o = Vec::with_capacity(v.len());
    for i in 0..v.len() { o.push(if i == 0 { v[0] } else { o[i - 1] + a * (v[i] - o[i - 1]) }); }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id == "fxmeb_ma_openclose" {
        let n = g("len").round().max(2.) as usize;
        let mut tgt = vec![0i8; x.c.len()];
        for t in n - 1..x.c.len() {
            let ma = x.c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
            // a price equal to the average signals neither way (float sums can differ from it in the last bit)
            let e = 1e-9 * ma.abs().max(1.);
            tgt[t] = if x.o[t] > ma + e && x.c[t] > ma + e { 1 } else if x.o[t] < ma - e && x.c[t] < ma - e { -1 } else if t > 0 { tgt[t - 1] } else { 0 };
        }
        return Some(target_trades(x, &tgt, from, to, g("fill") >= 0.5, "opposite signal"));
    }
    let slope = g("slope") >= 0.5;
    let (f, s, m, nxt) = (g("fast").round().max(2.) as usize, g("slow").round().max(3.) as usize, g("filter").round().max(2.) as usize, g("fill") >= 0.5);
    let (ef, es) = (ema(&x.c, f), ema(&x.c, s));
    let mut tgt = vec![0i8; x.c.len()];
    for t in 1..x.c.len() {
        tgt[t] = tgt[t - 1];
        if t + 1 < m.max(s) { continue; }
        let ma = x.c[t + 1 - m..=t].iter().sum::<f64>() / m as f64;
        let (up, down) = if slope { (es[t] > es[t - 1], es[t] < es[t - 1]) } else { (x.c[t] > ma, x.c[t] < ma) };
        if ef[t] > es[t] && ef[t - 1] <= es[t - 1] { tgt[t] = if up { 1 } else { 0 }; }
        else if ef[t] < es[t] && ef[t - 1] >= es[t - 1] { tgt[t] = if down { -1 } else { 0 }; }
    }
    Some(target_trades(x, &tgt, from, to, nxt, "opposite 10/25 cross"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_the_cross_only_on_the_confirmed_side() {
        let r: Vec<Row> = (0..1500).map(|i| { let f = i as f64; let c = 100. + 12. * (f / 40.).sin() + 3. * (f / 7.).cos() + 0.01 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fxmeb_ema1025", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        assert!(run("fxmeb_x", &x, 0, 5, &Params::new()).is_none());
        let o = run("fxmeb_ma_openclose", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(o.len() > 5 && o.windows(2).all(|w| w[0].dir == -w[1].dir));
        for z in &o { let i = z.legs[0].i - 1; let m = x.c[i - 24..=i].iter().sum::<f64>() / 25.; assert!(z.dir * (x.o[i] - m) > 0. && z.dir * (x.c[i] - m) > 0.); }
        let sl = run("fxmeb_ema1025", &x, 0, r.len() - 1, &Params::from([("slope".into(), 1.)])).unwrap();
        assert!(!sl.is_empty());
    }
}
