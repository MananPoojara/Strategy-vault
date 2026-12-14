//! Sector rotation (the Indicators page's Sectors tab; /api/lab/scan?mode=sectors). Industries are NSE's own, from the
//! NIFTY 500 constituent list (niftyindices.com ind_nifty500list.csv, mounted at VAULT_SECTOR_DIR); prices are each stock's
//! C&P database bars (cp.rs). Three views, one answer:
//! - Map: per stock and calendar month, the average return, the share of years up and the median over the complete months of
//!   the window (the sector box is the median stock, computed by the page);
//! - Table: each industry's equal-weight composite (the mean daily return of its stocks, chain-linked) by month, beside NIFTY 50;
//! - Rotation: those composites against NIFTY 50 as RS-Ratio (the EMA 10 / EMA 30 trend of relative strength) and RS-Momentum
//!   (that trend against 5 bars back), an open approximation of a Relative Rotation Graph, not JdK's proprietary formula.
//! The composites are not the official NSE sector indices. Read-only: nothing here changes a backtest.
use super::{cp, json::esc, rules::LabError, universe::calendar_map};
use crate::State;
use std::{collections::{BTreeMap, BTreeSet}, path::Path, sync::{Arc, Mutex, OnceLock}};

type Query = BTreeMap<String, String>;
pub const FILE: &str = "ind_nifty500list.csv";
/// A daily stock return beyond this is taken as a data or corporate-action break and left out of the composites.
const MAX_DAILY: f64 = 0.4;
/// Official NSE indices on the engine shown beside the industry composites (Table and Rotation only).
pub const INDICES: &[(&str, &str)] = &[("Nifty Bank", "NIFTYBANK"), ("Nifty Midcap 100", "NIFTYMIDCAP100")];
/// The bars back RS-Momentum compares RS-Ratio with. Rotation returns every bar of the window (the page plays it back).
const RRG_LAG: usize = 5;
pub const NOTES: [&str; 3] = [
    "Industries: NSE's NIFTY 500 constituent list. Prices: the C&P database. Complete calendar months only; the month the data is still in is left out.",
    "A sector's composite is the equal-weight mean of its stocks' daily returns, chain-linked; it is not the official NSE sector index (Nifty Bank and Nifty Midcap 100 are the official indices). Daily moves beyond ±40% are left out as data breaks.",
    "Rotation: RS-Ratio = 100 × EMA(10) / EMA(30) of the composite's strength against NIFTY 50; RS-Momentum = 100 × RS-Ratio / RS-Ratio 5 bars back (100 = in line): an open approximation of a Relative Rotation Graph.",
];

fn inv(m: impl Into<String>) -> LabError { LabError::Invalid(m.into()) }
fn need(m: impl Into<String>) -> LabError { LabError::NeedsData(m.into()) }

/// "YYYY-MM" (or a full date) -> months since year 0.
pub fn month_index(s: &str) -> Option<i32> {
    let (y, m) = (s.get(0..4)?.parse::<i32>().ok()?, s.get(5..7)?.parse::<i32>().ok()?);
    (s.as_bytes().get(4) == Some(&b'-') && (1..=12).contains(&m)).then_some(y * 12 + m - 1)
}
pub fn month_name(i: i32) -> String { format!("{:04}-{:02}", i.div_euclid(12), i.rem_euclid(12) + 1) }

/// Symbol -> (company, industry) from NSE's list (quoted fields allowed).
pub fn parse_industries(text: &str) -> Result<Vec<(String, String, String)>, String> {
    let split = |line: &str| -> Vec<String> {
        let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
        for ch in line.chars() {
            match ch { '"' => quoted = !quoted, ',' if !quoted => out.push(std::mem::take(&mut cur).trim().to_string()), c => cur.push(c) }
        }
        out.push(cur.trim().to_string());
        out
    };
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head = split(lines.next().ok_or("empty file")?.trim_start_matches('\u{feff}'));
    let col = |name: &str| head.iter().position(|h| h.eq_ignore_ascii_case(name)).ok_or(format!("no {name} column"));
    let (c, i, s) = (col("Company Name")?, col("Industry")?, col("Symbol")?);
    let rows: Vec<_> = lines.map(split).filter(|r| r.len() > c.max(i).max(s) && !r[s].is_empty() && !r[i].is_empty())
        .map(|r| (r[s].clone(), r[c].clone(), r[i].clone())).collect();
    if rows.is_empty() { return Err("no stock rows".into()); }
    Ok(rows)
}

/// One stock: its month-end closes by month index and its average traded value per session over its last year.
pub struct StockMonths { pub symbol: String, pub name: String, pub industry: String, pub closes: BTreeMap<i32, f64>, pub turnover: f64 }
impl StockMonths {
    pub fn new(symbol: &str, name: &str, industry: &str, date: &[String], close: &[f64], volume: Option<&[f64]>) -> StockMonths {
        let mut closes = BTreeMap::new();
        for (d, c) in date.iter().zip(close) { if let Some(m) = month_index(d) { if c.is_finite() && *c > 0. { closes.insert(m, *c); } } }
        // a year before the stock's last session, as the date string compares
        let turnover = match (date.last(), volume) {
            (Some(last), Some(v)) => {
                let from = format!("{:04}{}", last[..4].parse::<i32>().unwrap_or(0) - 1, &last[4..]);
                let (s, n) = date.iter().zip(close).zip(v).filter(|((d, _), _)| **d > from).fold((0., 0usize), |(s, n), ((_, c), v)| (s + c * v, n + 1));
                if n > 0 { s / n as f64 } else { 0. }
            }
            _ => 0.,
        };
        StockMonths { symbol: symbol.into(), name: name.into(), industry: industry.into(), closes, turnover }
    }
    /// The return of month `m` (close to close), when both month ends are present.
    pub fn ret(&self, m: i32) -> Option<f64> { Some(self.closes.get(&m)? / self.closes.get(&(m - 1))? - 1.) }
}

/// A calendar month's statistics over the window: n years, mean %, % of years up, years up, median %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell { pub n: usize, pub avg: f64, pub win: f64, pub up: usize, pub med: f64 }
pub fn cell(rs: &[f64]) -> Option<Cell> {
    if rs.is_empty() { return None; }
    let n = rs.len();
    let mut s = rs.to_vec(); s.sort_by(|a, b| a.total_cmp(b));
    let med = if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2. };
    let up = rs.iter().filter(|r| **r > 0.).count();
    Some(Cell { n, avg: rs.iter().sum::<f64>() / n as f64 * 100., win: up as f64 / n as f64 * 100., up, med: med * 100. })
}
/// The 12 calendar months and the pooled 13th, each from the window's months outside the excluded years; a month needs
/// `min` years (the pooled cell twelve times that) or it is empty.
pub fn cells(s: &StockMonths, months: &[i32], min: usize) -> Vec<Option<Cell>> {
    let mut by = vec![Vec::new(); 12];
    for &m in months { if let Some(r) = s.ret(m) { by[m.rem_euclid(12) as usize].push(r); } }
    let pooled: Vec<f64> = by.iter().flatten().copied().collect();
    by.iter().map(|rs| if rs.len() >= min { cell(rs) } else { None })
        .chain(std::iter::once(if pooled.len() >= min * 12 { cell(&pooled) } else { None })).collect()
}

/// Equal-weight composite levels on the reference sessions: 100 at an industry's first return, then each session the mean
/// of its stocks' returns that day (NaN before the first).
pub fn composite(sum: &[f64], count: &[usize]) -> Vec<f64> {
    let mut level = f64::NAN;
    sum.iter().zip(count).map(|(s, n)| {
        if *n > 0 { level = if level.is_nan() { 100. } else { level } * (1. + s / *n as f64); }
        level
    }).collect()
}

fn ema(xs: &[f64], n: usize) -> Vec<f64> {
    let k = 2. / (n as f64 + 1.);
    let mut e = f64::NAN;
    xs.iter().map(|x| { if x.is_finite() { e = if e.is_nan() { *x } else { e + k * (x - e) }; } e }).collect()
}
/// RS-Ratio and RS-Momentum of `level` against `bench` on the same bars: relative strength RS = 100 × level / bench; RS-Ratio =
/// 100 × EMA(RS, 10) / EMA(RS, 30), its trend (above 100: outrunning the benchmark); RS-Momentum = 100 × RS-Ratio / RS-Ratio
/// `lag` bars back, the trend's own direction. NaN until 30 bars of RS.
pub fn rrg(level: &[f64], bench: &[f64], lag: usize) -> (Vec<f64>, Vec<f64>) {
    let rs: Vec<f64> = level.iter().zip(bench).map(|(l, b)| if l.is_finite() && *b > 0. { 100. * l / b } else { f64::NAN }).collect();
    let (fast, slow) = (ema(&rs, 10), ema(&rs, 30));
    let first = rs.iter().position(|x| x.is_finite()).unwrap_or(rs.len());
    let ratio: Vec<f64> = (0..rs.len()).map(|i| if i >= first + 29 { 100. * fast[i] / slow[i] } else { f64::NAN }).collect();
    let mom = (0..ratio.len()).map(|i| if i >= lag && ratio[i - lag].is_finite() { 100. * ratio[i] / ratio[i - lag] } else { f64::NAN }).collect();
    (ratio, mom)
}

/// Days since 1970-01-01 of a YYYY-MM-DD date.
fn days(d: &str) -> Option<i64> {
    let (y, m, day) = (d.get(0..4)?.parse::<i64>().ok()?, d.get(5..7)?.parse::<i64>().ok()?, d.get(8..10)?.parse::<i64>().ok()?);
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let doe = y - era * 400;
    Some(era * 146097 + doe * 365 + doe / 4 - doe / 100 + (153 * m + 2) / 5 + day - 1 - 719468)
}
/// Day of the week, 0 = Monday.
fn weekday(d: &str) -> Option<i64> { days(d).map(|x| (x + 3).rem_euclid(7)) }
/// The sessions that close their (Monday-to-Sunday) week, and the last session.
pub fn week_ends(dates: &[String]) -> Vec<usize> {
    let week = |d: &str| days(d).map(|x| (x + 3).div_euclid(7));
    (0..dates.len()).filter(|&i| i + 1 == dates.len() || week(&dates[i]) != week(&dates[i + 1])).collect()
}

struct Base {
    key: String, data_end: String, end_month: i32,
    stocks: Vec<StockMonths>, missing: Vec<String>,
    dates: Vec<String>, nifty: Vec<f64>, levels: BTreeMap<String, Vec<f64>>,
}
static CACHE: OnceLock<Mutex<Option<Arc<Base>>>> = OnceLock::new();

fn industries_file() -> Result<Vec<(String, String, String)>, LabError> {
    let dir = std::env::var("VAULT_SECTOR_DIR").map_err(|_| need("sector map: this engine has no NSE industry list (VAULT_SECTOR_DIR)"))?;
    let text = std::fs::read_to_string(Path::new(&dir).join(FILE)).map_err(|_| need(format!("sector map: {FILE} is not in the engine's sector data")))?;
    parse_industries(&text).map_err(|e| need(format!("sector map: {FILE}: {e}")))
}

fn base(st: &State) -> Result<Arc<Base>, LabError> {
    let reference = crate::native_benchmark(crate::baskets::Market::India);
    let ctx = st.ctxs.get(reference).ok_or_else(|| need(format!("{reference} (the sector map's calendar and benchmark) is not on this engine")))?;
    let cat = cp::catalogue().ok_or_else(|| need("sector map: the C&P price database is not on this engine"))?;
    let list = industries_file()?;
    let key = format!("{}|{}|{}", ctx.r.len(), ctx.r.last().map_or("", |r| r.date.as_str()), list.len());
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Some(b) = cache.lock().unwrap().as_ref().filter(|b| b.key == key) { return Ok(b.clone()); }
    let dates: Vec<String> = ctx.r.iter().map(|r| r.date.clone()).collect();
    let nifty: Vec<f64> = ctx.r.iter().map(|r| r.close).collect();
    let mut by_ticker: BTreeMap<&str, &cp::Stock> = BTreeMap::new();
    for l in cat.lists.values() { for s in &l.stocks { by_ticker.entry(s.ticker.as_str()).or_insert(s); } }
    let names: BTreeSet<&str> = list.iter().map(|r| r.2.as_str()).collect();
    let mut sums: BTreeMap<&str, (Vec<f64>, Vec<usize>)> = names.iter().map(|n| (*n, (vec![0.; dates.len()], vec![0; dates.len()]))).collect();
    let (mut stocks, mut missing, mut data_end) = (Vec::new(), Vec::new(), String::new());
    for (symbol, name, industry) in &list {
        let Some(s) = by_ticker.get(symbol.as_str()) else { missing.push(symbol.clone()); continue };
        let Ok((b, _)) = s.read() else { missing.push(symbol.clone()); continue };
        if b.date.is_empty() { missing.push(symbol.clone()); continue; }
        if *b.date.last().unwrap() > data_end { data_end = b.date.last().unwrap().clone(); }
        let at = calendar_map(&dates, &b.date);
        let (sum, count) = sums.get_mut(industry.as_str()).unwrap();
        for t in 1..dates.len() {
            if let (Some(k), Some(j)) = (at[t], at[t - 1]) {
                let r = b.close[k] / b.close[j] - 1.;
                if r.is_finite() && r.abs() <= MAX_DAILY { sum[t] += r; count[t] += 1; }
            }
        }
        stocks.push(StockMonths::new(symbol, name, industry, &b.date, &b.close, b.volume.as_deref()));
    }
    if stocks.is_empty() { return Err(need("sector map: no stock of the NSE list has C&P prices")); }
    // the newest complete month: the data reaches that month's last reference session and the calendar has moved past it
    let last_in = |m: i32| dates.iter().rfind(|d| month_index(d) == Some(m));
    let m_end = month_index(&data_end).unwrap();
    let end_month = if last_in(m_end).is_some_and(|d| *d == data_end) && dates.last().is_some_and(|d| *d > data_end) { m_end } else { m_end - 1 };
    let mut levels: BTreeMap<String, Vec<f64>> = sums.into_iter().map(|(n, (s, c))| (n.to_string(), composite(&s, &c))).collect();
    // two official NSE indices the engine holds join the Table and the Rotation graph beside the composites
    for (name, ticker) in INDICES {
        if let Some(c) = st.ctxs.get(*ticker) {
            let own: Vec<String> = c.r.iter().map(|r| r.date.clone()).collect();
            let at = calendar_map(&dates, &own);
            let mut last = f64::NAN;
            levels.insert(name.to_string(), at.iter().map(|k| { if let Some(k) = k { last = c.r[*k].close; } last }).collect());
        }
    }
    let b = Arc::new(Base { key, data_end, end_month, stocks, missing, dates, nifty, levels });
    *cache.lock().unwrap() = Some(b.clone());
    Ok(b)
}

fn num(x: f64, digits: i32) -> String { if x.is_finite() { let p = 10f64.powi(digits); format!("{}", (x * p).round() / p) } else { "null".into() } }

pub fn sectors_json(st: &State, q: &Query) -> Result<String, LabError> {
    let b = base(st)?;
    // the window: the last `years` complete years of months, or from / to (YYYY-MM) inside the data
    let years: i32 = match q.get("years").filter(|v| !v.is_empty()) {
        None => 10,
        Some(v) => v.parse().ok().filter(|y| (1..=40).contains(y)).ok_or_else(|| inv("years must be a whole number from 1 to 40"))?,
    };
    let month = |k: &str| -> Result<Option<i32>, LabError> {
        q.get(k).filter(|v| !v.is_empty()).map(|v| month_index(v).ok_or_else(|| inv(format!("{k} must be YYYY-MM")))).transpose()
    };
    let to = month("to")?.map_or(b.end_month, |m| m.min(b.end_month));
    let from = month("from")?.unwrap_or(to - years * 12 + 1);
    if from > to { return Err(inv("from must be on or before to")); }
    let exclude: BTreeSet<i32> = q.get("exclude").map_or(Ok(BTreeSet::new()), |v| v.split(',').filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().parse::<i32>().map_err(|_| inv("exclude lists years, e.g. 2008,2020"))).collect())?;
    let months: Vec<i32> = (from..=to).filter(|m| !exclude.contains(&m.div_euclid(12))).collect();
    let span_years = ((to - from + 1) as f64 / 12.).ceil() as usize - exclude.iter().filter(|y| (from.div_euclid(12)..=to.div_euclid(12)).contains(y)).count();
    let min = (span_years / 2).max(2);

    // Map: stocks traded in the last year, by industry
    let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut mapped = 0;
    for s in b.stocks.iter().filter(|s| s.turnover > 0.) {
        let c = cells(s, &months, min).iter().map(|c| c.map_or("null".into(), |c| format!("[{},{},{},{},{}]", num(c.avg, 3), num(c.win, 1), c.n, c.up, num(c.med, 3)))).collect::<Vec<_>>().join(",");
        by.entry(&s.industry).or_default().push(format!("{{\"symbol\":\"{}\",\"name\":\"{}\",\"turnover\":{},\"cells\":[{c}]}}", esc(&s.symbol), esc(&s.name), num(s.turnover, 0)));
        mapped += 1;
    }
    let industries = by.iter().map(|(i, ss)| format!("{{\"industry\":\"{}\",\"stocks\":[{}]}}", esc(i), ss.join(","))).collect::<Vec<_>>().join(",");

    // Table: each composite's and NIFTY 50's month returns, month by month across the window
    let month_end: BTreeMap<i32, usize> = b.dates.iter().enumerate().filter_map(|(i, d)| month_index(d).map(|m| (m, i))).collect();
    let mret = |xs: &[f64], m: i32| -> f64 { match (month_end.get(&m), month_end.get(&(m - 1))) { (Some(&i), Some(&j)) => xs[i] / xs[j] - 1., _ => f64::NAN } };
    let series = |xs: &[f64]| format!("[{}]", months.iter().map(|&m| num(mret(xs, m) * 100., 3)).collect::<Vec<_>>().join(","));
    let table = format!("{{\"months\":[{}],\"nifty\":{},\"sectors\":{{{}}}}}", months.iter().map(|m| format!("\"{}\"", month_name(*m))).collect::<Vec<_>>().join(","),
        series(&b.nifty), b.levels.iter().map(|(n, l)| format!("\"{}\":{}", esc(n), series(l))).collect::<Vec<_>>().join(","));

    // Rotation: daily and weekly tails up to the data's last session
    let last = b.dates.iter().rposition(|d| *d <= b.data_end).unwrap_or(0);
    // the axes warm up on the bars before the window; the answer starts at the window's first month
    let start = format!("{}-01", month_name(from));
    let rot = |idx: &[usize]| -> String {
        let pick = |xs: &[f64]| idx.iter().map(|&i| xs[i]).collect::<Vec<f64>>();
        let bench = pick(&b.nifty);
        let from = idx.iter().position(|&i| b.dates[i] >= start).unwrap_or(0);
        let arr = |v: &[f64]| format!("[{}]", v[from..].iter().map(|x| num(*x, 2)).collect::<Vec<_>>().join(","));
        let sectors = b.levels.iter().map(|(n, l)| { let (r, m) = rrg(&pick(l), &bench, RRG_LAG); format!("\"{}\":{{\"ratio\":{},\"mom\":{}}}", esc(n), arr(&r), arr(&m)) })
            .collect::<Vec<_>>().join(",");
        format!("{{\"dates\":[{}],\"sectors\":{{{sectors}}}}}", idx[from..].iter().map(|&i| format!("\"{}\"", b.dates[i])).collect::<Vec<_>>().join(","))
    };
    let daily: Vec<usize> = (0..=last).collect();
    let weekly: Vec<usize> = week_ends(&b.dates[..=last]);

    let list = |v: Vec<String>| v.iter().map(|n| format!("\"{}\"", esc(n))).collect::<Vec<_>>().join(",");
    Ok(format!("{{\"label\":\"{}\",\"kind\":\"lab_sectors\",\"data_end\":\"{}\",\"window\":{{\"start\":\"{}\",\"end\":\"{}\",\"months\":{},\"years\":{span_years},\"min_years\":{min},\"latest\":\"{}\"}},\"exclude\":[{}],\"stocks\":{mapped},\"industries\":[{industries}],\"table\":{table},\"rotation\":{{\"daily\":{},\"weekly\":{}}},\"missing\":[{}],\"notes\":[{}]}}",
        super::rules::LABEL, b.data_end, month_name(from), month_name(to), months.len(), month_name(b.end_month),
        exclude.iter().map(|y| y.to_string()).collect::<Vec<_>>().join(","), rot(&daily), rot(&weekly), list(b.missing.clone()), list(NOTES.map(String::from).to_vec())))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dates(n: usize) -> Vec<String> {
        // weekdays from Mon 2024-01-01
        let mut out = vec![]; let mut d = 0;
        while out.len() < n { let s = civil(19723 + d); if weekday(&s).unwrap() < 5 { out.push(s); } d += 1; }
        out
    }
    fn civil(z: i64) -> String {
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        format!("{:04}-{:02}-{:02}", if m <= 2 { y + 1 } else { y }, m, d)
    }
    #[test] fn months_and_weekdays() {
        assert_eq!((month_index("2024-03-15"), month_name(month_index("2026-12").unwrap())), (Some(2024 * 12 + 2), "2026-12".to_string()));
        assert_eq!(month_index("2024-13"), None);
        assert_eq!((weekday("2024-01-01"), weekday("2026-12-01")), (Some(0), Some(1))); // Monday, Tuesday
        let d = dates(15); // three full weeks
        assert_eq!(week_ends(&d), vec![4, 9, 14]);
    }
    #[test] fn nse_list_parses_with_quoted_names() {
        let t = "\u{feff}Company Name,Industry,Symbol,Series,ISIN Code\nABB India Ltd.,Capital Goods,ABB,EQ,X\n\"Bajaj Finance, Ltd.\",Financial Services,BAJFINANCE,EQ,Y\n";
        let r = parse_industries(t).unwrap();
        assert_eq!(r, vec![("ABB".into(), "ABB India Ltd.".into(), "Capital Goods".into()), ("BAJFINANCE".into(), "Bajaj Finance, Ltd.".into(), "Financial Services".into())]);
        assert!(parse_industries("Symbol,Industry\n").is_err());
    }
    #[test] fn calendar_month_cells_average_count_and_pool() {
        // month-end closes: 100 at Dec 2019, then +10% every January and -5% every other month, 2020-2023
        let mut date = vec!["2019-12-31".to_string()]; let mut close = vec![100.];
        for y in 2020..2024 { for m in 1..=12 { let c = *close.last().unwrap() * if m == 1 { 1.1 } else { 0.95 }; date.push(format!("{y}-{m:02}-28")); close.push(c); } }
        let s = StockMonths::new("X", "X Ltd", "Metals", &date, &close, Some(&vec![1000.; date.len()]));
        let months: Vec<i32> = (month_index("2020-01").unwrap()..=month_index("2023-12").unwrap()).collect();
        let c = cells(&s, &months, 2);
        let jan = c[0].unwrap();
        assert_eq!((jan.n, jan.up, jan.win), (4, 4, 100.));
        assert!((jan.avg - 10.).abs() < 1e-9 && (jan.med - 10.).abs() < 1e-9);
        let feb = c[1].unwrap();
        assert!((feb.avg + 5.).abs() < 1e-9 && feb.win == 0.);
        let pooled = c[12].unwrap();
        assert_eq!((pooled.n, pooled.up), (48, 4));
        // too few years for the window: empty
        assert!(cells(&s, &months, 5).iter().all(Option::is_none));
        // turnover: the last year's average close × volume
        assert!(s.turnover > 0.);
    }
    #[test] fn composite_chains_the_mean_return_and_rrg_centres_on_100() {
        let l = composite(&[0., 0.02, 0.0, -0.03], &[0, 2, 1, 3]);
        assert!(l[0].is_nan() && (l[1] - 101.).abs() < 1e-9 && (l[2] - 101.).abs() < 1e-9 && (l[3] - 101. * 0.99).abs() < 1e-9);
        // a sector that outruns its benchmark steadily: RS-Ratio above 100; the same pace: momentum near 100
        let n: usize = 60;
        let bench: Vec<f64> = (0..n).map(|i| 100. + i as f64 * 0.1).collect();
        let lead: Vec<f64> = (0..n).map(|i| 100. * 1.002f64.powi(i as i32)).collect();
        let (ratio, mom) = rrg(&lead, &bench, 5);
        assert!(ratio[..29].iter().all(|x| x.is_nan()) && ratio[n - 1] > 100.);
        assert!(mom[n - 1].is_finite() && mom[n - 1] > 99.);
        // in line with the benchmark: both axes at 100
        let (r2, m2) = rrg(&bench, &bench, 5);
        assert!((r2[n - 1] - 100.).abs() < 1e-9 && (m2[n - 1] - 100.).abs() < 1e-9);
    }
}
