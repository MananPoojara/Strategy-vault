//! 'Instant Futures Profits' (Trade With Success, 2003; research share USB HDD 1/TradeStation Systems & Indicators/SP Instant Futures
//! Profit System for TS + Manual/IFP.pdf, system rules box p.36). Book id `ifp`. ES 30-minute bars: close vs day's open, CCI(14), ADX(15),
//! XMA(14) entry filters in the first 2.5 hours, CCI zero-cross exit, flat 15 minutes before the close; run here on real 1-minute bars
//! aggregated to 30 minutes. Lane K4 (27 Nov 2026, Q424). Independent pandas reference: authors/code-1123/ref/ifp_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ifp";
const ID: &str = "ifp_es30";

const NOTE: &str = "[Declared readings] Instant Futures Profits system (p.36, read in full: the entry filters are built up on pp.20-34 and the box on p.36 is the final system). 30-minute bars, price = the close of the current bar (printed: 'using the close of the current bar for price'), so every fill is the signal bar's close. Entries only in the first 2.5 hours: the first five 30-minute bars of the session (09:15-11:45 IST). Long: close > the day's open, CCI(14) > 0, ADX(15) < 25, close > XMA(14); short mirrored (close < open, CCI < 0, ADX < 25, close < XMA). Exit a long when CCI(14) < 0, a short when CCI(14) > 0 (the manual: an opposite-side signal reverses the position, p.33); all positions close at the close of the bar that ends 15 minutes before the session close (printed: 15 minutes before the close of the ES session; for NSE 15:30 that is the last candle ending by 15:15; in 2008-09, when candles start 09:55, it ends 14:55). Two numbered unstated choices (R4 #400): (1) CCI, ADX and XMA are read as the platform built-ins: CCI = (typical price - its 14-bar mean) / (0.015 x mean absolute deviation) with typical price (H+L+C)/3; ADX = Wilder DMI with 15-bar smoothing (first ADX = the mean of the first 15 DX, so the first signal is the 30th candle); XMA = exponential average with alpha 2/15 seeded with the first close; (2) the three indicators run as one continuous candle series through the window's days (the overnight gap is one bar step), as a continuous chart does. Declared adaptation (#340, not counted): the ES session 09:30-16:15 becomes the NSE session 09:15-15:30 IST on NIFTY 50 and NIFTYBANK 1-minute bars, 30-minute candles from the NSE session open; the rules print no price distances, so nothing else is scaled. The clock times of the 09:15 open hold since 18 Oct 2010. Before that NSE opened at 09:55 (to 31 Dec 2009) and at 09:00 (4 Jan to 15 Oct 2010), and the candles start at that open: the five entry candles are 09:55-12:25 and 09:00-11:30, and the flat candle ends 14:55 and 15:00.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Instant Futures Profits: 30-minute CCI / ADX / XMA trend filter, first 2.5 hours", group: "Trade With Success · Instant Futures Profits", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Time must be in the first 2.5 hours of the session ... Long trades: Price must be above the day's open, CCI(14) > 0, ADX(15) < 25, Price > XMA(14). Short trades: Price must be below the day's open, CCI(14) < 0, ADX(15) < 25, Price < XMA(14)\"  (p.36; ES, 30 minute bars, using the close of the current bar for price)",
            "E|\"ES, 30 minute bars, using the close of the current bar for price\"",
            "X|\"If CCI(14) < 0 Exit Long trade; If CCI(14) > 0 Exit Short trade; Exit all trades at close of stock market (15 mins. before close of ES session)\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("cci", "CCI length (printed 14)", 14., 5., 30., 1.), p("adx", "ADX length (printed 15)", 15., 5., 30., 1.),
              p("xma", "XMA length (printed 14)", 14., 5., 30., 1.), p("adxmax", "ADX must be below (printed 25)", 25., 10., 40., 1.)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("ifp_es30", "Instant Futures Profits", "30-minute CCI / ADX / XMA trend filter"))
}

const BAR: u16 = 30;
const WINDOW: usize = 5; // first 2.5 hours = five 30-minute candles
const FLAT: u16 = 15;     // flat at the last candle that ends at least 15 minutes before the session close (clock, R4 #662)

/// Index of the last held candle (`kk`: grid numbers from `m0`) that ends no later than `flat_by`.
fn last_candle(kk: &[u16], m0: u16, flat_by: u16) -> Option<usize> { kk.iter().rposition(|&q| m0 + BAR * (q + 1) <= flat_by) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nc, na, nx, amax) = (g("cci", 14.) as usize, g("adx", 15.) as usize, g("xma", 14.) as usize, g("adxmax", 25.));
    let alpha = 2. / (nx as f64 + 1.);
    let mut out = Vec::new();
    // continuous series state
    let (mut tp, mut ph, mut pl, mut pc): (Vec<f64>, f64, f64, f64) = (vec![], f64::NAN, f64::NAN, f64::NAN);
    let (mut xm, mut k) = (f64::NAN, 0usize);
    let (mut str_, mut sp, mut sm) = (0., 0., 0.);
    let (mut dxsum, mut adx, mut ndx) = (0., f64::NAN, 0usize);
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let (m0, day_open) = (crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date), first.o); // grid from the session open (R4 #662)
        // candles: (open, high, low, close)
        let mut cs: Vec<(f64, f64, f64, f64)> = vec![];
        let mut kk: Vec<u16> = vec![];
        let mut ends: Vec<u16> = vec![]; // last minute of each candle (R4 #725)
        for z in b.iter() {
            let q = z.m.saturating_sub(m0) / BAR;
            if kk.last() == Some(&q) { let c = cs.last_mut().unwrap(); c.1 = c.1.max(z.h); c.2 = c.2.min(z.l); c.3 = z.c; *ends.last_mut().unwrap() = z.m; } else { ends.push(z.m); kk.push(q); cs.push((z.o, z.h, z.l, z.c)); }
        }
        let flat_by = crate::intraday_ep::session_close(&x.r[j].ticker) - FLAT;
        let last = last_candle(&kk, m0, flat_by); // None: no such candle, no trade that day
        let mut pos: Option<(f64, f64, u16)> = None; // (dir, entry, entry minute)
        use crate::intraday_ep::Fill; // entry and exit are candle closes
        let push = |out: &mut Vec<Trade>, dir: f64, entry: f64, em: u16, xm: u16, xp: f64, why: &str| out.push(crate::intraday::filled(&x.r[j].ticker, Trade { dir, legs: vec![Leg { i: j, px: entry, w: 1.0 }], exit_i: j, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: j, open: false, exits: vec![] }, (em, Fill::Close), (xm, Fill::Close)));
        for (i, &(_, h, l, c)) in cs.iter().enumerate() {
            // indicators on this candle (the series continues across days even after the day's last tradable candle)
            tp.push((h + l + c) / 3.);
            let cci = if tp.len() >= nc {
                let w = &tp[tp.len() - nc..]; let mut s = 0.; for v in w { s += v; } let sma = s / nc as f64;
                let mut d = 0.; for v in w { d += (v - sma).abs(); } let md = d / nc as f64;
                Some(if md == 0. { 0. } else { (tp[tp.len() - 1] - sma) / (0.015 * md) })
            } else { None };
            xm = if xm.is_nan() { c } else { xm + alpha * (c - xm) };
            if !pc.is_nan() {
                let tr = (h - l).max((h - pc).abs()).max((l - pc).abs());
                let up = h - ph; let dn = pl - l;
                let pdm = if crate::connors::dm_gt(up, dn, h) && up > 0. { up } else { 0. }; let mdm = if crate::connors::dm_gt(dn, up, h) && dn > 0. { dn } else { 0. };
                k += 1;
                if k <= na { str_ += tr; sp += pdm; sm += mdm; } else { str_ = str_ - str_ / na as f64 + tr; sp = sp - sp / na as f64 + pdm; sm = sm - sm / na as f64 + mdm; }
                if k >= na {
                    let (pi, mi) = (100. * sp / str_, 100. * sm / str_);
                    let dx = if pi + mi == 0. { 0. } else { 100. * (pi - mi).abs() / (pi + mi) };
                    if ndx < na { dxsum += dx; ndx += 1; if ndx == na { adx = dxsum / na as f64; } } else { adx = (adx * (na as f64 - 1.) + dx) / na as f64; }
                }
            }
            ph = h; pl = l; pc = c;
            if last.map_or(true, |l| i > l) { continue; }
            if Some(i) == last { if let Some((d, en, em)) = pos.take() { push(&mut out, d, en, em, ends[i], c, "day end"); } continue; }
            let Some(cci) = cci else { continue };
            if let Some((d, en, em)) = pos { if (d > 0. && cci < 0.) || (d < 0. && cci > 0.) { push(&mut out, d, en, em, ends[i], c, "CCI exit"); pos = None; } }
            if pos.is_none() && (kk[i] as usize) < WINDOW && !adx.is_nan() && adx < amax {
                if c > day_open && cci > 0. && c > xm { pos = Some((1., c, ends[i])); } else if c < day_open && cci < 0. && c < xm { pos = Some((-1., c, ends[i])); }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::last_candle;
    #[test]
    fn flat_candle_ends_by_quarter_past_three() {
        let kk: Vec<u16> = (0..13).collect();
        let flat = 15 * 60 + 15;
        assert_eq!(last_candle(&kk, 595, flat), Some(9)); // 2009, 09:55 open: ends 14:55
        assert_eq!(last_candle(&kk, 540, flat), Some(11)); // 2010, 09:00 open: ends 15:00
        assert_eq!(last_candle(&kk, 559, flat), Some(10)); // late start 09:19: ends 14:49
        assert_eq!(last_candle(&kk, 555, flat), Some(11)); // 09:15: ends 15:15
        assert_eq!(last_candle(&[0], 17 * 60, flat), None);
    }
}
