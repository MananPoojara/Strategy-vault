//! Jake Bernstein, "6-2-4 Winning Strategies and Systems" report (Network Press, 2006), Key Date Seasonals, pdf pp.60-64: the four printed setup
//! records (July lean hogs, September heating oil, September soybeans, September Canadian dollar) with their trade tables. Book id `jb624`.
//! Lane K2 (Q452, 30 Nov 2026): held "needs contract histories" (H372); a contract month only names the future held over the calendar window
//! (R4 #277 (5)), Norgate &HE/&HO/&ZS/&6C continuous contracts are held (R4 #293) and the % stop is taken on the entry contract's raw price (R4 #423).
//! The stochastic-triggered system of the same lesson stays not testable (jb624_seasonal).
//! Independent check authors/conv-1123/k2q452/jb624kd_ref.py.
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{claim as c, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jb624";
/// (id, name, direction, entry month/day, exit month/day, stop %, rule text, trades, win%, period, family label)
type Kd = (&'static str, &'static str, f64, (u32, u32), (u32, u32), f64, &'static str, &'static str, &'static str, &'static str, &'static str);
const KD: &[Kd] = &[
    ("jb624_kd_hogs_0702", "July lean hogs key date · long Jul 2 to Jul 6, 1% close-only stop", 1.0, (7, 2), (7, 6), 1.0,
     "F|\"Long Jly Lean Hogs Enter: 7/2 Exit: 7/6 Stop %: 1.00\" (pdf p.60-61): 35 trades 1970-2004, 77.14% winners", "35", "77.14%", "1970-2004", "Hogs Jul 2-Jul 6"),
    ("jb624_kd_htgoil_0725", "September heating oil key date · long Jul 25 to Aug 13, 4% close-only stop", 1.0, (7, 25), (8, 13), 4.0,
     "F|\"Long Sep Htg Oil Enter: 7/25 Exit: 8/13 Stop %: 4.00\" (pdf p.61-62): 25 trades 1980-2004, 80% winners", "25", "80%", "1980-2004", "Heating oil Jul 25-Aug 13"),
    ("jb624_kd_soy_0714", "September soybeans key date · short Jul 14 to Jul 30, 5% close-only stop", -1.0, (7, 14), (7, 30), 5.0,
     "F|\"Short Sep Soybeans Enter: 7/14 Exit: 7/30 Stop%: 5.00\" (pdf p.62-63): 36 trades 1969-2004, 77.78% winners", "36", "77.78%", "1969-2004", "Soybeans Jul 14-Jul 30"),
    ("jb624_kd_cad_0717", "September Canadian dollar key date · short Jul 17 to Jul 24, 1% close-only stop", -1.0, (7, 17), (7, 24), 1.0,
     "F|\"Short Sep Canada $ Enter: 7/17 Exit: 7/24 Stop %: 1.00\" (pdf p.63-64): 28 trades 1977-2004, 82.14% winners", "28", "82.14%", "1977-2004", "Canadian dollar Jul 17-Jul 24"),
];
const NOTE: &str = "[Declared adaptations, R4 #340/#277 (5)/#423] The record is one contract month; the card runs the same calendar window on the Norgate continuous contract of the market (back-adjusted, P/L on the adjusted series, the stop % on the entry day's unadjusted close). This is the setup record as the report tables it, without the stochastic trigger the report adds before trading a setup (jb624_seasonal, not testable). [Unstated details, honest count 3 (R4 #400)] (1) the close-only stop fires when the close is at or beyond the stop level and fills at that close; (2) a year whose first bar on or after the entry date is not before the exit date takes no trade; (3) one unit, no costs. The setups were chosen by the author from history up to 2004: years to 2004 are in-sample, later years are not.";
const SHIFT: &str = "E|Enter on the close of the entry date; a date with no session moves to the next trading day (report tables, e.g. 3-Jul-1972, and p.69)";

pub fn catalogue() -> Vec<StrategyDef> {
    KD.iter().map(|k| StrategyDef { id: k.0, name: k.1, group: "Method #5 · Seasonal Key Dates", session: 0, dir: if k.2 > 0.0 { "Long" } else { "Short" },
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: Box::leak(vec![k.6, SHIFT, "X|Exit on the close of the exit date (a date with no session: the next trading day)",
            "X|\"The stop loss in % of enter price (close only stop)\" (p.58): exit on a close that is the listed % or more against the entry"].into_boxed_slice()),
        notes: NOTE, claim: c(k.7, k.8, "", k.9, "futures key date, one contract month") }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    KD.iter().find(|k| k.0 == id).map(|k| ("jb624_kd", "Key-date seasonals (6-2-4 report)", k.10))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let k = KD.iter().find(|k| k.0 == id)?;
    key_date(x, from, to, k.2, k.3, k.4, k.5)
}

/// Enter on the close of the entry date, out on the close of the exit date, close-only % stop (also used by jb30d_kd_crude_0127).
pub fn key_date(x: &Ctx, from: usize, to: usize, dir: f64, entry: (u32, u32), exit: (u32, u32), stop_pct: f64) -> Option<Vec<Trade>> {
    if from > to || to >= x.c.len() { return None; }
    let raw = crate::futures::raw_close(x)?;
    let stop = stop_pct / 100.0;
    let key = |i: usize| -> (u32, u32) { let d = &x.r[i].date; (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) };
    let year = |i: usize| &x.r[i].date[0..4];
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        if let Some(e) = cur.as_ref().map(|c| c.1) {
            let due = year(i) > year(e) || key(i) >= exit;
            let stopped = !due && dir * (x.c[i] - x.c[e]) <= -stop * raw[e]; // R4 #423: % of the entry contract's raw price
            if due || stopped { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, if due { "Exit date (close)" } else { "Close-only stop" })); }
            continue;
        }
        let first = key(i) >= entry && key(i) < exit && (year(i - 1) != year(i) || key(i - 1) < entry);
        if i < to && first { cur = Some((new_trade(dir, i, x.c[i], "close", i), i)); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, c: f64, raw: f64) -> (Row, f64) { (Row { ticker: "Lean Hogs (Norgate &HE)".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None }, raw) }
    /// The stop is a % of the UNADJUSTED entry close (adjusted 50, raw 100: 1% = 1.00 point), fires at the level, and a closed entry date moves forward.
    #[test]
    fn close_stop_is_percent_of_raw_entry_and_dates_shift() {
        let v = vec![bar("2000-06-30", 50., 100.), bar("2000-07-03", 50., 100.), bar("2000-07-05", 49.01, 99.01), bar("2000-07-06", 49.5, 99.5),
            bar("2001-07-02", 50., 100.), bar("2001-07-03", 49., 99.), bar("2001-07-06", 60., 110.)];
        let (r, raw): (Vec<Row>, Vec<f64>) = v.into_iter().unzip();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), raw);
        let t = run("jb624_kd_hogs_0702", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 3, 49.5)); // 0.99 against: no stop, exit on the exit date
        assert_eq!((t[1].legs[0].i, t[1].exit_i, t[1].exit_px), (4, 5, 49.)); // exactly 1.00 against: stopped at that close
    }
}
