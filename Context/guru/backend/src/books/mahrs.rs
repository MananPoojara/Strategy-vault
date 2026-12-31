//! Marvin Appel, Higher Returns from Safe Investments (FT Press / Pearson, 2010).
//! A bond / income book. Its only mechanical timing rules trade high-yield bond and municipal bond
//! mutual funds by their total-return NAV (NTHEX is held and runs, lane K6; the municipal fund is not),
//! and its option rule writes S&P 500 calls. Running bond-fund stops on an equity
//! index would be an asset-class swap (not allowed; the book itself says the stops do not suit most
//! stock investments, p.87). Page refs are printed pages. Sources: library/mahrs/.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mahrs";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir: "Long", status, needs_volume: false, needs_vix: false, needs_series: &[],
        book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    vec![
        d("mahrs_hy_stops", "High-yield bond fund 3% monthly buy and sell stops", "Ch 7 · Risk management: the stop loss (p.84-89)",
            Live,
            &["X|\"check the value of those shares (including reinvested interest distributions) at the end of each month, and to sell your shares any time they lose 3% of their most recent peak value\" (p.84)",
              "E|\"reenter the shares ... as soon as the shares rise 3% off of the most recent month-end low\" (p.86)"],
            "Book: DETWX 1988-2009 7.2%/yr, drawdown 17% vs 4.3%/yr buy and hold, 20 transactions; NTHEX 6.7%/yr, drawdown 15% (p.87-89). The book shows 20.5 years (p.87) and 20 transactions: from Sep 1988 that ends in Mar 2009, where this rule gives 6.8%/yr (to Jun 2009 it gives 7.4%/yr and a 21st transaction). Weekly evaluation mentioned as better but not specified (p.90). Runs on the NTHEX fund only (DETWX is not held); not yet selectable on the page. Two unstated choices (#339): (1) the account is invested at the first month-end of the window, as the book's example starts; (2) buys and sells fill at the value of the month-end that gives the signal, as the book computes it; this cannot be done in practice, because the value is known only after the close. The option 'Fill' = 1 trades at the next day's value: 6.5%/yr and a 16.2% month-end drawdown to Mar 2009, against 6.8% and 14.9%. The run starts 2 Jan 1985: in 1980-84 the held value changes only at month ends. Cash earns nothing and costs are not deducted, as printed. NTHEX values before 23 Dec 2021 have one source (Yahoo); the fund company's site does not answer."),
        d("mahrs_muni_stop", "Nuveen High Yield Municipal 6% weekly stops", "Ch 8 · Earn 7% per year, free of federal income tax (p.100-101)",
            NeedsData("needs weekly total-return NAV of the Nuveen High Yield Municipal Bond Fund (NHMAX); fund data is not in the vault"),
            &["X|\"evaluate the total return of your investment ... at the end of each week. You should sell your shares and move to cash whenever the fund slips by more than 6% from its peak weekly value.\" (p.101)",
              "E|\"Then you stay out of the fund until its total return lifts it at least 6% off of its weekly low point.\" (p.101)"],
            "Book: losses in 2007-2008 cut from 45% to below 10% (p.101); the author warns the rule was fitted to one episode (p.102)."),
        d("mahrs_covered_calls", "S&P 500 covered call writing (BXM)", "Ch 12 · Using options to earn income (p.153-166)",
            Live,
            &["E|\"you would buy shares of the S&P 500 SPDR (SPY). For every 100 shares of SPY you purchase, you would sell one call option.\" (p.162)",
              "E|\"you would write the SPY call with the nearest expiration date whose strike price is closest to (but not below) the current price of the shares of SPY\" (p.162); \"There is one options expiration date each month, on the third Friday.\"",
              "X|Read: a new call each month (the book names the monthly expiry, the third Friday, p.162): the expiring call settles on its last trading day and the next one is written at that close [convention: the book does not give the time of day]"],
            "Options phase 2: real option prices, no pricing model. Position = one unit of the underlying (bought at the close) plus one short call: the call is the nearest monthly expiry after today and the lowest listed strike at or above the close. Written at the close only if that call traded that day (US: 16:00 mid (bid+ask)/2, volume > 0 [labelled: no bid/ask edge]; India: traded close); otherwise the next day is tried. On its last trading day the call settles at intrinsic value on the close (a call above the strike is exercised: same value) and the next month's call is written at that close; each month is one trade. Daily value = underlying move minus the call's own price change (traded close / mid; India settlement price on untraded days, labelled). Return per month = (underlying points + call premium kept) / underlying close at entry. Dividends are not included (the vault's prices are not total-return; CBOE BXM includes them). Book: SPY 1988-2009 via the CBOE BXM index; here SPY, QQQ, IWM (option data 2008/2011-2025) and NIFTY 50 / NIFTY BANK with NSE index options (declared application; the index itself stands in for an index fund). Second source: Lehman and McMillan, New Insights on Covered Call Writing (2003), p.118-123 and summary PDF p.129: the same buy-write on the S&P 500 (CBOE BXM, one-month call, nearest out-of-the-money strike, written monthly); printed result (labelled printed, not ours): the BXM averaged 13.88 percent a year against 14.07 percent for the S&P 500 over 1988 to 2001 (13.5 years), with about one-third less deviation in monthly returns, before commissions and taxes. Third source: Rhoads, Trading Weekly Options (2013), pp.65-66 (lane K6, 20 Dec 2026, catalogue row D013514): the CBOE BXM buy-write (hold the S&P 500, sell the closest strike above the index, monthly on the third Friday); printed (labelled printed, not ours): $100 grew to about $152 over 1 Jan 2000 to 31 Dec 2012 (BXY, 2% out-of-the-money call, $166); SPY option data start 2008, so that period is not reproducible here. Fourth source (lane K6, 20 Dec 2026, catalogue row D012716): Wolfinger, Create Your Own Hedge Fund (2005), Ch.12 pp.111-112 (printed description of the five-step BXM: hold a portfolio mimicking the S&P 500; write the near-term SPX call early on the third Friday of each month, one month to expiry, strike just above the index (the first out-of-the-money call); hold to cash settlement; repeat monthly): the same rule; printed (labelled printed, not ours): BXM returned 525 percent against 317 percent for the S&P 500 index (price only), June 1988 to June 2004, with a yearly table (Table 12.1); the book says the BXM allows no adjustments and does not recommend following it; SPY option data start 2008, so that period is not reproducible here."),
        d("mahrs_high_dividend", "50 highest-dividend-yield large stocks (O'Shaughnessy)", "Ch 11 · Equity ETFs for dividend income (p.141-142)",
            NeedsData("needs a US large-company stock universe with yearly dividend yields; not in the vault"),
            &["E|\"all large company U.S. stocks compared with the 50 with the highest-dividend yield (evaluated once each year)\" (p.141, citing What Works on Wall Street)"],
            "A cited study (1952-2003, 13.6%/yr vs 11.7%), not the author's own rule."),
        d("mahrs_portfolios", "Bond ladders and lifetime-income portfolios", "Ch 4, 13 (p.45-49, p.167-175)",
            NotTestable("portfolio construction (ladders, allocation percentages) with no entry or exit timing"),
            &["F|e.g. \"Allocate 25% of Your Capital to High-Yield Bond Fund Trading\" (p.172)"], "Not a trading rule."),
    ]
}

/// Percentage buy and sell stops on a fund's total-return level (also apoi's 1.25/0.50 model). `points` are (bar that decides,
/// bar that fills). Invested at the first point of the window; then sell `down` below the highest level since the buy,
/// buy `up` above the lowest level since the sale.
pub(crate) fn swing(c: &[f64], points: &[(usize, usize)], from: usize, to: usize, up: f64, down: f64) -> Vec<Trade> {
    let mut out: Vec<Trade> = Vec::new();
    let mut held: Option<(usize, f64)> = None; // entry bar, entry price
    let mut mark = f64::NAN; // highest level while invested, lowest while out
    for &(s, f) in points.iter().filter(|p| p.0 >= from && p.1 <= to) {
        let v = c[s];
        let buy = mark.is_nan() || (held.is_none() && { mark = mark.min(v); v >= mark * (1. + up) - 1e-9 });
        if buy { held = Some((f, c[f])); mark = v; continue; }
        if let Some((e, px)) = held {
            mark = mark.max(v);
            if v <= mark * (1. - down) + 1e-9 {
                out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1. }], exit_i: f, exit_px: c[f], reason: "sell stop".into(), entry_kind: "close", signal_i: s, open: false, exits: vec![] });
                held = None; mark = v;
            }
        }
    }
    if let Some((e, px)) = held {
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] });
    }
    out
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    id.starts_with("mahrs_").then_some(("mahrs_income", "Income investing rules", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        "mahrs_covered_calls" => Some(vec![
            ParamDef { key: "otm", label: "Strike at least this % above the close (0 = book; Fontanills: slightly out of the money, try 1)", def: 0., min: 0., max: 15., step: 0.5 },
            ParamDef { key: "regime", label: "1 = hold and write only while the close is at or above its 200-day average (Fontanills, stable or rising market); the nearest monthly call is always under 45 days", def: 0., min: 0., max: 1., step: 1. },
        ]),
        "mahrs_hy_stops" => Some(vec![ParamDef { key: "fill", label: "0 = same month-end value (book), 1 = next day's value", def: 0., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

/// Options phase 2: covered call writing (p.161-163), one trade per monthly cycle; see the card note.
pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != "mahrs_covered_calls" { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let otm = p.get("otm").copied().unwrap_or(0.) / 100.;
    let regime = p.get("regime").copied().unwrap_or(0.) >= 0.5;
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let mut i = from;
    while i <= to {
        if regime && !(i >= 199 && x.c[i] >= x.c[i - 199..=i].iter().sum::<f64>() / 200.) { i += 1; continue; }
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i);
        let pick = opt::expiries(day).into_iter().find(|&e| opt::ltd(x, e) > today).and_then(|e| {
            opt::strikes(day, e, false).into_iter().find(|s| *s >= x.c[i] * (1. + otm)).map(|strike| Contract { expiry: e, put: false, strike })
        });
        let Some((c, px0)) = pick.and_then(|c| w.quote(i, c).and_then(|q| q.fill_close()).map(|v| (c, v))) else { i += 1; continue };
        let (j, mut pnl, why, open, marks) = opt::follow(&mut w, x, c, -1.0, i, px0, to, &mut |_| None);
        let [a, b] = opt::traded(&[(px0, -1.0, &pnl)]);
        for (k, v) in pnl.iter_mut().enumerate() { *v += x.c[i + k] - x.c[i]; }
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: [a + x.c[i], b + x.c[j]],
            reason: format!("{why} · long the underlying at {:.2}, sold {} call exp {} at {px0:.2} on {} · {}", x.c[i], c.strike, c.expiry, x.r[i].date, marks.text()) });
        if open || j == i { break; }
        i = j;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == "mahrs_hy_stops" {
        let n = x.r.len();
        if from > to || to >= n { return None; }
        let lag = (p.get("fill").copied().unwrap_or(0.) == 1.) as usize;
        let points: Vec<(usize, usize)> = (0..n.saturating_sub(1)).filter(|&i| x.r[i].date[..7] != x.r[i + 1].date[..7]).map(|i| (i, i + lag)).collect();
        return Some(swing(&x.c, &points, from, to, 0.03, 0.03));
    }
    option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swing_stops_from_the_high_and_the_low() {
        // in at 100; 103 then 99.9 is under 103*0.97 (out); 98 is the low; 100.9 is under 98*1.03, 101 is over it (in)
        let c = [100., 103., 99.9, 98., 100.9, 101.];
        let p: Vec<(usize, usize)> = (0..c.len()).map(|i| (i, i)).collect();
        let t = swing(&c, &p, 0, c.len() - 1, 0.03, 0.03);
        assert_eq!(t.iter().map(|t| (t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>(), vec![(0, 2, false), (5, 5, true)]);
    }
}
