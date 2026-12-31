//! Wolfinger, Create Your Own Hedge Fund (Wiley 2005; book id `wolfhf`, catalogue row D012716). READ2 rows 5972-5976, R4 #1292.
//! Ch 15 covered call writing (pdf 163-184), rolling (pdf 181-193, 232-233), Ch 16 put writing (pdf 217-218). Real option prices, no
//! pricing model (options phase 2). Lane K2 (31 Dec 2026). Reference: authors/conv-1123/k2wf/ref.py (written from the book text).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::options::{self as opt, Contract};

pub const BOOK: &str = "wolfhf";
const CALL: &str = "wolfhf_covered_call";
const WHEEL: &str = "wolfhf_put_then_call";

const NOTE: &str = "Real option prices, no pricing model: a fill needs a contract that traded that day, at the 16:00 mid (bid+ask)/2 (no bid/ask edge). One option per unit of the underlying, sized at the account equity; no interest on idle cash (p.143); no dividends (price-only closes); no costs unless set. The book trades within minutes of Monday's open; the option data hold 16:00 prices only, so both legs trade at that day's close (labelled). 'Monday after expiration Friday' is the first trading day after the monthly contract's last trading day. ";

const CALL_NOTE: &str = "[3 counted unstated choices: (1) 'at the money' = the listed strike nearest the close, a tie going to the lower (p.143, p.148 'as close to the money as possible'; the book itself sometimes picked the other side of a midway price); (2) a strike with no traded price that day is not written and the next day is tried; (3) assigned = the close is above the strike on the last trading day.] The book writes on VTI, MDY, EFA and OEF, which have no option data here: SPY, QQQ and IWM are a labelled adaptation (R4 #1292). Each call written is one trade; shares kept after a call expires stay in that trade until the next call is written. Three options, all off by default, from the book's worked examples (dollar amounts taken in percent of the price, labelled; one threshold each, the text gives none): roll down and out when the underlying is down more than this percent since the call was written (example 4, p.159-163); roll up and out when the close is this percent or more above the strike (example about 3.5: strike 107, price 110.71, p.172); early roll in the last week when next month's premium minus the buy-back is at least this percent of the price (example 5: $2.00 on a $40 fund, p.213). A rolled call is bought back and next month's at-the-money call sold at the same close (lower strike for roll down, higher for roll up). Printed (not reproducible here): the book's hypothetical account, +0.78 percent in its first month.";

const WHEEL_NOTE: &str = "[3 counted unstated choices: (1) 'slightly out of the money' = the highest listed strike below the close (p.197-198); (2) a strike with no traded price that day is not written and the next day is tried; (3) assigned = the close is beyond the strike on the last trading day (below for puts, above for calls).] The calls after an assignment are the at-the-money calls of the covered call card (strike nearest the close, a tie going to the lower). The book names IWV, IWM and QQQ; IWV has no option data here, and SPY is offered as a labelled stand-in (R4 #1292). Each option written is one trade; an assigned put's shares start at that day's close in the same trade (the put's settlement value carries the difference to the strike). The book's own rolls of losing puts (p.201-205) are a discretionary protective step and are not applied.";

fn def(id: &'static str, name: &'static str, group: &'static str, rules: &'static [&'static str], notes: String) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules, notes: Box::leak(notes.into_boxed_str()), claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        def(CALL, "Fund covered call: hold the shares, write the at-the-money front-month call the day after each expiry", "Ch 15 · Covered call writing",
            &["E|\"Each month investments are made on the Monday following expiration Friday\"; buy the fund and \"for each 100 shares ... write one at-the-money (ATM) call option\" of the front month (p.143)",
              "X|held to expiration: if the call expires worthless write a new one on Monday; if assigned, the shares are sold at the strike and bought again on Monday with a new call (p.146-148)"],
            format!("{NOTE}{CALL_NOTE}")),
        def(WHEEL, "Cash-secured puts, then covered calls on assigned shares, then puts again", "Ch 16 · Uncovered put writing",
            &["E|\"I'm writing put options that are slightly out of the money\", cash backed, for the next expiration (p.197)",
              "X|\"If the put expires worthless ... I'll continue with my plan to write new puts. But if I'm assigned and own the shares, I'll revert to the covered call writing program\"; when the shares are called away, puts again (p.198)"],
            format!("{NOTE}{WHEEL_NOTE}")),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(("wolfhf", "Wolfinger option writing", match id { CALL => "Covered call", WHEEL => "Puts then covered calls", _ => return None }))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        CALL => Some(vec![
            ParamDef { key: "roll_down", label: "Roll down and out when the underlying is down more than this percent since the call was written (0 = off; book example 4)", def: 0., min: 0., max: 20., step: 0.5 },
            ParamDef { key: "roll_up", label: "Roll up and out when the close is this percent or more above the strike (0 = off; book example 3.5)", def: 0., min: 0., max: 20., step: 0.5 },
            ParamDef { key: "early_roll", label: "In the last week, roll when next month's premium minus the buy-back is at least this percent of the price (0 = off; book example 5)", def: 0., min: 0., max: 10., step: 0.5 },
        ]),
        WHEEL => Some(Vec::new()),
        _ => None,
    }
}

/// Highest listed strike strictly below `close` (the put "slightly out of the money").
fn strike_below(strikes: &[f64], close: f64) -> Option<f64> { strikes.iter().copied().filter(|k| *k < close).last() }

/// The contract to write at bar i from `expiry`, if it traded: the call nearest the close or the put just below it.
fn pick(w: &mut opt::Window, x: &Ctx, i: usize, expiry: u32, put: bool) -> Option<(Contract, f64)> {
    let strikes = opt::strikes(w.at(i), expiry, put);
    let strike = if put { strike_below(&strikes, x.c[i]) } else { opt::nearest(&strikes, x.c[i]) }?;
    let c = Contract { expiry, put, strike };
    Some((c, w.quote(i, c)?.fill_close()?))
}

/// The roll on day k of the call `c` written on day i, if one of the switched-on options fires and both legs traded.
fn roll(w: &mut opt::Window, x: &Ctx, i: usize, k: usize, c: Contract, down: f64, up: f64, early: f64) -> Option<(Contract, f64, &'static str)> {
    let last_week = opt::day_no(opt::ltd(x, c.expiry)) - opt::day_no(opt::ymd(&x.r[k].date)) <= 7;
    let down_hit = down > 0.0 && x.c[k] < x.c[i] * (1.0 - down / 100.0);
    let up_hit = up > 0.0 && x.c[k] >= c.strike * (1.0 + up / 100.0);
    if !(down_hit || up_hit || early > 0.0 && last_week) { return None; }
    let old = w.quote(k, c)?.fill_close()?;
    let next = opt::expiries(w.at(k)).into_iter().find(|&e| e > c.expiry)?;
    let (n, px) = pick(w, x, k, next, false)?;
    if down_hit && n.strike < c.strike { return Some((n, px, "rolled down and out")); }
    if up_hit && n.strike > c.strike { return Some((n, px, "rolled up and out")); }
    (early > 0.0 && last_week && px - old >= early / 100.0 * x.c[k]).then_some((n, px, "rolled early"))
}

fn positions(w: &mut opt::Window, x: &Ctx, from: usize, to: usize, wheel: bool, down: f64, up: f64, early: f64) -> Vec<opt::Pos> {
    let mut out = Vec::new();
    // start on the first day after a monthly expiry inside the window; `held` = shares carried from the position before
    let mut i = from.max(1);
    while i <= to {
        let prev = opt::ymd(&x.r[i - 1].date);
        if opt::expiries(w.at(i - 1)).iter().any(|&e| opt::ltd(x, e) == prev) { break; }
        i += 1;
    }
    let (mut held, mut rolled): (bool, Option<(Contract, f64)>) = (false, None);
    while i <= to {
        let today = opt::ymd(&x.r[i].date);
        let (put, held_at_entry) = (wheel && !held, held);
        let chosen = rolled.take().or_else(|| {
            let e = opt::expiries(w.at(i)).into_iter().find(|&e| opt::ltd(x, e) > today)?;
            pick(w, x, i, e, put)
        });
        let Some((c, px0)) = chosen else { i += 1; continue }; // nothing traded: the next day is tried
        let last = opt::last_day(x, c.expiry);
        let mut next_roll = None;
        if !put && (down > 0.0 || up > 0.0 || early > 0.0) {
            let end = last.map_or(to, |e| e.saturating_sub(1).min(to));
            for k in i + 1..=end {
                if let Some((n, px, why)) = roll(w, x, i, k, c, down, up, early) { next_roll = Some((k, n, px, why)); break; }
            }
        }
        let (mut j, leg, mut why, mut open, marks) = opt::follow(w, x, c, -1.0, i, px0, to, &mut |k| next_roll.filter(|r| r.0 == k).map(|r| (opt::Exit::Close, r.3.to_string())));
        let mut leg_traded = opt::traded(&[(px0, -1.0, &leg)]);
        let mut pnl = leg;
        // `paid` / `got` = shares bought / sold inside this position
        let (mut paid, mut got) = (if put || held { 0.0 } else { x.c[i] }, 0.0);
        if !put { for (n, v) in pnl.iter_mut().enumerate() { *v += x.c[i + n] - x.c[i]; } }
        if let Some((k, n, px, _)) = next_roll {
            rolled = Some((n, px));
            held = true;
            j = k;
        } else if !open {
            let itm = if c.put { x.c[j] < c.strike } else { x.c[j] > c.strike };
            if c.put { held = itm; if itm { paid = c.strike; leg_traded[1] = 0.0; why = format!("{why} · assigned: shares bought at {}", c.strike); } else { why = format!("{why} · expired worthless"); } }
            else { held = !itm; if itm { got = c.strike; leg_traded[1] = 0.0; why = format!("{why} · assigned: shares sold at {}", c.strike); } else { why = format!("{why} · expired worthless, shares kept"); } }
            if held {
                // the shares ride until the next option is written
                let flat = *pnl.last().unwrap_or(&0.0);
                let base = x.c[j];
                let mut k = j + 1;
                let mut found = false;
                while k <= to {
                    pnl.push(flat + x.c[k] - base);
                    let d = opt::ymd(&x.r[k].date);
                    let e = opt::expiries(w.at(k)).into_iter().find(|&e| opt::ltd(x, e) > d);
                    if e.and_then(|e| pick(w, x, k, e, false)).is_some() { found = true; break; }
                    k += 1;
                }
                j = k.min(to);
                open = !found;
            }
        }
        let what = if put { "put" } else { "call" };
        let start = if put { String::new() } else if !held_at_entry { format!("shares bought at {:.2} · ", x.c[i]) } else { format!("shares held at {:.2} · ", x.c[i]) };
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open, traded: [leg_traded[0] + if put { 0.0 } else { paid }, leg_traded[1] + if put { paid } else { got }],
            reason: format!("{why} · {start}sold {} {what} exp {} at {px0:.2} on {} (underlying {:.2}) · {}", c.strike, c.expiry, x.r[i].date, x.c[i], marks.text()) });
        if open || j <= i { break; }
        // after an expiry that ends the position, write again from the next day
        i = if rolled.is_some() || held { j } else { j + 1 };
    }
    out
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<opt::Pos>, String>> {
    family_of(id)?;
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let mut w = opt::Window::new(chain, x, 16);
    let v = |k: &str| p.get(k).copied().unwrap_or(0.0);
    Some(Ok(positions(&mut w, x, from, to, id == WHEEL, v("roll_down"), v("roll_up"), v("early_roll"))))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| opt::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn put_strike_is_strictly_below() {
        let s = [100.0, 101.0, 102.0];
        assert_eq!(strike_below(&s, 101.0), Some(100.0));
        assert_eq!(strike_below(&s, 101.5), Some(101.0));
        assert_eq!(strike_below(&s, 100.0), None);
    }
}
