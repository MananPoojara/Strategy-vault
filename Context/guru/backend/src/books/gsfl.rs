//! Gary Smith, "How I Trade for a Living" (Wiley 1999; research share Vikas/Study Material/g/Gary Smith - How I Trade for a Living; catalogue row D001230). Book id `gsfl`. Chapter 16 "A Dynamite S&P Day
//! Trade System", System #1, Monday/Tuesday Opening Range Breakout (printed p.210-211): trade only Mondays and Tuesdays; buy at the open plus 30% of the average true range of the past 10 trading days, sell
//! short at the open minus 60% of it; 300-point stop; exit on the close if not stopped; a reversal system (occasionally two trades a day); true range ignores Globex and uses the previous close
//! (p.211). Lane K3 (16 Dec 2026). Independent reference authors/conv-1123/K3/gsfl_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "gsfl";
const ID: &str = "gsfl_mtorb";
const REF_PX: f64 = 1300.;
pub const SECTORS: [&str; 9] = ["XLB", "XLE", "XLF", "XLI", "XLK", "XLP", "XLU", "XLV", "XLY"];

const NOTE: &str = "[Declared adaptation (R4 #340/#364/#380) + 4 counted unstated choices (#339/#400)] The book trades the S&P 500 futures day session in 1996-1998 and prints the Futures Truth result of the system (264 trades, 43.2% winners, average trade $367 after $100 costs, 1996-1998); this card runs SPY (the tradable S&P 500 ETF) one-minute bars from 2000, as the labelled ETF application of the futures rule (R4 #340; a cash index cannot substitute for futures prices, so SPX is not offered); the printed 1996-1998 figures cannot be reproduced and are not compared. (1) The '300-point stop' is Futures Truth's S&P convention of hundredths of an index point (300 = 3.00 index points, $1,500 at $500 a point; consistent with the printed average win of $1,765), carried price-relative: stop = 3.00 x previous close / 1,300 (the 1998 S&P level; SPY is about a tenth of the index, so the ratio is kept). (2) 'Average true range of the past 10 trading days' = the simple mean of the ten daily true ranges before the day, each = max(high, previous close) - min(low, previous close) (the book's definition, p.211). (3) The reversal: each side can be entered once a day by its stop level (buy stop at open + 30% ATR, sell stop at open - 60% ATR); after a stop-out the opposite side can still be entered when its level is touched; a minute that touches both levels with no position = no trade. (4) Same-minute stop-and-reverse is not taken: after a stop-out inside a minute the opposite side is looked for from the NEXT minute (documented, conservative). Session open = the first one-minute bar's open; fills at the level or at the minute's open when it opened through; stop before level in one minute = the stop; the position is closed at the last minute's close. Mondays and Tuesdays only (calendar weekday of the date); no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: ID, name: "Monday/Tuesday opening range breakout: buy open + 30% ATR(10), sell short open - 60% ATR(10), fixed stop, out on the close", group: "S&P day trade systems", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"With this system you trade only on Mondays and Tuesdays\" (p.210)",
            "E|\"You go long (buy) at the opening price plus 30 percent of the average true range of the past 10 trading days in the S&P. You sell short at the opening price minus 60 percent of the average true range of the past 10 trading days\" (p.210-211)",
            "X|\"You use a 300-point stop and exit your position market on close if not stopped out. This isn't a retracement system, but it is a reversal system, where occasionally you might make two trades daily\"; true range = the higher of the previous close or today's high minus the lower of the previous close or today's low, ignoring Globex (p.211)",
        ],
        notes: NOTE, claim: None },
        d("gsfl_vbottom", "V-bottom: down all session, back to unchanged, buy the close", "Long", &[],
            &["F|SPY only", "E|\"V-bottom reversals occur intraday where the Dow has been in decidedly negative territory the entire trading session, down at least .75 percent, and then makes a furious comeback, closing either near the unchanged level or, preferably, up for the day\" (p.115-116); traded after a down day", "X|out on the close if the next session does not follow through, afterwards on a 3 to 4 percent reaction from the high (p.155, p.176-177)"],
            "3 unstated choices: (1) the session must stay below the prior close until 14:00; (2) follow-through = the next close above the entry close; (3) 3.5% off the highest close (book 3-4%). SPY stands for the Dow (declared). Runs on SPY only."),
        d("gsfl_late_surge", "Late-day surge after a choppy session, buy the close", "Long", &[],
            &["F|SPY only", "E|\"late-day upside surge patterns ... normally occur during the last 2 to 2 1/2 hours in a trading day that has seen trendless and choppy price action ... a close of at least .50 percent above the prior day's close ... only when it comes after a down day\" (p.116)", "X|out on the close if the next session does not follow through, afterwards on a 3 to 4 percent reaction from the high (p.155, p.176-177)"],
            "4 unstated choices: (1) the surge window is the last 2.5 hours; (2) choppy = price within 0.25% of the prior close when the window starts; (3) follow-through = the next close above the entry close; (4) 3.5% off the highest close. SPY stands for the Dow (declared). Runs on SPY only."),
        d("gsfl_friday", "Friday strength in Dow and Nasdaq 100, buy the close", "Long", &["GSFL.QQQ"],
            &["F|DIA only", "E|\"Stronger-than-average strength on a Friday is expected to be followed by more strength on Monday\" (p.116); \"I buy on the close of any Friday when the Dow and Nasdaq 100 both close up 0.[digit cut off] percent or more\" (What Works in Online Trading pdf p.112)", "X|out on the close if the next session does not follow through, afterwards on a 3 to 4 percent reaction from the high (p.155, p.176-177)"],
            "3 unstated choices: (1) 0.75% (the printed digit is unreadable in the scan); (2) follow-through = the next close above the entry close; (3) 3.5% off the highest close. DIA and QQQ stand for the Dow and Nasdaq 100. Runs on DIA only."),
        d("gsfl_monday_break", "Friday weakness that does not carry over to Monday, buy Monday close", "Long", &[],
            &["F|DIA only", "E|\"A Friday-to-Monday momentum break pattern occurs when the expected strength or weakness on Friday doesn't carry over to Monday\" (p.116). Long only: the author has one sell-side pattern", "X|out on the close if the next session does not follow through, afterwards on a 3 to 4 percent reaction from the high (p.155, p.176-177)"],
            "3 unstated choices: (1) \"extremely weak\" Friday = down 1.5% or more; (2) follow-through = the next close above the entry close; (3) 3.5% off the highest close. DIA stands for the Dow. A Friday holiday gives no signal. Printed days: on the Dow index all three fall 1.5% or more; on DIA 18 Oct 1999 signals, 25 Jan 1999 does not (DIA fell 0.88%, the Dow 1.55%) and 12 Jan 1998 is before DIA data. Runs on DIA only."),
        d("gsfl_quarter_end", "Small caps over the last trading day of the quarter", "Long", &[],
            &["F|IWM only", "E|\"long small-cap growth on the last trading day of each quarter\", bought the day before (What Works in Online Trading pdf p.126; How I Trade p.114)", "X|out on the close of the last trading day of the quarter (p.114)"],
            "1 unstated choice: IWM stands for the small-cap growth fund. Option two=1 buys two days before the last day (How I Trade p.114 calls it best). IWM data starts May 2000, so the ten quarters to March 1999 in the book were not checked. Runs on IWM only."),
        d("gsfl_thanksgiving_sector", "Friday before Thanksgiving: the strongest sector near its 52-week high, sell the fifth day of January", "Long", &[],
            &["F|sector ETFs XLB XLE XLF XLI XLK XLP XLU XLV XLY", "E|\"buy a fund on the Friday before Thanksgiving that is trading at or near its 52-week highs and has had strong momentum over the prior four weeks\" (pdf p.165)", "X|out on the fifth trading day of January (pdf p.165)"],
            "4 unstated choices: (1) near the high = within 2% of the highest close of 252 days; (2) one sector, the strongest of those near their high over 20 days; (3) fill at Friday's close; (4) out at the fifth January day, the earliest the book names (it says not to hurry). Sector ETFs stand in for sector funds (declared). Trades only the ETF that wins: run it on each of the nine."),
        d("gsfl_january_sector", "January barometer: the strongest sector of the first six days, held four months", "Long", &[],
            &["F|sector ETFs XLB XLE XLF XLI XLK XLP XLU XLV XLY", "E|\"invested in the sector that shows the most momentum (percentage gain) over the first five to seven trading days of the new year\" (pdf p.163)", "X|held two to six months (pdf p.163)"],
            "3 unstated choices: (1) 6 days (book 5 to 7); (2) held 4 months (book 2 to 6); (3) fill at the sixth day's close. Sector ETFs stand in for sector funds (declared); the picks the book prints for 1994-1999 are mostly older than these ETFs. Trades only the ETF that wins: run it on each of the nine."),
        d("gsfl_eqpcr_75", "CBOE equity-only put/call ratio 0.75 or higher: buy for one year", "Long/Short", &["CBOE_EQ_PCR"],
            &["F|SPY only", "E|\"In its entire history ... only 11 times that the daily equity-only put/call ratio has hit .75 or higher ... one year out. Factoring out multiple signals ... within 30 days of each other\" (p.83)", "X|out after one year (p.83)"],
            "2 unstated choices: (1) fill at the signal day's close; (2) \"one year out\" = the first close a calendar year later. SPY stands for the S&P 500. Ratio data is held 2003-10 to 2019-10, so none of the printed signals can be checked, and 0.75 is reached far more often than in the book (11 times in the whole history it quotes; 626 of 3967 days held from 2004 on). Option levels=1: buy at 0.90 or more, sell short below 0.40 (Fosback levels quoted by Ford, Trade Like a Pro, pdf p.222-223). Runs on SPY only."),
    ]
}

fn d(id: &'static str, name: &'static str, dir: &'static str, needs_series: &'static [&'static str], rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Momentum patterns", session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series, book: BOOK, rules, notes, claim: None }
}

/// The tradable instruments each daily card runs on.
pub fn home(id: &str) -> Option<&'static [&'static str]> {
    match id { "gsfl_vbottom" | "gsfl_late_surge" | "gsfl_eqpcr_75" => Some(&["SPY"]), "gsfl_friday" | "gsfl_monday_break" => Some(&["DIA"]), "gsfl_quarter_end" => Some(&["IWM"]),
        "gsfl_thanksgiving_sector" | "gsfl_january_sector" => Some(&SECTORS), _ => None }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { 
    let (label, m) = match id {
        ID => ("Smith S&P day trade system", "Monday/Tuesday opening range breakout"),
        "gsfl_vbottom" => ("Smith V-bottom", "close"), "gsfl_late_surge" => ("Smith late-day surge", "close"), "gsfl_friday" => ("Smith Friday strength", "close"),
        "gsfl_monday_break" => ("Smith Monday momentum break", "close"), "gsfl_quarter_end" => ("Smith quarter-end small caps", "close"), "gsfl_thanksgiving_sector" => ("Smith Thanksgiving sector", "close"), "gsfl_january_sector" => ("Smith January sector", "close"), "gsfl_eqpcr_75" => ("Smith put/call 0.75", "close"),
        _ => return None,
    };
    Some((if id == ID { "gsfl" } else { family(id) }, label, m))
}
fn family(id: &str) -> &'static str { match id { "gsfl_vbottom" => "gsfl_vbottom", "gsfl_late_surge" => "gsfl_late_surge", "gsfl_friday" => "gsfl_friday", "gsfl_thanksgiving_sector" => "gsfl_thanksgiving_sector", "gsfl_january_sector" => "gsfl_january_sector", "gsfl_monday_break" => "gsfl_monday_break", "gsfl_quarter_end" => "gsfl_quarter_end", _ => "gsfl_eqpcr_75" } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if home(id).is_some() {
        let mut v = match id {
            "gsfl_vbottom" => vec![p("depth", "Low at least this far under the prior close, percent (printed 0.75)", 0.75, 0.5, 2.0, 0.25), p("until", "Below the prior close until this hour (New York)", 14., 11., 15., 0.5), p("near", "May close this far under unchanged, percent", 0., 0., 0.25, 0.05)],
            "gsfl_late_surge" => vec![p("gain", "Close above the prior close, percent (printed 0.50)", 0.5, 0.25, 1.5, 0.25), p("hours", "Surge window, hours (book 2 to 2.5)", 2.5, 2., 2.5, 0.5), p("band", "Choppy: within this of the prior close when the window starts, percent", 0.25, 0.1, 1.0, 0.05)],
            "gsfl_friday" => vec![p("up", "Both up at least, percent", 0.75, 0.25, 2.0, 0.25)],
            "gsfl_monday_break" => vec![p("fall", "Friday down at least, percent", 1.5, 0.5, 3.0, 0.25)],
            "gsfl_quarter_end" => vec![p("two", "1 = buy two days before the last day", 0., 0., 1., 1.)],
            "gsfl_thanksgiving_sector" => vec![p("near", "Within this many percent of the 52-week high (book: at or near)", 2., 0., 5., 1.)],
            "gsfl_january_sector" => vec![p("days", "First trading days of the year (book 5 to 7)", 6., 5., 7., 1.), p("months", "Months held (book 2 to 6)", 4., 2., 6., 1.)],
            _ => vec![p("levels", "0 = buy at 0.75; 1 = buy at 0.90, sell short below 0.40", 0., 0., 1., 1.)],
        };
        if momentum(id) {
            v.push(p("off", "Out on this reaction from the highest close, percent (book 3 to 4)", 3.5, 3., 4., 0.5));
            v.push(p("scale", "1 = start with a third, add a third at +1% and +2%", 0., 0., 1., 1.));
            v.push(p("selling_day", "1 = sell half on a true selling day, the rest on a second within a week", 0., 0., 1., 1.));
        }
        return Some(v);
    }
    if id != ID { return None; }
    Some(vec![p("pruitt", "1 = Pruitt: every weekday, plus entries on a retracement from 75% to 25% of the prior true range around the pivot", 0., 0., 1., 1.), p("up", "Long trigger, share of ATR(10) above the open (printed 0.30)", 0.30, 0.1, 1.0, 0.05), p("dn", "Short trigger, share of ATR(10) below the open (printed 0.60)", 0.60, 0.1, 1.0, 0.05),
              p("stop", "Stop in index points at 1,300 (printed 300 hundredths = 3.00)", 3., 1., 8., 0.5)])
}

/// the cards that share the momentum exit and its options
fn momentum(id: &str) -> bool { matches!(id, "gsfl_vbottom" | "gsfl_late_surge" | "gsfl_friday" | "gsfl_monday_break") }

/// day of week of a YYYY-MM-DD date, 0 = Monday
fn weekday(d: &str) -> Option<u32> {
    let y: i32 = d.get(0..4)?.parse().ok()?; let m: i32 = d.get(5..7)?.parse().ok()?; let dd: i32 = d.get(8..10)?.parse().ok()?;
    let (yy, mm) = if m < 3 { (y - 1, m + 12) } else { (y, m) };
    let k = yy % 100; let j = yy / 100;
    let h = (dd + (13 * (mm + 1)) / 5 + k + k / 4 + j / 4 + 5 * j) % 7; // 0 = Saturday
    Some(((h + 5) % 7) as u32)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if home(id).is_some() { return Some(daily(id, x, from, to, p)); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (u, dn, sp) = (g("up", 0.30), g("dn", 0.60), g("stop", 3.));
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    let pruitt = g("pruitt", 0.) == 1.;
    for i in from.max(11)..=to {
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        if !pruitt && !matches!(weekday(date), Some(0) | Some(1)) { continue; }
        let Some(day) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let m: Vec<Bar1> = day.into_iter().filter(|b| b.m >= open).collect();
        if m.is_empty() { continue; }
        let atr = (i - 10..i).map(|t| x.h[t].max(x.c[t - 1]) - x.l[t].min(x.c[t - 1])).sum::<f64>() / 10.;
        let o = m[0].o;
        let (upl, dnl) = (o + u * atr, o - dn * atr);
        let stop_d = sp * x.c[i - 1] / REF_PX;
        let (mut long_done, mut short_done) = (false, false);
        // Pruitt: trigger at the prior pivot +/- 75% of the prior true range, entry back at pivot +/- 25% (p.221)
        let pivot = (x.h[i - 1] + x.l[i - 1] + x.c[i - 1]) / 3.;
        let tr = x.h[i - 1].max(x.c[i - 2]) - x.l[i - 1].min(x.c[i - 2]);
        let (mut armed_s, mut armed_l, mut re_long, mut re_short) = (false, false, false, false);
        let mut pos: Option<(f64, f64, f64)> = None; // (dir, entry, stop)
        let mut j = 0usize;
        while j < m.len() {
            let b = &m[j];
            // a trigger counts from the next minute on: the order inside one minute is unknown
            let (was_s, was_l) = (armed_s, armed_l);
            armed_s |= pruitt && b.h >= pivot + 0.75 * tr;
            armed_l |= pruitt && b.l <= pivot - 0.75 * tr;
            if let Some((d, ep, st)) = pos {
                let hit = if d > 0. { b.l <= st } else { b.h >= st };
                if hit {
                    let xp = if d > 0. { b.o.min(st) } else { b.o.max(st) };
                    out.push(day_trade(d, i, ep, i, xp, "stop", "stop", false));
                    pos = None;
                }
                j += 1;
                continue;
            }
            let (bu, bd) = (!long_done && b.h >= upl, !short_done && b.l <= dnl);
            if bu && bd { break; }
            if bu { long_done = true; let ep = b.o.max(upl); pos = Some((1., ep, ep - stop_d)); }
            else if bd { short_done = true; let ep = b.o.min(dnl); pos = Some((-1., ep, ep + stop_d)); }
            else if was_l && !re_long && b.h >= pivot - 0.25 * tr { re_long = true; let ep = b.o.max(pivot - 0.25 * tr); pos = Some((1., ep, ep - stop_d)); }
            else if was_s && !re_short && b.l <= pivot + 0.25 * tr { re_short = true; let ep = b.o.min(pivot + 0.25 * tr); pos = Some((-1., ep, ep + stop_d)); }
            // the entry minute: the stop is tested inside it as well
            if let Some((d, ep, st)) = pos {
                if (d > 0. && b.l <= st) || (d < 0. && b.h >= st) {
                    out.push(day_trade(d, i, ep, i, st, "stop", "stop", false));
                    pos = None;
                }
            }
            j += 1;
        }
        if let Some((d, ep, _)) = pos { out.push(day_trade(d, i, ep, i, m[m.len() - 1].c, "day end", "stop", false)); }
    }
    Some(out)
}

fn leg(i: usize, px: f64, w: f64) -> Leg { Leg { i, px, w } }

fn daily(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let c = &x.c;
    let up = |i: usize| c[i] / c[i - 1] - 1.;
    let day = |i: usize| weekday(&x.r[i].date);
    let month = |i: usize| x.r[i].date.get(5..7).unwrap_or("");
    let pcr = x.series("CBOE_EQ_PCR");
    let qqq = x.series("GSFL.QQQ");
    let mut counted: Option<usize> = None; // last put/call signal that counted
    let sectors: Option<Vec<&[f64]>> = SECTORS.iter().map(|s| x.series(&format!("GSFL.{s}"))).collect();
    let signal = |i: usize, counted: &mut Option<usize>| -> f64 {
        let yes = match id {
            "gsfl_vbottom" => {
                let pc = c[i - 1];
                if !(c[i - 1] < c[i - 2] && x.l[i] <= pc * (1. - g("depth", 0.75) / 100.) && c[i] >= pc * (1. - g("near", 0.) / 100.)) { false } else {
                    let until = (g("until", 14.) * 60.) as u16;
                    let early: Vec<f64> = crate::intraday_w2b::day(x, i).map_or(vec![], |m| m.iter().filter(|z| (570..until).contains(&z.m)).map(|z| z.h).collect());
                    !early.is_empty() && early.iter().all(|&h| h < pc)
                }
            }
            "gsfl_late_surge" => {
                let pc = c[i - 1];
                if !(c[i - 1] < c[i - 2] && c[i] >= pc * (1. + g("gain", 0.5) / 100.)) { false } else {
                    let start = 960 - (g("hours", 2.5) * 60.) as u16;
                    let at = crate::intraday_w2b::day(x, i).and_then(|m| m.iter().filter(|z| (570..start).contains(&z.m)).last().map(|z| z.c));
                    at.is_some_and(|a| (a / pc - 1.).abs() <= g("band", 0.25) / 100.)
                }
            }
            "gsfl_friday" => day(i) == Some(4) && qqq.is_some_and(|q| up(i) >= g("up", 0.75) / 100. && q[i] / q[i - 1] - 1. >= g("up", 0.75) / 100.),
            "gsfl_monday_break" => day(i - 1) == Some(4) && up(i - 1) <= -g("fall", 1.5) / 100. && up(i) > 0.,
            "gsfl_quarter_end" => {
                // entry the day before the last trading day of a quarter (two=1: two days before)
                let last = i + 1 + g("two", 0.) as usize;
                last + 1 <= to && matches!(month(last), "03" | "06" | "09" | "12") && month(last + 1) != month(last)
            }
            "gsfl_thanksgiving_sector" => {
                // Friday 16-22 November = the Friday before the fourth Thursday
                let dom: u32 = x.r[i].date.get(8..10).and_then(|v| v.parse().ok()).unwrap_or(0);
                month(i) == "11" && day(i) == Some(4) && (16..=22).contains(&dom) && i >= 251 && sectors.as_ref().is_some_and(|f| {
                    let near = |s: &[f64]| s[i] >= s[i - 251..=i].iter().cloned().fold(f64::MIN, f64::max) * (1. - g("near", 2.) / 100.);
                    let mom = |s: &[f64]| s[i] / s[i - 20] - 1.;
                    near(c) && mom(c) > 0. && f.iter().all(|s| !near(s) || mom(s) <= mom(c))
                })
            }
            "gsfl_january_sector" => {
                let n = g("days", 6.) as usize;
                i >= n && month(i) == "01" && month(i - n) == "12" && month(i + 1 - n) == "01" && sectors.as_ref().is_some_and(|f| f.iter().all(|s| s[i] / s[i - n] <= c[i] / c[i - n]))
            }
            "gsfl_eqpcr_75" => {
                let Some(r) = pcr else { return 0. };
                let alt = g("levels", 0.) == 1.;
                let d = if r[i] >= if alt { 0.90 } else { 0.75 } { 1. } else if alt && r[i] < 0.40 { -1. } else { 0. };
                if d == 0. || counted.is_some_and(|k| days_between(&x.r[k].date, &x.r[i].date) <= 30) { return 0.; }
                *counted = Some(i);
                return d;
            }
            _ => false,
        };
        if yes { 1. } else { 0. }
    };
    let four: Option<Vec<&[f64]>> = ["GSFL.DIA", "GSFL.SPY", "GSFL.QQQ", "GSFL.IWM"].iter().map(|n| x.series(n)).collect();
    // after two weeks of rising prices, Dow, S&P, Nasdaq 100 and Russell all down 1%+, or three down 1.5%+ and the fourth 0.75%+
    let selling = |k: usize| four.as_ref().is_some_and(|f| {
        let r: Vec<f64> = f.iter().map(|s| s[k] / s[k - 1] - 1.).collect();
        k >= 11 && f[0][k - 1] > f[0][k - 11] && r.iter().all(|&v| v <= -0.0075) && (r.iter().all(|&v| v <= -0.01) || r.iter().filter(|&&v| v <= -0.015).count() >= 3)
    });
    let mut out = vec![];
    let mut free = 0;
    for i in 2..=to {
        let d = signal(i, &mut counted);
        if d == 0. || i < from.max(free) || i >= to { continue; }
        let e = c[i];
        let scale = g("scale", 0.) == 1.;
        let mut legs = vec![leg(i, e, if scale { 1. / 3. } else { 1. })];
        let (mut peak, mut done) = (e, None);
        let sells = g("selling_day", 0.) == 1. && momentum(id);
        let mut half: Option<usize> = None; // bar of the first true selling day
        for k in i + 1..=to {
            let why = match id {
                "gsfl_quarter_end" => (k == i + 1 + g("two", 0.) as usize).then_some("last day of the quarter"),
                "gsfl_eqpcr_75" => (days_between(&x.r[i].date, &x.r[k].date) >= 365).then_some("one year"),
                // fifth trading day of January
                "gsfl_thanksgiving_sector" => (k >= 5 && month(k - 4) == "01" && month(k - 5) == "12").then_some("fifth day of January"),
                "gsfl_january_sector" => {
                    let ym = |t: usize| { let d = &x.r[t].date; (d[0..4].parse::<i32>().unwrap_or(0) * 12 + d[5..7].parse::<i32>().unwrap_or(0), d[8..10].parse::<i32>().unwrap_or(0)) };
                    let ((a, ad), (b, bd)) = (ym(i), ym(k));
                    let m = g("months", 4.) as i32;
                    (b - a > m || (b - a == m && bd >= ad)).then_some("months held")
                }
                _ => {
                    peak = peak.max(c[k]);
                    if k == i + 1 && c[k] <= e { Some("no follow-through") } else if c[k] <= peak * (1. - g("off", 3.5) / 100.) { Some("reaction from the high") } else { None }
                }
            };
            if let Some(w) = why { done = Some((k, w)); break; }
            if sells && selling(k) {
                match half { None => half = Some(k), Some(f) if k - f <= 5 => { done = Some((k, "second true selling day")); break; } _ => {} }
            }
            while scale && legs.len() < 3 && c[k] >= e * (1. + 0.01 * legs.len() as f64) { legs.push(leg(k, c[k], 1. / 3.)); }
        }
        let (k, why) = done.unwrap_or((to, "open"));
        let exits = half.filter(|&f| f < k).map_or(vec![], |f| vec![(f, c[f], 0.5), (k, c[k], 0.5)]);
        let px = if exits.is_empty() { c[k] } else { exits.iter().map(|z| z.1 * z.2).sum() };
        out.push(Trade { dir: d, legs, exit_i: k, exit_px: px, reason: why.into(), entry_kind: "close", signal_i: k, open: done.is_none(), exits });
        free = if done.is_some() { k } else { to };
    }
    out
}

/// calendar days from one YYYY-MM-DD to another
fn days_between(a: &str, b: &str) -> i64 {
    let n = |s: &str| -> i64 {
        let v = |r: std::ops::Range<usize>| s.get(r).and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
        let (mut y, m, d) = (v(0..4), v(5..7), v(8..10));
        if m <= 2 { y -= 1; }
        y * 365 + y / 4 - y / 100 + y / 400 + (153 * ((m + 9) % 12) + 2) / 5 + d
    };
    n(b) - n(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gsfl_weekday_and_empty() {
        assert_eq!(weekday("2026-12-14"), Some(0)); // a Monday
        assert_eq!(weekday("2026-12-16"), Some(2));
        assert_eq!(days_between("2023-12-31", "2024-03-01"), 61);
        assert_eq!(days_between("2025-03-05", "2026-03-05"), 365);
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
