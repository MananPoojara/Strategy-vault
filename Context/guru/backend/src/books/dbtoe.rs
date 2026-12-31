//! Guido J. Deboeck (ed.), Trading on the Edge: Neural, Genetic, and Fuzzy Systems (1994), catalogue D056795, pdf pp.13-14,
//! ruling R4 #1236. Book id `dbtoe`. Lane K4. The chapter prints these rules as examples of what it criticises.
//! Signals at the close, orders fill at the next open, stop and reverse.
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rrsim::{g, highest, lowest, o, pd, run_ts, sdef, A, P};

pub const BOOK: &str = "dbtoe";
pub const REVIEWED: &[&str] = &["dbtoe_composite", "dbtoe_nday_fade", "dbtoe_stoch_zone"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const GROUP: &str = "Trading on the Edge: simple rules";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, rules, notes| sdef(BOOK, id, name, GROUP, "Long/Short", Status::Live, rules, notes);
    vec![
        d("dbtoe_composite", "10/40 averages with a rising 5-day average, stop and reverse",
            &["E|Rule 2 (pdf p.13): long if the 10-day average is at or above the 40-day one and the 5-day average is above yesterday's, else short", "X|The opposite signal closes and reverses; no stop is printed"],
            "The book prints this rule as an example of what it criticises; no result is shown. Unstated (1): \"else short\" includes the days when only one of the two tests holds. Next-open fills."),
        d("dbtoe_nday_fade", "New 20-day low buys, new 20-day high sells",
            &["E|Rule 9 (pdf p.14): long if the low is the lowest low of n days, short if it is the highest (the page prints L there; read as the high)", "X|The opposite signal closes and reverses; no stop is printed"],
            "The book prints this rule as an example of what it criticises; no result is shown. Unstated (3): n = 20; the short side reads the high; a position stays until the opposite signal. A day making both does nothing. Next-open fills."),
        d("dbtoe_stoch_zone", "Stochastic %K and %D both beyond 10 / 90",
            &["E|Rule 6 (pdf p.14): long if %K and %D are below 0.1 and %D is at or above %K; short if both are above 0.9 and %D is at or below %K (the page calls the levels examples)", "X|The opposite signal closes and reverses; no stop is printed"],
            "The book prints this rule as an example of what it criticises; no result is shown. Unstated (3): 14-day stochastic; %D = 3-day simple average of %K; a position stays until the opposite signal. Next-open fills."),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let v = match id { "dbtoe_composite" => "Average composite", "dbtoe_nday_fade" => "N-day fade", "dbtoe_stoch_zone" => "Stochastic zone", _ => return None };
    Some(("dbtoe_rules", "Trading on the Edge simple rules", v))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    Some(match id {
        "dbtoe_composite" => vec![pd("short", "Short average", 10., 2., 60., 1.), pd("long", "Long average", 40., 5., 250., 1.), pd("mid", "Rising average", 5., 2., 60., 1.)],
        "dbtoe_nday_fade" => vec![pd("n", "Days (not printed)", 20., 2., 250., 1.)],
        "dbtoe_stoch_zone" => vec![pd("n", "Stochastic days (not printed)", 14., 2., 100., 1.), pd("zone", "Lower level; upper = 100 - it", 10., 1., 49., 1.)],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let len = x.c.len();
    let want: Vec<i8> = match id {
        "dbtoe_composite" => {
            let (s, l, m) = (sma(&x.c, g(p, "short", 10.) as usize), sma(&x.c, g(p, "long", 40.) as usize), sma(&x.c, g(p, "mid", 5.) as usize));
            (0..len).map(|i| if i == 0 || !(s[i].is_finite() && l[i].is_finite() && m[i - 1].is_finite()) { 0 }
                else if s[i] >= l[i] && m[i] > m[i - 1] { 1 } else { -1 }).collect()
        }
        "dbtoe_nday_fade" => {
            let n = g(p, "n", 20.) as usize;
            (0..len).map(|i| (x.l[i] <= lowest(&x.l, n, i)) as i8 - (x.h[i] >= highest(&x.h, n, i)) as i8).collect()
        }
        _ => {
            let (n, z) = (g(p, "n", 14.) as usize, g(p, "zone", 10.));
            let k: Vec<f64> = (0..len).map(|i| { let (lo, hi) = (lowest(&x.l, n, i), highest(&x.h, n, i)); if hi > lo { 100. * (x.c[i] - lo) / (hi - lo) } else { f64::NAN } }).collect();
            (0..len).map(|i| {
                if i < 2 { return 0; }
                let d = (k[i - 2] + k[i - 1] + k[i]) / 3.;
                (k[i] < z && d < z && d >= k[i]) as i8 - (k[i] > 100. - z && d > 100. - z && d <= k[i]) as i8
            }).collect()
        }
    };
    Some(run_ts(x, from, to, |i, st, _now, next| {
        if want[i] == 1 && st.pos != 1 { next.push(o(A::Buy, P::Mkt, "Buy")); } else if want[i] == -1 && st.pos != -1 { next.push(o(A::Sell, P::Mkt, "Sell")); }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules_trade() { super::super::nijat::tests::sane(run, REVIEWED); }
}

// Instrument admission: R4 #1236, lane K4 (29 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "Simple rules from Trading on the Edge; the book names no market for them, so indices, ETFs and stocks are a declared application.",
    basis: "Deboeck (ed.), Trading on the Edge, pdf pp.13-14 (R4 #1236); no independent reference yet",
};
