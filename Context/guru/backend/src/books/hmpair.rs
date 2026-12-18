//! Michael Heydt, "Mastering pandas for Finance" (Packt 2015), chapter 7 'Algorithmic trading', the Zipline pairs trade on Pepsi (PEP) and Coca-Cola (KO) (printed pp.197-201): OLS of PEP on KO over a 100-day batch window, refreshed every 100 days;
//! spread = PEP - (slope x KO + intercept); z-score of the spread over the last 100 spreads; z >= 2 and not invested: buy PEP and sell KO (int(100 / price) shares each); z <= -2: buy KO and sell PEP; |z| < 0.5 and invested: sell off both.
//! Catalogue book D000737, text D000737.txt; book id `hmdma` (same book as hmdma_dual). Lane K2 (catalogue 1214, 17 Dec 2026). Independent check authors/catalog-1214/K2w/hmpair_cmp.py.
//! Runs on the two-leg spread account (crate::spread) on the SPY calendar; the two stocks are the vault's own PEP and KO files (books::vanvliet::pair_series).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::spread::{self, Leg};

pub const BOOK: &str = "hmdma";
pub const ID: &str = "hmdma_pep_ko";
pub fn is_spread(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[3 card-specific unstated choices (R4 #339), numbered one per item; a textbook demonstration algorithm run by the book on 356 days (1997-01-02 to 1998-06-01) and printing six actions] Book rule (printed Zipline code, pp.198-201): ols_transform regresses the PEP price on the KO price over the last 100 days (batch_transform, refresh_period 100, window_length 100); spread = PEP - (slope x KO + intercept), appended each day; z = (spread - mean of the last 100 spreads) / np.std (population); z >= 2 and not invested: order int(100 / price) shares of PEP long and of KO short; z <= -2 and not invested: the reverse; |z| < 0.5 and invested: sell off both holdings. Three counted choices: (1) between two refreshes the regression of the last refresh is reused (what the batch transform returns; the book does not say), the first regression is taken on the first day with 100 bars of the run; (2) an order placed on the close of day t fills at the close of day t+1 (Zipline's next-bar fill; the share count is fixed on day t's price); (3) the vault's PEP and KO files are split-adjusted closes, the book's are Yahoo adjusted closes (dividend-adjusted, downloaded in 2015), so the regression and the z-scores differ slightly: the run reproduces the first three printed actions (KP 1997-07-16, DE 1997-07-22, PK 1997-08-05) and then departs (see the gate row). The run starts flat at its first bar and the 100-day windows start there, as the book's data frame starts on 1997-01-02.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Heydt Zipline pairs trade: PEP against KO, 100-day regression and z-score 2 in, 0.5 out", group: "Heydt · Mastering pandas for Finance",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|spread = PEP - (slope x KO + intercept) from an OLS of PEP on KO over a 100-day batch window; z-score of the spread over the last 100 spreads (ch.7, pp.198-200)",
            "E|\"if zscore>=2.0 and not self.invested: self.order('PEP', int(100/data['PEP'].price)); self.order('KO', -int(100/data['KO'].price))\"; \"elif zscore<=-2.0 and not self.invested:\" the reverse",
            "X|\"elif abs(zscore)<.5 and self.invested:\" sell off the KO and the PEP holdings"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some(("hmpair", "Heydt PEP/KO pairs trade", "z 2 in, 0.5 out, 100 days")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    is_spread(id).then(|| vec![ParamDef { key: "win", label: "Regression and z-score window, days (100)", def: 100., min: 10., max: 250., step: 5. }, ParamDef { key: "z", label: "Entry |z| (2)", def: 2., min: 0.5, max: 4., step: 0.1 }, ParamDef { key: "exit", label: "Exit |z| below (0.5)", def: 0.5, min: 0.1, max: 2., step: 0.1 }])
}

fn ols(y: &[f64], x: &[f64]) -> (f64, f64) {
    let n = y.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let slope = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>() / x.iter().map(|a| (a - mx).powi(2)).sum::<f64>();
    (my - slope * mx, slope)
}

/// The spread rule returns no single-instrument trades; it runs on `account`.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    is_spread(id).then(|| pair(x, from, to, p))
}
fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the PEP / KO pairs trade holds two actual stocks and runs only on the SPY calendar; the index is the calendar and the benchmark, never a stand-in for the stocks".into());
    }
    let key = |s: &str| super::vanvliet::pair_key(s);
    let miss = |s: &str| format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in");
    let (pep, ko) = (x.series(&key("PEP")).ok_or_else(|| miss("PEP"))?, x.series(&key("KO")).ok_or_else(|| miss("KO"))?);
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (w, zin, zout) = (g("win", 100.).round().max(5.) as usize, g("z", 2.), g("exit", 0.5));
    let j: Vec<usize> = spread::joint(&[pep, ko, &x.c]).into_iter().filter(|&i| i >= from && i <= to).collect();
    let mut out = Vec::new();
    let (mut params, mut last): (Option<(f64, f64)>, Option<usize>) = (None, None);
    let mut spreads: Vec<f64> = vec![];
    // (signal index in j, direction: +1 = long PEP / short KO)
    let mut orders: Vec<(usize, f64, i64, i64, bool)> = vec![]; // (signal k, dir, n_pep, n_ko, is_exit)
    for k in 0..j.len() {
        let t = j[k];
        if k + 1 >= w && last.map_or(true, |l| k - l >= w) {
            let (a, b): (Vec<f64>, Vec<f64>) = j[k + 1 - w..=k].iter().map(|&i| (pep[i], ko[i])).unzip();
            params = Some(ols(&a, &b)); last = Some(k);
        }
        let Some((ic, sl)) = params else { continue };
        spreads.push(pep[t] - (sl * ko[t] + ic));
        let win = &spreads[spreads.len().saturating_sub(w)..];
        let n = win.len() as f64;
        let m = win.iter().sum::<f64>() / n;
        let sd = (win.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n).sqrt();
        if !(sd > 0.) { continue; }
        let z = (spreads[spreads.len() - 1] - m) / sd;
        let invested = orders.last().map_or(false, |o| !o.4);
        let (np, nk) = ((100. / pep[t]).floor() as i64, (100. / ko[t]).floor() as i64);
        if z >= zin && !invested { orders.push((k, 1., np, nk, false)); }
        else if z <= -zin && !invested { orders.push((k, -1., np, nk, false)); }
        else if z.abs() < zout && invested { orders.push((k, 0., 0, 0, true)); }
    }
    // pair the orders: each entry order with the following exit order; fills at the next joint close
    let mut it = orders.into_iter().peekable();
    while let Some((k, d, np, nk, _)) = it.next() {
        let Some(&e) = j.get(k + 1) else { break };
        let (xi, why, op) = match it.next() {
            Some((k2, ..)) if j.get(k2 + 1).is_some() => (j[k2 + 1], format!("sold off at the {} close (|z| < {zout})", x.r[j[k2 + 1]].date), false),
            _ => (*j.last().unwrap(), "still open at the last bar (marked at its close)".to_string(), true),
        };
        let legs = [Leg { qty: np as f64, px: pep, base: pep, mult: 1. }, Leg { qty: -(nk as f64), px: ko, base: ko, mult: 1. }];
        let side = if d > 0. { format!("long {np} PEP, short {nk} KO") } else { format!("short {np} PEP, long {nk} KO") };
        let reason = format!("{side} at the {} close (order of {}); {why}", x.r[e].date, x.r[j[k]].date);
        out.push(spread::position(&legs, d, e, xi, reason, op).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))?);
    }
    Ok(out)
}
