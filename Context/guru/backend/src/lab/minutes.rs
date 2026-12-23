//! Intraday candles of a ticker (1-minute for indices, 5-minute for stocks), read only for the indicators that need them.
//! Files `<extra_data>/minutes/<TICKER>__MIN.bin` (the index or the share itself) and, for an index, `<TICKER>__FUT.bin`
//! (nearest futures contract, for volume); written by library/orderflow/minutes_store.py, whose docstring gives the layout.
use super::bars::Bars;
use super::resample::day_number;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candle { pub t: i32, pub o: f64, pub h: f64, pub l: f64, pub c: f64, pub v: f64 }
/// One session's candles in file prices; × `k` = the daily bar's own price basis (splits; futures → index level).
#[derive(Clone, Debug)]
pub struct Session { pub day: i64, pub k: f64, pub c: Vec<Candle> }
/// Sessions aligned to the daily bars.
#[derive(Clone, Debug)]
pub struct Minutes { pub step: i32, pub price: Vec<Option<Session>>, pub futures: Option<Vec<Option<Session>>> }
impl Minutes {
    /// The sessions that carry volume: an index has none of its own, so its nearest future's.
    pub fn volume(&self) -> &[Option<Session>] { self.futures.as_deref().unwrap_or(&self.price) }
}

pub fn decode(b: &[u8]) -> Option<(i32, Vec<(i64, Vec<Candle>)>)> {
    if b.get(..4)? != b"MIN1" { return None; }
    let step = *b.get(4)? as i32;
    let mut i = 5;
    let mut next = || -> Option<i64> {
        let (mut x, mut s) = (0i64, 0);
        loop {
            let y = *b.get(i)?;
            i += 1;
            x |= ((y & 127) as i64).checked_shl(s)?;
            if y < 128 { return Some(x); }
            s += 7;
            if s > 56 { return None; }
        }
    };
    let zz = |x: i64| (x >> 1) ^ -(x & 1);
    let (mut out, mut day, mut prev) = (Vec::new(), 0, 0);
    while let Some(d) = next() {
        day += d;
        let n = next()?;
        if !(1..=1440).contains(&n) || step < 1 { return None; }
        let (mut c, mut t) = (Vec::with_capacity(n as usize), 0);
        for _ in 0..n {
            t += next()? as i32 * step;
            let o = prev + zz(next()?);
            let cl = o + zz(next()?);
            let (h, l) = (o.max(cl) + next()?, o.min(cl) - next()?);
            c.push(Candle { t, o: o as f64 / 100., h: h as f64 / 100., l: l as f64 / 100., c: cl as f64 / 100., v: next()? as f64 });
            prev = cl;
        }
        out.push((day, c));
    }
    (i == b.len()).then_some((step, out))
}
fn load(kind: &str, ticker: &str) -> Option<(i32, Vec<(i64, Vec<Candle>)>)> {
    // `ami:<db>:<SYMBOL>` reads the symbol's one file, like fo::ticker_file
    let sym = ticker.rsplit(':').next().filter(|t| !t.is_empty() && !t.contains(['/', '\\']))?;
    let path = std::path::Path::new(crate::books::kets::EXTRA_DIR.get()?).join("minutes").join(format!("{}__{kind}.bin", sym.replace(' ', "_")));
    // shortcut: read and decoded on every call (about 10-30 ms, up to 10 MB), cache it if scans become slow
    let bytes = std::fs::read(&path).ok()?;
    let d = decode(&bytes);
    if d.is_none() { eprintln!("minutes: {} rejected", path.display()); }
    d
}
type Days = Vec<(i64, Vec<Candle>)>;
pub fn align(b: &Bars, step: i32, price: Days, futures: Option<Days>) -> Minutes {
    let on = |days: Days, fut: bool| -> Vec<Option<Session>> {
        let mut it = days.into_iter().peekable();
        (0..b.len()).map(|i| {
            let day = day_number(&b.date[i]);
            while it.peek().is_some_and(|x| x.0 < day) { it.next(); }
            if it.peek()?.0 != day { return None; }
            let c = it.next()?.1;
            let k = if fut {
                // the index closes at 15:30, its futures trade on
                b.close[i] / c.iter().rfind(|x| x.t + step <= 930).or(c.last())?.c
            } else {
                let (h, l) = c.iter().fold((f64::MIN, f64::MAX), |(h, l), x| (h.max(x.h), l.min(x.l)));
                let r = (b.high[i] + b.low[i]) / (h + l);
                if (r - 1.).abs() <= 0.01 { 1. } else { r }
            };
            (k.is_finite() && k > 0.).then_some(Session { day, k, c })
        }).collect()
    };
    Minutes { step, price: on(price, false), futures: futures.map(|f| on(f, true)) }
}
pub fn attach(b: &Bars) -> Result<Bars, String> {
    if b.minutes.is_some() { return Ok(b.clone()); }
    // `footprint_file` is set on daily ticker bars only
    if b.footprint_file.is_empty() { return Err("needs intraday data".into()); }
    let (step, price) = load("MIN", &b.fo_ticker).ok_or("needs intraday data")?;
    let mut out = b.clone();
    out.minutes = Some(std::sync::Arc::new(align(b, step, price, load("FUT", &b.fo_ticker).map(|f| f.1))));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    // written by minutes_store.encode([(1970-01-02, 555, 10, 11, 9, 10.5, 300), (1970-01-02, 556, 10.5, 10.5, 10, 10, 5), (1970-01-05, 555, 9.9, 10, 9.9, 10, 0)], 1)
    const FILE: &[u8] = &[77, 73, 78, 49, 1, 1, 2, 171, 4, 208, 15, 100, 50, 100, 172, 2, 1, 0, 99, 0, 0, 5, 3, 1, 171, 4, 19, 20, 0, 0, 0];
    #[test] fn decodes_the_builders_file_and_rejects_a_cut_one() {
        let (step, d) = decode(FILE).unwrap();
        assert_eq!((step, d.len(), d[0].0, d[1].0), (1, 2, 1, 4));
        assert_eq!(d[0].1, vec![Candle { t: 555, o: 10., h: 11., l: 9., c: 10.5, v: 300. }, Candle { t: 556, o: 10.5, h: 10.5, l: 10., c: 10., v: 5. }]);
        assert_eq!(d[1].1, vec![Candle { t: 555, o: 9.9, h: 10., l: 9.9, c: 10., v: 0. }]);
        assert!(decode(&FILE[..FILE.len() - 1]).is_none() && decode(b"MIN2").is_none() && decode(b"").is_none());
    }
}
