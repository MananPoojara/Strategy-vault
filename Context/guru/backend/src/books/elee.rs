//! Alexander Elder, "Entries & Exits: Visits to 16 Trading Rooms" (Wiley, 2006). Book id "elee". Catalogue only.
//! Source copy: Books/Alexander Elder/(Wiley Trading) Alexander Elder - Entries & Exits_ ... (2006).pdf (its text layer
//! is a +28 character shift; decoded and read in full, numbers checked on the page images). Page refs = printed pages.
//! The book is 16 traders' discretionary case studies; the only mechanical systems are listed below. README: library/elee/.
//! elee_schutzman is coded (lane K4, 17 Dec 2026, D039403; lead order 03:51): the mechanical exit only, the visual MACD-divergence exit dropped as one counted reading. Reference authors/catalog-1214/k4/elee_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef { id, name, group, session: 0, dir, status, rules, notes,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "elee", claim: None };
    vec![
        d("elee_schutzman", "Fred Schutzman's 89-day SMA / Bollinger / 34-day channel breakout", "Ch.2 Fred Schutzman", "Long/Short",
          Status::Live,
          &["F|\"1. Define the major trend and trade only in its direction. Here we use an 89-day SMA\" (p.34)",
            "E|\"2. Place Bollinger bands one standard deviation above and one standard deviation below the MA; watch for a breakout in the direction of the MA\"",
            "E|\"3. Place lines extending forward from each 34-day high and a 34-day low; watch for a breakout in the direction of the MA\"",
            "E|\"To enter a trade, all three signals have to occur, but not necessarily at the same time: The moving average has to turn in the direction of the trade and prices have to penetrate both the Bollinger band and the 34-day line, in the same direction. For #2 and #3 the latest signal simply has to be in our favor and not against us.\" (p.34)",
            "X|\"This system has two exit rules - either an MACD divergence (we prefer to identify them visually ...) or when prices move against the trend and close on the opposite side of their 89-day MA.\" (p.36)"],
          SCHUTZMAN_NOTE),
        d("elee_testa_ema", "Ray Testa's EMA crossover (long and short)", "Ch.5 Ray Testa Jr.", "Long/Short",
          Status::NotTestable("\"I use a crossover of fairly short-term exponential moving averages\" (p.99): the EMA lengths are not given"), &[], ""),
        d("elee_fcsi", "Peter Tatarnikov's Forex Club Sentiment Index system", "Ch.13 Peter Tatarnikov", "Long/Short",
          Status::NeedsData("FCSI = 100 x long positions / all positions among Forex Club's clients, per currency, daily (proprietary, not published), plus the currencies' daily closes; the vault has neither"),
          &["F|\"FCSI = (L/T) x 100; L = the number of long positions in any currency; T = the number of all positions in any currency\" (p.227)",
            "E|\"we go short, entering the market on close if FCSI rises above 70. We go long, market on close, if FCSI falls below 30.\" (p.227-228)",
            "X|\"We cover shorts when it drops below 60 and sell longs when it rises above 40.\" (p.228)",
            "F|\"If there are fewer than 10 positions in a currency, that signal becomes suspect.\" (p.231)"],
          "\"We are up 12% for the first quarter of 2005\" (p.228). Book trade: short euro on close, covered when FCSI fell below 60 (p.229-230)."),
        d("elee_discretionary", "The other 13 trading rooms (Haskell, Perolo, Rabbani, McMahon, Appel, Brenke, Lovvorn, Buffalin, Weis, Doane, Makhmudov, Willain, Knapp)", "Ch.1-16", "Long/Short",
          Status::NotTestable("rules not fully defined: discretionary chart reading (divergences, trendlines, 'value zone', squeeze plays, Wyckoff, company financials) and Willain's trade-by-trade Effective Volume, with no complete mechanical rule (Entries & Exits p.54, p.162)"),
          &["E|e.g. Lovvorn's squeeze play: \"a pullback to the fast EMA accompanied by shrinkage ... I look for an entry when the ranges are the smallest since the pullback began\" (p.162)",
            "X|e.g. Perolo: \"take profits on half of my position at a point between half and two-thirds of the distance to the stop loss\" (p.54)"], ""),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { catalogue().into_iter().find(|d| d.id == id).map(|d| (d.id, d.name, "")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == SCH).then(|| vec![pd("ma", "Moving average length in days (printed 89)", 89., 20., 200., 1.), pd("chan", "Channel length in days (printed 34)", 34., 10., 100., 1.), pd("sd", "Bollinger band width in standard deviations (printed 1)", 1., 0.5, 3., 0.5)])
}

const SCH: &str = "elee_schutzman";
const SCHUTZMAN_NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (Ch.2, pp.34-36): '1. Define the major trend and trade only in its direction. Here we use an 89-day SMA. 2. Place Bollinger bands one standard deviation above and one standard deviation below the MA; watch for a breakout in the direction of the MA. 3. Place lines extending forward from each 34-day high and a 34-day low; watch for a breakout in the direction of the MA. To enter a trade, all three signals have to occur, but not necessarily at the same time: The moving average has to turn in the direction of the trade and prices have to penetrate both the Bollinger band and the 34-day line, in the same direction. For #2 and #3 the latest signal simply has to be in our favor and not against us.' Exits: 'either an MACD divergence (we prefer to identify them visually, even though we have written code to recognize them) or when prices move against the trend and close on the opposite side of their 89-day MA' (p.36). Counted choices: (1) a penetration is a close beyond the band (the 89-day SMA plus or minus one population standard deviation of the same 89 closes) or beyond the highest high / lowest low of the 34 days before the bar; the latest penetration of each kind sets its signal (up or down) until the opposite one; (2) the moving average has turned when it is above (below) its value one bar earlier; (3) a trade is entered at the close of the first bar on which all three signals agree after they did not (so a new entry needs the agreement to be lost and regained), the position being closed by the exit and reversed only by a later agreement the other way; (4) the MACD-divergence exit is dropped (the book's code for it is not printed), so only the close on the opposite side of the 89-day average exits (the lead's ruling, 17 Dec 03:51). Convention (R4 #404, not counted): entries and exits are filled at the close of the signal bar; no exit is checked on the entry bar. The book's only trade (Euro, 19 Apr 2002 buy at 89.12, 13 Mar 2003 sell at 107.88, p.36) was compared on 17 Dec 2026 on the Norgate Euro future (&6E x 100, unadjusted): the card enters on 19 Apr 2002, the book's date, at 88.96 (book 89.12), and exits 8 Oct 2002 at 97.44 on the close beyond the 89-day average, not 13 Mar 2003 at 107.88, because the book's exit is the MACD-divergence reading the card drops (p.36); the card still runs on stocks, ETFs and indices only. The author says the system backtested profitably with drawdowns too high and was rejected (p.36). Price only, no costs; futures in the book, indices, ETFs and stocks here.";

fn sma_sd(c: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let len = c.len();
    let (mut m, mut s) = (vec![f64::NAN; len], vec![f64::NAN; len]);
    for i in n.saturating_sub(1)..len {
        if i + 1 < n { continue; }
        let w = &c[i + 1 - n..=i];
        let mean = w.iter().sum::<f64>() / n as f64;
        m[i] = mean;
        s[i] = (w.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n as f64).sqrt();
    }
    (m, s)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != SCH || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, ch, kd) = (g("ma").round() as usize, g("chan").round() as usize, g("sd"));
    let (ma, sd) = sma_sd(&x.c, n);
    let mut out: Vec<Trade> = vec![];
    // signal state: boll, chan in {-1, 0, +1}; position (dir, entry index, price)
    let (mut boll, mut chan) = (0i8, 0i8);
    let mut was = 0i8;
    let mut pos: Option<(f64, usize, f64)> = None;
    for i in 0..=to {
        if i < n + 1 || i < ch { continue; }
        let (up, dn) = (ma[i] + kd * sd[i], ma[i] - kd * sd[i]);
        if x.c[i] > up { boll = 1; } else if x.c[i] < dn { boll = -1; }
        let hh = x.h[i - ch..i].iter().cloned().fold(f64::MIN, f64::max);
        let ll = x.l[i - ch..i].iter().cloned().fold(f64::MAX, f64::min);
        if x.c[i] > hh { chan = 1; } else if x.c[i] < ll { chan = -1; }
        let turn: i8 = if ma[i] > ma[i - 1] { 1 } else if ma[i] < ma[i - 1] { -1 } else { 0 };
        let agree: i8 = if turn != 0 && boll == turn && chan == turn { turn } else { 0 };
        let entered = i >= from && agree != 0 && agree != was;
        if let Some((d, ei, ep)) = pos {
            if (d > 0.0 && x.c[i] < ma[i]) || (d < 0.0 && x.c[i] > ma[i]) {
                out.push(crate::intraday::day_trade(d, ei, ep, i, x.c[i], "close beyond the 89-day average", "close", false));
                pos = None;
            }
        }
        if entered && pos.is_none() { pos = Some((agree as f64, i, x.c[i])); }
        was = agree;
    }
    if let Some((d, ei, ep)) = pos.take() { out.push(crate::intraday::day_trade(d, ei, ep, to, x.c[to], "open at the end of the run", "close", true)); }
    Some(out)
}

// Instrument admission: Elder, Entries & Exits ch.2 Schutzman (lane K4, 17 Dec 2026): a daily rule on stocks, ETFs and indices, US and India, as a declared application.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "elee" && def.id == SCH,
    label: "Schutzman's system is shown on Euro and cotton futures; the rule runs on stocks, ETFs and indices (daily bars), US and India, as a declared application.",
    basis: "Elder, Entries & Exits (2006) ch.2 pp.34-36; independent check authors/catalog-1214/k4/elee_ref.py",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("2020-01-01+{i:04}"), open: v, high: v + 0.5, low: v - 0.5, close: v, volume: None }).collect()
    }
    #[test]
    fn the_card_is_live_and_runs_only_by_its_own_id() {
        assert!(matches!(catalogue()[0].status, Status::Live));
        let r = rows(&vec![100.0; 150]);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("elee_testa_ema", &x, 0, 149, &Params::new()).is_none());
        assert!(run(SCH, &x, 0, 149, &Params::new()).unwrap().is_empty());
    }
    /// A long rise breaks the band and the channel with a rising average (long entry), then a sharp fall closes under the average (exit).
    #[test]
    fn a_breakout_with_a_rising_average_buys_and_a_close_under_the_average_sells() {
        let mut c: Vec<f64> = (0..120).map(|i| 100.0 + (i as f64 * 0.5).sin()).collect();
        for k in 1..=40 { c.push(100.0 + 2.0 * k as f64); }
        for k in 1..=60 { c.push(180.0 - 4.0 * k as f64); }
        let r = rows(&c);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(SCH, &x, 0, c.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().any(|z| z.dir == 1.0 && z.exit_px < z.legs[0].px + 200.0), "{t:?}");
        let l = t.iter().find(|z| z.dir == 1.0).unwrap();
        assert!(l.legs[0].i >= 120 && l.exit_i > l.legs[0].i && !l.open, "{l:?}");
        assert!(t.iter().all(|z| z.exit_i > z.legs[0].i || z.open));
    }
    /// ELEE_CSV=<us_data.csv style file> ELEE_T=<ticker> ELEE_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/elee_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("ELEE_CSV"), std::env::var("ELEE_T"), std::env::var("ELEE_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|ma=55", "ma=55"), ("|chan=20", "chan=20"), ("|sd=2", "sd=2")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(SCH, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{SCH}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
