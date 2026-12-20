//! Gallacher, The Options Edge (1999; book id `opedge`, catalogue row D012385), Ch. 7-8 (printed pp.101-122, Figs 7-1, 7-2, 8-2): write an
//! at-the-money straddle and hold it to expiry; defensive rule: "if a commodity future closes at a price higher than the strike price of an
//! at-the-money straddle plus the value of the straddle premium received, a hypothetical long futures will be initiated at that closing price",
//! and likewise a short futures below strike minus premium. The book tests options on commodity futures (crude, silver ...); the vault holds
//! none, so this is a labelled adaptation on the SPY / QQQ / IWM monthly option chains, the shares standing in for the futures.
//! Real option prices, no pricing model (options phase 2). Lane K4 (21 Dec 2026). Reference: authors/code-1123/K4-d012385-ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "opedge";
pub const ID: &str = "opedge_atm_straddle";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Gallacher ATM straddle write with a futures hedge", group: "Gallacher · The Options Edge · Ch. 7-8",
        session: 0, dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &["E|Sell an at-the-money straddle (Ch. 7, Figs 7-1, 7-2: hypothetical straddles written on consecutive trading days, each held to option expiry)",
                 "X|held to expiry: the writer's gain is the premium received minus the straddle's residual value at expiry (Fig 7-1)",
                 "F|defensive rule (Ch. 8, Fig 8-2): a close above strike plus the premium received starts a long position in the future at that close, a close below strike minus the premium a short; the futures position is closed at expiry"],
        notes: "[Adapted: 3 counted unstated choices, numbered singly (#400/#404)] The book tests options on commodity futures; the vault holds none, so the card writes the SPY / QQQ / IWM monthly straddle and the shares stand in for the futures (declared adaptation, the 2008-2025 option snapshot). Unstated in the book: (1) one straddle per expiry cycle, written on the first trading day after the previous expiry (the book samples every trading day: p.daily = 1 writes one each day, positions overlapping, each sized at the account equity); (2) at the money = the listed strike nearest the close that has both a put and a call, both legs sold at the 16:00 mid; (3) each hedge side starts at most once per straddle (the first close beyond the threshold) and both sides, if both occur, are held to expiry. Engine defaults, labelled and not counted: mid-price fills, the nearest listed monthly expiry, final settlement at intrinsic value on the underlying close, position sized at the account equity, no costs.",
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
    ((i + 1..=j).find(|&b| c[b] > strike + credit), (i + 1..=j).find(|&b| c[b] < strike - credit))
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
        out.push(opt::Pos { dir: -1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open: res.iter().any(|r| r.3),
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
