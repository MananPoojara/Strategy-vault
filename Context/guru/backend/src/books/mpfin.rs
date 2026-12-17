//! James Ma Weiming, "Mastering Python for Finance" (2nd ed., Packt 2019), chapter on event-driven
//! backtesting, class `MeanRevertingStrategy` (book pp.487-497; research share Programming/Python copy, catalogue book D000736).
//! Book id `mpfin`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/mpfin_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["mpfin_zrev"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] The book's code keeps the last 20 daily closes, takes their percentage returns (19 returns) and z-scores the latest return against that window's mean and sample standard deviation (pandas std, n-1). A z-score below the buy threshold (-1.5) while not long buys (closing a short); above the sell threshold (+1.5) while not short sells (closing a long); the book's order is a market order filled at the next day's open. The book trades one unit (trade_qty = 1, 'trading one unit of AAPL stock each time'), so the printed log shows position 0 after the sell that follows the buy (rpnl -2.695): a buy while short or a sell while long only closes the position, a signal while flat opens one (reverse = 1 is the labelled two-unit stop-and-reverse option, not printed). The first z-score is on the 20th close (19 returns), as soon as the book's window is full. Checked against the printed AAPL trade (buy filled 2015-02-26 at 128.785, sell filled 2015-03-31 at 126.09, realised -2.695): the held split-adjusted AAPL (price x 4) gives the same two fills from the book's 2015-01-02 start. No stop, no target. Start flat. [Quality] The author calls it a simplistic belief of the markets and tunes the two thresholds in his backtest; the defaults are the printed -1.5 and 1.5 (no optimiser run here). The book trades AAPL daily; indices, ETFs and stocks are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mpfin_zrev", name: "Mastering Python for Finance daily z-score mean reversion (20 days, buy -1.5, sell +1.5, one unit, next open)", group: "Mastering Python for Finance (event-driven backtest)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "mpfin", rules: &[
            "F|\"lookback_intervals=20, buy_threshold=-1.5, sell_threshold=1.5\" (MeanRevertingStrategy.__init__, p.488); \"z_score = ((returns - returns.mean()) / returns.std())[-1]\" on the percentage returns of the last 20 closes (p.490)",
            "E|\"if self.buy_threshold > signal_value and not self.is_long: ... BUY signal ... elif self.sell_threshold < signal_value and not self.is_short: ... SELL signal\" (p.489); \"orders are executed at the opening of the next day\" (p.491)",
            "X|the opposite signal is the exit: a SELL signal when long and a BUY signal when short closes the one-unit position (`not self.is_long` / `not self.is_short`, p.489); flat-first, with reversal as the option (reverse = 1)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "mpfin_zrev").then_some(("mpfin_zrev", "Mastering Python for Finance z-score", "20d, -1.5/+1.5"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("n", "Look-back closes (20, giving 19 returns)", 20., 5., 120., 1.),
        p("buy", "Buy when the z-score is below (-1.5)", -1.5, -4., 0., 0.1), p("sell", "Sell when the z-score is above (+1.5)", 1.5, 0., 4., 0.1),
        p("reverse", "0 = one unit as printed (a sell while long, a buy while short, only goes flat); 1 = stop-and-reverse (two units, not printed)", 0., 0., 1., 1.)])
}

/// z-score of the latest daily return against the last `n` closes' returns (n-1 returns, sample std), as pandas does.
pub fn zscore(c: &[f64], n: usize) -> Vec<f64> {
    let mut z = vec![f64::NAN; c.len()];
    for i in n - 1..c.len() {
        let w = &c[i + 1 - n..=i];
        let r: Vec<f64> = w.windows(2).map(|p| p[1] / p[0] - 1.).collect();
        let m = r.iter().sum::<f64>() / r.len() as f64;
        let sd = (r.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (r.len() as f64 - 1.)).sqrt();
        if sd > 0. { z[i] = (r[r.len() - 1] - m) / sd; }
    }
    z
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, buy, sell) = (g("n").round().max(3.) as usize, g("buy"), g("sell"));
    let rev = g("reverse") >= 0.5;
    let z = zscore(&x.c, n);
    let mut tgt = vec![0i8; x.c.len()];
    for i in 1..x.c.len() {
        tgt[i] = tgt[i - 1];
        if z[i] < buy && tgt[i] != 1 { tgt[i] = if rev || tgt[i] == 0 { 1 } else { 0 }; }
        else if z[i] > sell && tgt[i] != -1 { tgt[i] = if rev || tgt[i] == 0 { -1 } else { 0 }; }
    }
    Some(target_trades(x, &tgt, from, to, true, "opposite z-score signal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_on_extreme_daily_returns_at_the_next_open() {
        let r: Vec<Row> = (0..600).map(|i| { let f = i as f64; let c = 100. + 6. * (f / 5.).sin() + 2. * (f / 1.7).cos();
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mpfin_zrev", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        let z = zscore(&x.c, 20);
        for q in &t { let s = q.legs[0].i - 1; assert!(if q.dir > 0. { z[s] < -1.5 } else { z[s] > 1.5 }); assert_eq!(q.legs[0].px, x.o[q.legs[0].i]); }
        assert!(run("mpfin_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "mpfin" && reviewed(def.id),
    label: "The book's daily z-score mean-reversion example is on AAPL; it runs here on stocks, indices and ETFs as a declared application.",
    basis: "Mastering Python for Finance, 2nd ed., event-driven backtesting chapter, printed pp.487-497; independent check authors/catalog-1214/K2w/mpfin_ref.py",
};
