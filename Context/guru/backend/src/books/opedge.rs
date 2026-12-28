//! Gallacher, The Options Edge (1999; book id `opedge`, catalogue row D012385), Ch. 7-8 (printed pp.101-126, Figs 7-1, 7-2, 8-2, 8-3): write an
//! at-the-money straddle and hold it to expiry; defensive rule: "if a commodity future closes at a price higher than the strike price of an
//! at-the-money straddle plus the value of the straddle premium received, a hypothetical long futures will be initiated at that closing price",
//! and likewise a short futures below strike minus premium. The book tests options on commodity futures (crude, silver ...); the vault holds
//! none, so this is a labelled adaptation on the SPY / QQQ / IWM monthly option chains, the shares standing in for the futures.
//! HELD (R4 #514, REV-1221c): NotTestable, no own figures published; the code and the reference stay as private diagnostics.
//! Real option prices, no pricing model (options phase 2). Lane K4 (21 Dec 2026). Reference: authors/code-1123/K4-d012385-ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "opedge";
pub const ID: &str = "opedge_atm_straddle";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Gallacher ATM straddle write with a futures hedge", group: "Gallacher · The Options Edge · Ch. 7-8",
        session: 0, dir: "Short", status: Status::NotTestable("held, R4 #514: the book liquidates a defensive futures hedge when it falls back through the straddle strike and repeats the defence (p.124), and the re-trigger level is not stated; the honest count of unstated readings is at least 5; the optional filter (implied volatility above 22 times its 30-day MAD, pp.126-130) needs a model price, and the held chains carry no implied volatility"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|Sell an at-the-money straddle (Ch. 7, Figs 7-1, 7-2: hypothetical straddles written on consecutive trading days, each held to option expiry)",
                 "X|held to expiry: the writer's gain is the premium received minus the straddle's residual value at expiry (Fig 7-1)",
                 "F|defensive rule (Ch. 8, Fig 8-2): a close above strike plus the premium received starts a long position in the future at that close, a close below strike minus the premium a short; the futures position is closed at expiry"],
        notes: "HELD (R4 #514, REV-1221c): no results are published. Book (Ch. 7-8, pp.101-126): write an at-the-money straddle and hold it to expiry; defence (p.123): a close above strike plus the premium received starts a long future at that close, a close below strike minus the premium a short; p.124 and Fig 8-2: a defensive future is liquidated when it falls back through the straddle strike (long) or rises back through it (short), the loss is realised and the writer repeats the defence if it is triggered again; optional filter (pp.126-130): implied volatility above 22 times its 30-day MAD. The book's markets are commodity futures options, which the vault does not hold; the SPY / QQQ / IWM chains would be a declared adaptation. Readings the book leaves open, counted singly: (1) one straddle per expiry cycle rather than every trading day; (2) the next straddle is written on the expiry day itself, at the close that settles the old one; (3) at the money = the listed strike nearest the close that has both a put and a call; (4) the hedge size is one share per straddle share; (5) the trigger level after a liquidation (the original strike plus or minus the original premium, or the decayed straddle value); (6) the premium credit is the 16:00 mid of both legs. That is more than 4, so the card is held (#339/#400/#484). The implied-volatility filter is not codable: the held option snapshots carry bid, ask, last, volume and open interest, no implied volatility, and a model price is not used. The code and an independent reference are kept as private diagnostics only.",
        claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("opedge_options", "Option-writing", "Rule"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "daily", label: "Write every trading day (0 = once per expiry cycle)", def: 0.0, min: 0.0, max: 1.0, step: 1.0 }])
}

/// First close beyond `strike + credit` (up) and beyond `strike - credit` (down) in bars `i+1..=j`.
pub fn hedge_bars(c: &[f64], i: usize, j: usize, strike: f64, credit: f64) -> (Option<usize>, Option<usize>) {
    ((i + 1..=j).find(|&b| crate::intraday::px_gt(c[b], strike + credit)), (i + 1..=j).find(|&b| crate::intraday::px_lt(c[b], strike - credit)))
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract};
    if id != ID { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let daily = p.get("daily").copied().unwrap_or(0.0) >= 0.5;
    let mut w = opt::Window::new(chain, x, 64);
    let mut out = Vec::new();
    let (mut i, mut last_exp) = (from, 0u32);
    while i <= to {
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i).to_vec();
        let Some(e) = opt::expiries(&day).into_iter().find(|&e| opt::ltd(x, e) > today) else { i += 1; continue };
        if !daily && e == last_exp { i += 1; continue; }
        let puts = opt::strikes(&day, e, true);
        let both: Vec<f64> = opt::strikes(&day, e, false).into_iter().filter(|k| puts.contains(k)).collect();
        let Some(k) = opt::nearest(&both, x.c[i]) else { i += 1; continue };
        let legs = [Contract { expiry: e, put: true, strike: k }, Contract { expiry: e, put: false, strike: k }];
        let px0: Vec<Option<f64>> = legs.iter().map(|&l| opt::find(&day, l).and_then(|q| q.fill_close())).collect();
        if px0.iter().any(|v| v.is_none()) { i += 1; continue; }
        let px0: Vec<f64> = px0.into_iter().flatten().collect();
        let credit: f64 = px0.iter().sum();
        let res: Vec<_> = legs.iter().zip(&px0).map(|(&l, &p0)| opt::follow(&mut w, x, l, -1.0, i, p0, to, &mut |_| None)).collect();
        let j = res.iter().map(|r| r.0).max().unwrap_or(i);
        let (up, dn) = hedge_bars(&x.c, i, j, k, credit);
        let pnl: Vec<f64> = (i..=j).map(|b| {
            let opts: f64 = res.iter().map(|r| r.1[(b - i).min(r.1.len() - 1)]).sum();
            opts + up.filter(|&u| b >= u).map_or(0.0, |u| x.c[b] - x.c[u]) + dn.filter(|&d| b >= d).map_or(0.0, |d| x.c[d] - x.c[b])
        }).collect();
        let hedge = |u: Option<usize>, s: &str| u.map_or(String::new(), |b| format!(" · {s} at {:.2} on {}", x.c[b], x.r[b].date));
        let [a, b] = opt::traded(&px0.iter().zip(&res).map(|(&p0, r)| (p0, -1.0, &r.1[..])).collect::<Vec<_>>());
        let futures: f64 = up.iter().chain(&dn).map(|&h| x.c[h] + x.c[j]).sum(); // each hedge is opened at its bar's close and closed at the end
        out.push(opt::Pos { dir: -1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open: res.iter().any(|r| r.3), traded: [a, b + futures],
            reason: format!("{} · sold {k} straddle exp {e} on {} for {credit:.2}{}{} · {}", res[0].2, x.r[i].date, hedge(up, "long future"), hedge(dn, "short future"), res[0].4.text()) });
        last_exp = e;
        if res.iter().any(|r| r.3) { break; }
        i = if daily { i + 1 } else { j.max(i + 1) };
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hedge_starts_on_first_close_beyond_strike_plus_or_minus_premium() {
        let c = [100.0, 101.0, 103.5, 99.0, 96.0, 104.0];
        assert_eq!(hedge_bars(&c, 0, 5, 100.0, 3.0), (Some(2), Some(4)));
        assert_eq!(hedge_bars(&c, 0, 5, 100.0, 5.0), (None, None));
        assert_eq!(hedge_bars(&c, 0, 1, 100.0, 0.5), (Some(1), None));
    }
}
