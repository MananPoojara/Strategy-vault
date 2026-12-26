//! Eryk Lewinson, "Python for Finance Cookbook" (2nd ed., Packt 2022), chapter 12 (pdf pp.546-593; catalogue row D060586). Book id `lewpf`. Lane K1 (R4 #548).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;
use super::msws::{rsi, sma};

pub const REVIEWED: &[&str] = &["lewpf_sma20", "lewpf_rsi", "lewpf_bb", "lewpf_sma_x"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

macro_rules! note { () => { "[Declared adaptation, R4 #340; library defaults the book does not state are listed per card; unverified] The book (ch.12, backtrader recipes) tests each rule on one US stock or on bitcoin (AAPL, META, MSFT, BTC-USD); the book's 2021 windows and Bitcoin are not held (AAPL, MSFT and META end 2020-09-11), so the cards run on the chosen ETF or index and the book's printed figures are not reproduced. Signals on the daily close, filled at the next open (backtrader's market order); the engine's own costs replace the book's commission." }; }

fn d(id: &'static str, name: &'static str, group: &'static str, dir: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "lewpf", rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        d("lewpf_sma20", "Lewinson 20-day SMA: long above, out below (next open)", "Ch.12 Backtesting trading strategies (pp.546-564)", "Long only",
          &["E|\"When the close price becomes higher than the 20-day SMA, buy one share.\" (p.554)",
            "X|\"When the close price becomes lower than the 20-day SMA and we have a share, sell it.\" (p.554)"], concat!(note!(), " Not stated by the book: the 20-day average includes today's close; a close equal to it changes nothing. The position follows the book's printed code (p.558), which decides over the sentence \"becomes higher\": it buys on any bar that closes above the average while no share is held, not only on the bar of the crossing. The book prints for AAPL 2021: 1,000 -> 1,048.01 (p.559).")),
        d("lewpf_rsi", "Lewinson RSI(14) long/short: cross of 30 up / 70 down, out at 50", "Ch.12 Backtesting trading strategies (pp.565-574)", "Long/Short",
          &["E|\"Enter a long position if the RSI crosses the lower threshold (standard value of 30) upward\"; \"Enter a short position if the RSI crosses the upper threshold (standard value of 70) downward\" (p.566)",
            "X|\"exit the position when the RSI becomes larger than the middle level (value of 50)\"; short: \"when the RSI becomes smaller than 50\" (p.566)"], concat!(note!(), " Not stated by the book: Wilder smoothing of the RSI (simple-average start); a cross means at or beyond the level yesterday and past it today. The book prints for META 2021, one share, 0.1% commission: 1,000 -> 1,042.56 (p.568).")),
        d("lewpf_bb", "Lewinson Bollinger(20,2): buy the cross up through the lower band, sell the cross down through the upper", "Ch.12 Backtesting trading strategies (pp.575-583)", "Long only",
          &["E|\"Buy when the price crosses the lower Bollinger band upward.\" (p.575)",
            "X|\"Sell (only if stocks are in possession) when the price crosses the upper Bollinger band downward.\" (p.575)"], concat!(note!(), " Bands: 20-day SMA +/- 2 standard deviations. Not stated by the book: population standard deviation; average and deviation include today's close; a cross means at or beyond the band yesterday and past it today. The book prints for MSFT 2021: 10,000 -> 12,668.27 (p.579); its all-in share count int(cash/open) and 0.1% commission are not modelled.")),
        d("lewpf_sma_x", "Lewinson 20/50-day SMA crossover, long only (next open)", "Ch.12 Backtesting trading strategies (pp.584-592)", "Long only",
          &["E|\"If the fast MA crosses over the slow one upward, we allocate 70% of available cash\" (20-day and 50-day SMA, p.585)",
            "X|\"If the fast MA crosses over the slow one downward, we sell all the BTC we have.\" (p.585)"], concat!(note!(), " The book prints for BTC-USD 2020-2021: 10,000 -> 43,547.99, +335% against +555% for holding (pp.588-590). The text says 70% of available cash (p.585); the book's code uses order_target_percent(0.7), 70% of portfolio value. Neither is modelled: the card holds a full position. Not stated by the book: the averages include today's close; a cross means at or beyond the slow average yesterday and past it today.")),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "lewpf_sma20" => ("lewpf_sma20", "Lewinson 20-day SMA", "20-day SMA"),
        "lewpf_rsi" => ("lewpf_rsi", "Lewinson RSI 30/70, exit 50", "RSI 30/70, exit 50"),
        "lewpf_bb" => ("lewpf_bb", "Lewinson Bollinger 20, 2", "Bollinger 20, 2"),
        "lewpf_sma_x" => ("lewpf_sma_x", "Lewinson SMA 20/50 cross", "SMA 20/50 cross"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "lewpf_sma20" => vec![p("n", "SMA length (20 days)", 20., 2., 200., 1.)],
        "lewpf_rsi" => vec![p("n", "RSI length (14)", 14., 2., 50., 1.), p("lo", "Long entry level (30)", 30., 5., 50., 1.), p("hi", "Short entry level (70)", 70., 50., 95., 1.), p("mid", "Exit level (50)", 50., 30., 70., 1.)],
        "lewpf_bb" => vec![p("n", "Band length (20 days)", 20., 5., 200., 1.), p("k", "Standard deviations (2)", 2., 0.5, 4., 0.1)],
        "lewpf_sma_x" => vec![p("fast", "Fast SMA (20)", 20., 2., 100., 1.), p("slow", "Slow SMA (50)", 50., 5., 250., 1.)],
        _ => return None,
    })
}

/// Position wanted at each close (1, -1, 0), from the previous position and that close's signals.
pub fn targets(id: &str, c: &[f64], g: &dyn Fn(&str) -> f64) -> Vec<i8> {
    let len = |k: &str| g(k).round().max(2.) as usize;
    let mut tgt = vec![0i8; c.len()];
    let (mut a, mut b, mut up, mut lo) = (vec![], vec![], vec![], vec![]);
    match id {
        "lewpf_sma20" => a = sma(c, len("n")),
        "lewpf_rsi" => a = rsi(c, len("n")),
        "lewpf_sma_x" => { a = sma(c, len("fast")); b = sma(c, len("slow")); }
        _ => {
            let (n, k) = (len("n"), g("k"));
            let m = sma(c, n);
            up = vec![f64::NAN; c.len()];
            lo = up.clone();
            for i in n - 1..c.len() {
                let sd = (c[i + 1 - n..=i].iter().map(|v| (v - m[i]).powi(2)).sum::<f64>() / n as f64).sqrt();
                (up[i], lo[i]) = (m[i] + k * sd, m[i] - k * sd);
            }
        }
    }
    for i in 1..c.len() {
        let was = tgt[i - 1];
        // comparisons with NaN (warm-up) are false, so nothing changes there
        tgt[i] = match id {
            "lewpf_sma20" => if c[i] > a[i] { 1 } else if c[i] < a[i] { 0 } else { was },
            "lewpf_rsi" => match was {
                1 => if a[i] > g("mid") { 0 } else { 1 },
                -1 => if a[i] < g("mid") { 0 } else { -1 },
                _ => if a[i - 1] <= g("lo") && a[i] > g("lo") { 1 } else if a[i - 1] >= g("hi") && a[i] < g("hi") { -1 } else { 0 },
            },
            "lewpf_bb" => if was == 0 { (c[i - 1] <= lo[i - 1] && c[i] > lo[i]) as i8 } else { !(c[i - 1] >= up[i - 1] && c[i] < up[i]) as i8 },
            _ => if was == 0 { (a[i - 1] <= b[i - 1] && a[i] > b[i]) as i8 } else { !(a[i - 1] >= b[i - 1] && a[i] < b[i]) as i8 },
        };
    }
    tgt
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    Some(target_trades(x, &targets(id, &x.c, &g), from, to, true, "exit signal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows() -> Vec<Row> {
        (0..900).map(|i| { let f = i as f64; let c = 100. + 12. * (f / 23.).sin() + 4. * (f / 3.1).cos();
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1., low: c - 1., close: c, volume: None } }).collect()
    }
    #[test]
    fn every_card_trades_at_the_open_after_its_signal() {
        let r = rows();
        let x = Ctx::new(&r, &r, &[]);
        for id in REVIEWED {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(t.len() > 3, "{id}");
            let v = targets(id, &x.c, &|k| params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
            for z in &t { let e = z.legs[0].i; assert!(z.legs[0].px == r[e].open && v[e - 1] == z.dir as i8 && v[e - 2] != v[e - 1], "{id}"); }
            assert_eq!(*id == "lewpf_rsi", t.iter().any(|z| z.dir < 0.), "{id}");
        }
    }
    #[test]
    #[ignore]
    fn lewpf_dump() {
        let (Ok(out), Ok(tk)) = (std::env::var("LEWPF_DUMP"), std::env::var("LEWPF_TICKER")) else { return };
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(f64::NAN);
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/us_data.csv").unwrap().lines().skip(1) {
            let mut q = false;
            let l: String = l.chars().filter_map(|ch| match ch { '"' => { q = !q; None } ',' if q => None, _ => Some(ch) }).collect();
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            let date = if d[0].len() == 4 { c[1].to_string() } else { format!("{}-{}-{}", d[2], d[1], d[0]) };
            r.push(Row { ticker: tk.clone(), date, open: num(c[2]), high: num(c[3]), low: num(c[4]), close: num(c[5]), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut o = String::new();
        for id in REVIEWED {
            for z in run(id, &x, 0, r.len() - 1, &Params::new()).unwrap() {
                o += &format!("{id}\t{}\t{}\t{}\t{:.4}\t{:.4}\n", z.dir as i8, r[z.legs[0].i].date, r[z.exit_i].date, z.legs[0].px, z.exit_px);
            }
        }
        std::fs::write(out, o).unwrap();
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "lewpf" && reviewed(def.id),
    label: "Lewinson's chapter 12 rules are price-only daily rules shown on single US stocks and bitcoin; here they run on stocks, indices and ETFs, US and India (adaptation).",
    basis: "Eryk Lewinson, Python for Finance Cookbook, 2nd ed., ch.12 (pdf pp.546-593); independent check authors/conv-1123/lewpf/lewpf_ref.py",
};
