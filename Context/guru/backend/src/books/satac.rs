//! Stephen Satchell (ed.), "Advances in Portfolio Construction and Implementation" (Butterworth-Heinemann 2003), ch.8 Emmanuel
//! Acar, "Modelling directional hedge funds", s.8.6 "An empirical application to the currency markets" (book p.207, PDF p.225). Book id `satac`.
//! The AR(1) forecasting strategy: "an autoregressive model of length one. This trend-following strategy simply says buy the
//! currency after a monthly appreciation and sell it after a depreciation." Monthly stop-and-reverse, always in the market.
//! The second strategy of s.8.6 (FRB, forward-rate bias: buy if the forthcoming monthly carry is positive, sell if negative) is one
//! card per currency, with the carry's sign taken from the two interest rates (R4 #346 files).
use crate::books::lg3k::tr;
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "satac";
const ID: &str = "satac_fx_ar1";
/// (id, name, foreign rate series)
const FRB: [(&str, &str, &[&str]); 2] = [
    ("satac_fx_frb_jpy", "Currency forward rate bias, $/Yen: hold the side with the positive carry", &["FX3M_USD_release", "FX3M_JPY_release"]),
    ("satac_fx_frb_eur", "Currency forward rate bias, $/Euro: hold the side with the positive carry", &["FX3M_USD_release", "FX3M_EUR_release"]),
];
const FRB_NOTE: &str = "Month end: if the foreign interest rate is above the US rate (positive carry) buy the currency, if below sell it; held to the next month end. Choices the book does not state: (1) the sign of the forthcoming carry is read from the previous month's average rates, known on the decision day; (2) the rates are the US Treasury bill and the Japanese overnight call rate (Bank of Japan) or 3-month Euribor (ECB, from 1994); (3) Norgate back-adjusted futures stand in for spot plus carry (R4 #340); (4) read: the position is taken at the month-end close and held to the next month-end close. The same-month, same-direction trades of the Singal forward-rate-bias card (vsbrw_forward_bias) on Yen and Euro FX futures are among this card's trades. Book: monthly, May 1987 to July 2002; its pairs are the dollar priced in yen or euro (the positions here are the same, seen from the other side); it prints the mean of the carry itself (Mean(F) 0.264% $/Yen, 0.025% $/Euro) and its correlation with the next month's return (0.191, 0.128), not the strategy's return.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![StrategyDef { id: ID, name: "Currency AR(1): buy after a monthly appreciation, sell after a depreciation", group: "Ch.8 Acar · s.8.6 currency markets",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|\"buy the currency after a monthly appreciation and sell it after a depreciation\" (p.207, AR1)",
            "F|Read: the month's change = this month-end close over the previous month-end close; the position is taken at the month-end close and held to the next month-end close (a one-month forecast), then re-decided",
            "X|Read: the position reverses at each month-end close (always in the market); a month with exactly no change makes no new signal and the position is closed flat for that month"],
        notes: "Book: $/Euro and $/Yen, monthly, end May 1987 to end July 2002 (Tables 8.3-8.4: AR(1) Corr(F,X) 0.139 $/Euro and 0.019 $/Yen; FRB 0.128 and 0.191); Table 8.4's AR(1) Mean(F) and Stdev(F) ($/Euro mean 0.073%, $/Yen 0.151%) equal Mean(X) and Stdev(X) of Table 8.3, so F there is the lagged-return forecast, not a strategy return, and no return is compared; declared adaptation (R4 #340): the Norgate back-adjusted Euro FX and Japanese Yen futures stand in for the spot-plus-carry series, from 1999 (euro) and 1972 (yen).",
        claim: None }];
    for (id, name, series) in FRB {
        v.push(StrategyDef { id, name, needs_series: series,
            rules: &["E|\"buy the currency pair if the forthcoming monthly carry is positive and sell it if this is negative\" (p.207, FRB)",
                "X|Held from one month-end close to the next, then re-decided"],
            notes: FRB_NOTE,
            claim: crate::connors::claim("", "", "Mean carry 0.264% a month $/Yen, 0.025% $/Euro; correlation with next month 0.191 / 0.128", "", "p.207, Table 8.4"), ..v[0].clone() });
    }
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if FRB.iter().any(|f| f.0 == id) { return Some(("satac_frb", "Currency forward rate bias (Acar)", "Monthly · always in the market")); }
    (id == ID).then_some(("satac_ar1", "Currency AR(1) (Acar)", "Monthly · always in the market"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "satac_fx_frb_jpy").then(|| vec![ParamDef { key: "carry_trade", label: "1 = yen-funded carry trade: only the long-dollar side, held 3 months (Benning p.209)", def: 0., min: 0., max: 1., step: 1. }])
}

/// Indices of the last bar of each calendar month (a bar whose next bar is in another month; the final bar only if `last`).
pub(crate) fn month_ends(x: &Ctx, to: usize) -> Vec<usize> {
    let ym = |i: usize| &x.r[i].date[..7];
    (0..=to).filter(|&i| i == to || ym(i) != ym(i + 1)).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let frb = FRB.iter().find(|f| f.0 == id);
    if (id != ID && frb.is_none()) || from > to || to >= x.c.len() { return None; }
    let rates = match frb.map(|f| (x.series(f.2[0]), x.series(f.2[1]))) {
        Some((Some(usd), Some(other))) => Some((usd, other)),
        Some(_) => return Some(vec![]), // no rate loaded, no trades
        None => None,
    };
    let me = month_ends(x, to);
    let mut out = vec![];
    let carry = id == "satac_fx_frb_jpy" && p.get("carry_trade").is_some_and(|v| *v >= 0.5);
    let mut free = 0; // first month-end index at which the carry trade may be entered again
    // the final bar is a month end only when the next bar (not loaded) is in another month: it is treated as the open mark instead
    let full: Vec<usize> = me.iter().copied().filter(|&i| i < to || x.r.get(to + 1).is_some_and(|n| n.date[..7] != x.r[to].date[..7])).collect();
    for w in 0..full.len() {
        let m = full[w];
        if m < from || w < free { continue; }
        let v = match &rates {
            Some((usd, other)) => other[m] - usd[m],
            None => match w.checked_sub(1).and_then(|k| full.get(k)) { Some(&p) => x.c[m] - x.c[p], None => continue },
        };
        let d = if v > 0. { 1. } else if v < 0. { -1. } else { continue };
        // long the dollar = short the yen future; taken only while the yen rate is below the dollar rate
        if carry && d > 0. { continue; }
        let hold = if carry { 3 } else { 1 };
        free = w + hold;
        match full.get(w + hold) {
            Some(&n) if n <= to => out.push(tr(d, m, x.c[m], n, x.c[n], "Next month-end close (reversal point)", "close", false)),
            _ => out.push(tr(d, m, x.c[m], to, x.c[to], "open", "close", true)),
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn month_end_signal_and_hold() {
        let d = ["2000-01-30", "2000-01-31", "2000-02-15", "2000-02-29", "2000-03-15", "2000-03-31", "2000-04-14", "2000-04-28"];
        let c = [100., 101., 99., 98., 99., 100., 100., 103.];
        let r: Vec<Row> = d.iter().zip(c).map(|(d, c)| Row { ticker: "T".into(), date: d.to_string(), open: c, high: c, low: c, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 7, &Params::new()).unwrap();
        // Jan end 101 (first month end, no prior); Feb end 98 < 101 -> short to Mar end (100); Mar end 100 > 98 -> long, still open at the last bar
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (-1., 3, 5));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].exit_i, t[1].open), (1., 5, 7, true)); // the last loaded bar is not a known month end
        // forward rate bias: long while the foreign rate is above the dollar's, short while below
        let mut y = Ctx::new(&r, &r, &[]);
        y.extra.insert("FX3M_USD_release".into(), vec![5.0; 8]);
        y.extra.insert("FX3M_JPY_release".into(), vec![6.0, 6.0, 6.0, 4.0, 4.0, 6.0, 6.0, 6.0]);
        let t = run("satac_fx_frb_jpy", &y, 0, 7, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|t| t.dir).collect::<Vec<_>>(), vec![1., -1., 1.]);
        // carry option: only the short-yen side (second month end), held three months, so still open at the last bar
        let t = run("satac_fx_frb_jpy", &y, 0, 7, &Params::from([("carry_trade".to_string(), 1.)])).unwrap();
        assert_eq!(t.iter().map(|t| (t.dir, t.legs[0].i, t.open)).collect::<Vec<_>>(), vec![(-1., 3, true)]);
    }
}
