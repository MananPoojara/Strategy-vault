//! Lane K4 (17 Dec 2026, D056793; lead audit result 04:26): Il Metodo Torreggiani (Migliorino, borsari.it, Italian), Appendix A "il mio hops" (pdf pp.45-46, book pp.96-99). Book id `mtorr`.
//! HELD: seven counted labelled choices (R4 #339, #486b); the code and the independent reference (authors/catalog-1214/k4/mtorr_ref.py) are kept, no result is published and the card is not
//! admitted to the minute routing.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};
use crate::intraday_ep6::{bar_segs, ts_high_first, Seg};

pub const BOOK: &str = "mtorr";
const ID: &str = "mtorr_hops";

const NOTE: &str = "[HELD: 7 counted labelled choices (R4 #339, #486b) + declared adaptation (R4 #340)] The book prints (Appendix A, pp.96-99, the 'mio hops'): the market opens at 23000 (or directly at 23200); 'il Fib30 deve salire di almeno 200 punti rispetto all'apertura, e poi ridiscenderne al di sotto per almeno 100 o 200 punti. Quando il mercato decide di riprendere la risalita ... ti metti in posizione di acquisto a 35-40 punti sopra il massimo, cioe' a 23235-23240 punti. Mettendo uno stop-loss di soli 100 punti'; objective 80/100 points; chart note 'entro 5 minuti dovete avere concluso ... altrimenti uscite'; the sell version is the mirror (35-40 points below the low, stop 100); 'in qualunque momento della giornata'. Counted choices: (1) the entry offset is 40 of the printed 35-40 points; (2) the target is 100 of the printed 80/100; (3) the pullback is 100 of the printed 100 or 200 points; (4) the five minutes run from the entry minute: the trade is closed at the close of the fifth one-minute bar counted from (and including) the entry bar; (5) the pullback is measured from the running extreme since the open and the entry level is frozen once it is made; (6) one trade a day (the book says to try again another day, 'riprovare un altro giorno'; counted under R4 #486b); a position still open at the last minute is closed there (the five-minute exit makes this rare, not counted); (7) price-relative scaling (R4 #380/#457, counted): the book's Fib30 points become price x (session open / 23000), the level of the book's own example, so 200 points are 0.87 percent of the open. Adaptation (R4 #340): the Fib30 index future is not held; SPY minute bars stand in. A minute is walked open -> (extreme nearer the open, ties the high) -> other extreme -> close; a gap from the previous close to the open is one jump (orders fill at the open). The book prints no result table (the author says only that the hops can earn 500 euro a day, p.45). Price only, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Torreggiani hops: 200-point excursion from the open, 100-point pullback, stop order 40 points beyond the extreme, 100-point stop, 100-point target, 5-minute limit", group: "Torreggiani · hops",
        session: 0, dir: "Both", status: Status::NotTestable("Withheld (R4 #339 / #486b): seven counted labelled choices (the 35-40 offset, the 80/100 target, the 100/200 pullback, the start of the five-minute clock, the pullback measurement, one trade a day, the price scaling of the book's Fib30 points); the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the index must rise at least 200 points from the open and then fall back below its high by 100 or 200 points (the mirror for sells) (Appendix A, p.96-97)",
            "E|buy stop \"35-40 punti sopra il massimo\"; the sell version 35-40 points below the low (pp.96-99)",
            "X|\"stop-loss di soli 100 punti\"; objective 80/100 points; \"entro 5 minuti dovete avere concluso ... altrimenti uscite\" (pp.96-99)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Torreggiani hops", "Torreggiani")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("exc", "Excursion from the open in Fib30 points (printed 200)", 200., 100., 400., 50.), pd("pb", "Pullback in points (printed 100 or 200)", 100., 50., 200., 50.),
        pd("off", "Entry offset beyond the extreme (printed 35-40)", 40., 20., 60., 5.), pd("stop", "Stop in points (printed 100)", 100., 50., 200., 10.),
        pd("tgt", "Target in points (printed 80 or 100)", 100., 50., 200., 10.), pd("mins", "Minutes to close the trade (printed 5)", 5., 1., 30., 1.)])
}

/// Run on the vault's 1-minute file; from the signal day `from` to `to`.
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (exc, pb, off, stop, tgt) = (g("exc"), g("pb"), g("off"), g("stop"), g("tgt"));
    let mins = g("mins").round() as usize;
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open).copied().collect();
        if day.is_empty() { continue; }
        let o0 = day[0].o;
        let u = o0 / 23000.0;
        let (exc, pb, off, stop, tgt) = (exc * u, pb * u, off * u, stop * u, tgt * u);
        let (mut mx, mut mn) = (o0, o0);
        let (mut arm_up, mut arm_dn, mut done) = (false, false, false);
        // pos: direction, entry price, stop, target
        let mut pos: Option<(f64, f64, f64, f64)> = None;
        let mut entered = 0usize;
        let mut ek = 0usize;
        let mut prev = o0;
        for (k, z) in day.iter().enumerate() {
            let hf = ts_high_first(z.o, z.h, z.l);
            let mut segs = vec![];
            if z.o != prev { segs.push(Seg { a: prev, b: z.o, gap: true }); }
            segs.extend(bar_segs(z.o, z.h, z.l, z.c, hf));
            for sg in segs {
                let mut a = sg.a;
                let b = sg.b;
                loop {
                    if a == b { break; }
                    let seg = Seg { a, b, gap: sg.gap };
                    let up = b > a;
                    // kinds: 0 stop, 1 target, 2 buy entry, 3 sell entry, 4 up-side pullback made, 5 down-side pullback made
                    let mut cand: Vec<(f64, u8)> = vec![];
                    if let Some((_, _, st, tg)) = pos { cand.push((st, 0)); cand.push((tg, 1)); }
                    if pos.is_none() && !done {
                        if up && arm_up { cand.push((mx + off, 2)); }
                        if !up && arm_dn { cand.push((mn - off, 3)); }
                        if !up && !arm_up && mx - o0 >= exc { cand.push((mx - pb, 4)); }
                        if up && !arm_dn && o0 - mn >= exc { cand.push((mn + pb, 5)); }
                    }
                    let mut best: Option<(f64, u8)> = None;
                    for &(lv, kd) in &cand {
                        if !seg.inside(lv) { continue; }
                        if best.map_or(true, |(bl, _)| (lv - a).abs() < (bl - a).abs()) { best = Some((lv, kd)); }
                    }
                    let Some((lv, kd)) = best else { break };
                    let px = if sg.gap && kd <= 3 { b } else { lv };
                    match kd {
                        0 | 1 => { let (d, ep, _, _) = pos.take().unwrap(); out.push(day_trade(d, entered, ep, i, px, if kd == 0 { "stop" } else { "target" }, "close", false)); }
                        2 => { pos = Some((1.0, px, px - stop, px + tgt)); done = true; entered = i; ek = k; }
                        3 => { pos = Some((-1.0, px, px + stop, px - tgt)); done = true; entered = i; ek = k; }
                        4 => { arm_up = true; }
                        _ => { arm_dn = true; }
                    }
                    a = sg.restart(lv);
                }
                if !arm_up { mx = mx.max(b); }
                if !arm_dn { mn = mn.min(b); }
            }
            prev = z.c;
            if pos.is_some() && k + 1 >= ek + mins {
                let (d, ep, _, _) = pos.take().unwrap();
                out.push(day_trade(d, entered, ep, i, z.c, "time", "close", false));
            }
        }
        if let Some((d, ep, _, _)) = pos.take() { out.push(day_trade(d, entered, ep, i, day[day.len() - 1].c, "square-off", "close", false)); }
    }
    Some(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    /// One SPY day (2020-01-08) whose minutes are (open, high, low, close), one per minute from 09:30, plus one earlier row.
    fn ctx(bars: &[(f64, f64, f64, f64)]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str, h: f64, l: f64| Row { ticker: "SPY".into(), date: d.into(), open: l, high: h, low: l, close: l, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07", 104.0, 102.0),
            mk(day, bars.iter().map(|b| b.1).fold(f64::MIN, f64::max), bars.iter().map(|b| b.2).fold(f64::MAX, f64::min))].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("mtorr{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    type B = (f64, f64, f64, f64);
    fn flat(p: f64) -> B { (p, p, p, p) }
    fn mv(a: f64, b: f64) -> B { (a, a.max(b), a.min(b), b) }
    /// Open 230 (u = 0.01): the excursion needs 2.0, the pullback 1.0, the offset 0.4, stop and target 1.0.
    #[test]
    fn the_card_is_held_and_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::NotTestable(_)));
        let (x, _r) = ctx(&[flat(230.0)]);
        assert!(run("other", &x, 0, 1, &Params::new()).is_none());
    }
    #[test]
    fn a_two_point_rise_a_one_point_pullback_and_a_break_of_the_high_plus_the_offset_buys_and_hits_the_target() {
        // 230 -> 232.0 (excursion 2.0 = 200 points), back to 230.9 (pullback > 1.0), up to the stop order 232.4, on to the target 233.4
        let (x, _r) = ctx(&[flat(230.0), mv(230.0, 232.0), mv(232.0, 230.9), mv(230.9, 232.4), mv(232.4, 233.5)]);
        let t = run(ID, &x, 1, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].dir == 1.0 && (t[0].legs[0].px - 232.4).abs() < 1e-9 && (t[0].exit_px - 233.4).abs() < 1e-9 && t[0].reason == "target", "{t:?}");
    }
    #[test]
    fn a_small_excursion_gives_no_trade_and_the_five_minute_limit_closes_the_trade() {
        let (x, _r) = ctx(&[flat(230.0), mv(230.0, 231.0), mv(231.0, 230.0), mv(230.0, 232.0), mv(232.0, 233.0)]);
        assert!(run(ID, &x, 1, 1, &Params::new()).unwrap().is_empty());
        // entry at 232.4 in minute 3, then flat: closed at the close of the fifth bar counted from the entry bar
        let mut v = vec![flat(230.0), mv(230.0, 232.0), mv(232.0, 230.9), mv(230.9, 232.4)];
        for _ in 0..6 { v.push(flat(232.4)); }
        let t = run(ID, &x_of(&v), 1, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].reason == "time" && (t[0].exit_px - 232.4).abs() < 1e-9, "{t:?}");
    }
    fn x_of(v: &[B]) -> Ctx<'static> { ctx(v).0 }
    #[test]
    fn the_mirror_sells_below_the_low_and_stops_out() {
        // 230 -> 228.0, bounce to 229.1, down to the sell stop 227.6, then back up through the stop 228.6
        let (x, _r) = ctx(&[flat(230.0), mv(230.0, 228.0), mv(228.0, 229.1), mv(229.1, 227.6), mv(227.6, 229.0)]);
        let t = run(ID, &x, 1, 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].dir == -1.0 && (t[0].legs[0].px - 227.6).abs() < 1e-9 && (t[0].exit_px - 228.6).abs() < 1e-9 && t[0].reason == "stop", "{t:?}");
    }
    /// K4_MTORR_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_mtorr_dump -- --ignored; then authors/catalog-1214/k4/cmp_mtorr.py.
    #[test]
    #[ignore]
    fn k4_mtorr_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_MTORR_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [(ID, ""), (ID, "pb=200"), (ID, "off=35"), (ID, "tgt=80")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
