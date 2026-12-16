//! Lane K4 (17 Dec 2026, D055207; lead order 01:13): Larry Pesavento, "Artificial Intelligence: New Era of Technical Analysis" (Traders Library 1995), the Volatility Stop &
//! Reverse entry (pdf 32 = book p.50; 5-minute bars, 7-bar range, multiplier 2.5; diary trades pdf 90, 125, 132). Book id `pesai`. HELD: five counted labelled choices (R4 #339);
//! the code and the independent reference (authors/catalog-1214/k4/pesai_ref.py) are kept, no result is published and the card is not admitted to the minute routing.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, Bar1};

pub const BOOK: &str = "pesai";
const ID: &str = "pesai_vol_stop_reverse";

const NOTE: &str = "[HELD: 5 counted labelled choices (R4 #339, #403)] The book prints (pdf 32, book p.50): 'The Volatility Stop calculates the volatility by using the average range of the price bar ... Range = (Range x (N - 1) + High - Low) / N; Short = Lowest Close + Range x C; Long = Highest Close - Range x C ... The reverse stop also acts to quantify risk as it relates to volatility. The constants should be kept between 2.5 and 4.0'; chart: 'December S&P 500 Volatility Stop & Reverse Entry - 5 minute - 7 Bar Range - 2.5 Multiplier'. The author gates the entry with his proprietary Tomahawk neural-net forecast ('When the neural network is predicting a strong move, the Volatility Stop triggers you into the market') and says the system 'is not mechanical'; the gate cannot be reproduced and is dropped (counted as a choice). Labelled choices: (1) a breach is a 5-minute close beyond the stop and the position reverses at that close; (2) both stops use the extreme close since the position opened (the formula), not the highest high of the text; (3) the range is seeded with the first bar's high-low; (4) flat at the start of each session until the first close beyond lowest close + C x Range (long) or highest close - C x Range (short), and flat at the session's last bar (the day-trading rule); (5) the neural-net gate is dropped. SPY / NIFTY minutes stand for the S&P futures. No result is published.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pesavento Volatility Stop & Reverse: 5-minute bars, 7-bar range, multiplier 2.5, stop and reverse on a close beyond the stop", group: "Pesavento Artificial Intelligence · volatility stop",
        session: 0, dir: "Both", status: Status::NotTestable("Withheld (R4 #339 / #403): five counted labelled choices, the author's neural-net gate cannot be reproduced and is dropped; the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|Range = (Range x (N - 1) + High - Low) / N; Short stop = Lowest Close + Range x C; Long stop = Highest Close - Range x C; 5-minute bars, N = 7, C = 2.5 (pdf 32)",
            "E|\"It is an excellent entry technique\": the reverse stop is the entry (stop and reverse, pdf 32, 102)",
            "X|exit at the opposite volatility stop; day trades are out on the close (pdf 80, 148)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Pesavento volatility stop and reverse", "Artificial Intelligence")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("n", "Range length N (printed 7)", 7., 2., 30., 1.), pd("c", "Multiplier C (printed 2.5; 2.5-4.0)", 2.5, 1., 5., 0.5)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if x.minutes.is_none() { return Some(vec![]); }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, c) = (g("n").round() as f64, g("c"));
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let open = crate::intraday::session_open(&x.r[i].ticker, &x.r[i].date);
        let day: Vec<Bar1> = m.iter().filter(|z| z.m >= open).copied().collect();
        if day.is_empty() { continue; }
        // 5-minute bars: bucket k = minutes [open + 5k, open + 5k + 5)
        let mut bars: Vec<(f64, f64, f64)> = vec![]; // high, low, close
        let mut last_k = u16::MAX;
        for z in &day {
            let k = (z.m - open) / 5;
            if k != last_k { bars.push((z.h, z.l, z.c)); last_k = k; } else { let b = bars.last_mut().unwrap(); b.0 = b.0.max(z.h); b.1 = b.1.min(z.l); b.2 = z.c; }
        }
        let mut range = bars[0].0 - bars[0].1;
        let (mut lo_c, mut hi_c) = (bars[0].2, bars[0].2);
        let mut pos: Option<(f64, f64)> = None; // direction, entry price
        let mut sess = |pos: &mut Option<(f64, f64)>, px: f64, why: &str, open_flag: bool, out: &mut Vec<Trade>| { if let Some((d, ep)) = pos.take() { out.push(day_trade(d, i, ep, i, px, why, "close", open_flag)); } };
        for k in 1..bars.len() {
            let (h, l, cl) = bars[k];
            range = (range * (n - 1.0) + h - l) / n;
            match pos {
                None => {
                    lo_c = lo_c.min(cl); hi_c = hi_c.max(cl);
                    if cl >= lo_c + c * range { pos = Some((1.0, cl)); lo_c = cl; hi_c = cl; }
                    else if cl <= hi_c - c * range { pos = Some((-1.0, cl)); lo_c = cl; hi_c = cl; }
                }
                Some((d, _)) => {
                    lo_c = lo_c.min(cl); hi_c = hi_c.max(cl);
                    if d > 0.0 && cl <= hi_c - c * range { sess(&mut pos, cl, "stop-and-reverse", false, &mut out); pos = Some((-1.0, cl)); lo_c = cl; hi_c = cl; }
                    else if d < 0.0 && cl >= lo_c + c * range { sess(&mut pos, cl, "stop-and-reverse", false, &mut out); pos = Some((1.0, cl)); lo_c = cl; hi_c = cl; }
                }
            }
        }
        sess(&mut pos, bars[bars.len() - 1].2, "square-off", false, &mut out);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;

    /// One SPY day (2020-01-08) whose minutes are given (open, high, low, close), one per minute from 09:30, plus one earlier row.
    fn ctx(bars: &[(f64, f64, f64, f64)]) -> (Ctx<'static>, &'static [Row]) {
        let mk = |d: &str, h: f64, l: f64| Row { ticker: "SPY".into(), date: d.into(), open: l, high: h, low: l, close: l, volume: None };
        let day = "2020-01-08";
        let rows: &'static [Row] = Box::leak(vec![mk("2020-01-07", 104.0, 102.0),
            mk(day, bars.iter().map(|b| b.1).fold(f64::MIN, f64::max), bars.iter().map(|b| b.2).fold(f64::MAX, f64::min))].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("pesai{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        for (k, b) in bars.iter().enumerate() { let m = 570 + k; body.push_str(&format!("{day},{:02}:{:02},{},{},{},{}\n", m / 60, m % 60, b.0, b.1, b.2, b.3)); }
        let start = "Date,Time,Open,High,Low,Close\n".len();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{start},{}\n", body.len() - start)).unwrap();
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        (x, rows)
    }
    fn is(z: &Trade, d: f64, ep: f64, xp: f64, why: &str) { assert!(z.dir == d && (z.legs[0].px - ep).abs() < 1e-9 && (z.exit_px - xp).abs() < 1e-9 && z.reason == why, "{z:?}"); }
    type B = (f64, f64, f64, f64);
    #[test]
    fn the_card_is_held_and_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::NotTestable(_)));
        let (x, _r) = ctx(&[(100.0, 101.0, 99.0, 100.0); 20]);
        assert!(run("other", &x, 0, 1, &Params::new()).is_none());
    }
    /// N = 2, C = 1, every bar spans 2 points (range 2): closes 100, 100, 103 (103 >= lowest close 100 + 2: long), 104, 101 (101 <= highest close 104 - 2: reverse to short at 101), 101 (square-off).
    #[test]
    fn long_then_reverse_then_square_off() {
        let v: Vec<B> = [100.0, 100.0, 103.0, 104.0, 101.0, 101.0].iter().flat_map(|&p| vec![(p, p + 1.0, p - 1.0, p); 5]).collect();
        let (x, _r) = ctx(&v);
        let t = run(ID, &x, 0, 1, &Params::from([("n".to_string(), 2.0), ("c".to_string(), 1.0)])).unwrap();
        assert_eq!(t.len(), 2, "{t:?}");
        is(&t[0], 1.0, 103.0, 101.0, "stop-and-reverse");
        is(&t[1], -1.0, 101.0, 101.0, "square-off");
    }

    /// K4_PES_OUT=<csv> VAULT_US=.. VAULT_IDX=.. VAULT_M1_DIR=.. cargo test --release k4_pesai_dump -- --ignored; then authors/catalog-1214/k4/cmp_pesai.py.
    #[test]
    #[ignore]
    fn k4_pesai_dump() {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("K4_PES_OUT").unwrap()).unwrap());
        for (file, t) in [("VAULT_US", "SPY"), ("VAULT_IDX", "NIFTY 50")] {
            let rows = crate::load_csv(&std::env::var(file).unwrap()).unwrap().remove(t).unwrap();
            let mut x = Ctx::new(&rows, &rows, &[]);
            x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(&std::env::var("VAULT_M1_DIR").unwrap(), t).unwrap())));
            let from = rows.partition_point(|r| r.date.as_str() < x.minutes.unwrap().first());
            for (id, kv) in [(ID, ""), (ID, "c=4")] {
                let mut p = Params::new();
                if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
                for z in run(id, &x, from, rows.len() - 1, &p).unwrap() {
                    writeln!(f, "{id}{}{kv},{t},{},{},{},{},{},\"{}\",{}", if kv.is_empty() { "" } else { "|" }, z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason, z.open).unwrap();
                }
            }
        }
    }
}
