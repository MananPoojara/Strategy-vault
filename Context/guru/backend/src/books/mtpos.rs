//! Michael C. Thomsett, "Put Option Strategies for Smarter Trading" (FT Press 2009; printed page = pdf page - 13). Book id
//! `mtpos`. Reading: claude-continuation-20261020/authors/thomsett/agents/pos/. Live: the Ch.4 three-day swing set-up on
//! the stock itself (p.option = 1 / 2 trades it with real SPY/QQQ/IWM options), plus the collar, covered short straddle and
//! covered short spread (R4 #1293; reference authors/conv-1123/k2mt/ref.py). The set-up in Winning with Stocks is not counted again.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::options::{self as opt, Contract};

pub const BOOK: &str = "mtpos";
const COLLAR: &str = "mtpos_collar";
const STRADDLE: &str = "mtpos_covered_straddle";
const SPREAD: &str = "mtpos_covered_spread";
pub const REVIEWED: &[&str] = &["mtpos_swing3", COLLAR, STRADDLE, SPREAD];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const OPT_NOTE: &str = "Real option prices, no pricing model: a fill needs a contract that traded that day, at the 16:00 mid (no bid/ask edge). One option per unit of the underlying. The book shows single stocks; SPY, QQQ and IWM are a labelled adaptation. A put that is sold is cash-backed: its strike is part of the capital, no leverage and no interest on cash. ";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let held = |id, name, group, st, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: st, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes: "Held after the 2026-10-24 reading (authors/thomsett/agents/pos).", claim: None };
    let opts = |id, name, group, rules, notes: &str| StrategyDef { id, name, group, session: 0, dir: "Long", status: Live, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes: Box::leak(format!("{OPT_NOTE}{notes}").into_boxed_str()), claim: None };
    vec![
        opts(COLLAR, "Collar: 100 shares, sell the first call above the price, buy a lower put, hold all to expiry", "Ch.3 · Collar (p.57-60)",
            &["E|\"A collar combines a covered call with a long put\": the call strike above the basis, \"the short call premium is higher than the long put premium\" (p.57)",
              "X|\"you do not close any of the portions of this position early\" (p.57): settled on the expiry day, then \"you are free to enter a subsequent one\" (p.60)"],
            "[3 counted unstated choices: (1) expiry = the furthest of the three listed monthlies (the example is about 7 months; the vault's chains stop there); (2) put strike = the listed strike nearest 6% below the call strike (example 85 call, 80 put); (3) a collar that fails the premium rule or did not trade is tried again each day.]"),
        opts(STRADDLE, "Covered short straddle: 100 shares, short call and short put at the strike nearest the price, two months", "Ch.10 · Covered short straddle (p.194-196)",
            &["E|\"100 shares of the underlying stock, a short call, and a short put. The strike should be as close as possible to the current price\", two-month options (p.194)",
              "X|Held to expiry; an assigned put buys 100 more shares at the strike (p.196 \"left alone and allowed to exercise\"), an assigned call delivers the shares"],
            "[3 counted unstated choices: (1) 'two months' = the second listed monthly expiry after the day; (2) the extra 100 shares of an assigned put are sold at the expiry close, when the next straddle is written; (3) a day without both trades is skipped.] 'Close after time value has fallen' and 'roll' carry no number and are not coded."),
        opts(SPREAD, "Covered short spread: 100 shares, short call and short put out of the money, two months", "Ch.10 · Covered short spread (p.196-199)",
            &["E|\"both call and put out of the money\", two- or three-month expirations; example 60.74: 65 call, 55 put (p.196-198)",
              "X|Held to expiry. p.close_at_strike = 1: a leg is bought back once the close reaches its strike (p.197, \"approaches or reaches the strike\")"],
            "[3 counted unstated choices: (1) strikes = listed ones nearest 7% above and 9% below the price (the example's distances); (2) 'two months' = the second listed monthly expiry after the day; (3) an assigned put's extra 100 shares are sold at the expiry close.]"),
        StrategyDef { id: "mtpos_swing3", name: "Three-day swing set-up: buy the reversal day after a 3-day downtrend, sell at the opposite set-up", group: "Ch.4 · Swing trading (p.65-69, 73-74)",
            session: 0, dir: "Long/Short", status: Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &[
                "F|\"Swing traders define an uptrend as three or more consecutive days ... the closing price is higher than the previous day's closing price; and second, the day's lowest price is higher than the previous day's closing price\" (p.65); \"A downtrend is the opposite\" (p.66)",
                "F|\"A reversal day ... The uptrend stops as soon as a downward-moving day occurs. This simply means that the stock's closing price is lower than its open, or vice versa\" (p.66)",
                "E|\"buy shares of stock at the bottom of the downtrend and then sell at the top\" (p.69): a reversal day (close above the open) after three or more downtrend days",
                "F|p.option = 1 (p.70-72): a call bought at the buy set-up, a put at the sell set-up, at or first in the money, nearest monthly expiry, closed at the opposite set-up or settled at expiry",
                "F|p.option = 2 (p.74-75): a put sold at the buy set-up, a call sold at the sell set-up, each bought back at the opposite set-up; the call is uncovered here, the put's strike is held in cash",
                "X|Sell at the top: the sell set-up (a reversal day after three or more uptrend days); \"the exit set-up does not usually serve as an entry set-up going in the opposite direction\" (p.69)",
            ],
            notes: "[Declared readings, not from the book] The reversal day must come right after the third (or later) trend day; the narrow-range day and high volume are 'and/or' confirmations without numbers and are not used. Entry and exit at the close of the set-up day. No stop and no time exit (the book gives none; a long without a sell set-up stays open). p.tt = 1 uses the figure note's higher-high / higher-low trend test (p.65; also Winning with Stocks p.80) instead of the text's close-and-low test. Long only by default, as the book recommends puts over shorting; p.short = 1 adds the mirror short. The book shows US stocks (YHOO, JNJ, TGT); index and ETF runs and Indian stocks are a declared application.",
            claim: None },
        held("mtpos_options", "Other option versions: spreads, straddles, synthetics, uncovered puts read by eye", "Ch.4-8", NeedsData("no testable entry or exit: 'buy puts at the top of the swing' is read by eye; NIFTY/BANKNIFTY option chains are held but the book's US stock options and strikes are not"), &["E|Buy puts at the top of the swing"]),
        held("mtpos_charts", "Chapter 9 chart reading", "Ch.9", NotTestable("chart interpretation by eye"), &["E|Judgement"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "mtpos_swing3" => ("mtpos_swing3", "Thomsett swing set-up", "3 days"),
        COLLAR => ("mtpos_covered", "Thomsett share and option positions", "Collar"),
        STRADDLE => ("mtpos_covered", "Thomsett share and option positions", "Short straddle"),
        SPREAD => ("mtpos_covered", "Thomsett share and option positions", "Short spread"),
        _ if id.starts_with("mtpos_") => ("mtpos_nt", "Thomsett Put Option Strategies (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == COLLAR || id == STRADDLE { return Some(Vec::new()); }
    if id == SPREAD { return Some(vec![ParamDef { key: "close_at_strike", label: "Buy back a leg when the close reaches its strike (0 = hold to expiry)", def: 0., min: 0., max: 1., step: 1. }]); }
    (id == "mtpos_swing3").then(|| vec![
        ParamDef { key: "days", label: "Trend days before the reversal (book: 3 or more)", def: 3., min: 2., max: 6., step: 1. },
        ParamDef { key: "tt", label: "Trend test: 0 close and low vs prior close (text), 1 higher high and higher low (figure note)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "short", label: "Also trade the short side (0 = long only, default)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "option", label: "0 trade the stock, 1 buy calls/puts (p.70-72), 2 sell puts/calls (p.74-75); real option prices, SPY/QQQ/IWM", def: 0., min: 0., max: 2., step: 1. },
    ])
}

/// (buy, sell) set-up of each bar: a reversal day after `p.days` or more trend days (index 0 is never a set-up).
fn setups(x: &Ctx, p: &Params) -> Vec<(bool, bool)> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let need = g("days", 3.).round().max(1.) as usize;
    let hl = g("tt", 0.) >= 0.5;
    let n = x.c.len();
    let (mut up, mut dn) = (vec![0usize; n], vec![0usize; n]);
    for i in 1..n {
        let (u, d) = if hl { (x.h[i] > x.h[i - 1] && x.l[i] > x.l[i - 1], x.h[i] < x.h[i - 1] && x.l[i] < x.l[i - 1]) }
            else { (x.c[i] > x.c[i - 1] && x.l[i] > x.c[i - 1], x.c[i] < x.c[i - 1] && x.h[i] < x.c[i - 1]) };
        up[i] = if u { up[i - 1] + 1 } else { 0 };
        dn[i] = if d { dn[i - 1] + 1 } else { 0 };
    }
    (0..n).map(|j| (j > 0 && dn[j - 1] >= need && x.c[j] > x.o[j], j > 0 && up[j - 1] >= need && x.c[j] < x.o[j])).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from > to || to >= x.r.len() { return None; }
    if let Some(r) = option_positions(id, x, from, to, p) { return Some(opt::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    if id != "mtpos_swing3" { return None; }
    let shorts = p.get("short").copied().unwrap_or(0.) >= 0.5;
    let set = setups(x, p);
    let (mut out, mut cur) = (vec![], None::<Trade>);
    for j in from.max(1)..=to {
        let (buy, sell) = set[j];
        if let Some(mut t) = cur.take() {
            if (t.dir > 0. && sell) || (t.dir < 0. && buy) {
                t.exit_i = j; t.exit_px = x.c[j]; t.signal_i = j;
                t.reason = (if t.dir > 0. { "sell set-up" } else { "buy set-up" }).into(); out.push(t);
            } else { cur = Some(t); }
            continue;
        }
        let d = if buy { 1. } else if sell && shorts { -1. } else { continue };
        cur = Some(Trade { dir: d, legs: vec![Leg { i: j, px: x.c[j], w: 1. }], exit_i: j, exit_px: x.c[j], reason: String::new(), entry_kind: "close", signal_i: j, open: false, exits: vec![] });
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = x.c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

/// The swing set-ups traded with options instead of stock (p.70-75): kind 1 buys a call / put, kind 2 sells a put / call.
fn swing_options(w: &mut opt::Window, x: &Ctx, from: usize, to: usize, p: &Params, sold: bool) -> Vec<opt::Pos> {
    let set = setups(x, p);
    let mut out = Vec::new();
    let mut i = from.max(1);
    while i <= to {
        let (buy, sell) = set[i];
        if !buy && !sell { i += 1; continue; }
        let put = buy == sold;
        let today = opt::ymd(&x.r[i].date);
        let picked = opt::expiries(w.at(i)).into_iter().find(|&e| opt::ltd(x, e) > today).and_then(|expiry| {
            let ks = opt::strikes(w.at(i), expiry, put);
            // at the money or the first strike in the money
            let strike = if put { ks.iter().copied().find(|k| *k >= x.c[i]) } else { ks.iter().copied().filter(|k| *k <= x.c[i]).last() }?;
            let c = Contract { expiry, put, strike };
            Some((c, w.quote(i, c)?.fill_close()?))
        });
        let Some((c, px0)) = picked else { i += 1; continue };
        let q = if sold { -1.0 } else { 1.0 };
        let (j, pnl, why, open, marks) = opt::follow(w, x, c, q, i, px0, to, &mut |k| {
            let (b, s) = set[k];
            (if buy { s } else { b }).then(|| (opt::Exit::Close, "opposite set-up".to_string()))
        });
        let traded = opt::traded(&[(px0, q, &pnl)]);
        let what = if put { "put" } else { "call" };
        out.push(opt::Pos { dir: if buy { 1.0 } else { -1.0 }, s0: if sold && put { c.strike } else { x.c[i] }, entry_i: i, exit_i: j, pnl, traded, open,
            reason: format!("{why} · {} {} {what} exp {} at {px0:.2} on {} (underlying {:.2}) · {}", if sold { "sold" } else { "bought" }, c.strike, c.expiry, x.r[i].date, x.c[i], marks.text()) });
        if open { break; }
        i = if j > i { j } else { i + 1 };
    }
    out
}

/// The option legs of one share position written at bar i: (contract, +1 bought / -1 sold, price).
fn legs(w: &mut opt::Window, x: &Ctx, i: usize, id: &str) -> Option<Vec<(Contract, f64, f64)>> {
    let today = opt::ymd(&x.r[i].date);
    let later: Vec<u32> = opt::expiries(w.at(i)).into_iter().filter(|&e| opt::ltd(x, e) > today).collect();
    let expiry = *if id == COLLAR { later.last() } else { later.get(1) }?;
    let s = x.c[i];
    let (calls, puts) = (opt::strikes(w.at(i), expiry, false), opt::strikes(w.at(i), expiry, true));
    let above: Vec<f64> = calls.iter().copied().filter(|k| *k > s).collect();
    let (call, put) = match id {
        COLLAR => { let k = *above.first()?; (k, opt::nearest(&puts, k * 0.94).filter(|p| *p < k)?) }
        STRADDLE => { let both: Vec<f64> = calls.iter().copied().filter(|k| puts.contains(k)).collect(); let k = opt::nearest(&both, s)?; (k, k) }
        _ => (opt::nearest(&above, s * 1.07)?, opt::nearest(&puts.iter().copied().filter(|k| *k < s).collect::<Vec<_>>(), s * 0.91)?),
    };
    let mut quote = |put: bool, strike: f64| { let c = Contract { expiry, put, strike }; Some((c, w.quote(i, c)?.fill_close()?)) };
    let ((cc, cpx), (pc, ppx)) = (quote(false, call)?, quote(true, put)?);
    let pq = if id == COLLAR { 1.0 } else { -1.0 };
    if id == COLLAR && cpx <= ppx { return None; }
    Some(vec![(cc, -1.0, cpx), (pc, pq, ppx)])
}

/// 100 shares with a short call and a long (collar) or short (straddle, spread) put, one cycle after another.
fn share_cycles(w: &mut opt::Window, x: &Ctx, from: usize, to: usize, id: &str, close_at_strike: bool) -> Vec<opt::Pos> {
    let mut out = Vec::new();
    let (mut i, mut held) = (from, false);
    let mut chosen = None;
    while i <= to {
        let Some(opening) = chosen.take().or_else(|| legs(w, x, i, id)) else { i += 1; continue };
        let mut j = i;
        let mut followed = Vec::new();
        for &(c, q, px0) in &opening {
            let strike_hit = &mut |k: usize| (close_at_strike && if c.put { x.c[k] <= c.strike } else { x.c[k] >= c.strike })
                .then(|| (opt::Exit::Close, "bought back at the strike".to_string()));
            let f = opt::follow(w, x, c, q, i, px0, to, strike_hit);
            j = j.max(f.0);
            followed.push((c, q, px0, f));
        }
        let mut pnl: Vec<f64> = (i..=j).map(|k| x.c[k] - x.c[i]).collect();
        let (mut bought, mut sold) = (if held { 0.0 } else { x.c[i] }, 0.0);
        let mut traded = [0.0, 0.0];
        let mut open = false;
        let mut text = Vec::new();
        held = true;
        for (c, q, px0, (end, leg, why, leg_open, marks)) in followed {
            for (n, v) in pnl.iter_mut().enumerate() { *v += leg[n.min(leg.len() - 1)]; }
            let mut t = opt::traded(&[(px0, q, &leg)]);
            open |= leg_open;
            let mut how = why;
            // exercised at expiry: the option is not sold, shares change hands at its strike
            if how.starts_with("final settlement") && opt::intrinsic(c, x.c[end]) > 0.0 {
                t[1] = 0.0;
                match (c.put, q > 0.0) {
                    (false, _) => { sold += c.strike; held = false; how = format!("{how} · shares called at {}", c.strike); }
                    (true, true) => { sold += c.strike; held = false; how = format!("{how} · put exercised: shares sold at {}", c.strike); }
                    (true, false) => { bought += c.strike; sold += x.c[end]; how = format!("{how} · put assigned: 100 more shares at {}, sold at {:.2}", c.strike, x.c[end]); }
                }
            }
            traded = [traded[0] + t[0], traded[1] + t[1]];
            text.push(format!("{} {} {} at {px0:.2}: {how} · {}", if q > 0.0 { "bought" } else { "sold" }, c.strike, if c.put { "put" } else { "call" }, marks.text()));
        }
        // the shares ride until the next options are written
        let mut k = j;
        if !open {
            let (flat, base) = (pnl[pnl.len() - 1], x.c[j]);
            loop {
                chosen = legs(w, x, k, id);
                if chosen.is_some() { break; }
                if k == to { open = true; break; }
                k += 1;
                pnl.push(flat + if held { x.c[k] - base } else { 0.0 });
            }
        }
        let cash = if id == COLLAR { 0.0 } else { opening[1].0.strike };
        out.push(opt::Pos { dir: 1.0, s0: x.c[i] + cash, entry_i: i, exit_i: k, pnl, open, traded: [traded[0] + bought, traded[1] + sold],
            reason: format!("shares at {:.2} on {}, expiry {} · {}", x.c[i], x.r[i].date, opening[0].0.expiry, text.join(" · ")) });
        if open || k <= i { break; }
        i = k;
    }
    out
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<opt::Pos>, String>> {
    let g = |k: &str| p.get(k).copied().unwrap_or(0.0);
    let kind = g("option").round() as u8;
    let swing = id == "mtpos_swing3" && kind > 0;
    if !swing && id != COLLAR && id != STRADDLE && id != SPREAD { return None; }
    let Some(chain) = x.options.filter(|_| x.r.first().is_some_and(|r| matches!(r.ticker.as_str(), "SPY" | "QQQ" | "IWM"))) else {
        return Some(Err(crate::books::oiss::NO_CHAIN.into()));
    };
    let mut w = opt::Window::new(chain, x, 16);
    Some(Ok(if swing { swing_options(&mut w, x, from, to, p, kind == 2) } else { share_cycles(&mut w, x, from, to, id, g("close_at_strike") >= 0.5) }))
}

// Instrument admission: Thomsett 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/thomsett/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"mtpos") && (crate::books::mtpos::reviewed(def.id)),
    label: "Put Option Strategies for Smarter Trading shows this set-up on US stocks; index, ETF and Indian stock runs are a declared application, not the author's test.",
    basis: "Michael C. Thomsett, Put Option Strategies for Smarter Trading (2009), Ch.4 (p.65-69, 73-74): reversal day after three or more trend days, buy at the bottom and sell at the opposite set-up, reviewed in authors/thomsett/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Close fills, no confirmation filters and long-only default are declared readings; no stop (none in the book).",
};
