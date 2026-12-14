//! Connors Research, "Short Selling Stocks with ConnorsRSI" (Connors Research Trading Strategy Series, 2013; Connors, Alvarez, Radtke).
//! Book id `cshort`. Section 3 "Strategy Rules" (printed p.11-17: Setup rules 1-6, Entry rule 7 with Variable Limits, Exit rules 8a-8e) and the Appendix (ConnorsRSI). Lane K4 (catalogue-1214, D080777).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cshort";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests every US stock that meets the price, volume, volatility and trend rules (2001-2013). It runs here one stock at a time on the stocks the vault holds with volume; index series and ETFs are not the book's universe (stocks above $5 with 500,000 shares of volume).",
    basis: "Connors Research, Short Selling Stocks with ConnorsRSI (2013), Section 3 (Setup rules 1-6, Entry rule 7, Exit rules 8a-8e); independent check authors/catalog-1214/k4/cshort_ref.py.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book gives ranges (X = 75, 80, 85, 90 or 95; N = 7, 10 or 13; Y = 2, 4, 6, 8 or 10; variable limits on or off; one of five exits); the defaults are the book's worked Zillow trade (X = 90, N = 10, Y = 6, no variable limits, exit when ConnorsRSI closes below 30). (1) Indicators the book names but does not define: ConnorsRSI(3,2,100) as in the book's Appendix (Wilder RSI seeded with the simple average of the first n changes), HV(100) = sample standard deviation of the last 100 daily ln returns x sqrt(252) x 100, ADX(10) = Wilder DMI with 10-day Wilder smoothing of +DM, -DM and true range and of DX. (2) 'Average volume over the past 21 trading days' and the N-day high both include the Setup day. (3) The short limit order lives the day after the Setup only and fills at the limit, or at the open if the open is already above the limit (variable limits: 1.5 x Y when the Setup close is above the 200-day average). (4) The exit is tested on the closes after the entry bar and fills at that close; one trade at a time, a new Setup is looked for from the bar after the exit. The test table is not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "cshort_stock", name: "ConnorsRSI Short Stock: ConnorsRSI(3,2,100) above X, HV(100) and ADX(10) above 40, N-day high, short on a limit Y% above the close, cover on a ConnorsRSI or moving-average exit", group: "Section 3 · Strategy rules", session: 0, dir: "Short",
        status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"1. The stock's price closes above $5 per share. 2. The average volume over the past 21 trading days is greater than 500,000 shares.\" (p.11)",
            "E|\"3. The stock closes with a ConnorsRSI(3,2,100) value greater than X, where X is 75, 80, 85, 90 or 95. 4. The stock's 100 day Historical Volatility, or HV(100), is greater than 40. 5. The stock's 10 day Average Directional Index, or ADX(10), value is greater than 40. 6. Today's High is the highest high in the past N days, where N is 7, 10 or 13.\" (p.11)",
            "E|\"7. Submitting a limit order to short the stock at a price Y% above yesterday's close, where Y is 2, 4, 6, 8, or 10.\" Variable limits: \"a limit percentage that is 1.5 times the standard limit when the stock is above the MA(200)\" (p.11-12)",
            "X|\"8a. The stock closes with a ConnorsRSI value less than 20. 8b. ... less than 30. 8c. ... less than 40. 8d. The closing price of the stock is less than the 5 day moving average. 8e. The closing price of the stock is lower than the previous day's close (First Down Close).\" (p.11)"], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == "cshort_stock" { Some(("cshort_stock", "ConnorsRSI Short Stock", "Short Selling Stocks with ConnorsRSI")) } else { None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "cshort_stock" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("x", "Rule 3: ConnorsRSI above X (book 75, 80, 85, 90, 95)", 90., 75., 95., 5.), p("n", "Rule 6: highest high in N days (book 7, 10, 13)", 10., 7., 13., 3.),
        p("y", "Rule 7: limit Y % above the Setup close (book 2, 4, 6, 8, 10)", 6., 2., 10., 2.), p("var_limit", "Variable limits (1 = 1.5 x Y above the 200-day average, 0 = off)", 0., 0., 1., 1.),
        p("exit", "Exit: 1 = ConnorsRSI < 20, 2 = < 30, 3 = < 40, 4 = close under the 5-day average, 5 = first down close (book rules 8a-8e)", 2., 1., 5., 1.),
        p("min_price", "Rule 1: close above $ (book 5)", 5., 0., 50., 1.), p("min_vol", "Rule 2: 21-day average volume above (book 500,000)", 500000., 0., 2000000., 50000.),
        p("hv", "Rule 4: HV(100) above (book 40)", 40., 0., 100., 5.), p("adx", "Rule 5: ADX(10) above (book 40)", 40., 0., 60., 5.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "cshort_stock" || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (xl, n, y, var, ex) = (g("x", 90.), g("n", 10.).round().max(1.) as usize, g("y", 6.) / 100., g("var_limit", 0.) > 0.5, g("exit", 2.).round() as i32);
    let (pmin, vmin, hvm, adxm) = (g("min_price", 5.), g("min_vol", 500000.), g("hv", 40.), g("adx", 40.));
    let c = &x.c;
    let cr = super::csel::crsi(c);
    let vol: Vec<Option<f64>> = x.r.iter().map(|r| r.volume).collect();
    let mut out = Vec::new();
    let mut t = from.max(220);
    while t + 1 <= to {
        let ok_vol = vol[t - 20..=t].iter().all(|v| v.is_some()) && vol[t - 20..=t].iter().map(|v| v.unwrap()).sum::<f64>() / 21. > vmin;
        let hi_n = x.h[t + 1 - n..t].iter().all(|&h| x.h[t] > h);
        if !(ok_vol && c[t] > pmin && cr[t] > xl && x.hv100[t] > hvm && x.adx10[t] > adxm && hi_n) { t += 1; continue; }
        let i = t + 1;
        let lim = c[t] * (1. + if var && c[t] > x.ma200[t] { 1.5 * y } else { y });
        if x.h[i] < lim { t += 1; continue; }
        let px = x.o[i].max(lim);
        let mut tr = Trade { dir: -1., legs: vec![Leg { i, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "limit", signal_i: t, open: true, exits: vec![] };
        let mut j = i + 1;
        while j <= to {
            let hit = match ex { 1 => cr[j] < 20., 2 => cr[j] < 30., 3 => cr[j] < 40., 4 => c[j] < x.ma5[j], _ => c[j] < c[j - 1] };
            if hit { tr.exit_i = j; tr.exit_px = c[j]; tr.reason = match ex { 1 => "ConnorsRSI closed below 20", 2 => "ConnorsRSI closed below 30", 3 => "ConnorsRSI closed below 40", 4 => "closed under the 5-day average", _ => "first down close" }.into(); tr.signal_i = j; tr.open = false; break; }
            j += 1;
        }
        if tr.open { tr.signal_i = to; }
        let next = if tr.open { to + 1 } else { tr.exit_i + 1 };
        out.push(tr);
        t = next;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn exit_codes_are_the_five_book_rules() {
        let p = super::params("cshort_stock").unwrap();
        assert_eq!(p.iter().find(|d| d.key == "exit").unwrap().max, 5.);
        assert_eq!(p.iter().find(|d| d.key == "x").unwrap().def, 90.);
    }
}
