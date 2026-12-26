//! Larry Williams, "The Right Stock at the Right Time: Prospering in the Coming Good Years" (Wiley 2003). Book id `lwrsr`.
//! Source (read in place; COPY PENDING): research drive "Trading Books/Larry Williams - The Right Stock at the Right Time.
//! Prospering in the Coming Good Years/Larry Williams - The Right Stock At The Right Time. Prospering In The Coming Good
//! Years.pdf" (239 pp, text). Page refs = printed pages. Transcription and checks: library/lwrsr/.
//!
//! Only the October/April Dow trade (Table 3.2) has exact dates; everything else is a long-term road map, stock selection on
//! fundamentals, or needs data the vault lacks.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwrsr";
const FUND: &str = "lwrsr_fund_timing";
pub const SERIES: &[&str] = &["DJ_INDUSTRIAL", "DJ_TRANSPORT", "DJ_UTILITY"];

macro_rules! sd {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr, $claim:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: $claim }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{Live, NeedsData, NotTestable};
    vec![
        sd!("lwrsr_oct_apr", "Buy the Dow the last day of October, sell the last trading day of April", "Ch 3 · The October effect", "Long", Live,
            &["E|\"I assumed buying the Dow Jones Industrial Average on the last day in October\" (p.32): Read: on the close of the last trading day of October",
              "X|\"and exiting on the last trading day of April\" (p.32): on that day's close"],
            "Table 3.2 (p.33): one trade a year 1976-2000, average gain 9.05%. Book instrument: the DJIA (DJI in the vault; NIFTY 50 = instrument swap). Similar in spirit to apta_six_best (exit May 4) but a different exit day.",
            claim("25", "", "9.05% a year", "6 months", "1976-2000")),
        sd!("lwrsr_apr_oct", "Buy the Dow the last day of April, sell the last trading day of October", "Ch 3 · The October effect", "Long", Live,
            &["E|\"buy the Dow Jones Industrial Average on the last day of April\" (p.33): on the close", "X|\"and exit on the last trading day of October\" (p.33-34): on that day's close"],
            "Table 3.2 (p.33): average gain 1.1% a year, 1976-2000.", claim("25", "", "1.1% a year", "6 months", "1976-2000")),
        sd!("lwrsr_decennial", "Decennial pattern, four-year phenomenon, 'sure thing seven' and 'straight eight' years, March-to-December / -September tables", "Ch 1-2 · Cycles", "Long",
            NotTestable("Road maps ('years ending in twos and threes', 'the fall of any year ending in seven', 'about the eighth week of the eight year') without exact entry/exit days; Tables 2.1-2.2 use Shiller's monthly-average S&P prices, which are not tradable fills."),
            &[], "", None),
        sd!("lwrsr_value_fed_sentiment", "Dow yield above 6%, Fed discount rate, bond volatility stop, gold, odd-lot / adviser sentiment, mutual-fund cash", "Ch 4 · Bottoms", "Long",
            NeedsData("Dow yield, fund cash, sentiment and forward earnings data are not held, and the bond volatility signal has no exit"), &[], "", None),
        sd!("lwrsr_stock_selection", "Dow stock and utility portfolios (price-to-sales, price-to-book, working capital, forward P/E, profit margin, high yield), rolling Dow/Utilities programme", "Ch 8-11 · Selection", "Long",
            NeedsData("Needs the Dow 30 and Dow Utilities constituents with fundamentals (sales, book value, earnings estimates, yields); the entry day ('the last week of October') is also not exact."), &[], "", None),
        StrategyDef { id: FUND, name: "Fabian formula and Freeburg's variant (39-week averages; 2% / 4% / 8% Dow, Transports, Utilities rule)", group: "Ch 11 · Fund timing", session: 0, dir: "Long", status: Live,
            needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, claim: claim("", "", "$10,000 -> $11.7 million (Freeburg)", "", "1929-1993"), rules: &[
            "E|\"Buy when the Dow 30 index closes 2 percent above the lowest point of the market decline, and the Dow Transports are 4 percent above the lowest point of the market decline, and the Dow Utilities are 8 percent above the lowest point of the decline.\" (p.191)",
            "X|\"Sell, move to cash, and liquidate the fund when the Dow is 2 percent below the highest high of the up move at the same time Transports are 4 percent below and the Utilities 8 percent below.\" (p.191)",
            "F|Option, the Fabian formula (p.190): buy when the fund closes the week above its 39-week average and the Dow Industrials or Utilities are above theirs; sell on the mirror."],
            notes: "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339)] The 'fund' is the chosen US index fund or index; signals use the Norgate $DJI, $DJT and $DJU closes, held to 2020-09-04, where the test ends. Choices: (1) signals and fills on the week's last close (p.191 suggests acting around Friday's close); (2) 'lowest point' and 'highest high' are weekly closes since the last opposite signal; (3) all three averages must qualify in the same week; (4) the 39-week average is a simple average and includes the current week. \"2 percent above\" is read as at least 2 percent (likewise 4 and 8). Keeping the position between a buy and a sell is not a choice: p.190 prints a buy and a sell condition and \"That's all there is to it. No other rules\". No starting position is printed, so none is assumed: no trade before a flat and an invested start agree. First such week on the data used (2/4/8 / Fabian): DJI 1970-05-01 / 1970-09-25, SPX 1983-10-21 / 1983-09-30, NDX 1990-08-24 / 1991-01-04, SPY 1993-04-16 / 1993-10-22, DIA 1998-03-20 / 1998-10-16, QQQ 1999-09-24 / 1999-12-03, IWM 2000-08-11 / 2001-02-23; any other instrument: first usable week found by the same method. On DJI and SPX the site's first trade is later than that week (1985-11-15 and 1991-10-18): the NYSE was closed on 1985-09-27 and 1991-05-27, but our DJI series holds a row with volume 0 on the first of these days and our SPX series on both, so the Dow averages have no value there; until that data fault is fixed the run starts after them (DJI 1985-09-30, SPX 1991-05-28). Choice (1) matters: p.191 advises Thursday closes for the signals, and with Thursday-ended weeks, filled at the Thursday close, DJI from 1985-11-15 gives 9.1x (32 trades) against 11.8x (30 trades). UNVERIFIED. 1929-1993, $10,000, on the held $DJI as the fund, price only, against the print: 2/4/8 rule $366,000 (5.7% a year) against $11.7 million; Fabian $468,000 against $8.10 million; buy and hold $122,000 (3.9% a year) against $2.94 million (9.2% a year); 1929-1939 2/4/8 rule -0.7% a year against +5.3% (holding -6.3% against -2.1%). The 1929-1993 and Thursday figures were computed outside the site. That the print includes dividends is our inference; the page does not say so." },
        sd!("lwrsr_sentiment_options", "Fade the crowd with individual stock sentiment; put writing", "Ch 9 · Sentiment", "Long/Short",
            NeedsData("Needs per-stock sentiment polls and option prices."), &[], "", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = |a, b, c| Some((a, b, c));
    match id {
        "lwrsr_oct_apr" => f("lwrsr_october", "October effect", "October to April"),
        "lwrsr_apr_oct" => f("lwrsr_october", "October effect", "April to October"),
        "lwrsr_fund_timing" => f("lwrsr_fund", "Fund timing", "Dow three averages"),
        "lwrsr_decennial" | "lwrsr_value_fed_sentiment" | "lwrsr_stock_selection" | "lwrsr_sentiment_options" =>
            f("lwrsr_other", "Long-term timing and selection", "Not testable / needs data"),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        "lwrsr_oct_apr" | "lwrsr_apr_oct" => Some(vec![]),
        FUND => Some(vec![ParamDef { key: "formula", label: "0 = Freeburg 2/4/8% rule, 1 = Fabian 39-week averages", def: 0., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

/// Last bar of each calendar month (needs the next bar to know the month ended).
fn month_end(x: &Ctx, i: usize, m: &str) -> bool { i + 1 < x.r.len() && &x.r[i].date[5..7] == m && x.r[i + 1].date[5..7] != x.r[i].date[5..7] }

/// Position after each week's last close. Freeburg: all three averages 2/4/8% off their extreme together; Fabian: 39-week averages.
fn weekly_state(weeks: &[[f64; 4]], fabian: bool) -> Vec<i8> {
    const PCT: [f64; 3] = [0.02, 0.04, 0.08];
    // The page gives no starting position (R4 #678): run one flat and one invested start, and take no position before the
    // first week in which both hold the same position and the same lowest / highest closes; from there the start no longer counts.
    let mut run = [(0i8, [f64::NAN; 3]), (1i8, [f64::NAN; 3])];
    let mut agreed = false;
    (0..weeks.len()).map(|w| {
        for (st, ext) in run.iter_mut() {
            if fabian {
                if w >= 38 {
                    let above: [i8; 4] = std::array::from_fn(|k| { let m = weeks[w - 38..=w].iter().map(|v| v[k]).sum::<f64>() / 39.; (weeks[w][k] > m) as i8 - (weeks[w][k] < m) as i8 });
                    // 0 = Industrials, 2 = Utilities, 3 = the fund itself
                    if above[3] > 0 && (above[0] > 0 || above[2] > 0) { *st = 1; } else if above[3] < 0 && (above[0] < 0 || above[2] < 0) { *st = 0; }
                }
                continue;
            }
            let v = [weeks[w][0], weeks[w][1], weeks[w][2]];
            for k in 0..3 { ext[k] = if *st == 0 { ext[k].min(v[k]) } else { ext[k].max(v[k]) }; }
            let turn = (0..3).all(|k| if *st == 0 { v[k] >= ext[k] * (1. + PCT[k]) } else { v[k] <= ext[k] * (1. - PCT[k]) });
            if turn { *st = 1 - *st; *ext = v; }
        }
        agreed |= run[0].0 == run[1].0 && (fabian || run[0].1 == run[1].1);
        if agreed { run[0].0 } else { 0 }
    }).collect()
}

fn fund_timing(x: &Ctx, from: usize, to: usize, fabian: bool) -> Option<Vec<Trade>> {
    let (past, s) = super::history(x, SERIES)?; // R4 #933: the three averages start on their own history
    if s.iter().any(|v| v.len() != past + x.c.len()) { return None; }
    let dates = super::history_dates(x, SERIES[0]);
    // the test ends where the shortest Dow series ends
    let end = s.iter().map(|v| v[past..].iter().rposition(|a| a.is_finite())).collect::<Option<Vec<_>>>()?.into_iter().min()?.min(to);
    if from >= end { return Some(vec![]); }
    let (mut last, mut weeks, mut at) = ([f64::NAN; 4], vec![], vec![]);
    for i in 0..=past + end {
        for k in 0..3 { if s[k][i].is_finite() { last[k] = s[k][i]; } }
        last[3] = if i < past { f64::NAN } else { x.c[i - past] }; // the fund has no price before bar 0
        let week = |j: usize| (crate::day_number(&dates[j]) + 3).div_euclid(7);
        if i + 1 < dates.len() && week(i) != week(i + 1) && last[..3].iter().all(|v| v.is_finite()) && (i < past || last[3].is_finite()) { weeks.push(last); at.push(i); }
    }
    let state = weekly_state(&weeks, fabian);
    let mut tgt = vec![0i8; past + x.c.len()];
    for (w, &i) in at.iter().enumerate() { let next = at.get(w + 1).copied().unwrap_or(tgt.len()); tgt[i..next].fill(state[w]); }
    Some(crate::books::rbtie::target_trades(x, &super::past_targets(tgt, past, from), from, end, false, "sell signal of the averages"))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    params(id)?;
    if from > to || to >= x.r.len() { return None; }
    if id == FUND { return fund_timing(x, from, to, p.get("formula").copied().unwrap_or(0.) == 1.); }
    let (buy_m, sell_m) = if id == "lwrsr_oct_apr" { ("10", "04") } else { ("04", "10") };
    let mut out = vec![];
    let mut ent: Option<usize> = None;
    for i in from..=to {
        if let Some(e) = ent {
            if month_end(x, i, sell_m) {
                out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: i, exit_px: x.c[i], reason: "last trading day of the month, close".into(),
                    entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                ent = None;
            }
        } else if month_end(x, i, buy_m) && i < to { ent = Some(i); }
    }
    if let Some(e) = ent {
        out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(),
            entry_kind: "close", signal_i: to, open: true, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod fund_tests {
    #[test]
    fn all_three_averages_must_turn_together() {
        // week 2: Industrials +3%, Transports +5%, Utilities only +5% (needs 8%); week 3 all qualify; week 4 all fall past 2/4/8%
        let w = [[100., 100., 100., 1.], [103., 105., 105., 1.], [103., 105., 109., 1.], [100., 100., 100., 1.]];
        assert_eq!(super::weekly_state(&w, false), vec![0, 0, 1, 0]);
        // the invested start is long from week 1, the flat one is not: no position until they agree
        assert_eq!(super::weekly_state(&w[..2], false), vec![0, 0]);
        // R4 #685: the two starts agree on the position before they agree on the extremes, so still no position
        let w = [[110., 110., 110., 1.], [100., 100., 105., 1.], [103., 105., 114., 1.]];
        assert_eq!(super::weekly_state(&w, false), vec![0, 0, 0]);
    }

    #[test]
    fn fabian_waits_out_a_mixed_week() {
        // first average week: the fund is above its average, Industrials and Utilities are below: neither start moves
        let mut w = vec![[100.; 4]; 38];
        w.push([99., 100., 99., 101.]);
        w.push([101.; 4]);
        let mut want = vec![0; 39];
        want.push(1);
        assert_eq!(super::weekly_state(&w, true), want);
    }
}
