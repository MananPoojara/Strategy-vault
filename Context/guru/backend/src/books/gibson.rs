//! Roger C. Gibson, Asset Allocation, 4th ed. (catalogue D053956): Pu Shen's earnings-yield minus
//! Treasury-bill rule (PDF pp.100-101, R4 #624 group S 3). Lane K1. Reference: authors/conv-1123/shen/ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gibs";
pub const ID: &str = "gibson_shen_spread";
const WARMUP: usize = 192; // month-ends, 1954-1969

const NOTE: &str = "UNVERIFIED: the book's figures (1970-2000: 72 of 372 months with a low spread, stocks returning -0.4 percent a month in them against 1.5 in the other 300, total returns) are not reproduced: ours has 97 low months of 371 on S&P 500 Index (Norgate $SPX), price only, and cash earns nothing. Norgate $SPX decisions start January 1970 and the file ends 4 September 2020; SPX (from 1983) starts January 1999. A position already under way when the window opens is not entered late: on SPX, window from 2014, the first trade is entered on 1 November 2023. Unstated choices: (1) the 10th percentile is taken over every month-end spread from January 1954 (first Treasury bill figure) or the start of the ticker file up to that day, never later ones, and no decision is made until 192 month-ends exist (1954-1969, the years before the book's sample); (2) earnings are the S&P 500's 12-month earnings (Robert Shiller's series), a quarter's figure used from three months after its end; (3) the bill yield is the last published 3-month daily figure; (4) the check is at the month's last close. On Norgate $SPX the open equals the close before 1962 and mostly repeats the previous close to about 2005, so there a next-open fill is in effect the signal close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Shen: out of stocks when the earnings yield minus the T-bill yield is in its lowest tenth", group: "Gibson · Shen earnings-yield spread", dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &["SHIL_EPS4Q", "BOU_TB3M", "DGS10"], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"sells stocks when the spread between the S&P 500 earnings/price ratio and the yield on the three-month Treasury bill falls below the 10th percentile value for the spread\" (PDF p.100): long at a month-end close when the spread is not that low",
            "X|The same sentence: to cash at a month-end close when the spread is below its 10th percentile",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Shen earnings-yield spread", "valuation level")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "ten_year", label: "Yield compared with earnings/price: 0 = 3-month T-bill (book), 1 = 10-year Treasury", def: 0., min: 0., max: 1., step: 1. }])
}

/// Position after each bar: decided on month-end bars only, held in between.
fn targets(spread: &[f64], month_end: &[bool], warmup: usize) -> Vec<i8> {
    let (mut hist, mut state) = (Vec::<f64>::new(), 0i8);
    spread.iter().zip(month_end).map(|(&s, &end)| {
        if end && s.is_finite() {
            hist.push(s);
            if hist.len() > warmup {
                let below = hist.iter().filter(|&&h| h < s).count();
                state = i8::from(below * 10 >= hist.len());
            }
        }
        state
    }).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let (Some(eps), Some(bill)) = (x.series("SHIL_EPS4Q"), x.series(if p.get("ten_year").is_some_and(|v| *v >= 0.5) { "DGS10" } else { "BOU_TB3M" })) else { return Some(vec![]) };
    let spread: Vec<f64> = (0..x.c.len()).map(|i| 100.0 * eps[i] / x.c[i] - bill[i]).collect();
    let month_end: Vec<bool> = (0..x.r.len()).map(|i| x.r.get(i + 1).is_some_and(|n| n.date[..7] != x.r[i].date[..7])).collect();
    let tgt = targets(&spread, &month_end, WARMUP);
    Some(crate::books::rbtie::target_trades(x, &tgt, from, to, false, "earnings-yield spread in its lowest tenth"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn leaves_below_the_tenth_percentile_on_month_ends_only() {
        let mut s: Vec<f64> = (0..10).map(|i| 10.0 + i as f64).collect();
        s.extend([1.0, 0.5, 30.0]);
        let mut end = vec![true; 13];
        end[11] = false;
        // 1.0 is the lowest of 11 (none below: out); 0.5 is mid-month (ignored); 30.0 buys back.
        assert_eq!(super::targets(&s, &end, 3)[8..], [1, 1, 0, 0, 1]);
    }
}
