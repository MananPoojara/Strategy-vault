// Guru backtest API — Rust does the computation only, returns JSON; the UI lives in ../frontend.
// std only, same style as Context/main.rs.
//   cargo run --release -- [idx_data.csv] [port=8090] [india_vix dir]
#![recursion_limit = "256"] // the futures card lists are one long iterator chain
mod books;
mod fut1; // R4 #416: India day-trade cards on the NIFTY / NIFTYBANK FUT1 minutes
mod nse_firing; // R4 #347 / Q20: NSE vs NYSE firing-rate line on every NSE twin card
mod nse_holidays; // R4 #364: NSE closures derived from the NIFTY 50 bars
mod nse_expiry; // lane CV6 (R4 #340): NSE monthly option expiry derived from the held NIFTY chain
mod us_distribution_notes; // R4 #755/#757: basket card note text
mod us_filler_notes; // R4 #779/#784: data rule on days without trading
mod release; // lane M3 (R4 #346): extra_data series keyed by their ReleaseDate
mod futures; // lane F1 (R4 #293): Norgate continuous futures
mod spread; // lane P1: two-leg spread positions
mod jobs;
mod summary_store; // PERF item 1 (1 Dec 2026): precomputed default summaries served from the release's capture files
mod connors;
mod carry;
mod plots; // user 24 Dec 2026: indicator lines a strategy decided on, handed over for the backtest page
mod family_split; // R4 #386 / Q390: family grouping split for families of distinct printed systems
mod readiness;
mod gate;
mod accounting;
mod baskets;
mod basket_portfolio;
mod basket_jobs; // Q511 (A)(2): background basket runs with progress
mod instrument_policy;
mod trade_validation;
mod unit_exposure_report;
mod unit_exposure_arithmetic;
mod unit_exposure_detail;
mod pristine_daily;
mod pristine_spans;
mod pristine_report;
mod pristine_controller;
mod pristine_stats;
mod pristine_wire;
mod pristine_request;
mod pristine_transport;
mod pristine_http;
mod pristine_api;
mod intraday; // intraday phase 1: real 1-minute bars (one day at a time)
mod nyse_early; // R4 #737: official NYSE early closes
mod intraday_w2b; // ---- intraday wave 2b block: more same-day rules on 1-minute bars ---- end intraday wave 2b block ----
mod intraday_w3; // intraday wave 3 (K24): TD Demand Line break on 1-minute bars
mod intraday_ep; // intraday EP1/EP2 (K39): N-minute bars from the 1-minute file
mod intraday_ep6; // EP6 (K59, #243): the shared minute-order resolver for daily-bar rules
mod second; // EP4 (K51, decision #223): a second instrument aligned to the traded one
mod optw1; // lane F2 (R4 #293): NIFTY weekly options on real 1-minute prices (Singhal's option rules)
mod options; // options phase 2: real EOD option chains (one day at a time) + held-contract mark-to-market account

// Source-prefix loading and exact account work are serialized for this owner.
// Metadata stays responsive, and concurrent requests receive a retry response.
static PRISTINE_RESEARCH_SLOT: std::sync::Mutex<()> = std::sync::Mutex::new(());

use connors::{Ctx, Params, Status, Trade};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool,Ordering};
use std::sync::{Arc,OnceLock};

#[derive(Clone, Debug)]
pub struct Row {
    pub ticker: String,
    pub date: String, // YYYY-MM-DD
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: Option<f64>,
}

/// Q-1219a (R4 #505 (f)): a multi-unit account trade lists its allocation (a multiple of the starting account value 1), so the site equity can be rebuilt from the export. Results unchanged.
fn with_unit_allocation(mut json:String,alloc:Option<f64>)->String{
    if let Some(a)=alloc {json.pop();let _=write!(json,",\"allocation\":{},\"allocation_basis\":\"Unit allocation of the multi-unit account (decision 211): a multiple of the starting account value 1, sized when the position's first unit filled; the unit's account P&L = allocation x ret\"}}",full_precision_trade_return(a));}
    json
}
#[cfg(test)]
mod guru_ownership_tests {
    use super::*;
    #[test]
    fn catalogues_are_separate_and_unsupported_ross_methods_have_no_claims() {
        let connors = guru_catalogue("connors");
        let ross = guru_catalogue("ross");
        assert!(!connors.is_empty());
        assert!(!ross.is_empty());
        assert!(connors.iter().all(|d| !d.book.starts_with("jr_")));
        assert!(connors.iter().all(|d| d.book != books::chande::BOOK));
        assert!(ross.iter().all(|d| d.book.starts_with("jr_")));
        // only the reviewed Joe Ross rules (books::joe_ross_rules, and lane K80's two Trading by the Minute day trades,
        // books::jrtbtm::INTRA) run; the source references stay held, nothing claims a book result
        let runs = |id: &str| books::joe_ross_rules::reviewed(id) || books::jrtbtm::INTRA.contains(&id) || books::jrtbtm::DAILY.contains(&id);
        assert!(ross.iter().all(|d| d.claim.is_none() && (d.status != Status::Live || runs(d.id))));
        assert_eq!(ross.iter().filter(|d| d.status == Status::Live).count(), books::joe_ross_rules::REVIEWED.len() + books::joe_ross_at4::REVIEWED.len() + books::jrtbtm::INTRA.len() + books::jrtbtm::DAILY.len());
        assert!(guru_catalogue("unknown").is_empty());
        let chande= guru_catalogue("chande");
        assert_eq!(chande.len(),5);
        assert!(chande.iter().all(|d|d.book==books::chande::BOOK && d.claim.is_none()));
    }
    #[test]
    fn caller_cannot_override_the_route_owner() {
        let q = BTreeMap::from([("_guru".into(), "connors".into())]);
        assert_eq!(owned_query(&q, "ross").get("_guru").unwrap(), "ross");
    }
}

const BENCHMARK: &str = "NIFTY 50"; // Liquidity Filter denominator (course used the S&P 500)

// ---------------------------------------------------------------- data

/// DD-MM-YYYY (Indian default), YYYY-MM-DD or D/M/YYYY -> YYYY-MM-DD.
fn normalize_date(s: &str) -> Option<String> {
    let p: Vec<i64> = s.trim().split(|c| c == '-' || c == '/').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
    if p.len() != 3 {
        return None;
    }
    let (y, d, m) = if p[0] > 31 { (p[0], p[2], p[1]) } else { (p[2], p[0], p[1]) };
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

// parse_csv_fields / parse_csv_number: copied verbatim from Context/main.rs
// (quoted fields, "22,331.40"-style thousands separators).
fn parse_csv_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && matches!(chars.peek(), Some('"')) {
                    current.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }

    fields.push(current.trim().to_string());
    fields
}

fn parse_csv_number(value: &str) -> Result<f64, std::num::ParseFloatError> {
    value.trim_matches('"').replace(',', "").parse::<f64>()
}

/// NYSE full-closure days (2001-09-11..14, Sandy 2012-10-29/30, Bush 2018-12-05, Carter 2025-01-09). A US index bar on such
/// a day with open = high = low = close and no volume is a vendor carry-forward, not a session (us_data.csv: SPX 2001-09-11,
/// flat 1092.54, volume 0); it is skipped at load. The data file itself is untouched.
fn phantom_closure_bar(ticker: &str, date: &str, ohlc: [f64; 4], volume: Option<f64>) -> bool {
    const CLOSED: &[&str] = &["2001-09-11", "2001-09-12", "2001-09-13", "2001-09-14", "2012-10-29", "2012-10-30", "2018-12-05", "2025-01-09"];
    matches!(ticker, "SPX" | "NDX" | "DJI") && CLOSED.contains(&date) && volume.is_none() && ohlc.iter().all(|&v| v == ohlc[0])
}

/// R4 #963: 46 of 53 us_data.csv tickers store prices as 32-bit numbers (102.58999633789062 for 102.59), which hides exact
/// ties. A value that is exactly a 32-bit number is read as the shortest price (0 to 4 decimals) with that 32-bit form
/// (above 1,024 several 4-decimal numbers share it); any other value stays.
fn f32_price(v: f64) -> f64 {
    if v as f32 as f64 != v { return v; }
    (0..=4).map(|d| 10f64.powi(d)).map(|m| (v * m).round() / m).find(|&p| p as f32 as f64 == v).unwrap_or(v)
}

fn load_csv(path: &str) -> Result<BTreeMap<String, Vec<Row>>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().ok_or("empty csv")?.split(',').map(str::trim).collect();
    let col = |n: &str| head.iter().position(|h| *h == n).ok_or(format!("column {n} missing"));
    let (ti, di, oi, hi, li, ci) = (col("Ticker")?, col("Date")?, col("Open")?, col("High")?, col("Low")?, col("Close")?);
    let vi = col("Volume").ok();
    let mut out: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    let mut dropped = 0;
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let f = parse_csv_fields(line);
        let num = |i: usize| f.get(i).and_then(|v| parse_csv_number(v).ok());
        let price = |i: usize| num(i).map(f32_price);
        let (Some(date), Some(o), Some(h), Some(l), Some(c)) =
            (f.get(di).and_then(|d| normalize_date(d)), price(oi), price(hi), price(li), price(ci))
        else {
            dropped += 1;
            continue;
        };
        let volume = vi.and_then(num).filter(|v| *v > 0.0);
        let ticker = f[ti].clone();
        if phantom_closure_bar(&ticker, &date, [o, h, l, c], volume) {
            eprintln!("skipped phantom bar {ticker} {date} (NYSE closed; flat {c}, volume 0)");
            continue;
        }
        out.entry(ticker.clone()).or_default().push(Row { ticker, date, open: o, high: h, low: l, close: c, volume });
    }
    for rows in out.values_mut() {
        rows.sort_by(|a, b| a.date.cmp(&b.date));
        rows.dedup_by(|a, b| a.date == b.date);
    }
    if dropped > 0 {
        eprintln!("warning: dropped {dropped} unparseable rows");
    }
    Ok(out)
}

/// India VIX 1-minute files (Ticker,Date,Time,Expiry,Open,High,Low,Close,...[,Padding Flag])
/// -> daily OHLC: open = first minute, high/low = extremes, close = last minute.
/// Rows with Padding Flag = 1 are vendor fillers, not prints, so they are skipped.
fn load_vix_dir(dir: &str) -> Vec<Row> {
    let mut bars: BTreeMap<(String, String), [f64; 4]> = BTreeMap::new(); // (date, time) dedups file overlap
    let mut identity:Option<String>=None;
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    for e in entries.flatten().filter(|e| e.path().extension().map_or(false, |x| x == "csv")) {
        let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().unwrap_or("").split(',').map(str::trim).collect();
        let col = |n: &str| head.iter().position(|h| *h == n);
        let (Some(si), Some(di), Some(ti), Some(oi), Some(hi), Some(li), Some(ci)) = (col("Ticker"), col("Date"), col("Time"), col("Open"), col("High"), col("Low"), col("Close")) else { continue };
        let pad = col("Padding Flag");
        for line in lines {
            let f: Vec<&str> = line.split(',').collect();
            if pad.and_then(|p| f.get(p)).map_or(false, |v| v.trim() == "1") {
                continue;
            }
            let num = |i: usize| f.get(i).and_then(|v| v.trim().parse::<f64>().ok());
            let (Some(d), Some(t), Some(o), Some(h), Some(l), Some(c)) = (f.get(di).and_then(|d| normalize_date(d)), f.get(ti), num(oi), num(hi), num(li), num(ci)) else { continue };
            let Some(symbol)=f.get(si).map(|s|s.trim()).filter(|s|!s.is_empty()) else {return Vec::new()};
            if identity.as_deref().is_some_and(|old|old!=symbol){eprintln!("warning: volatility source contains mixed instrument identities; admission disabled");return Vec::new();}
            if identity.is_none(){identity=Some(symbol.into());}
            bars.insert((d, t.trim().to_string()), [o, h, l, c]);
        }
    }
    // The 09:15 bar of India VIX repeats the previous close (NSE's opening print): it keeps the day's open but does not set
    // the high/low when later minutes exist (it set the low on 78% of days). Daily one-bar files are unaffected.
    let mut out: Vec<Row> = Vec::new();
    let mut open_print = false;
    for ((date, time), [o, h, l, c]) in bars {
        match out.last_mut() {
            Some(r) if r.date == date => {
                if open_print {
                    (r.high, r.low, open_print) = (h, l, false);
                } else {
                    r.high = r.high.max(h);
                    r.low = r.low.min(l);
                }
                r.close = c;
            }
            _ => {
                open_print = identity.as_deref()==Some("INDIA VIX")&&time.starts_with("09:15");
                out.push(Row { ticker: identity.clone().unwrap_or_default(), date, open: o, high: h, low: l, close: c, volume: None });
            }
        }
    }
    out
}

/// K4 (K8 review of rgc_fund_djia): the direction of the last discount change, built from the whole file, so a price
/// history that starts after a change still knows it (-1 cut, +1 raise).
fn discount_moves(out: &mut BTreeMap<(String, String), BTreeMap<String, f64>>) {
    let Some(levels) = out.get(&("*".to_string(), "BOU_DISCOUNT".to_string())) else { return };
    let (mut prev, mut dir, mut moves) = (f64::NAN, f64::NAN, BTreeMap::new());
    for (date, &v) in levels {
        if v != prev && prev.is_finite() { dir = if v < prev { -1.0 } else { 1.0 }; }
        prev = v;
        if dir.is_finite() { moves.insert(date.clone(), dir); }
    }
    release::mark("BOU_DISCOUNT_MOVE");
    out.insert(("*".to_string(), "BOU_DISCOUNT_MOVE".to_string()), moves);
}

/// External data (extra_data/): `<SERIES>.csv` applies to every ticker, `<TICKER>__<SERIES>.csv` to one ticker
/// (spaces in the ticker written as `_`). Columns: Date + one or more numeric columns; one column -> key SERIES,
/// several -> SERIES.<Column>. Returns (ticker or "*", key) -> (date -> value).
fn load_extra(dir: &str) -> BTreeMap<(String, String), BTreeMap<String, f64>> {
    let mut out: BTreeMap<(String, String), BTreeMap<String, f64>> = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return out };
    for e in entries.flatten().filter(|e| e.path().extension().map_or(false, |x| x.eq_ignore_ascii_case("csv"))) {
        let stem = e.path().file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let (ticker, series) = match stem.split_once("__") {
            Some((t, s)) => (t.replace('_', " "), s.to_string()),
            None => ("*".to_string(), stem),
        };
        let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
        let mut lines = text.lines();
        let head = parse_csv_fields(lines.next().unwrap_or(""));
        // lane M3 (R4 #346): a file with a ReleaseDate column is keyed by that date (release.rs); a blank release date is a gap
        let rel = head.iter().position(|h| h.trim().eq_ignore_ascii_case("releasedate"));
        let named = |n: &str| head.iter().position(|h| h.trim().eq_ignore_ascii_case(n));
        let Some(di) = rel.or(named("date")) else { continue };
        let asof = named("asof").and_then(|i| lines.clone().next().and_then(|l| parse_csv_fields(l).get(i).and_then(|d| normalize_date(d))));
        let cols: Vec<usize> = (0..head.len()).filter(|&i| i != di && !(rel.is_some() && (Some(i) == named("date") || Some(i) == named("reportdate")))).collect();
        for line in lines {
            let f = parse_csv_fields(line);
            let Some(date) = f.get(di).and_then(|d| normalize_date(d)) else { continue };
            for &i in &cols {
                if let Some(v) = f.get(i).and_then(|x| parse_csv_number(x).ok()) {
                    let key = if cols.len() == 1 { series.clone() } else { format!("{series}.{}", head[i].trim()) };
                    if rel.is_some() { release::mark(&key); }
                    if let Some(a) = asof.as_deref() { release::mark_event(&key, a); } // an AsOf column makes the file an event list
                    out.entry((ticker.clone(), key)).or_default().insert(date.clone(), v);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- stats

#[derive(Debug)]
struct Run {
    trades: Vec<Trade>,
    from: usize,
    to: usize,
    equity: Vec<f64>, // strategy equity, one value per bar in [from, to]
    bh: Vec<f64>,     // buy & hold equity (long; short strategies still compare to B&H)
    source_account:Option<books::elcim_account::Account>,
    bandy_account:Option<books::hbiab_reviewed::Account>,
    unit_exposure_report:Option<unit_exposure_report::Report>,
    /// Q561 (R4 #460): close series a futures-daily / FUT1 run marks open trades with (fut1::ledger_view), None elsewhere
    fut_marks:Option<Vec<f64>>,
    /// options phase 2: overlapping option positions valued daily at the held contracts' own prices
    option_account:Option<options::Account>,
}

fn backtest_costs(ctx:&Ctx,id:&str,from:usize,to:usize,costs:accounting::Costs,p:&Params)->Result<Run,String>{
    if books::lkqts::macs_candidate(id){return Err("needs_data: MACS requires the selected server-qualified RAW native series; generic Ctx/canonical fallback is unsupported".into());}
    if books::hbqts::reviewed::is_dema_index(id) {
        let trades=connors::run(id,ctx,from,to,p).ok_or("QTS DEMA source implementation unavailable")?;
        trade_validation::check_structure(&trades,from,to)?;
        let report=unit_exposure_report::build(ctx,&trades,from,to,costs)?;
        return Ok(Run{trades,from,to,equity:report.days.iter().map(|d|d.equity).collect(),bh:report.days.iter().map(|d|d.benchmark_equity).collect(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:Some(report),option_account:None});
    }

    if !books::hbiab_reviewed::reviewed(id){return backtest(ctx,id,from,to,costs.side_rate(),p);}
    let account=books::hbiab_reviewed::run_with_bps(id,ctx,from,to,costs.fees_bps,costs.slippage_bps,p)?;
    trade_validation::check(&account.trades,from,to,0.)?;
    Ok(Run{trades:account.trades.clone(),from,to,equity:account.days.iter().map(|d|d.equity).collect(),bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:Some(account),fut_marks:None,unit_exposure_report:None,option_account:None})
}

fn selected_backtest_costs(selected:&SelectedContext,st:&State,q:&BTreeMap<String,String>,ctx:&Ctx,id:&str,from:usize,to:usize,costs:accounting::Costs,p:&Params)->Result<Run,String>{
    if !books::lkqts::macs_candidate(id){return backtest_costs(ctx,id,from,to,costs,p);}
    let series=selected.macs_raw_series(st,q,ctx,to)?;
    let trades=books::lkqts::macs_raw_source_run(&series,from,to,p,books::lkqts::MacsThresholdProfile::DetailedProseInclusive)
        .ok_or("calculation_unavailable: MACS RAW native source states or execution are unsupported")?;
    normalized_run(ctx,trades,from,to,costs.side_rate())
}

fn backtest(ctx: &Ctx, id: &str, from: usize, to: usize, cost: f64, p: &Params) -> Result<Run,String> {
    intraday::clear_fills(); // account paths (options, spreads, rotation) never enter connors::run
    if books::hbqts::reviewed::is_dema_index(id) {return Err("QTS DEMA canonical unit reporting requires separate fee/slippage components through backtest_costs".into());}
    // options phase 2: option rules run on their own account (overlapping positions valued at the held contracts' prices)
    if let Some(pos)=options::positions(id,ctx,from,to,p) {return option_run(ctx,pos?,from,to,cost);}
    // lane P1: two-leg spreads (books::vanvliet, books::ecqt on spread.rs), both legs entered and exited together on one account
    if let Some(a)=spread::run(id,ctx,from,to,cost,p) {let a=a?;return Ok(Run{trades:a.trades.clone(),from,to,equity:a.equity.clone(),bh:futures::buy_hold(ctx,from,to).unwrap_or_else(||(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect()),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)});}
    // R4 #727: the Masonson 2:1 cards hold a margin account (books::masmt); the run starts where its rates are held
    if let Some(a)=books::masmt::margin_account(id,ctx,from,to,cost,p) {let (from,to,a)=a?;let to=a.ruin.unwrap_or(to);let equity=a.equity[..=to-from].to_vec();return Ok(Run{trades:a.trades.clone(),from,to,equity,bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)});}
    // lane K28: rotation rules hold several ETFs on one account (books::rotation), valued at each ETF's own close
    if let Some(a)=books::rotation::account(id,ctx,from,to,cost,p,books::rotation::PRELOADED.get().copied()) {let a=a?;return Ok(Run{trades:a.trades.clone(),from,to,equity:a.equity.clone(),bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)});}
    // lane K56 (EP5): basket ranking rules hold several stocks of a vault basket on one account (books::rotation)
    if let Some(a)=books::rotation::basket_account(id,ctx,from,to,cost,p) {let a=a?;return Ok(Run{trades:a.trades.clone(),from,to,equity:a.equity.clone(),bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)});}
    // lane K43: pyramids, unequal lots and overlapping positions of one rule on one account (books::units)
    if let Some(a)=books::units::run(id,ctx,from,to,cost,p) {let a=a?;let to=a.ruin.unwrap_or(to);let equity=a.equity[..=to-from].to_vec();
        // back-adjusted futures closes are no return base; the older futures units cards keep their line (a live number)
        let held=if id=="ggeai_mom_3_6_12" || id=="lkqts_meo" {futures::buy_hold(ctx,from,to)} else {None};
        return Ok(Run{trades:a.trades.clone(),from,to,equity,bh:held.unwrap_or_else(||(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect()),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)});}

    if books::hbiab_reviewed::reviewed(id) {
        let account=books::hbiab_reviewed::run(id,ctx,from,to,cost,p)?;
        // This cash account validates paid fees on true filled notionals itself.
        trade_validation::check(&account.trades,from,to,0.)?;
        return Ok(Run{trades:account.trades.clone(),from,to,equity:account.days.iter().map(|d|d.equity).collect(),bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:Some(account),fut_marks:None,unit_exposure_report:None,option_account:None});
    }
    if id==books::elcim_account::ID {
        let account=books::elcim_account::run(ctx,from,to,cost,p)?;
        trade_validation::check(&account.trades,from,to,cost)?;
        return Ok(Run{trades:account.trades.clone(),from,to,equity:account.days.iter().map(|d|d.equity).collect(),bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:Some(account),bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None});
    }
    fut1::take_refusal(); // a refusal left by an earlier run on this thread that never reached this check (account-path ids) must not leak into this id
    let trades = match connors::run(id, ctx, from, to, p) { Some(t) => t, None => return Err(fut1::take_refusal().unwrap_or_else(|| "Strategy implementation unavailable".into()).into()) };
    if let Some(r) = fut1::take_refusal() { return Err(r); } // R4 #419: the FUT1 wrapper refuses a trade it cannot price (multi-leg / scale-out)
    let marks=fut1::ledger_view(id,ctx,from,to)?.and_then(|v|futures::marks(&v,&trades)); // Q561 (R4 #460)
    let r=normalized_run_marked(ctx,trades,from,to,cost,marks);
    // Q417 (lane K2): only where the single-position guard refused, the units account runs the id (results that existed stay as they were)
    if let Err(e)=&r { if books::units::refused_by_guard(e) { if let Some(a)=books::units::run_refused(id,ctx,from,to,cost,p) {let a=a?;let to=a.ruin.unwrap_or(to);let equity=a.equity[..=to-from].to_vec();return Ok(Run{trades:a.trades.clone(),from,to,equity,bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)});} } }
    r
}

/// Shared ordinary percentage account finalization, also exercised with frozen
/// event fixtures. Source-account and fixed-unit report models remain separate.
/// Strategy-settings trade filters (user request 25 Nov 2026), off by default (no key = the run unchanged).
/// `penny` > 0: a trade whose signal-bar close (the entry bar for a close fill, else the bar before) is at or below it is
/// dropped from the rule's own trade list; the rule is not re-run, so no later entry replaces it. `dead_stock=1`: no entry on
/// the last bar, and a position still open there is sold at that bar's close (its existing mark, both sides' costs).
fn trade_filters(q:&BTreeMap<String,String>)->Result<(f64,bool),String>{
    let penny=match q.get("penny").map(|s|s.trim()).filter(|s|!s.is_empty()) {
        None=>0.,
        Some(s)=>s.parse::<f64>().ok().filter(|n|n.is_finite()&&*n>=0.&&*n<=1e6).ok_or("penny must be a price from 0 to 1000000")?,
    };
    let dead=match q.get("dead_stock").map(|s|s.trim()) {None|Some("")|Some("0")=>false,Some("1")=>true,_=>return Err("dead_stock must be 0 or 1".into())};
    Ok((penny,dead))
}
fn apply_trade_filters(ctx:&Ctx,run:Run,(penny,dead):(f64,bool),cost:f64)->Result<Run,String>{
    if penny<=0.&&!dead {return Ok(run);}
    // option_account is set by every multi-position account backtest() returns: option chains, spreads (spread::run),
    // ETF rotation and basket ranking (books::rotation::account / basket_account) and pyramids or overlapping units
    // (books::units::run). Their equity is their own account's, so they are refused here and never rebuilt below.
    if run.source_account.is_some()||run.bandy_account.is_some()||run.unit_exposure_report.is_some()||run.option_account.is_some()||futures::ctx_market(ctx).is_some() {
        return Err("calculation_unavailable: Dead stock and penny stock settings apply to single-instrument stock, ETF and index runs; this strategy's reviewed account model does not take them.".into());
    }
    let (from,to)=(run.from,run.to);
    let trades=run.trades.into_iter().filter(|t|{
        let e=t.legs[0].i;
        !(dead&&e>=to) && !(penny>0.&&ctx.c[if t.entry_kind=="close"{e}else{e.saturating_sub(1)}]<=penny)
    }).map(|mut t|{if dead&&t.open {t.open=false;t.reason="dead stock: sold at the last close".into();}t}).collect();
    normalized_run_marked(ctx,trades,from,to,cost,run.fut_marks)
}

fn normalized_run(ctx: &Ctx, trades: Vec<Trade>, from: usize, to: usize, cost: f64) -> Result<Run,String> {normalized_run_marked(ctx,trades,from,to,cost,None)}
/// `fut_marks`: Q561 (R4 #460) the futures close series a futures-daily / FUT1 run marks open trades with; buy and hold stays on `ctx`.
fn normalized_run_marked(ctx: &Ctx, trades: Vec<Trade>, from: usize, to: usize, cost: f64, fut_marks: Option<Vec<f64>>) -> Result<Run,String> {
    // lane F1 (R4 #293 (2)): on a futures context each trade is priced in the contract held at entry (unadjusted)
    let (trades,futures_close)=if futures::ctx_market(ctx).is_some() {let (t,c)=futures::raw_basis(ctx,trades)?;(t,Some(c))} else {(trades,None)};
    trade_validation::check_structure(&trades,from,to)?;
    let mut equity = equity_curve(fut_marks.as_deref().or(futures_close.as_deref()).unwrap_or(&ctx.c), &trades, from, to, cost);
    if equity.iter().any(|v|!v.is_finite()) {return Err("calculation_unavailable: Unsupported nonfinite normalized equity; no reset, clipping or invented funding is applied.".into());}
    // Ruin (user request 2026-10-24): the account is wiped out on the first day equity reaches 0. The run stops at the
    // end of the trade that did it: later trades are dropped, equity stays 0, nothing is borrowed or refunded.
    let (mut trades,mut to)=(trades,to);
    if let Some(k)=equity.iter().position(|v|*v<=0.).map(|k|k+from) {
        let mut n=trades.iter().position(|t|t.exit_i>=k).ok_or("calculation_unavailable: account wiped out outside any trade")?;
        // R4 #905: that trade may have closed on day k still solvent; a later one opened by then emptied the account
        let marks=fut_marks.as_deref().or(futures_close.as_deref()).unwrap_or(&ctx.c);
        while trades.get(n+1).is_some_and(|t|t.legs[0].i<=k) && equity_curve(marks,&trades[..=n],from,to,cost)[k-from]>0. {n+=1;}
        trades.truncate(n+1);to=trades[n].exit_i;equity.truncate(to-from+1);
        trade_validation::check(&trades[..n],from,to,cost)?;
    } else {trade_validation::check(&trades,from,to,cost)?;}
    let bh = futures::buy_hold(ctx,from,to).unwrap_or_else(|| (from..=to).map(|k| ctx.c[k] / ctx.c[from]).collect());
    Ok(Run { trades, from, to, equity, bh,source_account:None,bandy_account:None,fut_marks,unit_exposure_report:None,option_account:None })
}

/// options phase 2: the run of an option rule. Equity = options::account (each open position valued every day at its
/// held contract's own price). A wiped-out account ends the run on that day, as in normalized_run.
fn option_run(ctx:&Ctx,pos:Vec<options::Pos>,from:usize,to:usize,cost:f64)->Result<Run,String>{
    let a=options::account(pos,from,to,cost);
    let to=a.ruin.unwrap_or(to);
    if a.trades.iter().any(|t|!t.exit_px.is_finite()||!t.legs[0].px.is_finite()||t.legs[0].px<=0.) {return Err("calculation_unavailable: an option position has no finite value. No performance is published.".into());}
    let equity=a.equity[..=to-from].to_vec();
    if equity.iter().any(|v|!v.is_finite()) {return Err("calculation_unavailable: Unsupported nonfinite option account equity.".into());}
    Ok(Run{trades:a.trades.clone(),from,to,equity,bh:(from..=to).map(|k|ctx.c[k]/ctx.c[from]).collect(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:Some(a)})
}

/// Daily equity: each trade's legs marked to the close (scale-out pieces at their fill once out).
fn equity_curve(close: &[f64], trades: &[Trade], from: usize, to: usize, cost: f64) -> Vec<f64> {
    let n = to - from + 1;
    let mut equity = vec![1.0; n];
    let mut cur = 1.0;
    let mut next = from;
    for t in trades {
        let start = t.legs[0].i;
        for k in next..start {
            equity[k - from] = cur;
        }
        let e0 = cur;
        for k in start..=t.exit_i {
            let px = if k == t.exit_i { t.exit_px } else { t.mark(k, close[k]) };
            let mut v = 0.0;
            for l in t.legs.iter().filter(|l| l.i <= k) {
                v += l.w * (t.dir * (px / l.px - 1.0) - cost);
                if k == t.exit_i {
                    v -= l.w * cost;
                }
            }
            if cost != 0.0 { v -= carry::charge(t, k); }
            equity[k - from] = e0 * (1.0 + v);
        }
        cur = equity[t.exit_i - from];
        next = t.exit_i + 1;
    }
    for k in next..=to {
        equity[k - from] = cur;
    }
    // a wiped-out account stays at 0 (no borrowing, no recovery from a negative balance); see normalized_run
    if let Some(k)=equity.iter().position(|v|*v<=0.) {equity[k..].fill(0.);}
    equity
}

/// Test helper: a wiped-out run is published, never below 0, ends at 0 and carries the plain-English flag.
#[cfg(test)]
fn assert_ruined(ctx:&Ctx,run:&Run){
    assert!(run.equity.iter().all(|v|*v>=0.) && *run.equity.last().unwrap()==0. && ruin_json(ctx,run).contains("Account wiped out on"),"{:?}",run.equity);
}
/// R4 #992: the borrowed size of a units run (books::units), in its own words.
fn leverage_json(run:&Run)->String{
    run.option_account.as_ref().and_then(|a|a.leverage.as_ref()).map_or_else(String::new,|l|format!(",\"leverage_note\":\"{}\"",esc(&books::units::leverage_note(l))))
}
/// Plain-English ruin flag for a run whose equity was wiped out (normalized_run stops it at that trade).
fn ruin_json(ctx:&Ctx,run:&Run)->String{
    let Some(k)=run.equity.iter().position(|v|*v<=0.) else {return String::new()};
    let (date,n,end)=(&ctx.r[run.from+k].date,run.trades.len(),&ctx.r[run.to].date);
    format!(",\"ruin\":{{\"date\":\"{date}\",\"trade\":{n},\"end\":\"{end}\",\"note\":\"Account wiped out on {date} (trade {n} lost more than the remaining equity); the run stops there.\"}}")
}

fn max_dd(eq: &[f64]) -> (f64, usize) {
    // Position zero is the declared pre-event unit baseline, not a fabricated quote/date.
    let (mut peak, mut dd, mut peak_i, mut longest) = (1.0, 0.0f64, 0, 0);
    for (i, &v) in eq.iter().enumerate() {
        if v >= peak {
            peak = v;
            peak_i = i+1;
        }
        dd = dd.min(v / peak - 1.0);
        longest = longest.max(i+1 - peak_i);
    }
    (dd, longest)
}

/// Calendar days since 1970-01-01 (Howard Hinnant's days_from_civil).
fn day_number(date: &str) -> i64 {
    let (y, m, d): (i64, i64, i64) = (date[0..4].parse().unwrap(), date[5..7].parse().unwrap(), date[8..10].parse().unwrap());
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + (yoe * 365 + yoe / 4 - yoe / 100 + doy) - 719_468
}

/// Test length in years (actual calendar days / 365.25), used for CAGR.
fn years(ctx: &Ctx, from: usize, to: usize) -> f64 {
    ((day_number(&ctx.r[to].date) - day_number(&ctx.r[from].date)) as f64 / 365.25).max(1.0 / 365.25)
}

/// Cost per side of trade `i`'s notional: an option pays on its own traded prices (options::Account::cost_scale), every other trade in full.
fn trade_cost(run: &Run, i: usize, cost: f64) -> f64 { cost * run.option_account.as_ref().map_or(1.0, |a| a.cost_scale(i)) }
fn stats(ctx: &Ctx, run: &Run, cost: f64) -> BTreeMap<&'static str, f64> {
    if let Some(report)=&run.unit_exposure_report {return report.common_stats(ctx,&run.trades,run.from,run.to,unit_exposure_report::View::Net);}

    let mut s = BTreeMap::new();
    let eq = &run.equity;
    let yrs = years(ctx, run.from, run.to);
    // after a ruin (equity 0) nothing is left to gain or lose: those days return 0, not 0/0
    let rets: Vec<f64> = std::iter::once(eq[0]-1.).chain(eq.windows(2).map(|w| if w[0]==0. {0.} else {w[1] / w[0] - 1.0})).collect();
    let nr = rets.len().max(1) as f64;
    let mean = rets.iter().sum::<f64>() / nr;
    let sd = (rets.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (nr - 1.0).max(1.0)).sqrt();
    let dsd = (rets.iter().map(|r| r.min(0.0).powi(2)).sum::<f64>() / nr).sqrt();
    let total = eq.last().unwrap() - 1.0;
    let cagr = eq.last().unwrap().powf(1.0 / yrs) - 1.0;
    let (mdd, dd_days) = max_dd(eq);
    let bh_last = *run.bh.last().unwrap();
    // Exposure: share of bars on which a position was held (a bar shared by an exit at the
    // open and a new entry at the close counts once).
    let mut held = vec![false; eq.len()];
    for t in &run.trades {
        held[t.legs[0].i - run.from..=t.exit_i - run.from].iter_mut().for_each(|h| *h = true);
    }
    let in_mkt = held.iter().filter(|h| **h).count();

    // Trade statistics use CLOSED trades only; a still-open trade is in the equity curve
    // (marked to market) but has no final result yet.
    let closed: Vec<&Trade> = run.trades.iter().filter(|t| !t.open).collect();
    let tr: Vec<f64> = if let Some(account)=&run.bandy_account {
        account.trades.iter().zip(&account.trade_audit).filter(|(t,_)|!t.open).map(|(_,a)|if cost==0.{a.gross/a.entry_equity}else{a.net/a.entry_equity}).collect()
    } else {run.trades.iter().enumerate().filter(|(_, t)| !t.open).map(|(i, t)| t.ret(trade_cost(run, i, cost))).collect()};
    let n = tr.len() as f64;
    let wins: Vec<f64> = tr.iter().copied().filter(|r| *r > 0.0).collect();
    let losses: Vec<f64> = tr.iter().copied().filter(|r| *r <= 0.0).collect();
    let avg = tr.iter().sum::<f64>() / n;
    let tsd = (tr.iter().map(|r| (r - avg).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let gross_win: f64 = wins.iter().sum();
    let gross_loss: f64 = -losses.iter().sum::<f64>();
    let mut sorted = tr.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (mut streak, mut max_streak) = (0, 0);
    for r in &tr {
        streak = if *r <= 0.0 { streak + 1 } else { 0 };
        max_streak = max_streak.max(streak);
    }
    let avg_win = wins.iter().sum::<f64>() / wins.len() as f64;
    let avg_loss = losses.iter().sum::<f64>() / losses.len() as f64;

    s.insert("total_return", total);
    s.insert("cagr", cagr);
    s.insert("vol", sd * 252f64.sqrt());
    s.insert("sharpe", mean / sd * 252f64.sqrt());
    s.insert("sortino", mean / dsd * 252f64.sqrt());
    s.insert("max_dd", mdd);
    s.insert("max_dd_days", dd_days as f64);
    s.insert("mar", cagr / -mdd); // MAR ratio: CAGR / |max DD| over the whole test (Calmar uses 36 months)
    s.insert("exposure", in_mkt as f64 / eq.len() as f64);
    s.insert("bh_total", bh_last - 1.0);
    s.insert("bh_cagr", bh_last.powf(1.0 / yrs) - 1.0);
    s.insert("bh_max_dd", max_dd(&run.bh).0);
    s.insert("years", yrs);
    s.insert("trades", n);
    s.insert("win_rate", wins.len() as f64 / n);
    s.insert("avg_trade", avg);
    let m = sorted.len();
    s.insert("median_trade", match m {
        0 => f64::NAN,
        _ if m % 2 == 1 => sorted[m / 2],
        _ => (sorted[m / 2 - 1] + sorted[m / 2]) / 2.0,
    });
    s.insert("avg_win", avg_win);
    s.insert("avg_loss", avg_loss);
    s.insert("payoff", avg_win / -avg_loss);
    s.insert("profit_factor", gross_win / gross_loss);
    s.insert("best", sorted.last().copied().unwrap_or(f64::NAN));
    s.insert("worst", sorted.first().copied().unwrap_or(f64::NAN));
    s.insert("t_stat", avg / (tsd / n.sqrt()));
    s.insert("max_consec_losses", max_streak as f64);
    s.insert("avg_bars", closed.iter().map(|t| (t.exit_i - t.legs[0].i) as f64).sum::<f64>() / n);
    s.insert("avg_deployed", closed.iter().map(|t| t.deployed()).sum::<f64>() / n);
    s.insert("open_trade", run.trades.iter().enumerate().find(|(_, t)| t.open).map_or(f64::NAN, |(i, t)| t.ret(trade_cost(run, i, cost))));
    s.insert("trades_per_year", n / yrs);
    // Conclusion stats (the user's definitions; the Excel "Formulas" sheet recomputes each from the trade list):
    // net profit = sum of closed-trade net returns; the separately declared
    // compounded model supplies CAGR and CAR/MDD (CAGR / |max DD|).
    // expectancy ratio = (win% x avg win - loss% x |avg loss|) / |avg loss|  (Van Tharp: expectancy per unit of average loss);
    // monthly thickness = avg trade return / avg holding days x 30, holding days = calendar days entry -> exit (a same-day trade counts 1).
    let hold_days = closed.iter().map(|t| ((day_number(&ctx.r[t.exit_i].date) - day_number(&ctx.r[t.legs[0].i].date)) as f64).max(1.0)).sum::<f64>() / n;
    let (wr, al) = (wins.len() as f64 / n, -avg_loss);
    let exp_ratio = if losses.is_empty() { f64::NAN } else { (wr * if wins.is_empty() { 0.0 } else { avg_win } - (1.0 - wr) * al) / al };
    s.insert("net_profit",tr.iter().sum());
    s.insert("closed_return_sum",tr.iter().sum());
    s.insert("compounded_return",total);
    s.insert("car_mdd", cagr / -mdd);
    s.insert("expectancy_ratio", exp_ratio);
    s.insert("avg_hold_days", hold_days);
    s.insert("monthly_thickness", avg / hold_days * 30.0);
    s
}

/// Additive return accounting. Monetary sizing and exact intraday MAE/MFE are
/// deliberately unavailable; changing a cost input does not manufacture them.
fn financial_stats(ctx: &Ctx, run: &Run, costs: accounting::Costs) -> BTreeMap<&'static str,f64> {
    if let Some(report)=&run.unit_exposure_report {return report.financial_stats(ctx,&run.trades,run.from,run.to);}

    if let Some(account)=&run.bandy_account {
        let mut s=stats(ctx,run,costs.side_rate());
        let zero=Run{trades:run.trades.clone(),from:run.from,to:run.to,equity:account.days.iter().map(|d|d.gross).collect(),bh:run.bh.clone(),source_account:None,bandy_account:Some(account.clone()),fut_marks:None,unit_exposure_report:None,option_account:None};
        let gross=stats(ctx,&zero,0.);
        for (key,source) in [("gross_total_return","total_return"),("gross_avg_trade","avg_trade"),("gross_win_rate","win_rate"),("gross_sharpe","sharpe"),("gross_max_dd","max_dd")] {s.insert(key,gross[source]);}
        let (mut ledger,mut fees,mut slips)=(0.,0.,0.);
        for a in &account.trade_audit {ledger+=a.gross;let turnover=a.notional+a.exit_notional.unwrap_or(0.);fees+=turnover*costs.fees_bps/10000.;slips+=turnover*costs.slippage_bps/10000.;}
        s.insert("ledger_gross_return",ledger);s.insert("fee_return",fees);s.insert("slippage_return",slips);s.insert("avg_net_pnl",s["avg_trade"]);
        s.insert("open_trade",account.trades.iter().zip(&account.trade_audit).find(|(t,_)|t.open).map_or(f64::NAN,|(_,a)|a.net/a.entry_equity));
        return s;
    }
    if let Some(a)=&run.option_account {
        let mut s=stats(ctx,run,costs.side_rate());
        let zero=Run{trades:run.trades.clone(),from:run.from,to:run.to,equity:a.gross[..run.equity.len()].to_vec(),bh:run.bh.clone(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
        let gross=stats(ctx,&zero,0.);
        for (key,source) in [("gross_total_return","total_return"),("gross_avg_trade","avg_trade"),("gross_win_rate","win_rate"),("gross_sharpe","sharpe"),("gross_max_dd","max_dd")] {s.insert(key,gross[source]);}
        s.insert("avg_net_pnl",s["avg_trade"]);
        let (mut ledger,mut fees,mut slips)=(0.,0.,0.);
        for (i,(t,al)) in run.trades.iter().zip(&a.alloc).enumerate() {let sides=2.*a.cost_scale(i);ledger+=al*t.ret(0.);fees+=al*sides*costs.fees_bps/10000.;slips+=al*sides*costs.slippage_bps/10000.;}
        s.insert("ledger_gross_return",ledger);s.insert("fee_return",fees);s.insert("slippage_return",slips);
        return s;
    }
    let mut s=stats(ctx,run,costs.side_rate());
    let gross=if let Some(account)=&run.source_account {
        let zero=Run{trades:run.trades.clone(),from:run.from,to:run.to,equity:account.days.iter().map(|d|d.gross).collect(),bh:run.bh.clone(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
        stats(ctx,&zero,0.)
    } else if costs.side_rate()==0. {s.clone()} else {
        let zero=Run{trades:run.trades.clone(),from:run.from,to:run.to,equity:equity_curve(run.fut_marks.clone().or_else(||futures::marks(ctx,&run.trades)).as_deref().unwrap_or(&ctx.c),&run.trades,run.from,run.to,0.),bh:run.bh.clone(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None}; // lane F3: futures marks
        stats(ctx,&zero,0.)
    };
    for (key,source) in [("gross_total_return","total_return"),("gross_avg_trade","avg_trade"),("gross_win_rate","win_rate"),("gross_sharpe","sharpe"),("gross_max_dd","max_dd")] {s.insert(key,gross[source]);}
    s.insert("avg_net_pnl",s["avg_trade"]); // average net return per closed trade, not an INR amount
    let (mut allocation,mut ledger_gross,mut fee_return,mut slippage_return)=(1.,0.,0.,0.);
    for (i,t) in run.trades.iter().enumerate() {
        if let Some(account)=&run.source_account {
            let audit=&account.trade_audit[i];let sides=if t.open {1.}else{2.};
            ledger_gross+=audit.gross;fee_return+=sides*audit.notional*costs.fees_bps/10000.;slippage_return+=sides*audit.notional*costs.slippage_bps/10000.;
        } else {
            // Preserve the legacy O(trades) accounting path; summary/optimization
            // must not gain a full held-bar excursion pass for this source batch.
            ledger_gross+=allocation*t.ret(0.);fee_return+=allocation*2.*t.deployed()*costs.fees_bps/10000.;slippage_return+=allocation*2.*t.deployed()*costs.slippage_bps/10000.;allocation*=1.+t.ret(costs.side_rate());
        }
    }
    if let Some(account)=&run.source_account {s.insert("open_trade",account.trades.iter().enumerate().find(|(_,t)|t.open).map_or(f64::NAN,|(i,_)|account.trade_audit[i].net/account.trade_audit[i].entry_equity));}
    s.insert("ledger_gross_return",ledger_gross);
    s.insert("fee_return",fee_return);s.insert("slippage_return",slippage_return);
    s
}

fn benchmark_stats(ctx:&Ctx,run:&Run)->BTreeMap<&'static str,f64>{
    if let Some(report)=&run.unit_exposure_report {return report.benchmark_stats(ctx,run.from,run.to);}

    let benchmark=Run{trades:vec![],from:run.from,to:run.to,equity:run.bh.clone(),bh:run.bh.clone(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
    let all=stats(ctx,&benchmark,0.);
    ["total_return","cagr","sharpe","max_dd","vol","sortino","mar"].into_iter().map(|k|(k,all[k])).collect()
}

// ---------------------------------------------------------------- json

fn num(v: f64) -> String {
    if v.is_finite() { format!("{}", (v * 1e6).round() / 1e6) } else { "null".into() }
}
fn full_precision_trade_return(v:f64)->String{
    if v.is_finite(){v.to_string()}else{"null".into()}
}
fn esc(s: &str) -> String {
    // 20 Nov 2026: escape control characters too (a card note with a newline made the strategies endpoint invalid JSON)
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}
fn stats_json(s: &BTreeMap<&str, f64>) -> String {
    let body: Vec<String> = s.iter().map(|(k, v)| format!("\"{k}\":{}", num(*v))).collect();
    format!("{{{}}}", body.join(","))
}

fn guru_catalogue(guru: &str) -> Vec<connors::StrategyDef> {
    connors::catalogue().into_iter().filter(|d| match guru {
        "connors" => !d.book.starts_with("jr_") && d.book!=books::chande::BOOK,
        "ross" => d.book.starts_with("jr_"),
        "chande" => d.book==books::chande::BOOK,
        _ => false,
    }).collect()
}
fn owned_query(q: &BTreeMap<String, String>, guru: &str) -> BTreeMap<String, String> {
    let mut owned=q.clone();
    owned.insert("_guru".into(), guru.into());
    owned
}
fn query_catalogue(q: &BTreeMap<String, String>) -> Vec<connors::StrategyDef> {
    guru_catalogue(q.get("_guru").map_or("connors", String::as_str))
}
fn experiment_json(id:&str)->String {
    if !id.starts_with("ch_"){return "null".into();}
    format!("{{\"kind\":\"market_adaptation\",\"source_study_reproduced\":false,\"source_edition\":1997,\"source_partial\":true,\"basis\":\"{}\"}}",esc(books::chande::BASIS))
}
fn opens_on_futures(listed: bool, gated: Option<&gate::G>) -> bool {
    listed && gated.is_some_and(|g| g.verdict != "withheld")
}
fn catalogue_json(guru: &str) -> String {
    let items: Vec<String> = guru_catalogue(guru)
        .iter()
        .map(|d| {
            let gated = gate::get(d.id);
            let (status, why) = match d.status {
                Status::Live if gated.is_some_and(|g| g.verdict == "withheld") && !instrument_policy::reviewed_cash_rule(d) && !gate::india_reopened(d.id) => ("not_testable", gated.map_or("", |g| g.reason)),
                // a held rule's plain-language card reason (instrument_policy::held_reason) replaces the generic review note
                // R4 #588: that text is about index/ETF/stock runs; a card listed on its own futures contracts stays open there unless the gate withholds it or has no row
                Status::Live if instrument_policy::held_reason(d.id).is_some() && !opens_on_futures(!futures::card_markets(d.id).is_empty(), gated) => ("not_testable", instrument_policy::held_reason(d.id).unwrap_or("")),
                Status::Live if instrument_policy::policy(d).requirement=="source_review_required" => ("not_testable", "Source-specific rules and required instrument have not completed admission review; no backtest is published."),
                Status::Live => ("live", ""),
                Status::NeedsData(w) => ("needs_data", w),
                Status::NotTestable(w) => ("not_testable", w),
            };
            let rules: Vec<String> = d.rules.iter().map(|r| format!("\"{}\"", esc(r))).collect();
            let claim = d.claim.as_ref().map_or("null".into(), |c| {
                format!(
                    "{{\"trades\":\"{}\",\"win\":\"{}\",\"avg\":\"{}\",\"hold\":\"{}\",\"period\":\"{}\"}}",
                    esc(c.trades), esc(c.win), esc(c.avg), esc(c.hold), esc(c.period)
                )
            });
            format!(
                "{{\"id\":\"{}\",\"name\":\"{}\",\"group\":\"{}\",\"session\":{},\"dir\":\"{}\",\"status\":\"{}\",\"status_note\":\"{}\",\"needs_volume\":{},\"needs_vix\":{},\"needs_series\":[{}],\"book\":\"{}\",\"family\":\"{}\",\"family_name\":\"{}\",\"variant\":\"{}\",\"rules\":[{}],\"notes\":\"{}\",\"claim\":{},\"instrument_policy\":{},\"gate\":{}}}",
                d.id, esc(d.name), esc(d.group), d.session, d.dir, status, esc(why), d.needs_volume, d.needs_vix, d.needs_series.iter().map(|x| format!("\"{}\"", esc(x))).collect::<Vec<_>>().join(","), d.book, connors::family_of(d.id).0, esc(connors::family_of(d.id).1), esc(connors::family_of(d.id).2), rules.join(","), esc(&futures::zb_open_notes(d.id, &connors::next_open_note(d.id, d.notes))), claim, instrument_policy::metadata_json(d), gated.map_or("null".into(), |g| format!("{{\"verdict\":\"{}\",\"note\":\"{}\",\"allowed\":{},\"open_from\":{},\"book\":\"{}\",\"ours\":\"{}\"}}", if g.verdict=="verified" {"table_compared"} else {g.verdict}, esc(g.reason), g.allowed.map_or("null".into(), |a| format!("[{}]", a.iter().map(|t| format!("\"{}\"", t)).collect::<Vec<_>>().join(","))), g.clamp_open, esc(g.book), esc(g.ours)))
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// PERF-2 (12 Dec 2026): the /strategies and /params bodies are built from compiled tables only (no data, query, clock or file: both
/// engines serve the same bytes), yet the Connors catalogue took 1.2-1.4 s to build (21.5 MB) on EVERY page load. Each body is built once
/// per process by the same functions and kept; static_catalogue_bodies_equal_fresh_builds checks the cached bytes equal a fresh build.
const STATIC_CATALOGUE_ROUTES: [(&str, &str, bool); 6] = [
    ("/api/guru/connors/strategies", "connors", false), ("/api/guru/connors/params", "connors", true),
    ("/api/guru/chande/strategies", "chande", false), ("/api/guru/chande/params", "chande", true),
    ("/api/guru/ross/strategies", "ross", false), ("/api/guru/ross/params", "ross", true),
];
fn static_catalogue_body(path: &str) -> Option<&'static str> {
    static BODIES: [std::sync::OnceLock<String>; 6] = [const { std::sync::OnceLock::new() }; 6];
    let i = STATIC_CATALOGUE_ROUTES.iter().position(|r| r.0 == path)?;
    let (_, guru, params) = STATIC_CATALOGUE_ROUTES[i];
    Some(BODIES[i].get_or_init(|| if params { params_json(guru) } else { catalogue_json(guru) }).as_str())
}

/// Market/date-specific data admission; this does not claim book-result reproduction.
fn readiness_json(st: &State, q: &BTreeMap<String, String>) -> Result<String, String> {
    if q.contains_key("p.__raw_query_error") || q.get("id").is_some_and(|id|books::lkqts::stock_research_profile(id)) {checked_params_of(q)?;}
    let selected=select_context(st,q)?;let held=selected.context(st);
    let (ctx,from,to,_)=resolve_context(&held,q)?;
    let costs=accounting::Costs::parse(q)?;
    let p=checked_params_of(q)?;
    let cat=query_catalogue(q);
    if q.get("id").is_some_and(|id| !cat.iter().any(|d| d.id==id)) { return Err("unknown strategy".into()); }
    // PERF-1 (10 Dec 2026): each row is independent (read-only context, the same admission the summary workers run), so the rows are
    // computed on readiness_workers() scoped workers and kept in catalogue order: the body is byte-identical to the sequential map.
    let wanted:Vec<&connors::StrategyDef>=cat.iter().filter(|d| q.get("id").map_or(true,|id| d.id==id)).collect();
    let rows:Vec<String>=ordered_parallel_map(wanted.len(),readiness_workers(),|k| {
        let d=wanted[k];
        let admitted=admit(ctx,d,from,to,&p,&selected,st,q);
        // Q32b (lane K4): readiness only (the run path is untouched): the structural check the run will make, over the window the run will use
        let admitted=admitted.and_then(|(s,e,a)|match window_start(ctx,d,s,&p).filter(|&w|w<e).and_then(|w|readiness::structural_issue(ctx,d,w,e,&p)){Some(i)=>Err(i),None=>Ok((s,e,a))});
        let (start,end,auto)=admitted.as_ref().map_or((from,to,Auto::default()),|(s,e,n)|(*s,*e,n.clone()));
        let issue=admitted.err();
        let ready=format!("{}Required data checks passed. This is a new run on the selected instrument, not verification of the book's published results.",auto.text());
        let (mut status,note)=issue.as_ref().map_or(("ready",ready.as_str()),|i| (i.status,i.note.as_str()));
        let note=if let Some(roll)=costs.rollover_issue(){if issue.is_none(){status="needs_data";}format!("{note} {roll}")}else{note.into()};
        format!("{{\"id\":\"{}\",\"status\":\"{}\",\"note\":\"{}\",\"from\":\"{}\",\"to\":\"{}\"{}}}",d.id,status,esc(&note),ctx.r[start].date,ctx.r[end].date,auto.json())
    });
    Ok(format!("{{\"ticker\":\"{}\",\"from\":\"{}\",\"to\":\"{}\",\"strategies\":[{}],\"costs\":{},\"provenance\":{}}}",esc(&ctx.r[0].ticker),ctx.r[from].date,ctx.r[to].date,rows.join(","),if q.get("id").is_some_and(|id|books::hbqts::reviewed::is_dema_index(id)){unit_exposure_report::costs_json(costs)}else{costs.json()},source_provenance(st,q)))
}

// ---------------------------------------------------------------- http

struct State {
    ctxs: BTreeMap<String, Ctx<'static>>,
    baskets:baskets::Catalogue,
    vix:Vec<Row>,
    market_extra:BTreeMap<(String,String),BTreeMap<String,f64>>,
}

enum SelectedContext<'a>{Preloaded(&'a Ctx<'static>),Native{rows:Vec<Row>,evidence:&'a baskets::NativeEvidence}}
enum ContextRef<'a>{Preloaded(&'a Ctx<'a>),Native(Ctx<'a>)}
impl<'a> std::ops::Deref for ContextRef<'a>{type Target=Ctx<'a>;fn deref(&self)->&Self::Target{match self{Self::Preloaded(c)=>c,Self::Native(c)=>c}}}
impl SelectedContext<'_>{
    /// MACS-only fresh typed source. Global summaries and optimizer subwindows
    /// retain their existing semantics; each call binds its own genuine0..to prefix.
    fn macs_raw_series(&self,st:&State,q:&BTreeMap<String,String>,ctx:&Ctx,to:usize)
        ->Result<baskets::macs_source_data::ValidatedSeries,String>{
        let bad=||"needs_data: MACS requires the same actual server-qualified native stock rows and complete RAW decimal prefix; no request flag or rounded-price fallback is accepted".to_owned();
        if !matches!(self,Self::Native{evidence,..} if evidence.asset_type()=="individual_stock") || to>=ctx.r.len(){return Err(bad());}
        let key=q.get("ticker").ok_or_else(bad)?;
        let series=st.baskets.macs_raw_decimal_series(key,to).map_err(|e|format!("needs_data: {e}"))?;
        if series.rows().len()!=ctx.r.len() || series.rows()[..=to].iter().zip(&ctx.r[..=to]).any(|(a,b)|
            a.ticker!=b.ticker || a.date!=b.date || [a.open,a.high,a.low,a.close].map(f64::to_bits)!=[b.open,b.high,b.low,b.close].map(f64::to_bits)) {return Err(bad());}
        Ok(series)
    }

    fn context<'a>(&'a self,st:&'a State)->ContextRef<'a>{
        match self {
            Self::Preloaded(c)=>ContextRef::Preloaded(c),
            Self::Native{rows,evidence}=>{
                let benchmark=native_benchmark(evidence.market());
                let bench=st.ctxs.get(benchmark).filter(|c|!c.r.is_empty()&&c.r.iter().all(|r|r.ticker==benchmark)).map_or(&[][..],|c|c.r);
                let (source_vix,_)=market_vix(&st.vix,Some(evidence.market()));
                let mut ctx=Ctx::new(rows,bench,source_vix);
                ctx.native_market=Some(evidence.market());
                let vix:BTreeMap<&str,&Row>=source_vix.iter().map(|r|(r.date.as_str(),r)).collect();
                for (name,field) in [("Open",0),("High",1),("Low",2),("Close",3)]{
                    let values:Vec<f64>=rows.iter().map(|r|vix.get(r.date.as_str()).map_or(f64::NAN,|v|[v.open,v.high,v.low,v.close][field])).collect();
                    ctx.extra.insert(format!("VIX_OHLC.{name}"),values.clone());ctx.extra.insert(format!("VIX.{name}"),values);
                }
                for ((symbol,key),values) in &st.market_extra {
                    if is_vix_series(key)&&self.volatility_source(st).is_none(){continue;}
                    if symbol=="*"||rows.first().is_some_and(|r|symbol==&r.ticker){
                        ctx.extra.insert(key.clone(),release::column(key,rows.iter().map(|r|r.date.as_str()),values));
                        if key=="DGS10"||key=="DTB3" {ctx.extra.insert(format!("{key}_PREV"),release::prior(rows.iter().map(|r|r.date.as_str()),values));}
                    }
                }
                // EP4 (K51, #223): second series from the engine's own price file (NDX-SPX for hfm Ch.6 on US stocks, D1 CUD-06, unchanged)
                if let Some(data)=books::rotation::PRELOADED.get() {second::inject(&mut ctx,data);}
                ContextRef::Native(ctx)
            }
        }
    }
    fn native(&self)->bool{matches!(self,Self::Native{..})}
    fn evidence(&self)->Option<&baskets::NativeEvidence>{match self {Self::Native{evidence,..}=>Some(evidence),_=>None}}
    fn volatility_source<'a>(&self,st:&'a State)->Option<&'a str>{
        let market=match self {Self::Native{evidence,..}=>Some(evidence.market()),Self::Preloaded(c)=>preloaded_market(&c.r[0].ticker)};
        market_vix(&st.vix,market).1
    }
}
fn native_benchmark(market:baskets::Market)->&'static str {match market {baskets::Market::India=>BENCHMARK,baskets::Market::UnitedStates=>"SPX"}}
fn preloaded_market(ticker:&str)->Option<baskets::Market>{
    match ticker {
        "NIFTY 50"|"NIFTY BANK"|"NIFTYBANK"|"NIFTY IT"|"NIFTYIT"|"NIFTY MIDCAP 100"|"NIFTYMIDCAP100"|"NIFTYMIDCAPSELECT"|"NIFTY MIDCAP SELECT"=>Some(baskets::Market::India),
        "SPX"|"NDX"|"DJI"=>Some(baskets::Market::UnitedStates),
        t if instrument_policy::US_ETFS.contains(&t)=>Some(baskets::Market::UnitedStates),
        "CBOE Volatility Index (Norgate &VX)"=>Some(baskets::Market::UnitedStates), // mcmop_vx_level reads the cash VIX beside the future
        _=>None,
    }
}
fn is_vix_series(key:&str)->bool {key=="VIX"||key=="VIX_OHLC"||key.starts_with("VIX.")||key.starts_with("VIX_OHLC.")}
fn market_vix(rows:&[Row],market:Option<baskets::Market>)->(&[Row],Option<&str>){
    let expected=match market {Some(baskets::Market::India)=>"INDIA VIX",Some(baskets::Market::UnitedStates)=>"CBOE VIX",None=>return (&[],None)};
    if !rows.is_empty()&&rows.iter().all(|r|r.ticker==expected){(rows,Some(expected))}else{(&[],None)}
}
fn select_context<'a>(st:&'a State,q:&BTreeMap<String,String>)->Result<SelectedContext<'a>,String>{
    let ticker=q.get("ticker").map(String::as_str).unwrap_or(BENCHMARK);
    if let Some(c)=st.ctxs.get(ticker){return Ok(SelectedContext::Preloaded(c));}
    if let Some(evidence)=st.baskets.native_evidence(ticker){
        for key in ["from","to"] {if q.get(key).is_some_and(|value|!value.is_empty()&&!baskets::valid_date(value)){return Err(format!("needs_data: Native requested {key} must be a valid YYYY-MM-DD date; no date is repaired."));}}
        return st.baskets.adjusted_rows(ticker).map(|rows|SelectedContext::Native{rows,evidence});
    }
    Err(format!("unknown ticker {ticker}"))
}
fn source_provenance(st:&State,q:&BTreeMap<String,String>)->String{st.baskets.provenance_json(q.get("ticker").map(String::as_str).unwrap_or(BENCHMARK)).unwrap_or("null".into())}
/// Read-only chart history from the same admitted source used by strategy calculations.
/// It intentionally retains pre-period bars so indicators can use the engine's warmup.
fn chart_ohlc_json(st:&State,q:&BTreeMap<String,String>)->Result<String,String>{
    fn arr(out:&mut String,values:&mut impl Iterator<Item=String>){out.push('[');for (i,value) in values.enumerate(){if i>0{out.push(',');}out.push_str(&value);}out.push(']');}
    fn source_num(v:f64)->String{if v.is_finite(){v.to_string()}else{"null".into()}}
    let selected=select_context(st,q)?;
    let rows=match &selected {SelectedContext::Preloaded(ctx)=>ctx.r,SelectedContext::Native{rows,..}=>rows.as_slice()};
    if rows.is_empty(){return Err("Chart source has no admitted prices".into());}
    let mut out=format!("{{\"ticker\":\"{}\",\"full_history\":true,\"provenance\":{},\"d\":",esc(&rows[0].ticker),source_provenance(st,q));
    arr(&mut out,&mut rows.iter().map(|r|format!("\"{}\"",r.date)));
    for (name,field) in [("o",0),("h",1),("l",2),("c",3)]{let _=write!(out,",\"{name}\":");arr(&mut out,&mut rows.iter().map(|r|source_num([r.open,r.high,r.low,r.close][field])));}
    out.push_str(",\"v\":");arr(&mut out,&mut rows.iter().map(|r|r.volume.map_or("null".into(),source_num)));out.push('}');Ok(out)
}
/// Every run's admission (readiness + native source checks) with auto-start: a start refused only because the data a
/// rule needs begins later moves to the first fully covered date, with a plain note (see readiness::auto_start).
/// Returns (start, end, notes): the end moves earlier only when a required input ends first (see readiness::auto_end).
fn admit(ctx:&Ctx,d:&connors::StrategyDef,from:usize,to:usize,p:&Params,selected:&SelectedContext,st:&State,q:&BTreeMap<String,String>)->Result<(usize,usize,Auto),readiness::Issue>{
    admit_span(ctx,d,from,to,p,selected,st,q).map(|(s,e,mut a)|{a.scale=futures::price_scale_note(&ctx.r[s].ticker,&ctx.r[s].date).or_else(||futures::evening_open_note(d.id,&ctx.r[s].ticker));if let Some(ev)=selected.evidence(){let paid=(ev.market()==baskets::Market::UnitedStates).then(||baskets::distribution_note(&ctx.r[s].ticker)).flatten();a.quote=Some([quote_bar_note(ctx.r,s,e),paid].into_iter().flatten().collect::<Vec<_>>().join(" ")).filter(|n|!n.is_empty());}(s,e,a)})
}
/// R4 #884: a label only, when the run window of a stock holds bars of a 20+ run with open=low=close below the high (or the mirror). Both forms count into one run.
fn quote_bar_note(r:&[Row],s:usize,e:usize)->Option<String>{
    let flag=|b:&Row|b.open==b.close&&((b.low==b.close&&b.high>b.close)||(b.high==b.close&&b.low<b.close));
    let (mut at,mut span)=(0,None);
    for c in r.chunk_by(|a,b|flag(a)==flag(b)) {
        let (a,b)=(at,at+c.len()-1); at+=c.len();
        if c.len()>=20&&flag(&c[0])&&a<=e&&b>=s { span=Some((span.map_or(a.max(s),|(first,_)|first),b.min(e))); }
    }
    span.map(|(a,b):(usize,usize)|format!("Between {} and {} this stock has runs of 20 or more days on which open and close equal the low while the high differs (or equal the high while the low differs), so rules and fills that use the day's open, high or low are unreliable there.",r[a].date,r[b].date))
}
fn admit_span(ctx:&Ctx,d:&connors::StrategyDef,from:usize,to:usize,p:&Params,selected:&SelectedContext,st:&State,q:&BTreeMap<String,String>)->Result<(usize,usize,Auto),readiness::Issue>{
    // a native stock's admitted history starts at ctx.r[0]; an earlier requested start begins there
    let early=q.get("from").filter(|f|selected.evidence().is_some()&&!f.is_empty()&&f.as_str()<ctx.r[0].date.as_str());
    let requested=early.map_or(ctx.r[from].date.as_str(),|f|f.as_str());
    let (to,ended)=readiness::auto_end(ctx,d,from,to,p);
    let refuse=|f:usize,t:usize|readiness::check(ctx,d,f,t,p).or_else(||native_admission(ctx,d,f,t,selected,st,q));
    let (start,note)=match readiness::auto_start(ctx,from,to,requested,|f|refuse(f,to)) {
        Ok(found)=>found,
        Err(issue)=>return longest_span(ctx,d,from,to,p,requested,&refuse).map(|(s,e,mut a)|{if a.end.is_none(){a.end=ended.clone();}(s,e,a)}).ok_or(issue),
    };
    let note=note.or_else(||early.map(|f|format!("Started {}: this stock's data in the vault begins then. The requested start {f} is earlier; no prices are filled or estimated.",ctx.r[0].date)));
    Ok((start,to,Auto{start:note,end:ended,scale:None,quote:None,standing:None}))
}
/// Longest gap-free span (user request 2026-10-26): when a series the rule reads is missing on days inside the window
/// (e.g. NYSE breadth on 1999-11-26, 2002-06-20, 2019-08-20) and moving the start alone leaves too short a run, the run
/// uses the longest stretch between missing days that passes every check (auto_start applied inside each stretch).
/// Same floor as auto_start (a year, or half a shorter request). Nothing is filled; the calculation is untouched.
fn longest_span(ctx:&Ctx,d:&connors::StrategyDef,from:usize,to:usize,p:&Params,requested:&str,refuse:&dyn Fn(usize,usize)->Option<readiness::Issue>)->Option<(usize,usize,Auto)>{
    let (gaps,name)=readiness::series_gaps(ctx,d,from,to,p);
    let name=name?;
    let mut spans:Vec<(usize,usize)>=std::iter::once(from).chain(gaps.iter().map(|g|g+1)).zip(gaps.iter().map(|&g|g.wrapping_sub(1)).chain(std::iter::once(to)))
        .filter(|&(a,b)|a<b && b<=to).collect();
    spans.sort_by_key(|&(a,b)|std::cmp::Reverse(b-a));
    let mut best:Option<(usize,usize,Option<String>)>=None;
    for (a,b) in spans {
        if best.as_ref().is_some_and(|(s,e,_)|e-s>=b-a) {break;}
        if let Ok((s,n))=readiness::auto_start(ctx,a,b,&ctx.r[a].date,|f|refuse(f,b)) {
            if best.as_ref().map_or(true,|(bs,be,_)|b-s>be-bs) {best=Some((s,b,n));}
        }
    }
    let (s,e,inner)=best?;
    if e-s+1<250.min((to-from+1)/2) {return None;}
    let days:Vec<&str>=gaps.iter().take(6).map(|&g|ctx.r[g].date.as_str()).collect();
    let more=if gaps.len()>6 {format!(" and {} more",gaps.len()-6)} else {String::new()};
    let start=format!("Ran {} to {}: the longest stretch with no missing {name} data. {name} (or another series this rule reads) is missing on {} day(s) in the requested period {requested} to {} ({}{more}). No missing values are filled or estimated.{}",
        ctx.r[s].date,ctx.r[e].date,gaps.len(),ctx.r[to].date,days.join(", "),inner.map_or(String::new(),|n|format!(" {n}")));
    let end=(e<to).then(||format!("Ended {}: {name} is missing on {}, the next day. The requested end {} is later; no data is filled or estimated.",ctx.r[e].date,ctx.r[e+1].date,ctx.r[to].date));
    Some((s,e,Auto{start:Some(start),end,scale:None,quote:None,standing:None}))
}
/// R4 #926 ADDENDUM: the cards listed in K2-926-STANDING.tsv (those also in K2-930-FIRSTSTATE.tsv wait for their ruling).
const STANDING_CARDS:&[&str]=&["apbtm_weekly_breadth", "capttm_haurlan", "capttm_haurlan_nse", "dmadw_weekly", "dmtfly_flying", "dmtfly_flying_nse", "dmutil_ud", "maetf_yield_curve", "mbhfe_capacity_util", "mbhfe_consumer_sentiment", "mbhfe_ind_production", "mbsot_nhnl_tbill", "mbsot_renshaw_divcon", "mbsot_simple_prime", "mbsot_trim_yield", "mbsot_yield_curve", "msnib_ma40w", "msnib_ma40w_brk12", "mzwws_installment_debt", "mzwws_monetary_model", "mzwws_prime_rate", "mzwws_super_model", "ndbrm_cpi_smoothing", "ndbrm_prime_reversal", "nfgu_pal_model", "ramtm_stock_model", "rchsc_band12m", "rchsc_ema12m", "sdytm_yield_15y_ma", "stdow_primary", "thnhl_ema55", "weir_duration", "weir_ma_cross", "weir_put_call", "weir_steep_gold", "weir_ten_year_10pct", "weir_vix_ma", "weir_yield_composite", "weir_yield_curve", "wilbb_bb_rsi", "winston_ma15m"];
/// Said when nothing is traded, or the unshown stretch is a year or more, or over 10 % of the window. Text only.
fn standing_note(ctx:&Ctx,id:&str,(state,from,next,to):(i8,usize,Option<usize>,usize))->Option<String>{
    if !STANDING_CARDS.contains(&id){return None;}
    let side=if state>0{"long"}else{"short"};
    let Some(i)=next else {return Some(format!("The rule was already {side} at the start of this test period; no new signal inside this period, so no trade is shown."));};
    let long_enough=day_number(&ctx.r[i].date)-day_number(&ctx.r[from].date)>=365||(i-from)*10>to-from;
    long_enough.then(||format!("The rule was already {side} at the start of this test period; that position is not shown, the first trade is the next new signal on {}.",ctx.r[i].date))
}
/// Plain notes for a run whose start or end moved to the data's coverage (API fields auto_start / auto_end).
#[derive(Clone,Default)]
struct Auto{start:Option<String>,end:Option<String>,scale:Option<&'static str>,quote:Option<String>,standing:Option<String>}
impl Auto{
    fn add_end(&mut self,n:Option<String>){if let Some(n)=n{self.end=Some(self.end.take().map_or(n.clone(),|e|format!("{e} {n}")));}}
    fn is_some(&self)->bool{self.start.is_some()||self.end.is_some()||self.scale.is_some()}
    fn text(&self)->String{[&self.start,&self.end].into_iter().flatten().map(|n|format!("{n} ")).collect()}
    fn json(&self)->String{let note=[self.scale.or(self.quote.as_deref()),self.standing.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" ");let note=Some(note).filter(|n|!n.is_empty());[("auto_start",self.start.as_deref()),("auto_end",self.end.as_deref()),("price_scale",note.as_deref())].into_iter().filter_map(|(k,n)|n.map(|n|format!(",\"{k}\":\"{}\"",esc(n)))).collect()}
}
fn native_admission(ctx:&Ctx,def:&connors::StrategyDef,from:usize,to:usize,selected:&SelectedContext,st:&State,q:&BTreeMap<String,String>)->Option<readiness::Issue>{
    let Some(evidence)=selected.evidence() else {return instrument_policy::check(def,&ctx.r[0].ticker,false)};
    if let Some(issue)=instrument_policy::check_native(def,&ctx.r[0].ticker,evidence){return Some(issue);}
    let last=&ctx.r.last().unwrap().date;
    if q.get("to").is_some_and(|t|!t.is_empty()&&t.as_str()>last.as_str()){return Some(readiness::Issue{status:"needs_data",note:format!("Selected end exceeds admitted native source coverage ending {last}. Later unsupported prices are unavailable; the requested end is not silently shortened.")});}
    let benchmark=native_benchmark(evidence.market());
    let benchmark_source=st.ctxs.get(benchmark).filter(|c|!c.r.is_empty()&&c.r.iter().all(|r|r.ticker==benchmark)).map(|_|benchmark);
    if let Some(issue)=instrument_policy::check_native_market_inputs(def,evidence,benchmark_source,selected.volatility_source(st)){return Some(issue);}
    if def.book=="kfsc" && books::kfsc::reviewed_hv_rule(def.id) {
        let calendar=st.ctxs.get(benchmark).filter(|c|!c.r.is_empty() && c.r.iter().all(|r|r.ticker==benchmark)).map_or(&[][..],|c|c.r);
        if let Some(note)=books::kfsc::hv_calendar_issue(ctx.r,calendar,from,to) {return Some(readiness::Issue{status:"needs_data",note});}
        if let Some(note)=books::kfsc::hv_requested_end_issue(ctx.r,calendar,to,q.get("to").map(String::as_str)) {return Some(readiness::Issue{status:"needs_data",note});}
    }
    if connors::params(def.id).iter().any(|p|p.key=="lf")&&ctx.lf[from.max(19).min(to)..=to].iter().any(|v|!v.is_finite()){
        return Some(readiness::Issue{status:"needs_data",note:format!("This stock strategy requires the Liquidity Filter denominator from actual {benchmark} benchmark close and volume. Benchmark volume/coverage is missing; stock OHLC or unknown auxiliary fields cannot replace it.")});
    }
    if books::lkqts::macs_candidate(def.id){if let Err(note)=selected.macs_raw_series(st,q,ctx,to){return Some(readiness::Issue{status:"needs_data",note});}}
    None
}

fn query(path: &str) -> (String, BTreeMap<String, String>) {
    let (p, q) = path.split_once('?').unwrap_or((path, ""));
    let mut params:BTreeMap<String,String> = q
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (k.to_string(), pct_decode(&v.replace('+', " "))))
        .collect();
    // Scope strict duplicate/bare-key handling to a request naming any protected
    // Kestner profile, even if a later duplicate id would otherwise hide it.
    let protected=q.split('&').filter_map(|kv|kv.split_once('=')).any(|(key,value)|
        pct_decode(key)=="id" && books::lkqts::stock_research_profile(&pct_decode(&value.replace('+'," "))));
    if protected {
        let mut seen=std::collections::BTreeSet::new();let mut invalid=false;
        for token in q.split('&').filter(|s|!s.is_empty()) {
            match token.split_once('=') {
                Some((key,_))=>{let decoded=pct_decode(key);if key.is_empty() || decoded!=key || !seen.insert(decoded) {invalid=true;}}
                None=>invalid=true,
            }
        }
        // Added after collection; client ordering cannot clear this sentinel.
        if invalid {params.insert("p.__raw_query_error".into(),"server_rejected_duplicate_or_malformed_kestner_query".into());}
    }
    (p.to_string(), params)
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(v)) => {
                out.push(v);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Strategy parameters from `p.<key>=<value>` query params (missing = the book's value).
fn params_of(q: &BTreeMap<String, String>) -> Params {
    if q.get("id").is_some_and(|id|id==books::elcim_account::ID) {
        // Only this bounded source admission changes raw parsing. Invalid values
        // cannot silently disappear and inherit the reviewed default settings.
        return q.iter().filter_map(|(k,v)|k.strip_prefix("p.").map(|key|(key.to_owned(),v.parse().unwrap_or(f64::NAN)))).collect();
    }
    q.iter().filter_map(|(k, v)| Some((k.strip_prefix("p.")?.to_string(), v.parse().ok()?))).collect()
}

/// Compare an HV setting's raw decimal text before binary float rounding or
/// underflow. Equivalent scientific notation is allowed; no parameter is rounded.
fn hv_raw_default(text:&str,default:f64)->bool {
    fn canonical(text:&str)->Option<(String,i64)> {
        let (negative,text)=if let Some(v)=text.strip_prefix('-'){(true,v)}else{(false,text.strip_prefix('+').unwrap_or(text))};
        let (mantissa,exponent)=if let Some(i)=text.find(|c|c=='e'||c=='E'){(&text[..i],text[i+1..].parse::<i64>().ok()?)}else{(text,0)};
        let (whole,fraction)=mantissa.split_once('.').unwrap_or((mantissa,""));
        let digits=format!("{whole}{fraction}");if digits.is_empty()||!digits.bytes().all(|b|b.is_ascii_digit()){return None;}
        let digits=digits.trim_start_matches('0');if digits.is_empty(){return Some(("0".into(),0));}if negative{return None;}
        let significant=digits.trim_end_matches('0');
        let power=exponent.checked_sub(fraction.len() as i64)?.checked_add((digits.len()-significant.len()) as i64)?;
        Some((significant.into(),power))
    }
    canonical(text).is_some_and(|v|Some(v)==canonical(&default.to_string()))
}

/// New exact-default reviews must not silently discard malformed query inputs.
/// Existing methods keep their previous parsing contract until separately reviewed.
fn checked_params_of(q: &BTreeMap<String, String>) -> Result<Params,String> {
    if q.get("p.__raw_query_error").is_some_and(|v|v=="server_rejected_duplicate_or_malformed_kestner_query") {
        return Err("Kestner request contains duplicate or malformed query fields; no collapsed defaults are admitted".into());
    }
    let p=params_of(q);
    if let Some(id)=q.get("id").filter(|id|books::lkqts::stock_research_profile(id)) {
        let schema=books::lkqts::params(id).ok_or("Unknown Kestner stock candidate")?;
        if books::lkqts::sob_candidate(id) && q.keys().any(|key| matches!(key.as_str(),"profile"|"source_profile"|"source_convention"|"execution_scope")) {
            return Err("Kestner SOB profile and source convention are server-owned; request overrides are unsupported".into());
        }
        if books::lkqts::tiar_candidate(id) && q.keys().any(|key| matches!(key.as_str(),"profile"|"source_profile"|"source_convention"|"execution_scope")) {
            return Err("Kestner TIAR profile and source convention are server-owned; request overrides are unsupported".into());
        }
        if books::lkqts::macs_candidate(id) && q.keys().any(|key|matches!(key.as_str(),"profile"|"source_profile"|"source_convention"|"execution_scope"|"numeric_convention")) {
            return Err("Kestner MACS RAW profile and numeric/source convention are server-owned; request overrides are unsupported".into());
        }
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown Kestner parameter: {key}"))?;
                if !hv_raw_default(text,setting.def) && !(name=="rev" && text=="1") {return Err(format!("Kestner {key} must equal its exact source default before rounding or underflow"));}
            }
            if let Some(name)=key.strip_prefix("g.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown Kestner grid: {key}"))?;
                let raw:Vec<&str>=text.split(':').map(str::trim).collect();
                let ok=match raw.as_slice() {
                    [v]=>hv_raw_default(v,setting.def),
                    [lo,hi,step]=>hv_raw_default(lo,setting.def) && hv_raw_default(hi,setting.def) && step.parse::<f64>().is_ok_and(|v|v.is_finite() && v>0.),
                    _=>false,
                };
                if !ok {return Err(format!("Kestner grid {key} allows only its exact singleton source default and finite positive step"));}
            }
        }
        if let Some(note)=books::lkqts::validate_stock_research_profile(id,&p) {return Err(note);}
        return Ok(p);
    }
    if let Some(id)=q.get("id").filter(|id|books::hbqts::reviewed::is_dema_index(id)) {
        let schema=books::hbqts::params(id).ok_or("Unknown QTS index configuration")?;
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown QTS index parameter: {key}"))?;
                if !hv_raw_default(text,setting.def){return Err(format!("QTS index {key} must equal its exact reviewed decimal default before rounding or underflow"));}
            }
            if let Some(name)=key.strip_prefix("g.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown QTS index grid: {key}"))?;
                let raw:Vec<&str>=text.split(':').map(str::trim).collect();
                let ok=match raw.as_slice(){[v]=>hv_raw_default(v,setting.def),[lo,hi,step]=>hv_raw_default(lo,setting.def)&&hv_raw_default(hi,setting.def)&&step.parse::<f64>().is_ok_and(|v|v.is_finite()&&v>0.),_=>false};
                if !ok{return Err(format!("QTS index grid {key} permits only the exact singleton reviewed value and finite positive step"));}
            }
        }
        if let Some(note)=books::hbqts::reviewed::validate_dema_index(&p){return Err(note);}return Ok(p);
    }
    if let Some(id)=q.get("id").filter(|id|books::hbiab_reviewed::reviewed(id)) {
        let schema=books::hbiab::params(id).ok_or("Unknown reviewed Bandy configuration")?;
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown Bandy parameter: {key}"))?;
                if !hv_raw_default(text,setting.def){return Err(format!("Bandy {key} must equal its exact reviewed decimal default before rounding or underflow"));}
            }
            if let Some(name)=key.strip_prefix("g.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown Bandy grid: {key}"))?;
                let raw:Vec<&str>=text.split(':').map(str::trim).collect();
                let ok=match raw.as_slice(){[v]=>hv_raw_default(v,setting.def),[lo,hi,step]=>hv_raw_default(lo,setting.def)&&hv_raw_default(hi,setting.def)&&step.parse::<f64>().is_ok_and(|v|v.is_finite()&&v>0.),_=>false};
                if !ok{return Err(format!("Bandy grid {key} permits only the exact singleton reviewed value and finite positive step"));}
            }
        }
        if let Some(note)=books::hbiab_reviewed::validate(id,&p){return Err(note);}return Ok(p);
    }
    if let Some(id)=q.get("id").filter(|id|books::kfsc::reviewed_hv_rule(id)) {
        let schema=books::kfsc::params(id).ok_or("Unknown reviewed high-volatility configuration")?;
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let value=text.parse::<f64>().map_err(|_|format!("Invalid high-volatility parameter: {key}"))?;
                if let Some(note)=books::kfsc::validate_hv(id,&Params::from([(name.into(),value)])) {return Err(note.into());}
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown high-volatility parameter: {key}"))?;
                if !hv_raw_default(text,setting.def){return Err(format!("High-volatility parameter {key} must equal its exact reviewed decimal value before rounding or underflow"));}
            }
            if let Some(name)=key.strip_prefix("g.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown high-volatility grid parameter: {key}"))?;
                let values:Vec<f64>=text.split(':').map(|v|v.trim().parse::<f64>()).collect::<Result<_,_>>().map_err(|_|format!("Invalid high-volatility grid: {key}"))?;
                let raw:Vec<&str>=text.split(':').map(str::trim).collect();
                let allowed=values.iter().all(|v|v.is_finite()) && match (values.as_slice(),raw.as_slice()) {
                    ([v],[text])=>*v==setting.def && hv_raw_default(text,setting.def),
                    ([lo,hi,step],[raw_lo,raw_hi,_])=>*lo==setting.def && *hi==setting.def && *step>0. && hv_raw_default(raw_lo,setting.def) && hv_raw_default(raw_hi,setting.def),
                    _=>false,
                };
                if !allowed {return Err(format!("High-volatility grid {key} covers only one exact reviewed setting; finite unchanged endpoints and a finite positive step are required"));}
            }
        }
        if let Some(note)=books::kfsc::validate_hv(id,&p) {return Err(note.into());}
        return Ok(p);
    }
    if let Some(id)=q.get("id").filter(|id|books::kfsc::reviewed_momentum_rule(id)) {
        let schema=books::kfsc::params(id).ok_or("Unknown reviewed Short Course momentum configuration")?;
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let value=text.parse::<f64>().map_err(|_|format!("Invalid reviewed Short Course momentum parameter: {key}"))?;
                if let Some(note)=books::kfsc::validate_momentum(id,&Params::from([(name.into(),value)])) {return Err(note.into());}
            }
            if let Some(name)=key.strip_prefix("g.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown reviewed Short Course momentum grid parameter: {key}"))?;
                // Raw exact endpoints and finite positive steps precede legacy
                // rounding/count conversion; no unbounded expansion is possible.
                let values:Vec<f64>=text.split(':').map(|v|v.trim().parse::<f64>()).collect::<Result<_,_>>().map_err(|_|format!("Invalid reviewed Short Course momentum grid: {key}"))?;
                let allowed=values.iter().all(|v|v.is_finite()) && match values.as_slice() {
                    [v]=>*v==setting.def,
                    [lo,hi,step]=>*lo==setting.def && *hi==setting.def && *step>0.,
                    _=>false,
                };
                if !allowed {return Err(format!("Short Course momentum grid {key} covers only one exact reviewed setting; finite endpoints, positive finite step and unchanged unrounded values are required"));}
            }
        }
        if let Some(note)=books::kfsc::validate_momentum(id,&p) {return Err(note.into());}
        return Ok(p);
    }
    if let Some(id)=q.get("id").filter(|id|books::kfsc::reviewed_stock_rule(id)) {
        let schema=books::kfsc::params(id).ok_or("Unknown reviewed Short Course configuration")?;
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let value=text.parse::<f64>().map_err(|_|format!("Invalid reviewed Short Course parameter: {key}"))?;
                if let Some(note)=books::kfsc::validate_reviewed(id,&Params::from([(name.into(),value)])) {return Err(note.into());}
            }
            if let Some(name)=key.strip_prefix("g.") {
                let setting=schema.iter().find(|s|s.key==name).ok_or_else(||format!("Unknown reviewed Short Course grid parameter: {key}"))?;
                // Check raw endpoints and counts before the legacy parser rounds
                // to1e-9 or converts a potentially unbounded float count to usize.
                let values:Vec<f64>=text.split(':').map(|v|v.trim().parse::<f64>()).collect::<Result<_,_>>().map_err(|_|format!("Invalid reviewed Short Course grid: {key}"))?;
                let allowed=values.iter().all(|v|v.is_finite()) && match values.as_slice() {
                    [v]=>*v==setting.def,
                    [lo,hi,step]=>*lo==setting.def && *hi==setting.def && *step>0.,
                    _=>false,
                };
                if !allowed {return Err(format!("Short Course grid {key} covers only one exact reviewed setting; finite endpoints, positive finite step and unchanged unrounded values are required"));}
            }
        }
        if let Some(note)=books::kfsc::validate_reviewed(id,&p) {return Err(note.into());}
        return Ok(p);
    }
    if let Some(id)=q.get("id").filter(|id|books::sbma::four_reviewed_stock_rule(id)) {
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("p.") {
                let value=text.parse::<f64>().map_err(|_|format!("Invalid reviewed Burns parameter: {key}"))?;
                if let Some(note)=books::sbma::validate_four_reviewed(id,&Params::from([(name.into(),value)])) {return Err(note.into());}
            }
            if let Some(name)=key.strip_prefix("g.") {
                for value in four_burns_grid(text)? {
                    if let Some(note)=books::sbma::validate_four_reviewed(id,&Params::from([(name.into(),value)])) {return Err(note.into());}
                }
            }
        }
        if let Some(note)=books::sbma::validate_four_reviewed(id,&p) {return Err(note.into());}
        return Ok(p);
    }
    if q.get("id").is_some_and(|id|id==books::elcim_account::ID) {
        if let Some(note)=books::elcim_account::validate(&p) {return Err(note);}
        let schema=books::elcim::params(books::elcim_account::ID).ok_or("Unknown protected Elder configuration")?;
        for (key,text) in q {
            if let Some(name)=key.strip_prefix("g.") {
                let Some(setting)=schema.iter().find(|d|d.key==name) else {return Err(format!("Unknown protected Elder grid parameter: {key}"));};
                protected_elder_grid(text,setting.def)?;
            }
        }
        return Ok(p);
    }
    let Some(id)=q.get("id").filter(|id|id.as_str()!="ehrs_sinetrend" && books::ehrs::reviewed_sinetrend(id)) else {return Ok(p);};
    let schema=books::ehrs::params(id).ok_or("Unknown reviewed Ehlers configuration")?;
    for (key,text) in q {
        if let Some(name)=key.strip_prefix("p.") {
            if !schema.iter().any(|d|d.key==name) || text.parse::<f64>().is_err() {
                return Err(format!("Invalid reviewed Ehlers parameter: {key}"));
            }
        }
        if let Some(name)=key.strip_prefix("g.") {
            let Some(setting)=schema.iter().find(|d|d.key==name) else {return Err(format!("Unknown reviewed Ehlers grid parameter: {key}"));};
            let unreviewed=||format!("Unreviewed Ehlers grid setting: {key}; only the exact configuration default is admitted");
            // Bound this reviewed request before the legacy grid parser casts
            // its floating count to usize. Nonfinite endpoints or huge counts
            // can otherwise overflow even though no alternate value is admitted.
            // Keep malformed syntax and ordinary legacy errors with grid().
            if let Ok(values)=text.split(':').map(|v|v.trim().parse::<f64>()).collect::<Result<Vec<_>,_>>() {
                if values.iter().any(|v|!v.is_finite()) {return Err(unreviewed());}
                if let [value]=values[..] {
                    if value!=setting.def {return Err(unreviewed());}
                }
                if let [lo,hi,step]=values[..] {
                    if step>0. && hi>=lo {
                        let steps=((hi-lo)/step+1e-9).floor();
                        if !steps.is_finite() || steps>999. {return Err(unreviewed());}
                        // Exact review applies before grid() rounds to 1e-9.
                        if (0..=steps as usize).any(|k|lo+k as f64*step!=setting.def) {return Err(unreviewed());}
                    }
                }
            }
            if grid(text)?.iter().any(|value|!value.is_finite() || *value!=setting.def) {
                return Err(unreviewed());
            }
        }
    }
    if let Some(note)=books::ehrs::validate(id,&p) {return Err(note);}
    Ok(p)
}

/// Bound only the four newly reviewed Burns grids before legacy integer conversion.
fn four_burns_grid(text:&str)->Result<Vec<f64>,String> {
    let bad=||"Reviewed Burns grid requires finite values and at most 1000 steps".to_string();
    let values:Vec<f64>=text.split(':').map(|v|v.trim().parse::<f64>()).collect::<Result<_,_>>().map_err(|_|bad())?;
    if values.iter().any(|v|!v.is_finite()) {return Err(bad());}
    let count=match values.as_slice() {
        [_]=>0., [lo,hi,step] if *step>0. && hi>=lo => (hi-lo)/step, _=>return Err(bad()),
    };
    if !count.is_finite() || count>999. {return Err(bad());}
    // Validate the unrounded values. Legacy grid() rounds to1e-9; a changed
    // near-default value must not acquire review by rounding into the default.
    let (lo,step)=match values.as_slice() {[a]=>(*a,1.),[a,_,s]=>(*a,*s),_=>unreachable!()};
    Ok((0..=(count+1e-9).floor() as usize).map(|i|lo+i as f64*step).collect())
}

/// Only this protected account gets a raw exact-default grid contract. Validate
/// before the legacy parser's rounding and floating-count-to-usize conversion.
fn protected_elder_grid(text:&str,expected:f64)->Result<(),String> {
    let bad=||"Protected Elder grid requires finite exact reviewed defaults and at most1000 values".to_string();
    let values=text.split(':').map(|v|v.trim().parse::<f64>()).collect::<Result<Vec<_>,_>>().map_err(|_|bad())?;
    if values.iter().any(|v|!v.is_finite()) {return Err(bad());}
    let (lo,step,steps)=match values.as_slice() {
        [value]=>(*value,1.,0.),
        [lo,hi,step] if *step>0. && hi>=lo => (*lo,*step,((hi-lo)/step+1e-9).floor()),
        _=>return Err(bad()),
    };
    if !steps.is_finite() || steps>999. {return Err(bad());}
    // There is one admitted value per setting: range bounds cannot encode an
    // alternate raw value even when float step/count rounding omits that bound.
    if let [lo,hi,_]=values.as_slice() {if *lo!=expected || *hi!=expected {return Err(bad());}}
    if (0..=steps as usize).any(|k|lo+k as f64*step!=expected) {return Err(bad());}
    if grid(text)?.iter().any(|v|!v.is_finite() || *v!=expected) {return Err(bad());}
    Ok(())
}

fn reviewed_single_session(id:&str)->bool {
    books::hbiab_reviewed::reviewed(id) || books::hbqts::reviewed::is_dema_index(id)
}

/// Resolve ticker + [from, to] (inclusive bar indices) + cost from query params.
fn resolve_context<'a>(ctx:&'a Ctx<'a>, q: &BTreeMap<String, String>) -> Result<(&'a Ctx<'a>, usize, usize, f64), String> {
    resolve_context_window(ctx, q, false)
}
/// The catalogue may resolve one observed session so its individually reviewed
/// methods can be evaluated. Ordinary detail/optimizer admission is unchanged.
fn resolve_context_window<'a>(ctx:&'a Ctx<'a>, q: &BTreeMap<String, String>, single_session_catalogue: bool) -> Result<(&'a Ctx<'a>, usize, usize, f64), String> {
    let dates: Vec<&str> = ctx.r.iter().map(|r| r.date.as_str()).collect();
    let from = q.get("from").filter(|s| !s.is_empty()).map_or(0, |f| dates.partition_point(|d| *d < f.as_str()));
    let to = q
        .get("to")
        .filter(|s| !s.is_empty())
        .map_or(dates.len() - 1, |t| dates.partition_point(|d| *d <= t.as_str()).saturating_sub(1));
    let single_session = single_session_catalogue || q.get("id").is_some_and(|id|reviewed_single_session(id));
    if from > to || (from == to && !single_session) {
        return Err("empty date range".into());
    }
    if single_session && q.get("to").is_some_and(|t|!t.is_empty() && dates.first().is_some_and(|first|t.as_str()<*first)){return Err("empty date range".into());}
    let cost = accounting::Costs::parse(q)?.side_rate(); // fees + slippage, bps per side exactly once
    Ok((ctx, from, to, cost))
}
#[cfg(test)]
fn resolve<'a>(st:&'a State,q:&BTreeMap<String,String>)->Result<(&'a Ctx<'a>,usize,usize,f64),String>{
    let t=q.get("ticker").map(String::as_str).unwrap_or(BENCHMARK);resolve_context(st.ctxs.get(t).ok_or("unknown ticker")?,q)
}

/// VIX strategies start where India VIX data starts, so their CAGR is not diluted by years they could never trade.
/// R4 #948: options that move a close-fill rule to next-open fills need the real-open start too.
fn open_fill_option(d: &connors::StrategyDef, p: &connors::Params) -> bool { d.id == "kftsm_swing" && p.get("active").is_some_and(|&v| v >= 0.5) || d.id == "kalosz_dynamic_breakout" && p.get("stoporder").is_some_and(|&v| v >= 0.5) }

fn window_start(ctx: &Ctx, d: &connors::StrategyDef, from: usize, p: &connors::Params) -> Option<usize> {
    // Accuracy gate: rules that fill at the open start where this index's opens are real (stale earlier).
    let from = match (gate::get(d.id), ctx.r.get(from).and_then(|r| gate::real_open_from(&r.ticker))) {
        (Some(g), Some(cutoff)) if g.clamp_open || instrument_policy::intraday_w1_spx_id(d.id) || open_fill_option(d, p) => from.max(ctx.r.partition_point(|r| r.date.as_str() < cutoff)), // intraday wave 1: the SPX-only rules read the daily open
        _ => from,
    };
    // options phase 2: option rules start where the underlying's option prices start
    let from = match options::coverage(d.id, ctx).filter(|_| instrument_policy::options_p2(d) || d.id == "mtpos_swing3" && p.get("option").is_some_and(|&v| v >= 0.5)) {
        Some((first, _)) => from.max(ctx.r.partition_point(|r| r.date.as_str() < first.as_str())),
        None => from,
    };
    if books::rbhetf::is_spread(d.id) && ctx.r.first().is_some_and(|r| r.ticker == futures::SPX_TICKER) { // R4 #922 (2): the book-market run starts when all eight indices and the VXO exist
        return books::rbhetf::us_start(ctx).map(|f| from.max(f));
    }
    // R4 #967: the card needs the minutes, so its run starts on their first day (a data limit)
    let from = match ctx.minutes { Some(m) if d.id == books::dobf2::ID || d.id == "jjmtafm_pivot_day" || d.id == "tdnmtt_spring_lv_pr" || books::apwms::HALF_HOUR.contains(&d.id) => from.max(ctx.r.partition_point(|r| r.date.as_str() < m.first())), _ => from };
    if !d.needs_vix {
        return Some(from);
    }
    if (d.id == "ats_cvr1" || d.id.starts_with("ptjmt_cvr4")) && futures::ctx_market(ctx).is_some() { // R4 #441: on &SP the volatility source is VXO_OHLC, not the served CBOE VIX
        return ctx.series("VXO_OHLC.Close").and_then(|v| v.iter().position(|x| x.is_finite())).map(|f| from.max(f));
    }
    ctx.vix.first.map(|f| from.max(f))
}

/// Why `window_start` left no window: the accuracy gate's real-open clamp (stale index opens) moved the start past the
/// end, or the volatility index does not cover the period.
fn window_refusal(ctx: &Ctx, d: &connors::StrategyDef, from: usize, to: usize, p: &connors::Params) -> String {
    if let (Some(g), Some(r)) = (gate::get(d.id), ctx.r.get(from)) {
        if let Some(cut) = gate::real_open_from(&r.ticker).filter(|c| (g.clamp_open || instrument_policy::intraday_w1_spx_id(d.id) || open_fill_option(d, p)) && r.date.as_str() < *c && ctx.r.partition_point(|x| x.date.as_str() < *c) >= to) {
            return format!("This rule fills at the opening price; {} opens in this file are real only from {cut} (earlier opens repeat the previous close), and the selected period ends before that. Choose a period that runs past {cut}.", r.ticker);
        }
    }
    "Required volatility-index data does not cover this period".into()
}

/// PERF-1 (10 Dec 2026): workers of one whole-catalogue summary. Was capped at 4, so an engine given 8 cores ran a summary on 4
/// (NIFTY 50 2010-2020: 4 workers each busy ~95 s). Now the cores this process may use: `available_parallelism` follows the
/// container's cpuset and CPU quota. VAULT_SUMMARY_WORKERS (1-64) overrides it. Rows are still reassembled in catalogue order.
fn summary_workers() -> usize {
    static FIXED: OnceLock<Option<usize>> = OnceLock::new();
    FIXED.get_or_init(|| std::env::var("VAULT_SUMMARY_WORKERS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (1..=64).contains(n)))
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |v| v.get()).min(64))
}
/// PERF-1 (review): readiness runs on the LIGHT lane next to single /run backtests, so it takes about half the engine's cores
/// (at least 1) and leaves the rest for them. VAULT_READINESS_WORKERS (1-64) overrides it.
fn readiness_workers() -> usize {
    static FIXED: OnceLock<Option<usize>> = OnceLock::new();
    FIXED.get_or_init(|| std::env::var("VAULT_READINESS_WORKERS").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (1..=64).contains(n)))
        .unwrap_or_else(|| (std::thread::available_parallelism().map_or(1, |v| v.get()).min(64) / 2).max(1))
}
/// PERF-1: `f(0..n)` on up to `workers` scoped threads (each takes the next index), results returned in index order.
/// A panic in `f` is re-raised on the caller, as the sequential loop would.
fn ordered_parallel_map<T: Send>(n: usize, workers: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let workers = workers.min(n).max(1);
    if workers <= 1 { return (0..n).map(&f).collect(); }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let parts: Vec<Vec<(usize, T)>> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..workers).map(|_| sc.spawn(|| {
            let mut got = Vec::new();
            loop { let k = next.fetch_add(1, Ordering::Relaxed); if k >= n { break; } got.push((k, f(k))); }
            got
        })).collect();
        hs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let mut slots: Vec<Option<T>> = (0..n).map(|_| None).collect();
    for part in parts { for (k, v) in part { slots[k] = Some(v); } }
    slots.into_iter().map(|v| v.expect("every index is computed once")).collect()
}
#[cfg(test)]
fn summary(st: &State, q: &BTreeMap<String, String>) -> Result<String, String> {summary_until(st,q,&AtomicBool::new(false))}
/// `stop` is set by the job table when no client is left; checked once per strategy. A stopped run is an Err nobody reads.
fn summary_until(st: &State, q: &BTreeMap<String, String>, stop: &AtomicBool) -> Result<String, String> {
    if q.contains_key("p.__raw_query_error") || q.get("id").is_some_and(|id|books::hbqts::reviewed::is_dema_index(id) || books::lkqts::stock_research_profile(id)){checked_params_of(q)?;}

    let selected=select_context(st,q)?;let held=selected.context(st);
    let mut definitions=query_catalogue(q);
    if let Some(id)=q.get("id").filter(|id|books::lkqts::stock_research_profile(id)) {definitions.retain(|d|d.id==id);}
    let single_session_catalogue=!q.contains_key("id") && definitions.iter().any(|d|reviewed_single_session(d.id));
    let (ctx, from, to, _cost) = resolve_context_window(&held, q, single_session_catalogue)?;
    let costs=accounting::Costs::parse(q)?;costs.ensure_rollover()?;
    // PERF item 3 (R4, 1 Dec 2026): the per-definition work is independent (read-only context), so it runs on scoped workers (summary_workers); rows are
    // reassembled in catalogue order, so the body is byte-identical to the sequential loop. `stop` is checked before every definition as before.
    let one = |k: usize| -> Result<Vec<String>, String> {
    let mut rows = Vec::new();
    for d in definitions[k..k + 1].iter() {
        if stop.load(Ordering::Relaxed) {return Err("cancelled".into());}
        let (from,to,auto)=match admit(ctx,d,from,to,&Params::new(),&selected,st,q) {Ok(a)=>a,Err(issue)=>{
            rows.push(format!("{{\"id\":\"{}\",\"blocked\":\"{}\",\"readiness\":\"{}\"}}", d.id, esc(&issue.note), issue.status));
            continue;
        }};
        let Some(from) = window_start(ctx, d, from, &Params::new()).filter(|&f| f < to || (f==to && reviewed_single_session(d.id))) else {
            let note=if from==to {"Single-session results are not admitted for this method".to_string()}else{window_refusal(ctx, d, from, to, &Params::new())};
            rows.push(format!("{{\"id\":\"{}\",\"blocked\":\"{}\",\"readiness\":\"needs_data\"}}", d.id,esc(&note)));
            continue;
        };
        let run = match selected_backtest_costs(&selected,st,q,ctx,d.id,from,to,costs,&Params::new()){Ok(run)=>run,Err(note)=>{rows.push(format!("{{\"id\":\"{}\",\"blocked\":\"{}\",\"readiness\":\"calculation_unavailable\"}}",d.id,esc(&note)));continue;}};
        // ~120-point equity sparkline for the strategy list
        let step = (run.equity.len() / 120).max(1);
        // Q32b S1: step_by never reaches the last bar; chain it so the preview ends on the final equity (total_return = last equity - 1)
        let last = run.equity.len().saturating_sub(1);
        let spark: Vec<String> = run.equity.iter().enumerate().filter(|(i, _)| i % step == 0 || *i == last).map(|(_, v)| if run.unit_exposure_report.is_some(){unit_exposure_report::number(*v)}else{num(*v)}).collect();
        rows.push(format!("{{\"id\":\"{}\",\"stats\":{},\"spark\":[{}],\"costs\":{}}}", d.id, if run.unit_exposure_report.is_some(){unit_exposure_report::stats_json(&financial_stats(ctx,&run,costs))}else{stats_json(&financial_stats(ctx, &run, costs))}, spark.join(","),if run.unit_exposure_report.is_some(){unit_exposure_report::costs_json(costs)}else if run.bandy_account.is_some(){bandy_costs_json(costs)}else if run.source_account.is_some(){costs.source_account_json()}else{costs.json()}));
        if d.book==books::chande::BOOK {let item=rows.last_mut().unwrap();item.pop();let _=write!(item,",\"experiment\":{}}}",experiment_json(d.id));}
        if selected.native(){let item=rows.last_mut().unwrap();item.pop();let _=write!(item,",\"provenance\":{}}}",source_provenance(st,q));}
        let mut auto=auto;auto.add_end(fut1::hole_note(d.id,ctx,run.from,run.to,&run.trades));auto.add_end(fut1::gap_note(d.id,ctx,run.from,run.to,&run.trades));
        if auto.is_some(){let item=rows.last_mut().unwrap();item.pop();let _=write!(item,",\"from\":\"{}\",\"to\":\"{}\"{}}}",ctx.r[from].date,ctx.r[to].date,auto.json());}
        else if auto.quote.is_some(){let item=rows.last_mut().unwrap();item.pop();let _=write!(item,"{}}}",auto.json());}
        let ruin=ruin_json(ctx,&run)+&leverage_json(&run);if !ruin.is_empty(){let item=rows.last_mut().unwrap();item.pop();let _=write!(item,"{ruin}}}");}
    }
    Ok(rows)
    };
    let n = definitions.len();
    // Q519 item 2: a background summary job exposes done/total (thread-local set by the job thread; None for a synchronous request)
    let prog = basket_portfolio::PROGRESS.with(|p| p.borrow().clone());
    if let Some(p) = &prog { p.total.store(n, Ordering::Relaxed); p.done.store(0, Ordering::Relaxed); p.phase.store(4, Ordering::Relaxed); }
    let workers = summary_workers().min(n.max(1));
    let mut slots: Vec<Option<Result<Vec<String>, String>>> = (0..n).map(|_| None).collect();
    if workers <= 1 {
        for (k, slot) in slots.iter_mut().enumerate() { let r = one(k); if let Some(p) = &prog { p.done.fetch_add(1, Ordering::Relaxed); } let bad = r.is_err(); *slot = Some(r); if bad { break; } }
    } else {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let failed = AtomicBool::new(false);
        let parts: Vec<Vec<(usize, Result<Vec<String>, String>)>> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..workers).map(|_| sc.spawn(|| {
                let mut got = Vec::new();
                loop {
                    if failed.load(Ordering::Relaxed) { break; }
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k >= n { break; }
                    let r = one(k);
                    if let Some(p) = &prog { p.done.fetch_add(1, Ordering::Relaxed); }
                    if r.is_err() { failed.store(true, Ordering::Relaxed); }
                    got.push((k, r));
                }
                got
            })).collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
        });
        for part in parts { for (k, r) in part { slots[k] = Some(r); } }
    }
    let mut rows: Vec<String> = Vec::with_capacity(n);
    for slot in slots {
        match slot { Some(Ok(mut r)) => rows.append(&mut r), Some(Err(e)) => return Err(e), None => return Err("cancelled".into()) }
    }
    Ok(format!("[{}]", rows.join(",")))
}

/// Typed diagnostic periods come from the method's effective schema defaults.
/// An unlabelled or differently typed moving average is not an SMA rule check.
struct DiagnosticSeries {
    rsi: Option<(usize, Vec<f64>)>,
    ma: Option<(usize, Vec<f64>)>,
    trend: Option<(usize, Vec<f64>)>,
    kestner_next: Option<books::lkqts::NextDiagnostics>,
    kestner_sob: Option<books::lkqts::SobDiagnostics>,
    kestner_tiar: Option<books::lkqts::TiarSourceDiagnostics>,
    kestner_macs: Option<books::lkqts::MacsSourceDiagnostics>,
}
fn diagnostic_series(ctx: &Ctx, id: &str, p: &Params) -> DiagnosticSeries {
    diagnostic_series_through(ctx,id,p,ctx.r.len().saturating_sub(1))
}
fn diagnostic_series_through(ctx: &Ctx,id: &str,p: &Params,to: usize) -> DiagnosticSeries {
    if books::lkqts::tiar_candidate(id) {
        return DiagnosticSeries{rsi:None,ma:None,trend:None,kestner_next:None,kestner_sob:None,kestner_tiar:books::lkqts::tiar_source_diagnostics(ctx,to,p),kestner_macs:None};
    }
    if books::lkqts::sob_candidate(id) {
        return DiagnosticSeries{rsi:None,ma:None,trend:None,kestner_next:None,kestner_sob:books::lkqts::sob_diagnostics(ctx,to,p),kestner_tiar:None,kestner_macs:None};
    }
    if books::lkqts::next_candidate(id) {
        return DiagnosticSeries{rsi:None,ma:None,trend:None,kestner_next:books::lkqts::next_diagnostics(id,ctx,to,p),kestner_sob:None,kestner_tiar:None,kestner_macs:None};
    }
    if id=="lkqts_ma1040" {
        return DiagnosticSeries{rsi:None,ma:Some((10,ctx.sma_n(10).into_owned())),trend:Some((40,ctx.sma_n(40).into_owned())),kestner_next:None,kestner_sob:None,kestner_tiar:None,kestner_macs:None};
    }
    let schema = connors::params(id);
    let period = |key: &str, kind: &str| {
        let def = schema.iter().find(|item| item.key == key)?;
        if !def.label.to_ascii_lowercase().contains(kind) { return None; }
        let value = p.get(key).copied().unwrap_or(def.def);
        // Diagnostic bounds do not alter the strategy's own parameter checks or calculations.
        if !value.is_finite() || !(1.0..=10_000.0).contains(&value) { return None; }
        Some(value.round().max(1.0) as usize)
    };
    DiagnosticSeries {
        rsi: period("rsi_n", "rsi").map(|n| (n, ctx.rsi_n(n).into_owned())),
        ma: period("ma", "sma").map(|n| (n, ctx.sma_n(n).into_owned())),
        trend: period("trend", "sma").map(|n| (n, ctx.sma_n(n).into_owned())),
        kestner_next:None,
        kestner_sob:None,kestner_tiar:None,kestner_macs:None,
    }
}

fn kestner_next_rule_state(i:usize,series:&DiagnosticSeries)->String {
    let Some(d)=&series.kestner_next else {return "null".into()};
    let Some(Some(state))=d.states.get(i) else {return "null".into()};
    let values=state.values.iter().map(|(name,value)|format!("\"{name}\":{}",full_precision_trade_return(*value))).collect::<Vec<_>>().join(",");
    format!("{{\"profile\":\"{}\",{},\"long_condition\":{},\"short_condition\":{}}}",d.profile,values,state.long_condition,state.short_condition)
}


fn kestner_macs_rule_state(i:usize,series:&DiagnosticSeries)->String {
    let Some(d)=&series.kestner_macs else{return "null".into()};let Some(Some(s))=d.states.get(i) else{return "null".into()};
    let pairs=s.pairs.iter().map(|p|format!("{{\"short_length\":{},\"long_length\":{},\"comparison_anchor\":{},\"centered_short_mean\":{},\"centered_long_mean\":{},\"pair_long\":{},\"pair_short\":{},\"pair_tie\":{}}}",p.short_length,p.long_length,full_precision_trade_return(p.comparison_anchor),full_precision_trade_return(p.centered_short_mean),full_precision_trade_return(p.centered_long_mean),p.pair_long,p.pair_short,p.pair_tie)).collect::<Vec<_>>().join(",");
    format!("{{\"profile\":\"{}\",\"arithmetic_convention\":\"{}\",\"pairs\":[{pairs}],\"long_pairs\":{},\"short_pairs\":{},\"tied_pairs\":{},\"macs\":{},\"long_condition\":{},\"short_condition\":{}}}",d.profile,d.arithmetic_convention,s.long_pairs,s.short_pairs,s.tied_pairs,s.macs,s.long_condition,s.short_condition)
}

fn validate_macs_execution_clocks(ctx:&Ctx,run:&Run,series:&DiagnosticSeries)->Result<(),String> {
    let fail=||"calculation_unavailable: MACS source trade cannot be bound to its completed-close predicate and next actual open or terminal mark".to_owned();
    let d=series.kestner_macs.as_ref().ok_or_else(fail)?;
    if d.profile!=books::lkqts::MACS_SOURCE_PROFILE || d.arithmetic_convention!=books::lkqts::MACS_RAW_NUMERIC_CONVENTION || d.states.len()!=run.to+1 {return Err(fail());}
    let side=|i:usize,dir:f64|d.states.get(i).and_then(Option::as_ref).is_some_and(|s|
        match dir {1.=>s.long_condition && !s.short_condition,-1.=>s.short_condition && !s.long_condition,_=>false});
    for t in &run.trades {
        if t.legs.len()!=1 || t.legs[0].w!=1. || t.entry_kind!="open" || !t.exits.is_empty() {return Err(fail());}
        let e=&t.legs[0];
        if e.i<=run.from || e.i>run.to || e.px!=ctx.o[e.i] || !side(e.i-1,t.dir)
            || t.exit_i<e.i || t.exit_i>run.to {return Err(fail());}
        if t.open {
            if t.exit_i!=run.to || t.signal_i!=run.to || t.exit_px!=ctx.c[run.to] {return Err(fail());}
        } else if t.signal_i<e.i || t.signal_i.checked_add(1)!=Some(t.exit_i)
            || t.exit_px!=ctx.o[t.exit_i] || !side(t.signal_i,-t.dir) {return Err(fail());}
    }
    Ok(())
}


/// Full-precision backend TIAR source state; no inferred/frontend indicator recurrence.
fn kestner_tiar_rule_state(i:usize,series:&DiagnosticSeries)->String {
    let Some(d)=&series.kestner_tiar else {return "null".into()};
    let Some(Some(s))=d.states.get(i) else {return "null".into()};
    format!("{{\"profile\":\"{}\",\"close\":{},\"close_lag5\":{},\"close_lag10\":{},\"close_lag15\":{},\"long_condition\":{},\"short_condition\":{}}}",d.profile,full_precision_trade_return(s.close),full_precision_trade_return(s.close_lag5),full_precision_trade_return(s.close_lag10),full_precision_trade_return(s.close_lag15),s.long_condition,s.short_condition)
}

/// Validate actual one-leg next-open/reversal/terminal structures before serializing clocks.
fn validate_tiar_execution_clocks(ctx:&Ctx,run:&Run,series:&DiagnosticSeries)->Result<(),String> {
    let fail=||"calculation_unavailable: TIAR source trade cannot be bound to its completed-close predicate and next actual open or terminal mark".to_owned();
    let d=series.kestner_tiar.as_ref().ok_or_else(fail)?;
    if d.profile!=books::lkqts::TIAR_SOURCE_PROFILE || d.states.len()!=run.to+1 {return Err(fail());}
    let side=|i:usize,dir:f64|d.states.get(i).and_then(Option::as_ref).is_some_and(|s|
        match dir {1.=>s.long_condition && !s.short_condition,-1.=>s.short_condition && !s.long_condition,_=>false});
    for t in &run.trades {
        if t.legs.len()!=1 || t.legs[0].w!=1. || t.entry_kind!="open" || !t.exits.is_empty() {return Err(fail());}
        let e=&t.legs[0];
        if e.i<=run.from || e.i>run.to || e.px!=ctx.o[e.i] || !side(e.i-1,t.dir)
            || t.exit_i<e.i || t.exit_i>run.to {return Err(fail());}
        if t.open {
            if t.exit_i!=run.to || t.signal_i!=run.to || t.exit_px!=ctx.c[run.to] {return Err(fail());}
        } else if t.signal_i<e.i || t.signal_i.checked_add(1)!=Some(t.exit_i)
            || t.exit_px!=ctx.o[t.exit_i] || !side(t.signal_i,-t.dir) {return Err(fail());}
    }
    Ok(())
}

/// Source state comes from the same fixed SOB diagnostic used by its runner.
/// Before79 it is unavailable;79..117 have a statistic but no complete channel.
fn kestner_sob_rule_state(i:usize,series:&DiagnosticSeries)->String {
    let Some(d)=&series.kestner_sob else {return "null".into()};
    let Some(Some(s))=d.states.get(i) else {return "null".into()};
    let integer=|v:Option<i16>|v.map_or("null".into(),|n|n.to_string());
    format!("{{\"profile\":\"{}\",\"high_horizon\":{},\"low_horizon\":{},\"statistic\":{},\"upper_40\":{},\"lower_40\":{},\"predicate_ready\":{},\"long_condition\":{},\"short_condition\":{}}}",d.profile,s.high_horizon,s.low_horizon,s.statistic,integer(s.upper_40),integer(s.lower_40),s.upper_40.is_some()&&s.lower_40.is_some(),s.long_condition,s.short_condition)
}

/// Refuse to serialize an inferred causal clock unless the actual SOB trade
/// still has its reviewed one-leg next-open/reversal/terminal-mark structure.
fn validate_sob_execution_clocks(ctx:&Ctx,run:&Run,series:&DiagnosticSeries)->Result<(),String> {
    let fail=||"calculation_unavailable: SOB source trade cannot be bound to its completed-close predicate and next actual open or terminal mark".to_owned();
    let d=series.kestner_sob.as_ref().ok_or_else(fail)?;
    if d.profile!=books::lkqts::SOB_PROPOSED_PROFILE || d.states.len()!=run.to+1 {return Err(fail());}
    let side=|i:usize,dir:f64|d.states.get(i).and_then(Option::as_ref).is_some_and(|s|
        s.upper_40.is_some() && s.lower_40.is_some() && match dir {1.=>s.long_condition && !s.short_condition,-1.=>s.short_condition && !s.long_condition,_=>false});
    for t in &run.trades {
        if t.legs.len()!=1 || t.legs[0].w!=1. || t.entry_kind!="open" || !t.exits.is_empty() {return Err(fail());}
        let e=&t.legs[0];
        if e.i<=run.from || e.i>run.to || e.px!=ctx.o[e.i] || !side(e.i-1,t.dir)
            || t.exit_i<e.i || t.exit_i>run.to {return Err(fail());}
        if t.open {
            if t.exit_i!=run.to || t.signal_i!=run.to || t.exit_px!=ctx.c[run.to] {return Err(fail());}
        } else if t.signal_i<e.i || t.signal_i.checked_add(1)!=Some(t.exit_i)
            || t.exit_px!=ctx.o[t.exit_i] || !side(t.signal_i,-t.dir) {return Err(fail());}
    }
    Ok(())
}

/// Completed-bar context labelled by actual date, indicator kind and period.
/// This describes a bar; it does not certify the source strategy or execution price.
fn snapshot(ctx: &Ctx, i: usize, series: &DiagnosticSeries) -> String {
    if i >= ctx.r.len() { return "null".into(); }
    let pct = |a: f64, b: f64| num((a / b - 1.0) * 100.0);
    let period = |value: &Option<(usize, Vec<f64>)>| value.as_ref().map_or("null".into(), |(n, _)| n.to_string());
    let kind = |value: &Option<(usize, Vec<f64>)>, name: &str| if value.is_some() { format!("\"{name}\"") } else { "null".into() };
    let rsi = series.rsi.as_ref().map_or("null".into(), |(_, values)| num(values[i]));
    let distance = |value: &Option<(usize, Vec<f64>)>| value.as_ref().map_or("null".into(), |(_, values)| pct(ctx.c[i], values[i]));
    format!(
        "{{\"date\":\"{}\",\"close\":{},\"rsi2\":{},\"vs_sma200\":{},\"vs_sma5\":{},\"vix_rsi2\":{},\"rsi_p\":{},\"rsi_period\":{},\"rsi_kind\":{},\"vs_ma_p\":{},\"ma_period\":{},\"ma_kind\":{},\"vs_trend_p\":{},\"trend_period\":{},\"trend_kind\":{},\"basis\":\"Completed daily close indicator context; not a source-rule or execution-price verification\"}}",
        esc(&ctx.r[i].date), num(ctx.c[i]), num(ctx.rsi2[i]), pct(ctx.c[i], ctx.ma200[i]), pct(ctx.c[i], ctx.ma5[i]), num(ctx.vix.rsi2.get(i).copied().unwrap_or(f64::NAN)),
        rsi, period(&series.rsi), kind(&series.rsi, "Wilder"), distance(&series.ma), period(&series.ma), kind(&series.ma, "SMA"), distance(&series.trend), period(&series.trend), kind(&series.trend, "SMA")
    )
}

/// A next-open exit cannot know that session's completed-close indicators.
/// Keep this source-specific diagnostic honest without changing legacy snapshots.
fn hv_exit_snapshot(ctx:&Ctx,t:&Trade)->String {
    if t.open {return "null".into();}
    format!("{{\"date\":\"{}\",\"phase\":\"open\",\"execution_px\":{},\"close\":null,\"rsi2\":null,\"vs_sma200\":null,\"vs_sma5\":null,\"vix_rsi2\":null,\"rsi_p\":null,\"rsi_period\":null,\"rsi_kind\":null,\"vs_ma_p\":null,\"ma_period\":null,\"ma_kind\":null,\"vs_trend_p\":null,\"trend_period\":null,\"trend_kind\":null,\"basis\":\"Idealized next genuine session OPEN exit. This session's completed-close indicators are unavailable at its open and are omitted.\"}}",ctx.r[t.exit_i].date,t.exit_px)
}

/// Causal clocks for the exact next-open Kestner stock applications. The legacy
/// signal field remains the exit-rule/terminal clock; it is never relabelled entry.
fn kestner_execution_clock(ctx:&Ctx,id:&str,t:&Trade,series:&DiagnosticSeries)->String {
    let precise=full_precision_trade_return;
    let state=|i:usize| {
        if books::lkqts::next_candidate(id) || books::lkqts::sob_candidate(id) || books::lkqts::tiar_candidate(id) || books::lkqts::macs_candidate(id) {
            let rule_state=if books::lkqts::macs_candidate(id){kestner_macs_rule_state(i,series)}else if books::lkqts::tiar_candidate(id){kestner_tiar_rule_state(i,series)}else if books::lkqts::sob_candidate(id){kestner_sob_rule_state(i,series)}else{kestner_next_rule_state(i,series)};
            if rule_state=="null" || i>=ctx.r.len() {return "null".into();}
            return format!("{{\"date\":\"{}\",\"phase\":\"completed_close\",\"close\":{},\"rule_state\":{rule_state}}}",ctx.r[i].date,precise(ctx.c[i]));
        }
        let fields=match id {
            "lkqts_cb4020" if i>=39 => {
                let extrema=|n:usize,high:bool|ctx.c[i+1-n..=i].iter().copied().fold(if high {f64::NEG_INFINITY}else{f64::INFINITY},|a,b|if high {a.max(b)}else{a.min(b)});
                format!("\"highest_close_40\":{},\"lowest_close_40\":{},\"highest_close_20\":{},\"lowest_close_20\":{}",precise(extrema(40,true)),precise(extrema(40,false)),precise(extrema(20,true)),precise(extrema(20,false)))
            },
            "lkqts_ma1040" if i>=40 =>match (&series.ma,&series.trend) {
                (Some((10,fast)),Some((40,slow)))=>format!("\"sma_10\":{},\"sma_40\":{},\"previous_sma_10\":{},\"previous_sma_40\":{}",precise(fast[i]),precise(slow[i]),precise(fast[i-1]),precise(slow[i-1])),
                _=>return "null".into(),
            },
            "lkqts_mom80" if i>=80=>format!("\"close_80_observations_ago\":{}",precise(ctx.c[i-80])),
            _=>return "null".into(),
        };
        format!("{{\"date\":\"{}\",\"phase\":\"completed_close\",\"close\":{},\"rule_state\":{{{fields}}}}}",ctx.r[i].date,precise(ctx.c[i]))
    };
    let entry=t.legs[0].i;
    let fill=|i:usize,px:f64|format!("{{\"date\":\"{}\",\"phase\":\"open\",\"price\":{}}}",ctx.r[i].date,precise(px));
    format!("{{\"entry_signal\":{},\"entry_fill\":{},\"exit_signal\":{},\"exit_fill\":{},\"terminal_mark\":{},\"legacy_signal_basis\":\"exit signal close for a closed trade; terminal observation for an open holding\",\"basis\":\"Actual supplied observations and idealized next-open fills; terminal mark is not an exit. Entry/exit rule states exclude the fill session's future close.\"}}",entry.checked_sub(1).map_or("null".into(),state),fill(entry,t.legs[0].px),if t.open {"null".into()}else{state(t.signal_i)},if t.open {"null".into()}else{fill(t.exit_i,t.exit_px)},if t.open {format!("{{\"date\":\"{}\",\"phase\":\"close_mark\",\"price\":{},\"exit_filled\":false}}",ctx.r[t.exit_i].date,precise(t.exit_px))}else{"null".into()})
}

fn bandy_costs_json(costs:accounting::Costs)->String {
    format!("{{\"fees_bps\":{},\"slippage_bps\":{},\"rollover_bps\":{},\"total_side_bps\":{},\"taxes\":null,\"rolls\":null,\"basis\":\"User-entered execution fees and slippage on actual entry and exit notional in a normalized fractional cash account; not a statutory tax schedule\",\"rollover_status\":\"No verified contract roll-event mapping\",\"slippage_status\":\"User-entered notional charge; observed fill prices are not rewritten\",\"money_status\":\"Dimensionless fractional units; no monetary quantities or taxes\",\"open_trade_cost_basis\":\"Bandy cash account charges actual entry/exit notional on filled sides; open marks pay entry only, separate hypothetical liquidation estimates are not deducted\"}}",full_precision_trade_return(costs.fees_bps),full_precision_trade_return(costs.slippage_bps),full_precision_trade_return(costs.rollover_bps),full_precision_trade_return(costs.fees_bps+costs.slippage_bps))
}

/// Production Bandy serializer, also exercised by the bounded verification adapter.
fn bandy_detail(ctx:&Ctx,id:&str,from:usize,to:usize,costs:accounting::Costs,run:&Run)->String {
    let account=run.bandy_account.as_ref().expect("Bandy report requires its own cash account");
    let precise=full_precision_trade_return;
    let list=|values:Vec<String>|format!("[{}]",values.join(","));
    let dates=list((from..=to).map(|i|format!("\"{}\"",ctx.r[i].date)).collect());
    let numbers=|v:&[f64]|list(v.iter().copied().map(precise).collect());
    let mut trades=Vec::new();
    for (i,(t,a)) in run.trades.iter().zip(&account.trade_audit).enumerate(){
        let legs=list(t.legs.iter().map(|l|format!("[{},{},{}]",l.i-from,precise(l.px),precise(l.w))).collect());
        let snapshot=|index:usize,phase:&str,px:f64|format!("{{\"date\":\"{}\",\"phase\":\"{}\",\"execution_px\":{},\"basis\":\"Fill or mark event; completed future-close indicators omitted\"}}",ctx.r[index].date,phase,precise(px));
        trades.push(format!("{{\"dir\":1,\"legs\":{},\"entry\":\"{}\",\"exit\":\"{}\",\"exit_i\":{},\"exit_px\":{},\"avg_px\":{},\"ret\":{},\"ret_full_precision\":{},\"bars\":{},\"open\":{},\"reason\":\"{}\",\"entry_kind\":\"{}\",\"at_entry\":{},\"at_exit\":{},\"signal\":\"{}\",\"exits\":[],\"accounting\":{}}}",legs,ctx.r[t.legs[0].i].date,ctx.r[t.exit_i].date,t.exit_i-from,precise(t.exit_px),precise(t.legs[0].px),precise(a.net/a.entry_equity),precise(a.net/a.entry_equity),t.exit_i-t.legs[0].i,t.open,esc(&t.reason),t.entry_kind,snapshot(t.legs[0].i,t.entry_kind,t.legs[0].px),snapshot(t.exit_i,if t.open{"mark"}else{t.entry_kind},t.exit_px),ctx.r[t.signal_i].date,account.ledger_json(i,ctx,costs.fees_bps,costs.slippage_bps)));
    }
    let gross=Run{trades:run.trades.clone(),from,to,equity:account.days.iter().map(|d|d.gross).collect(),bh:run.bh.clone(),source_account:None,bandy_account:Some(account.clone()),fut_marks:None,unit_exposure_report:None,option_account:None};
    let ohlc=format!("{{\"d\":{},\"o\":{},\"h\":{},\"l\":{},\"c\":{},\"v\":{}}}",dates,numbers(&ctx.o[from..=to]),numbers(&ctx.h[from..=to]),numbers(&ctx.l[from..=to]),numbers(&ctx.c[from..=to]),list((from..=to).map(|i|ctx.r[i].volume.map_or("null".into(),precise)).collect()));
    format!("{{\"id\":\"{}\",\"book\":\"hbiab\",\"dates\":{},\"close\":{},\"equity\":{},\"gross_equity\":{},\"bh\":{},\"trades\":{},\"ohlc\":{},\"source_account\":{},\"model_initial_equity\":1,\"stats\":{},\"gross_stats\":{},\"benchmark_symbol\":\"{}\",\"benchmark_stats\":{},\"costs\":{},\"accounting_basis\":\"{}\"}}",id,dates,numbers(&ctx.c[from..=to]),numbers(&run.equity),numbers(&gross.equity),numbers(&run.bh),list(trades),ohlc,account.json(ctx),stats_json(&financial_stats(ctx,run,costs)),stats_json(&stats(ctx,&gross,0.)),esc(&ctx.r[from].ticker),stats_json(&benchmark_stats(ctx,run)),bandy_costs_json(costs),esc(books::hbiab_reviewed::basis(id)))
}

/// Lane E6: the most trades one run response carries. A run with more trades (gh52w ~80k, acbff_mega_1min ~1M) answers
/// summary-only unless the caller asks for a page (trades_offset / trades_limit, limit at most the cap).
const TRADE_CAP:usize=20_000;
/// None = the full trade list, byte-identical to the response before E6 (no page asked for, and at or under the cap).
/// Some((offset,limit)) = only trades[offset..offset+limit] (chronological) plus a trades_page block; limit 0 = summary-only.
/// Source-account runs and the kfsc high-volatility orders carry per-trade arrays that must stay aligned with the full list, so they are never paged.
fn trade_page(q:&BTreeMap<String,String>,total:usize,pageable:bool)->Result<Option<(usize,usize)>,String>{
    let get=|k:&str|q.get(k).map(|v|v.parse::<usize>().map_err(|_|format!("{k} must be a whole number")));
    let (offset,limit)=(get("trades_offset").transpose()?,get("trades_limit").transpose()?);
    if !pageable {return if offset.is_some()||limit.is_some() {Err("This source-account run serves its full trade list only".into())} else {Ok(None)};}
    if offset.is_none()&&limit.is_none() {return Ok((total>TRADE_CAP).then_some((0,0)));}
    let limit=limit.unwrap_or(TRADE_CAP);
    if limit>TRADE_CAP {return Err(format!("trades_limit is at most {TRADE_CAP}"));}
    Ok(Some((offset.unwrap_or(0).min(total),limit)))
}

fn detail(st: &State, q: &BTreeMap<String, String>) -> Result<String, String> {
    if q.contains_key("p.__raw_query_error") || q.get("id").is_some_and(|id|books::lkqts::stock_research_profile(id)) {checked_params_of(q)?;}
    let selected=select_context(st,q)?;let held=selected.context(st);
    let (ctx, from, to, cost) = resolve_context(&held, q)?;
    let costs=accounting::Costs::parse(q)?;
    let id = q.get("id").ok_or("id missing")?;
    let cat = query_catalogue(q);
    let def = cat.iter().find(|d| d.id == id.as_str()).ok_or("unknown strategy")?;
    let p = checked_params_of(q)?;
    let (from,to,mut auto)=admit(ctx,def,from,to,&p,&selected,st,q).map_err(|issue|format!("{}: {}", issue.status, issue.note))?;
    costs.ensure_rollover()?;
    let from = window_start(ctx, def, from, &p).filter(|&f| f < to || (f==to && reviewed_single_session(id))).ok_or_else(|| window_refusal(ctx, def, from, to, &p))?;
    let _plots = plots::scope();
    books::rbtie::take_standing();
    let run = selected_backtest_costs(&selected,st,q,ctx,id,from,to,costs,&p)?;
    auto.standing=books::rbtie::take_standing().and_then(|s|standing_note(ctx,id,s));
    let filters=trade_filters(q)?;
    if filters.0>0.||filters.1 {auto.standing=None;} // R4 #926: the filter may drop the trade whose date the note names
    let run = apply_trade_filters(ctx,run,filters,costs.side_rate())?;
    // Rollover (carry.rs): the finished trades are priced again with it. Runs on their own account, and futures prices, do not take it.
    let carry=carry::parse(q)?;
    let carried=carry.is_some()&&run.source_account.is_none()&&run.bandy_account.is_none()&&run.unit_exposure_report.is_none()&&run.option_account.is_none()&&run.fut_marks.is_none()&&futures::ctx_market(ctx).is_none();
    let _carry=carry.filter(|_|carried).map(|rates|carry::scope(ctx.r.iter().map(|r|day_number(&r.date)).collect(),rates));
    let run=if carried {let (a,b)=(run.from,run.to);normalized_run(ctx,run.trades,a,b,costs.side_rate())?} else {run};
    let (from,to)=(run.from,run.to); // a run may start after the requested date (margin rates) or end early (wiped out)
    if run.unit_exposure_report.is_some() {
        let mut output=unit_exposure_detail::render(ctx,&run,costs)?;output.pop();let _=write!(output,",\"provenance\":{}{}}}",source_provenance(st,q),auto.json());return Ok(output);
    }
    if run.bandy_account.is_some() {
        let mut output=bandy_detail(ctx,id,from,to,costs,&run);output.pop();let _=write!(output,",\"provenance\":{}{}}}",source_provenance(st,q),auto.json());return Ok(output);
    }
    let mut diagnostics = diagnostic_series_through(ctx,id,&p,to);
    if books::lkqts::macs_candidate(id){
        let series=selected.macs_raw_series(st,q,ctx,to)?;
        diagnostics.kestner_macs=books::lkqts::macs_raw_source_diagnostics(&series,to,&p,books::lkqts::MacsThresholdProfile::DetailedProseInclusive);
        validate_macs_execution_clocks(ctx,&run,&diagnostics)?;
    }
    if books::lkqts::next_candidate(id) && diagnostics.kestner_next.is_none() {return Err("calculation_unavailable: Kestner causal indicator states are unavailable for the genuine selected prefix".into());}
    if books::lkqts::sob_candidate(id) {validate_sob_execution_clocks(ctx,&run,&diagnostics)?;}
    if books::lkqts::tiar_candidate(id) {validate_tiar_execution_clocks(ctx,&run,&diagnostics)?;}
    let price_number:fn(f64)->String=if books::lkqts::next_candidate(id) || books::lkqts::sob_candidate(id) || books::lkqts::tiar_candidate(id) || books::lkqts::macs_candidate(id) {full_precision_trade_return} else {num};
    // Keep all existing profiles' row precision unchanged. SOB source fills must
    // bind exactly to the full-precision native quotes and causal clock.
    let fill_number:fn(f64)->String=if books::lkqts::sob_candidate(id) || books::lkqts::tiar_candidate(id) || books::lkqts::macs_candidate(id){full_precision_trade_return}else{num};
    let mut o = String::with_capacity(1 << 20);
    let arr = |v: &mut String, it: &mut dyn Iterator<Item = String>| {
        v.push('[');
        v.push_str(&it.collect::<Vec<_>>().join(","));
        v.push(']');
    };
    o.push_str("{\"dates\":");
    arr(&mut o, &mut (from..=to).map(|k| format!("\"{}\"", ctx.r[k].date)));
    o.push_str(",\"close\":");
    arr(&mut o, &mut (from..=to).map(|k| price_number(ctx.c[k])));
    o.push_str(",\"equity\":");
    arr(&mut o, &mut run.equity.iter().map(|v| num(*v)));
    o.push_str(",\"bh\":");
    arr(&mut o, &mut run.bh.iter().map(|v| num(*v)));
    o.push_str(",\"trades\":");
    // Lane E6 (decisions #208/#239): a large trade list is served summary-only or by page; a run at or under the cap is unchanged.
    let page=trade_page(q,run.trades.len(),run.source_account.is_none()&&!(def.book=="kfsc"&&books::kfsc::reviewed_hv_rule(id)))?; // both carry per-trade arrays
    let mut allocation=1.;
    let fut_view=fut1::ledger_view(id,ctx,run.from,run.to)?;let lctx=fut_view.as_ref().unwrap_or(ctx); // Q561 (R4 #460): excursions on the futures bars
    let twins=intraday::twins(&run.trades); // R4 #907 (2)
    arr(&mut o, &mut run.trades.iter().enumerate().filter_map(|(i,t)| {
        if let Some(account)=&run.source_account {allocation=account.trade_audit[i].entry_equity;}
        if let Some(a)=&run.option_account {allocation=a.alloc[i];}
        let costs=accounting::Costs{fees_bps:trade_cost(&run,i,costs.fees_bps),slippage_bps:trade_cost(&run,i,costs.slippage_bps),..costs};
        // Outside the page: only the allocation moves on. TradeLedger::new's net_ret is t.ret(side rate) (source accounts are
        // never paged); skipping its excursion pass (a minute-file read per partial bar) keeps a summary-only answer fast.
        if page.is_some_and(|(offset,limit)|i<offset||i>=offset+limit) {allocation*=1.+t.ret(costs.side_rate());return None;}
        intraday::set_twin(twins[i]);
        let mut ledger=if run.source_account.is_some(){accounting::TradeLedger::source_account(ctx,t,allocation,costs)}else{accounting::TradeLedger::new(lctx,t,allocation,costs)};
        intraday::set_twin((0,0));
        // R4 #348 lane W1: Stridsman stop/target/reversal exits are price-level fills (accounting::path_points_with); strmm/strtw cards only
        // options phase 2: the underlying's daily range says nothing about the option's excursion
        if run.option_account.as_ref().is_some_and(|a|a.model!=books::units::MODEL) {ledger.observed_mae=None;ledger.observed_mfe=None;ledger.excursion_bars=0;} // a multi-unit trade is on the underlying itself (lane K43)
        allocation*=1.+ledger.net_ret;
        let legs: Vec<String> = t.legs.iter().map(|l| format!("[{},{},{}]", l.i - from, fill_number(l.px), num(l.w))).collect();
        let mut row=format!(
            "{{\"dir\":{},\"legs\":[{}],\"entry\":\"{}\",\"exit\":\"{}\",\"exit_i\":{},\"exit_px\":{},\"avg_px\":{},\"ret\":{},\"ret_full_precision\":{},\"bars\":{},\"open\":{},\"reason\":\"{}\",\"entry_kind\":\"{}\",\"at_entry\":{},\"at_exit\":{},\"signal\":\"{}\",\"exits\":[{}],\"accounting\":{}}}",
            t.dir, legs.join(","), ctx.r[t.legs[0].i].date, ctx.r[t.exit_i].date, t.exit_i - from, fill_number(t.exit_px),
            fill_number(t.avg_px()), num(ledger.net_ret), full_precision_trade_return(ledger.net_ret), t.exit_i - t.legs[0].i, t.open, esc(&t.reason), t.entry_kind,
            snapshot(ctx, if books::lkqts::stock_research_profile(id){t.legs[0].i.saturating_sub(1)}else{t.legs[0].i}, &diagnostics), if books::kfsc::reviewed_hv_rule(id) {hv_exit_snapshot(ctx,t)} else if books::lkqts::stock_research_profile(id)&&t.open {"null".into()}else {snapshot(ctx, t.signal_i, &diagnostics)}, ctx.r[if books::kfsc::reviewed_hv_rule(id) {t.exit_i}else{t.signal_i}].date,
            t.exits.iter().map(|(i, px, f)| format!("[{},{},{}]", i - from, num(*px), num(*f))).collect::<Vec<_>>().join(","),with_unit_allocation(ledger.json(),run.option_account.as_ref().filter(|a|a.model==books::units::MODEL).map(|a|a.alloc[i]))
        );
        if books::lkqts::stock_research_profile(id) {row.pop();let _=write!(row,",\"execution_clock\":{}}}",kestner_execution_clock(ctx,id,t,&diagnostics));}
        Some(row)
    }));
    o.push_str(&plots::json(from,to,num));
    if let Some((l,s))=carry {let _=write!(o,",\"carry\":{{\"long_bps\":{},\"short_bps\":{},\"applied\":{carried}}}",num(l),num(s));}
    if let Some((offset,limit))=page {let _=write!(o,",\"trades_page\":{{\"offset\":{offset},\"limit\":{limit},\"total\":{},\"cap\":{TRADE_CAP}}}",run.trades.len());}
    if let Some(d)=&diagnostics.kestner_next {
        let qualified=q.get("ticker").filter(|key|st.baskets.native_evidence(key).is_some()).ok_or("needs_data: Kestner report requires the actual server-qualified stock identity")?;
        let _=write!(o,",\"kestner_research\":{{\"id\":\"{}\",\"book\":\"lkqts\",\"qualified_ticker\":\"{}\",\"ticker\":\"{}\",\"provenance\":{},\"profile\":\"{}\",\"source_convention\":\"{}\",\"states\":[",esc(id),esc(qualified),esc(&ctx.r[from].ticker),source_provenance(st,q),d.profile,esc(books::lkqts::next_source_convention(id).unwrap_or("")));
        for i in from..=to {
            if i>from {o.push(',');}
            let _=write!(o,"{{\"source_index\":{i},\"date\":\"{}\",\"phase\":\"completed_close\",\"close\":{},\"rule_state\":{}}}",ctx.r[i].date,full_precision_trade_return(ctx.c[i]),kestner_next_rule_state(i,&diagnostics));
        }
        o.push_str("]}");
    }
    if let Some(d)=&diagnostics.kestner_sob {
        let qualified=q.get("ticker").filter(|key|st.baskets.native_evidence(key).is_some()).ok_or("needs_data: SOB report requires the actual server-qualified stock identity")?;
        let _=write!(o,",\"kestner_research\":{{\"id\":\"{}\",\"book\":\"lkqts\",\"qualified_ticker\":\"{}\",\"ticker\":\"{}\",\"provenance\":{},\"profile\":\"{}\",\"source_convention\":\"{}\",\"states\":[",esc(id),esc(qualified),esc(&ctx.r[from].ticker),source_provenance(st,q),d.profile,esc(books::lkqts::sob_source_convention()));
        for i in from..=to {
            if i>from {o.push(',');}
            let _=write!(o,"{{\"source_index\":{i},\"date\":\"{}\",\"phase\":\"completed_close\",\"close\":{},\"rule_state\":{}}}",ctx.r[i].date,full_precision_trade_return(ctx.c[i]),kestner_sob_rule_state(i,&diagnostics));
        }
        o.push_str("]}");
    }
    if let Some(d)=&diagnostics.kestner_tiar {
        let qualified=q.get("ticker").filter(|key|st.baskets.native_evidence(key).is_some()).ok_or("needs_data: TIAR report requires the actual server-qualified stock identity")?;
        let _=write!(o,",\"kestner_research\":{{\"id\":\"{}\",\"book\":\"lkqts\",\"qualified_ticker\":\"{}\",\"ticker\":\"{}\",\"provenance\":{},\"profile\":\"{}\",\"source_convention\":\"{}\",\"states\":[",esc(id),esc(qualified),esc(&ctx.r[from].ticker),source_provenance(st,q),d.profile,esc(books::lkqts::tiar_source_convention()));
        for i in from..=to {
            if i>from {o.push(',');}
            let _=write!(o,"{{\"source_index\":{i},\"date\":\"{}\",\"phase\":\"completed_close\",\"close\":{},\"rule_state\":{}}}",ctx.r[i].date,full_precision_trade_return(ctx.c[i]),kestner_tiar_rule_state(i,&diagnostics));
        }
        o.push_str("]}");
    }
    if let Some(d)=&diagnostics.kestner_macs {
        let qualified=q.get("ticker").filter(|key|st.baskets.native_evidence(key).is_some()).ok_or("needs_data: MACS report requires the actual server-qualified stock identity")?;
        let _=write!(o,",\"kestner_research\":{{\"id\":\"{}\",\"book\":\"lkqts\",\"qualified_ticker\":\"{}\",\"ticker\":\"{}\",\"provenance\":{},\"profile\":\"{}\",\"source_convention\":\"{}\",\"states\":[",esc(id),esc(qualified),esc(&ctx.r[from].ticker),source_provenance(st,q),d.profile,esc(books::lkqts::macs_source_convention()));
        for i in from..=to {
            if i>from {o.push(',');}
            let _=write!(o,"{{\"source_index\":{i},\"date\":\"{}\",\"phase\":\"completed_close\",\"close\":{},\"rule_state\":{}}}",ctx.r[i].date,full_precision_trade_return(ctx.c[i]),kestner_macs_rule_state(i,&diagnostics));
        }
        o.push_str("]}");
    }
    if selected.native(){let _=write!(o,",\"provenance\":{}",source_provenance(st,q));}
    let mut auto=auto;auto.add_end(fut1::hole_note(id,ctx,run.from,run.to,&run.trades));auto.add_end(fut1::gap_note(id,ctx,run.from,run.to,&run.trades));
    o.push_str(&auto.json());o.push_str(&ruin_json(ctx,&run));o.push_str(&leverage_json(&run));
    if selected.native() || def.book==books::chande::BOOK {
        o.push_str(",\"ohlc\":{");
        o.push_str("\"d\":");arr(&mut o,&mut (from..=to).map(|k|format!("\"{}\"",ctx.r[k].date)));
        for (name,field) in [("o",0),("h",1),("l",2),("c",3)]{let _=write!(o,",\"{name}\":");arr(&mut o,&mut (from..=to).map(|k|price_number([ctx.o[k],ctx.h[k],ctx.l[k],ctx.c[k]][field])));}
        o.push_str(",\"v\":");arr(&mut o,&mut (from..=to).map(|k|ctx.r[k].volume.map_or("null".into(),price_number)));o.push('}');
    }
    if def.book=="kfsc" && books::kfsc::reviewed_hv_rule(id) {
        let state=books::kfsc::hv_states(ctx);
        let precise=|v:f64|if v.is_finite(){v.to_string()}else{"null".into()};
        let _=write!(o,",\"high_volatility_research\":{{\"source_convention\":\"{}\",\"basis\":\"Normalized unit-allocation return research; exact price-return cost deductions per side. No funded capital, borrow or source portfolio reproduction. Terminal liquidation is an estimate.\",\"states\":[",esc(books::kfsc::HV_CONVENTION));
        for i in from..=to {
            if i>from {o.push(',');}
            let _=write!(o,"{{\"source_index\":{},\"date\":\"{}\",\"open\":{},\"high\":{},\"low\":{},\"close\":{},\"previous_close\":{},\"true_range\":{},\"simple_mean65\":{},\"close_fraction\":{},\"friday\":{},\"high_volatility\":{},\"tr_above\":{},\"upper_zone\":{},\"lower_zone\":{},\"exact_supported\":{},\"direction\":{}}}",i,ctx.r[i].date,precise(ctx.o[i]),precise(ctx.h[i]),precise(ctx.l[i]),precise(ctx.c[i]),precise(ctx.c[i-1]),precise(state.true_range[i]),precise(state.simple_mean65[i]),precise(state.close_fraction[i]),state.friday[i],state.high_volatility[i],state.high_volatility[i],state.upper_zone[i],state.lower_zone[i],state.exact_supported[i],state.direction[i]);
        }
        o.push_str("],\"orders\":[");
        let mut first_order=true;
        for t in &run.trades {
            let entry=t.legs[0].i;
            if !first_order {o.push(',');}first_order=false;
            let _=write!(o,"{{\"date\":\"{}\",\"source_index\":{},\"phase\":\"close\",\"event\":\"entry\",\"source_signal_date\":\"{}\",\"direction\":{},\"price\":{},\"filled\":true}}",ctx.r[entry].date,entry,ctx.r[t.signal_i].date,t.dir,precise(t.legs[0].px));
            if !t.open {let _=write!(o,",{{\"date\":\"{}\",\"source_index\":{},\"phase\":\"open\",\"event\":\"exit\",\"direction\":{},\"price\":{},\"filled\":true}}",ctx.r[t.exit_i].date,t.exit_i,t.dir,precise(t.exit_px));}
        }
        o.push_str("],\"normalized_equity_with_liquidation_estimate\":[");
        for (i,value) in run.equity.iter().enumerate(){if i>0{o.push(',');}o.push_str(&precise(*value));}
        o.push_str("]}");
    }
    let gross_equity=if let Some(a)=&run.option_account {a.gross[..run.equity.len()].to_vec()} else {run.source_account.as_ref().map_or_else(||equity_curve(run.fut_marks.clone().or_else(||futures::marks(ctx,&run.trades)).as_deref().unwrap_or(&ctx.c),&run.trades,from,to,0.),|a|a.days.iter().map(|d|d.gross).collect())};
    o.push_str(",\"gross_equity\":");arr(&mut o,&mut gross_equity.iter().copied().map(num));
    let gross=Run{trades:run.trades.clone(),from,to,equity:gross_equity,bh:run.bh.clone(),source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
    if let Some(a)=&run.option_account {
        let _=write!(o,",\"option_account\":{{\"model\":\"{}\",\"basis\":\"{}\"}},\"model_initial_equity\":1,\"stats\":{},\"gross_stats\":{},\"benchmark_symbol\":\"{}\",\"benchmark_stats\":{},\"costs\":{},\"accounting_basis\":\"{}\"}}",a.model,esc(a.basis),stats_json(&financial_stats(ctx,&run,costs)),stats_json(&stats(ctx,&gross,0.)),esc(&ctx.r[from].ticker),stats_json(&benchmark_stats(ctx,&run)),costs.json(),esc(a.basis));
        return Ok(o);
    }
    if let Some(account)=&run.source_account {
        let _=write!(o,",\"source_account\":{},\"model_initial_equity\":1,\"stats\":{},\"gross_stats\":{},\"benchmark_symbol\":\"{}\",\"benchmark_stats\":{},\"costs\":{},\"accounting_basis\":\"{}\"}}",account.json(ctx),stats_json(&financial_stats(ctx,&run,costs)),stats_json(&stats(ctx,&gross,0.)),esc(&ctx.r[from].ticker),stats_json(&benchmark_stats(ctx,&run)),costs.source_account_json(),esc(books::elcim_account::BASIS));
        return Ok(o);
    }
    let _ = write!(o, ",\"model_initial_equity\":1,\"stats\":{},\"gross_stats\":{},\"benchmark_symbol\":\"{}\",\"benchmark_stats\":{},\"costs\":{},\"accounting_basis\":\"Return-only report. The normalized compounding model begins at unit equity 1 before the first event. The first daily model return is equity[0]/1 - 1, including an initial fee or loss, and risk/drawdown reports retain that initial event. Net profit/closed_return_sum sums actual closed-trade net percentage returns and equals unrounded avg_net_pnl times closed trades. Open marks are excluded from that sum. total_return/compounded_return and charts use a separately labelled sequential unit-exposure compounding model including open liquidation estimates. No sized portfolio result is implied. Gross equity/stats independently compound the same fills at zero cost. Ledger gross/fee/slippage returns use the actual net pretrade allocation, so ledger_gross_return minus fee_return minus slippage_return reconciles net total_return. Open trades include modeled liquidation costs. No monetary sizing, statutory tax schedule or verified futures roll events are supplied.\"}}", stats_json(&financial_stats(ctx, &run, costs)),stats_json(&stats(ctx,&gross,0.)),esc(&ctx.r[from].ticker),stats_json(&benchmark_stats(ctx,&run)),costs.json());
    if def.book==books::chande::BOOK {o.pop();let _=write!(o,",\"experiment\":{}}}",experiment_json(id));}
    Ok(o)
}

/// Basket jobs use their own bounded, fail-fast permit. The shared single-stock
/// strategy engine and its calculation guards are unchanged.
const JSON_TYPE:&str="application/json; charset=utf-8";
const TEXT_TYPE:&str="text/plain; charset=utf-8";
fn compute_endpoint(st:&State,endpoint:&str,q:&BTreeMap<String,String>,stop:&AtomicBool)->jobs::Outcome {
    let result=match endpoint {
        "summary"=>summary_until(st,q,stop),
        "optimize"=>optimize_until(st,q,stop),
        "readiness"=>readiness_json(st,q),
        "run"=>detail(st,q),
        _=>basket_portfolio::run_until(st,q,stop),
    };
    match result {
        Ok(body)=>{
            // The basket time budget depends on the moment and on host load, not on the request.
            let cacheable=!(endpoint=="basket-run"&&body.contains("-second resource budget; no partial result"));
            jobs::Outcome{status:"200 OK",ctype:JSON_TYPE,body:body.into_bytes(),cacheable}
        }
        Err(note)=>jobs::Outcome{status:if note.starts_with("busy:")&&endpoint=="basket-run"{"429 Too Many Requests"}else{"400 Bad Request"},ctype:TEXT_TYPE,body:note.into_bytes(),cacheable:false},
    }
}
/// Files a result can depend on after startup. Rows in memory cannot change, so a changed preloaded file only causes a
/// harmless recompute; the stock CSVs and minute/option files are read per request, and a hit must not hide a change to
/// them (baskets.rs re-hashes each read and refuses a changed file; the recompute this forces keeps that refusal).
static DATA_FILES:OnceLock<Vec<std::path::PathBuf>>=OnceLock::new();
fn collect_data_files(file:Option<&str>,dirs:&[Option<&str>],basket_index:Option<std::path::PathBuf>)->Vec<std::path::PathBuf>{
    let mut files:Vec<_>=file.map(std::path::PathBuf::from).into_iter().chain(basket_index).collect();
    for dir in dirs.iter().flatten() {
        files.push(dir.into());
        if let Ok(entries)=std::fs::read_dir(dir){files.extend(entries.flatten().map(|e|e.path()));}
    }
    files
}
fn data_fingerprint(st:&State,q:&BTreeMap<String,String>)->u64{
    use std::hash::{Hash,Hasher};use std::os::unix::fs::MetadataExt;
    let mut hash=std::collections::hash_map::DefaultHasher::new();
    let mut stamp=|path:&std::path::Path|{
        path.hash(&mut hash);
        if let Ok(m)=std::fs::metadata(path){(m.len(),m.ino(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec()).hash(&mut hash);}
    };
    for path in DATA_FILES.get().into_iter().flatten(){stamp(path);}
    if let Some(path)=q.get("ticker").and_then(|key|st.baskets.source_path(key)){stamp(&path);}
    if let Some(basket)=q.get("basket"){for member in st.baskets.source_members(basket){if let Some(path)=st.baskets.source_path(&member.key){stamp(&path);}}}
    hash.finish()
}
/// Two workers for whole-catalogue work on the engine's two cores, two more so a 16 ms single backtest never waits behind a 13 s summary.
fn job_table()->&'static jobs::Table{
    static TABLE:OnceLock<Arc<jobs::Table>>=OnceLock::new();
    TABLE.get_or_init(||{
        // PERF 4: optional SSD copy of the expensive bodies. VAULT_DISK_CACHE_DIR unset = off. The salt ties a file to THIS binary (FNV over its bytes)
        // and THIS data (size + mtime of every path argument, the basket dir and the gap file), so a deploy or the nightly data job makes old files unreachable.
        if let Ok(dir)=std::env::var("VAULT_DISK_CACHE_DIR") {
            let mut h=jobs::disk::fnv(&std::fs::read(std::env::current_exe().unwrap_or_default()).unwrap_or_default(),0xcbf29ce484222325);
            let mut ids: Vec<String>=std::env::args().skip(1).filter(|a|a.starts_with('/')||a.starts_with('.')).collect();
            if let Ok(b)=std::env::var("VAULT_BASKET_DATA_DIR") { ids.push(b); }
            for a in ids {
                let m=std::fs::metadata(&a).ok();
                let t=m.as_ref().and_then(|m|m.modified().ok()).and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0,|d|d.as_nanos());
                h=jobs::disk::fnv(format!("{a}|{}|{t}",m.as_ref().map_or(0,|m|m.len())).as_bytes(),h);
                // one level down: a data directory's own mtime does not change when a file inside is rewritten
                if m.as_ref().is_some_and(|m|m.is_dir()) { if let Ok(rd)=std::fs::read_dir(&a) { let mut v: Vec<(String,u64,u128)>=rd.filter_map(|e|e.ok()).filter_map(|e|{let m=e.metadata().ok()?;Some((e.file_name().to_string_lossy().into_owned(),m.len(),m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos()))}).collect(); v.sort(); for (n,l,t) in v { h=jobs::disk::fnv(format!("{n}|{l}|{t}").as_bytes(),h); } } }
            }
            jobs::disk::configure(&dir,format!("{h:016x}"));
        }
        jobs::Table::start(2,2)
    })
}
fn serve_job(mut stream:TcpStream,st:Arc<State>,path:&str,guru:&str,endpoint:&str,mut q:BTreeMap<String,String>){
    // PERF follow-up 6: `stale_ok=1` is a transport flag (the page accepts a labelled previous-night answer while the data is being recomputed); it never reaches the calculation or the keys
    let stale_ok=q.remove("stale_ok").as_deref()==Some("1");
    // `job` (basket-run only) selects the background mode; `_job` is internal and a caller cannot set it
    let job_mode=if matches!(endpoint,"basket-run"|"summary"){q.remove("job")}else{None};
    q.remove("_job");
    if matches!(endpoint,"summary"|"readiness"|"basket-run") { // a captured default run (summary, readiness, basket run) is stored with the same key scheme and stamps (PERF 1/5, Q511)
        if let Some(body)=summary_store::lookup(path,&q) {
            let head=format!("HTTP/1.1 200 OK\r\nContent-Type: {JSON_TYPE}\r\nContent-Length: {}\r\nX-Vault-Source: precomputed\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",body.len());
            let _=stream.write_all(head.as_bytes());let _=stream.write_all(&body);
            return;
        }
        if stale_ok {
            if let Some((body,as_of))=summary_store::lookup_stale(path,&q) {
                let head=format!("HTTP/1.1 200 OK\r\nContent-Type: {JSON_TYPE}\r\nContent-Length: {}\r\nX-Vault-Source: precomputed-stale\r\nX-Vault-Stale: {as_of}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",body.len());
                let _=stream.write_all(head.as_bytes());let _=stream.write_all(&body);
                return;
            }
        }
    }
    let key=format!("{path}\0{q:?}\0{:x}",data_fingerprint(&st,&q));
    if let Some(mode)=job_mode {
        let reply=if mode=="start" {
            let (st2,guru2,q2)=(st.clone(),guru.to_string(),q.clone());
            if endpoint=="summary" {
                let ep=endpoint.to_string();
                basket_jobs::start(key,move|stop|{let _slot=basket_jobs::summary_slot();let owned=owned_query(&q2,&guru2);compute_endpoint(&st2,&ep,&owned,stop)})
            } else {
                basket_jobs::start(key,move|stop|{let mut owned=owned_query(&q2,&guru2);owned.insert("_job".into(),"1".into());compute_endpoint(&st2,"basket-run",&owned,stop)})
            }
        } else {basket_jobs::poll(&mode)};
        let no_store="Cache-Control: no-store\r\n";
        match reply {
            basket_jobs::Reply::Running(json)=>{
                let head=format!("HTTP/1.1 202 Accepted\r\nContent-Type: {JSON_TYPE}\r\nContent-Length: {}\r\n{no_store}Access-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",json.len());
                let _=stream.write_all(head.as_bytes());let _=stream.write_all(json.as_bytes());
            }
            basket_jobs::Reply::Finished(out)=>{
                let head=format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{no_store}Access-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",out.status,out.ctype,out.body.len());
                let _=stream.write_all(head.as_bytes());let _=stream.write_all(&out.body);
            }
            basket_jobs::Reply::Unknown=>respond(&mut stream,"404 Not Found",TEXT_TYPE,b"unknown or expired basket job; start the run again"),
            basket_jobs::Reply::Busy=>{
                let note=b"busy: The basket queue is full; retry shortly.";
                let head=format!("HTTP/1.1 429 Too Many Requests\r\nContent-Type: {TEXT_TYPE}\r\nContent-Length: {}\r\nRetry-After: 5\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",note.len());
                let _=stream.write_all(head.as_bytes());let _=stream.write_all(note);
            }
        }
        return;
    }
    let lane=if matches!(endpoint,"run"|"readiness"){jobs::Lane::Light}else{jobs::Lane::Heavy};
    let (guru,endpoint)=(guru.to_string(),endpoint.to_string());
    let compute:jobs::Compute=Box::new(move|stop|compute_endpoint(&st,&endpoint,&owned_query(&q,&guru),stop));
    match job_table().serve(key,lane,compute,&||jobs::peer_gone(&stream)) {
        jobs::Reply::Done(out)=>respond(&mut stream,out.status,out.ctype,&out.body),
        jobs::Reply::Busy=>{
            let note=b"busy: The research queue is full; retry shortly.";
            let head=format!("HTTP/1.1 429 Too Many Requests\r\nContent-Type: {TEXT_TYPE}\r\nContent-Length: {}\r\nRetry-After: 5\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",note.len());
            let _=stream.write_all(head.as_bytes());let _=stream.write_all(note);
        }
        jobs::Reply::Gone=>{}
    }
}

fn params_json(guru: &str) -> String {
    let items: Vec<String> = guru_catalogue(guru)
        .iter()
        .filter(|d| d.status == Status::Live)
        .map(|d| {
            let ps: Vec<String> = connors::params(d.id)
                .iter()
                .map(|p| format!("{{\"key\":\"{}\",\"label\":\"{}\",\"def\":{},\"min\":{},\"max\":{},\"step\":{}}}", p.key, esc(p.label), num(p.def), num(p.min), num(p.max), num(p.step)))
                .collect();
            format!("\"{}\":[{}]", d.id, ps.join(","))
        })
        .collect();
    format!("{{{}}}", items.join(","))
}

/// "min:max:step" (or a single value) -> grid values, rounded to 1e-9 so 0.1 steps land on clean numbers.
fn grid(spec: &str) -> Result<Vec<f64>, String> {
    let bad = || format!("bad range '{spec}', expected min:max:step");
    let v: Vec<f64> = spec.split(':').map(|x| x.trim().parse::<f64>()).collect::<Result<_, _>>().map_err(|_| bad())?;
    let (lo, hi, step) = match v[..] {
        [a] => (a, a, 1.0),
        [a, b, s] if s > 0.0 && b >= a => (a, b, s),
        _ => return Err(bad()),
    };
    let n = ((hi - lo) / step + 1e-9).floor() as usize + 1;
    if n > 1000 {
        return Err(format!("'{spec}' gives {n} values; use a bigger step"));
    }
    Ok((0..n).map(|k| ((lo + k as f64 * step) * 1e9).round() / 1e9).collect())
}

const MAX_COMBOS: usize = 50_000;
const FULL_COLS: &[&str] = &["total_return", "cagr", "sharpe", "sortino", "max_dd", "mar", "trades", "win_rate", "profit_factor", "avg_trade", "exposure", "t_stat", "avg_bars", "expectancy_ratio", "monthly_thickness", "avg_hold_days", "net_profit", "avg_net_pnl", "gross_total_return", "gross_avg_trade", "gross_win_rate", "gross_sharpe", "gross_max_dd", "ledger_gross_return", "fee_return", "slippage_return"];
const PART_COLS: &[&str] = &["total_return", "cagr", "sharpe", "max_dd", "trades", "win_rate", "t_stat"];

/// Every combination of the requested parameter ranges, run in parallel. Rows come in
/// mixed-radix order (last dimension changes fastest) so the UI can find grid neighbours.
/// With `split`, each combo is also run on [from, split) (in-sample) and [split, to] (out-of-sample).
#[cfg(test)]
fn optimize(st: &State, q: &BTreeMap<String, String>) -> Result<String, String> {optimize_until(st,q,&AtomicBool::new(false))}
fn optimize_until(st: &State, q: &BTreeMap<String, String>, stop: &AtomicBool) -> Result<String, String> {
    if q.contains_key("p.__raw_query_error") || q.get("id").is_some_and(|id|books::lkqts::stock_research_profile(id)) {checked_params_of(q)?;}
    let t0 = std::time::Instant::now();
    let selected=select_context(st,q)?;let held=selected.context(st);
    let (ctx, from, to, cost) = resolve_context(&held, q)?;
    let costs=accounting::Costs::parse(q)?;
    let id = q.get("id").ok_or("id missing")?.as_str();
    let cat = query_catalogue(q);
    let def = cat.iter().find(|d| d.id == id).ok_or("unknown strategy")?;
    let base = checked_params_of(q)?;
    let (from,to,_auto)=admit(ctx,def,from,to,&base,&selected,st,q).map_err(|issue|format!("{}: {}", issue.status, issue.note))?;
    costs.ensure_rollover()?;
    // A requested grid may select a different volatility series than the base setting.
    if let Some(spec) = q.get("g.src") {
        for value in grid(spec)? {
            let mut candidate=base.clone();candidate.insert("src".into(),value);
            if let Some(issue)=readiness::check(ctx,def,from,to,&candidate) {
                return Err(format!("{}: Grid src={value}: {}",issue.status,issue.note));
            }
        }
    }
    // a grid over `active` includes next-open runs
    let mut opens = base.clone(); if q.contains_key("g.active") { opens.insert("active".into(), 1.0); }
    let from = window_start(ctx, def, from, &opens).filter(|&f| f < to || (f==to && reviewed_single_session(id))).ok_or_else(|| window_refusal(ctx, def, from, to, &opens))?;
    let mut dims: Vec<(&str, Vec<f64>)> = Vec::new();
    for p in connors::params(id) {
        if let Some(spec) = q.get(&format!("g.{}", p.key)) {
            dims.push((p.key, grid(spec)?));
        }
    }
    let combos: usize = dims.iter().map(|d| d.1.len()).product();
    if id==books::elcim_account::ID {
        for (key,values) in &dims {for &v in values {let mut p=base.clone();p.insert((*key).into(),v);if let Some(note)=books::elcim_account::validate(&p){return Err(note);}}}
        if q.keys().any(|k|k.starts_with("g.")&&!dims.iter().any(|(key,_)|k==&format!("g.{key}"))){return Err("Unknown protected Elder grid parameter".into());}
    }
    if def.book==books::chande::BOOK {
        for (key,values) in &dims {
            for &value in values {let mut candidate=base.clone();candidate.insert((*key).into(),value);
                if let Some(note)=books::chande::validate(id,&candidate) {return Err(note);}}
        }
        if q.keys().any(|k|k.starts_with("g.") && !dims.iter().any(|(name,_)|k==&format!("g.{name}"))) {
            return Err("Unknown Chande grid parameter".into());
        }
    }
    if combos > MAX_COMBOS {
        return Err(format!("{combos} combinations; the limit is {MAX_COMBOS}. Narrow a range or raise a step."));
    }
    let dates: Vec<&str> = ctx.r.iter().map(|r| r.date.as_str()).collect();
    let split = q
        .get("split")
        .filter(|s| !s.is_empty())
        .map(|s| dates.partition_point(|d| *d < s.as_str()))
        .filter(|&s| s > from + 20 && s + 20 < to);
    let metrics_v = |p: &Params| -> Result<Vec<f64>,String> {
        if let Some(issue)=readiness::check(ctx,def,from,to,p){return Err(issue.note);}
        let full = selected_backtest_costs(&selected,st,q,ctx,id,from,to,costs,p)?;
        let s = financial_stats(ctx, &full, costs);
        let mut out: Vec<f64> = FULL_COLS.iter().map(|k| s[k]).collect();
        for (a, b) in split.map(|s| [(from, s - 1), (s, to)]).into_iter().flatten() {
            let r = selected_backtest_costs(&selected,st,q,ctx,id,a,b,costs,p)?;
            let s = financial_stats(ctx, &r, costs);
            out.extend(PART_COLS.iter().map(|k| s[k]));
        }
        Ok(out)
    };
    let book_metrics=metrics_v(&Params::new())?;
    let serialize_stat:fn(f64)->String=if books::hbqts::reviewed::is_dema_index(id){unit_exposure_report::statistic_number}else{num};
    let metrics = book_metrics.iter().map(|v|serialize_stat(*v)).collect::<Vec<_>>().join(",");
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(combos);
    // each row: parameter values, then FULL_COLS (and IS/OOS PART_COLS)
    let rows_v: Vec<Vec<f64>> = std::thread::scope(|sc| -> Result<Vec<Vec<f64>>,String> {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                let (dims, base, metrics_v) = (&dims, &base, &metrics_v);
                sc.spawn(move || {
                    (t..combos)
                        .step_by(threads)
                        .map(|k| {
                            if stop.load(Ordering::Relaxed) {return Err("cancelled".to_string());}
                            let (mut p, mut r, mut vals) = (base.clone(), k, vec![0.0; dims.len()]);
                            for (j, (key, vs)) in dims.iter().enumerate().rev() {
                                let v = vs[r % vs.len()];
                                r /= vs.len();
                                p.insert(key.to_string(), v);
                                vals[j] = v;
                            }
                            vals.extend(metrics_v(&p)?);
                            Ok((k, vals))
                        })
                        .collect::<Result<Vec<_>,String>>()
                })
            })
            .collect();
        let mut all: Vec<(usize, Vec<f64>)> = Vec::new();
        for h in hs {all.extend(h.join().map_err(|_|"Optimization worker failed safely; no results published".to_string())??);}
        all.sort_by_key(|r| r.0);
        Ok(all.into_iter().map(|r| r.1).collect())
    })?;
    let col = |name: &str| dims.len() + FULL_COLS.iter().position(|c| *c == name).unwrap();
    // a setting must trade regularly: at least half the book setting's yearly rate, clamped to 1..5 trades a year, and 10 in total
    let yrs = years(ctx, from, to);
    let book_trades = book_metrics[FULL_COLS.iter().position(|c| *c == "trades").unwrap()];
    let (per_year, min_trades) = optimizer_trade_requirement(book_trades, yrs);
    // settings with identical results are one candidate, represented by the one with the fewest changes from the book
    let defs: Vec<f64> = dims.iter().map(|(k, _)| connors::params(id).iter().find(|p| p.key == *k).map_or(f64::NAN, |p| p.def)).collect();
    // Additive accounting columns must not change the historical outcome-
    // deduplication population, percentiles or picks at unchanged side costs.
    let outcome_cols:Vec<usize>=(dims.len()..dims.len()+16).chain(dims.len()+FULL_COLS.len()..rows_v.first().map_or(0,Vec::len)).collect();
    let (rank_json, pool) = conclude_rank_with_outcomes(&rows_v, col("trades"), &RANK_STATS.map(|(k, _)| col(k)), min_trades, per_year, &defs,Some(&outcome_cols));
    // slim=1: only the ranked candidates' rows (as {"index": row}), so the conclusion view does not download every combo
    let slim = q.get("slim").is_some_and(|v| v == "1");
    let row_s = |r: &Vec<f64>| format!("[{}]", r.iter().map(|v| serialize_stat(*v)).collect::<Vec<_>>().join(","));
    let rows: Vec<String> = if slim { vec![] } else { rows_v.iter().map(row_s).collect() };
    let picked: Vec<String> = if slim { pool.iter().map(|&i| format!("\"{i}\":{}", row_s(&rows_v[i]))).collect() } else { vec![] };
    let mut cols: Vec<String> = dims.iter().map(|d| format!("\"p.{}\"", d.0)).collect();
    cols.extend(FULL_COLS.iter().map(|c| format!("\"{c}\"")));
    for part in split.map(|_| ["is_", "oos_"]).into_iter().flatten() {
        cols.extend(PART_COLS.iter().map(|c| format!("\"{part}{c}\"")));
    }
    let dims_json: Vec<String> = dims.iter().map(|(k, v)| format!("{{\"key\":\"{k}\",\"values\":[{}]}}", v.iter().map(|x| serialize_stat(*x)).collect::<Vec<_>>().join(","))).collect();
    let fixed: Vec<String> = base.iter().map(|(k, v)| format!("\"{}\":{}", esc(k), serialize_stat(*v))).collect();
    Ok(format!(
        "{{\"id\":\"{id}\",\"from\":\"{}\",\"to\":\"{}\",\"split\":{},\"combos\":{combos},\"threads\":{threads},\"ms\":{},\"dims\":[{}],\"fixed\":{{{}}},\"cols\":[{}],\"book\":[{}],\"rank\":{rank_json},\"picked\":{{{}}},\"rows\":[{}],\"costs\":{},\"provenance\":{},\"experiment\":{}}}",
        dates[from], dates[to], split.map_or("null".into(), |s| format!("\"{}\"", dates[s])), t0.elapsed().as_millis(),
        dims_json.join(","), fixed.join(","), cols.join(","), metrics, picked.join(","), rows.join(","),if books::hbqts::reviewed::is_dema_index(id){unit_exposure_report::costs_json(costs)}else if books::hbiab_reviewed::reviewed(id){bandy_costs_json(costs)}else if id==books::elcim_account::ID{costs.source_account_json()}else{costs.json()},source_provenance(st,q),experiment_json(id)
    ))
}

/// The five stats the conclusion ranks on (column name, label).
const RANK_STATS: [(&str, &str); 5] = [("cagr", "CAGR"), ("sharpe", "Sharpe"), ("monthly_thickness", "Monthly thickness"), ("expectancy_ratio", "Expectancy ratio"), ("mar", "CAR/MDD")];
const MIN_TRADES: f64 = 10.0; // below this, Sharpe / expectancy of a combo are noise
const MIN_PER_YEAR: (f64, f64) = (1.0, 5.0); // required trades a year = half the book's rate, kept within these bounds
const GROUP_N: usize = 5;


/// Keep the displayed annual rate unchanged, but round the required total in
/// trade-count units. Dividing an integer count by years and multiplying back
/// can turn an exact integer minimum into its next integer at ceil().
/// Inputs come from finite closed-trade counts and the positive calendar years().
fn optimizer_trade_requirement(book_trades: f64, yrs: f64) -> (f64, f64) {
    let per_year = ((book_trades / yrs) * 0.5).clamp(MIN_PER_YEAR.0, MIN_PER_YEAR.1);
    let min_trades = (book_trades * 0.5)
        .clamp(MIN_PER_YEAR.0 * yrs, MIN_PER_YEAR.1 * yrs)
        .ceil()
        .max(MIN_TRADES);
    (per_year, min_trades)
}

/// Claude's conclusion ranking over every optimizer combination:
/// 1. eligible = one row per distinct outcome (identical stats), kept as the setting with the fewest changes from the book, with enough closed trades (min_trades: per_year a year over the window, at least MIN_TRADES) and all five stats finite;
/// 2. percentile of each stat across the eligible combos (rank-based, ties averaged, 0-100);
/// 3. five groups: the top GROUP_N combos by each stat;
/// 4. cross-comparison: every candidate in the pooled groups is compared on all five stats with each group's leader
///    (its stat as a share of the leader's value, and its percentile);
/// 5. score = mean of the five percentiles (a candidate must be good on all five, not one); ties -> higher weakest percentile, then CAGR.
/// The top 3 by score are the picks. Returns JSON with everything needed to show / audit each step.
fn conclude_rank(rows: &[Vec<f64>], trades_col: usize, stat_cols: &[usize; 5], min_trades: f64, per_year: f64, defs: &[f64]) -> (String, Vec<usize>) {
    conclude_rank_with_outcomes(rows,trades_col,stat_cols,min_trades,per_year,defs,None)
}
fn conclude_rank_with_outcomes(rows: &[Vec<f64>], trades_col: usize, stat_cols: &[usize; 5], min_trades: f64, per_year: f64, defs: &[f64],outcome_cols:Option<&[usize]>) -> (String, Vec<usize>) {
    let nd = defs.len();
    let changes = |i: usize| (0..nd).filter(|&j| (rows[i][j] - defs[j]).abs() > 1e-9).count();
    let mut by_outcome: BTreeMap<Vec<u64>, usize> = BTreeMap::new(); // identical stats = identical trades
    for i in (0..rows.len()).filter(|&i| rows[i][trades_col] >= min_trades && stat_cols.iter().all(|&c| rows[i][c].is_finite())) {
        let key: Vec<u64> = if let Some(cols)=outcome_cols {cols.iter().map(|&j|(rows[i][j] as f32).to_bits() as u64).collect()}else{rows[i][nd..].iter().map(|v| (*v as f32).to_bits() as u64).collect()}; // historical summary identity, not proof of identical trades
        let e = by_outcome.entry(key).or_insert(i);
        if changes(i) < changes(*e) { *e = i; }
    }
    let mut elig: Vec<usize> = by_outcome.into_values().collect();
    elig.sort();
    if elig.is_empty() {
        return (format!("{{\"eligible\":0,\"distinct\":0,\"total\":{},\"min_trades\":{},\"per_year\":{},\"groups\":[],\"pool\":[],\"top3\":[]}}", rows.len(), num(min_trades), num(per_year)), vec![]);
    }
    let m = elig.len();
    // percentile per stat: position among eligible sorted ascending, ties share the average rank, scaled to 0..100
    let pct: Vec<Vec<f64>> = stat_cols.iter().map(|&c| {
        let mut ord: Vec<usize> = (0..m).collect();
        ord.sort_by(|&a, &b| rows[elig[a]][c].partial_cmp(&rows[elig[b]][c]).unwrap());
        let mut p = vec![0.0; m];
        let mut k = 0;
        while k < m {
            let mut j = k;
            while j + 1 < m && rows[elig[ord[j + 1]]][c] == rows[elig[ord[k]]][c] { j += 1; }
            let r = (k + j) as f64 / 2.0;
            for t in k..=j { p[ord[t]] = if m == 1 { 100.0 } else { r / (m - 1) as f64 * 100.0 }; }
            k = j + 1;
        }
        p
    }).collect();
    let groups: Vec<Vec<usize>> = stat_cols.iter().map(|&c| {
        let mut ord: Vec<usize> = (0..m).collect();
        ord.sort_by(|&a, &b| rows[elig[b]][c].partial_cmp(&rows[elig[a]][c]).unwrap().then(a.cmp(&b)));
        ord.truncate(GROUP_N);
        ord
    }).collect();
    let mut pool: Vec<usize> = groups.iter().flatten().copied().collect();
    pool.sort();
    pool.dedup();
    let score = |e: usize| (0..5).map(|s| pct[s][e]).sum::<f64>() / 5.0;
    let weakest = |e: usize| (0..5).map(|s| pct[s][e]).fold(f64::MAX, f64::min);
    let mut ranked = pool.clone();
    ranked.sort_by(|&a, &b| score(b).partial_cmp(&score(a)).unwrap()
        .then(weakest(b).partial_cmp(&weakest(a)).unwrap())
        .then(rows[elig[b]][stat_cols[0]].partial_cmp(&rows[elig[a]][stat_cols[0]]).unwrap()));
    let cand = |e: usize| {
        let r = &rows[elig[e]];
        let vs_leader: Vec<String> = (0..5).map(|s| { let l = rows[elig[groups[s][0]]][stat_cols[s]]; num(if l != 0.0 { r[stat_cols[s]] / l } else { f64::NAN }) }).collect();
        let in_groups: Vec<String> = (0..5).filter(|&s| groups[s].contains(&e)).map(|s| format!("\"{}\"", RANK_STATS[s].0)).collect();
        format!("{{\"row\":{},\"score\":{},\"weakest\":{},\"pct\":[{}],\"vs_leader\":[{}],\"groups\":[{}]}}",
            elig[e], num(score(e)), num(weakest(e)), (0..5).map(|s| num(pct[s][e])).collect::<Vec<_>>().join(","), vs_leader.join(","), in_groups.join(","))
    };
    let groups_json: Vec<String> = groups.iter().enumerate().map(|(s, g)| format!("{{\"stat\":\"{}\",\"label\":\"{}\",\"rows\":[{}]}}", RANK_STATS[s].0, RANK_STATS[s].1, g.iter().map(|&e| elig[e].to_string()).collect::<Vec<_>>().join(","))).collect();
    (format!("{{\"eligible\":{m},\"distinct\":{m},\"total\":{},\"min_trades\":{},\"per_year\":{},\"stats\":[{}],\"groups\":[{}],\"pool\":[{}],\"top3\":[{}]}}",
        rows.len(), num(min_trades), num(per_year), RANK_STATS.iter().map(|(k, _)| format!("\"{k}\"")).collect::<Vec<_>>().join(","), groups_json.join(","),
        ranked.iter().map(|&e| cand(e)).collect::<Vec<_>>().join(","), ranked.iter().take(3).map(|&e| cand(e)).collect::<Vec<_>>().join(",")), ranked.iter().map(|&e| elig[e]).collect())
}

/// YT's own written conclusions, one text file per key (e.g. "rsi2_4" or "rsi2_4.us").
fn note_path(q: &BTreeMap<String, String>) -> Result<String, String> {
    let k = q.get("key").ok_or("key missing")?;
    if k.is_empty() || k.len() > 80 || !k.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)) || k.starts_with('.') {
        return Err("bad key".into());
    }
    let dir = std::env::var("VAULT_NOTES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../notes").into());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(format!("{dir}/{k}.txt"))
}

fn respond(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let head = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n", body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn handle(mut stream: TcpStream, st: Arc<State>) {
    // Read the head, then the body up to Content-Length (POST /api/notes only; 1 MB cap).
    let (mut buf, mut chunk) = (Vec::new(), [0u8; 8192]);
    let head_end = loop {
        let n = stream.read(&mut chunk).unwrap_or(0);
        buf.extend_from_slice(&chunk[..n]);
        if let Some(h) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break h;
        }
        if n == 0 || buf.len() > 1 << 16 {
            return;
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let len: usize = head
        .lines()
        .find_map(|l| l.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case("content-length")).and_then(|(_, v)| v.trim().parse().ok()))
        .unwrap_or(0);
    if len > 1 << 20 {
        return respond(&mut stream, "413 Payload Too Large", "text/plain", b"note too large");
    }
    while buf.len() < head_end + 4 + len {
        match stream.read(&mut chunk) {
            Ok(n) if n > 0 => buf.extend_from_slice(&chunk[..n]),
            _ => break,
        }
    }
    let body = &buf[(head_end + 4).min(buf.len())..];
    let mut parts = head.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    // The new owner decodes ORIGINAL request bytes before legacy query()
    // collection can discard repeated or malformed names. A rejected request
    // returns here; it never reaches legacy context conversion or execution.
    if target.starts_with("/api/guru/pristine/") {
        let result = pristine_http::parse(&buf[..head_end]).and_then(|request| {
            use pristine_http::Endpoint;
            let _research_slot = if matches!(request.endpoint, Endpoint::Strategies | Endpoint::Params) {
                None
            } else {
                Some(PRISTINE_RESEARCH_SLOT.try_lock().map_err(|_| pristine_request::Failure {
                    stage: "request", code: "pristine_server_busy", at: None, signal_i: None, source_i: None,
                })?)
            };
            match request.endpoint {
                Endpoint::Strategies => Ok(pristine_api::catalogue_json()),
                Endpoint::Params => Ok(pristine_api::params_json()),
                Endpoint::Readiness => pristine_api::readiness(&st.baskets, &request.query),
                Endpoint::Summary => pristine_api::summary(&st.baskets, &request.query),
                Endpoint::Run => pristine_request::execute(&st.baskets, &request.query),
            }
        });
        return match result {
            Ok(body) => respond(&mut stream, "200 OK", "application/json; charset=utf-8", body.as_bytes()),
            Err(error) => {
                let status = match error.code {
                    "pristine_unknown_endpoint" => "404 Not Found",
                    "pristine_method_not_allowed" => "405 Method Not Allowed",
                    "pristine_server_busy" => "429 Too Many Requests",
                    _ => "400 Bad Request",
                };
                respond(&mut stream, status, "application/json; charset=utf-8", pristine_api::failure_json(&error).as_bytes())
            }
        };
    }
    let (path, q) = query(target);
    if method == "POST" && path == "/api/notes" {
        let r = note_path(&q).and_then(|f| {
            let tmp = format!("{f}.tmp");
            std::fs::write(&tmp, body).and_then(|_| std::fs::rename(&tmp, &f)).map_err(|e| e.to_string())
        });
        return match r {
            Ok(()) => respond(&mut stream, "200 OK", "text/plain", b"saved"),
            Err(e) => respond(&mut stream, "400 Bad Request", "text/plain", e.as_bytes()),
        };
    }
    if method != "GET" {
        return respond(&mut stream, "405 Method Not Allowed", "text/plain", b"GET only");
    }
    if let Some((guru,endpoint))=path.strip_prefix("/api/guru/").and_then(|rest|rest.split_once('/'))
        .filter(|(guru,endpoint)|matches!(*guru,"connors"|"chande"|"ross")&&matches!(*endpoint,"summary"|"optimize"|"basket-run"|"run"|"readiness")) {
        return serve_job(stream,st,&path,guru,endpoint,q);
    }
    let json = |r: Result<String, String>, s: &mut TcpStream| match r {
        Ok(b) => respond(s, "200 OK", "application/json; charset=utf-8", b.as_bytes()),
        Err(e) => respond(s, "400 Bad Request", "text/plain; charset=utf-8", e.as_bytes()),
    };
    match path.as_str() {
        "/api/ohlc" => json(chart_ohlc_json(&st,&q), &mut stream),
        "/api/tickers" => {
            let mut items: Vec<String> = st
                .ctxs
                .iter()
                .map(|(t, c)| format!("{{\"ticker\":\"{}\",\"first\":\"{}\",\"last\":\"{}\",\"has_volume\":{},\"series\":[{}]}}", esc(t), c.r[0].date, c.r[c.r.len() - 1].date, c.has_volume, c.extra.keys().filter(|k| c.series(k).is_some()).map(|k| format!("\"{}\"", esc(k))).collect::<Vec<_>>().join(",")))
                .collect();
            items.extend(st.baskets.tickers_json());
            json(Ok(format!("[{}]", items.join(","))), &mut stream)
        }
        "/api/gurus" => {
            let cat = guru_catalogue("connors");
            let ross = guru_catalogue("ross");
            let live = cat.iter().filter(|d| d.status == Status::Live).count();
            let thesis: Vec<String> = connors::THESIS.iter().map(|(h, b)| format!("{{\"title\":\"{}\",\"body\":\"{}\"}}", esc(h), esc(b))).collect();
            json(Ok(format!(
                "[{{\"id\":\"{}\",\"name\":\"{}\",\"tagline\":\"{}\",\"book\":\"{}\",\"strategies\":{},\"testable\":{},\"thesis\":[{}]}},{{\"id\":\"ross\",\"name\":\"Joe Ross\",\"tagline\":\"Price-action methods: 7 backtested from complete book rules; the rest need trader judgement or intraday data.\",\"book\":\"Reviewed core sources; full corpus review in progress\",\"strategies\":{},\"testable\":0,\"thesis\":[]}},{{\"id\":\"chande\",\"name\":\"Tushar Chande\",\"tagline\":\"Trend reversal and breakout-pullback rules with independently checked OHLC execution. Original futures studies are not reproduced.\",\"book\":\"Beyond Technical Analysis (1997, supplied partial edition)\",\"strategies\":5,\"testable\":2,\"thesis\":[]}},{{\"id\":\"pristine\",\"name\":\"Pristine Trading\",\"tagline\":\"Two source-reviewed daily stock adaptations. Explicit supplied-USD-series research only; original book performance and historical-dollar equivalence remain unverified.\",\"book\":\"Trading the Pristine Method, Part 1 (supplied manual; edition year unconfirmed)\",\"strategies\":2,\"testable\":2,\"thesis\":[]}}]",
                connors::GURU_ID, esc(connors::GURU_NAME), esc(connors::TAGLINE), esc(connors::BOOK), cat.len(), live, thesis.join(","), ross.len()
            )), &mut stream)
        }
        p if static_catalogue_body(p).is_some() => respond(&mut stream, "200 OK", "application/json; charset=utf-8", static_catalogue_body(p).unwrap_or_default().as_bytes()),
        "/api/notes" => match note_path(&q) {
            Ok(f) => respond(&mut stream, "200 OK", "text/plain; charset=utf-8", &std::fs::read(f).unwrap_or_default()),
            Err(e) => respond(&mut stream, "400 Bad Request", "text/plain", e.as_bytes()),
        },
        _ => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

#[cfg(test)]
mod pristine_route_tests {
    use super::*;
    static SERIAL:std::sync::Mutex<()>=std::sync::Mutex::new(());
    fn request(line: &[u8]) -> String {
        use std::net::Shutdown;
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let address=listener.local_addr().unwrap();
        let state=Arc::new(State{ctxs:BTreeMap::new(),baskets:baskets::Catalogue::default(),vix:vec![],market_extra:BTreeMap::new()});
        let server=std::thread::spawn(move||{
            let (stream,_)=listener.accept().unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            stream.set_write_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            handle(stream,state);
        });
        let mut client=TcpStream::connect(address).unwrap();
        client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        client.write_all(line).unwrap();client.shutdown(Shutdown::Write).unwrap();
        let mut output=String::new();client.read_to_string(&mut output).unwrap();
        server.join().unwrap();output
    }
    #[test]
    fn static_catalogue_bodies_equal_fresh_builds() {
        // PERF-2: the cached /strategies and /params bodies are byte-identical to a fresh build, also over HTTP, for every guru
        let _serial=SERIAL.lock().unwrap();
        for (path, guru, params) in STATIC_CATALOGUE_ROUTES {
            let fresh = if params { params_json(guru) } else { catalogue_json(guru) };
            assert_eq!(static_catalogue_body(path), Some(fresh.as_str()), "{path}");
            assert_eq!(static_catalogue_body(path), Some(fresh.as_str()), "{path} (second call)");
            let out = request(format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes());
            let (head, body) = out.split_once("\r\n\r\n").unwrap();
            assert!(head.starts_with("HTTP/1.1 200 OK") && head.contains("Content-Type: application/json; charset=utf-8"), "{path}");
            assert_eq!(body, fresh, "{path} over HTTP");
        }
        assert_eq!(static_catalogue_body("/api/guru/connors/summary"), None);
        assert_eq!(static_catalogue_body("/api/guru/pristine/strategies"), None);
    }
    #[test]
    fn metadata_is_separate_and_has_no_published_book_figures() {
        let _serial=SERIAL.lock().unwrap();
        let out=request(b"GET /api/guru/pristine/strategies HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 200"));
        for id in pristine_api::IDS {assert!(out.contains(id));}
        assert!(out.contains("\"owner\":\"pristine\""));
        assert!(out.contains("\"claim\":null"));
        assert!(out.contains("\"source_performance_reproduced\":false"));
        assert!(out.contains("\"allowed_markets\":[\"us\"]"));
        assert!(out.contains("prior-session low - 0.05"));
        let owners=request(b"GET /api/gurus HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(owners.starts_with("HTTP/1.1 200"));
        for owner in ["connors","ross","chande","pristine"] {
            assert_eq!(owners.matches(&format!("\"id\":\"{owner}\"")).count(),1);
        }
    }
    #[test]
    fn raw_query_failures_do_not_fall_back_to_legacy_run() {
        let _serial=SERIAL.lock().unwrap();
        for (target,code) in [
            ("run?id=a&id=b","pristine_duplicate_query_field"),
            ("run?id=a&%69d=b","pristine_duplicate_query_field"),
            ("run?id=%FF","pristine_invalid_query_encoding"),
            ("params?capital=1","pristine_metadata_query_unsupported"),
        ] {
            let out=request(format!("GET /api/guru/pristine/{target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes());
            assert!(out.starts_with("HTTP/1.1 400"),"{out}");assert!(out.contains(code));
            assert!(!out.contains("\"stats\":")&&!out.contains("\"pristine_report\":"));
        }
    }
    #[test]
    fn mode_and_stock_are_required_before_any_legacy_context() {
        let _serial=SERIAL.lock().unwrap();
        let out=request(b"GET /api/guru/pristine/run?id=ptpm1_daily_cbs_cog&ticker=NIFTY+50 HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 400"));assert!(out.contains("explicit_research_mode_required"));
        let out=request(b"GET /api/guru/pristine/run?id=ptpm1_daily_cbs_cog&ticker=NIFTY+50&research_mode=supplied_usd_series_units HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 400"));assert!(out.contains("pristine_unknown_qualified_ticker"));
        assert!(!out.contains("\"stats\":")&&!out.contains("\"pristine_report\":"));
    }
    #[test]
    fn new_owner_does_not_inherit_legacy_optimization_or_post_routes() {
        let _serial=SERIAL.lock().unwrap();
        let out=request(b"GET /api/guru/pristine/optimize HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 404"));
        let out=request(b"POST /api/guru/pristine/run HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 405"));
    }
    #[test]
    fn concurrent_research_is_bounded_without_blocking_metadata() {
        let _serial=SERIAL.lock().unwrap();
        let _slot=PRISTINE_RESEARCH_SLOT.lock().unwrap();
        let out=request(b"GET /api/guru/pristine/run?id=ptpm1_daily_cbs_cog HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 429"));assert!(out.contains("pristine_server_busy"));
        assert!(!out.contains("\"stats\":")&&!out.contains("\"pristine_report\":"));
        let out=request(b"GET /api/guru/pristine/params HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(out.starts_with("HTTP/1.1 200"));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let csv = args.get(1).cloned().unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../idx_data.csv").into());
    let port = args.get(2).cloned().unwrap_or_else(|| "8090".into());
    let vix_dir = args.get(3).cloned().unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../india_vix").into());
    let startup_stamp = summary_store::data_stamp(&csv, &vix_dir); // PERF item 1: identity of the data about to be loaded (taken before it is read)
    let t0 = std::time::Instant::now();
    let vix = load_vix_dir(&vix_dir);
    match (vix.first(), vix.last()) {
        (Some(a), Some(b)) => println!("Volatility source {}: {} daily bars {} → {} ({:.1?}); market admission checks preserve the actual source identity",a.ticker, vix.len(), a.date, b.date, t0.elapsed()),
        _ => eprintln!("warning: no consistent volatility-index data in {vix_dir}; VIX strategies will be blocked"),
    }
    let mut data = load_csv(&csv).unwrap_or_else(|e| panic!("load data: {e}"));
    // lane F1 (R4 #293): the US engine also serves Norgate continuous futures from futures/norgate-20200908 next to its price file
    // lane PE (R4 #319): the NYSE Composite context (Norgate $NYA close + volume), Holt's cards only
    if data.contains_key("SPX") { futures::load_nya(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-indices-20200908"), &mut data); }
    if data.contains_key("SPX") { futures::load_comp(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-indices-20200908"), &mut data); } // lane U4 (Q30): Nasdaq Composite context
    if data.contains_key("SPX") { futures::load_dow(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-indices-20200908"), &mut data); } // lane K2 (R4 #394): Norgate $DJI 1896-2020 for the kpss cards
    if data.contains_key("SPX") { futures::load_spx(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-indices-20200908"), &mut data); } // lane I2 (R4 #394): S&P 500 back to 1928 (Masonson 1950-95 windows)
    if data.contains_key("SPX") { futures::load_crb(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures").join(futures::ADDED_INDICES), &mut data); } // lane K1 (R4 #643): CRB index context
    let futures_raw = if data.contains_key("SPX") { futures::load(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-20200908"), &mut data) } else { BTreeMap::new() };
    // lane K6: the fund of the Appels' high-yield timing rules (US engine: extra_data folder, argument 4)
    if data.contains_key("SPX") { if let Some(d) = args.get(4) { futures::load_nthex(&std::path::Path::new(d).join("ADJ_NTHEX.csv"), &mut data); } }
    // ponytail: rows leaked for a 'static borrow — data is loaded once for the server's lifetime.
    let data: &'static BTreeMap<String, Vec<Row>> = Box::leak(Box::new(data));
    nse_holidays::set_from(data.get("NIFTY 50"));
    let _=books::rotation::PRELOADED.set(data); // lane K28: rotation rules read the other ETFs of this file
    let extra_dir = args.get(4).cloned().unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../extra_data").into());
    let _ = books::kets::EXTRA_DIR.set(extra_dir.clone()); // lane H3c: the sunspot calendar series (kets_solar) reads extra_data/SUNSPOTS.csv
    let mut extra = load_extra(&extra_dir);
    discount_moves(&mut extra);
    books::mzwws::bou_states(&mut extra);
    if let Some(h) = extra.get(&("*".to_string(), "DPRIME".to_string())) { let _ = books::mzwws::DPRIME_FULL.set(h.clone()); }
    // lane I1: NSE F&O bhavcopy series (index futures open interest, stock-option put/call) from futures/nse-fo-bhavcopy-20261113
    // next to the India price file; India engine only, a missing folder loads nothing, an extra_data file of the same name wins
    if data.contains_key("NIFTY 50") {
        for (k, v) in load_extra(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/nse-fo-bhavcopy-20261113").to_string_lossy()) { extra.entry(k).or_insert(v); }
    }
    let _ = books::rotation::RAW_CLOSE.set(futures_raw.iter().filter(|((_, k), _)| k == "RAW.Close").map(|((t, _), v)| (t.clone(), v.clone())).collect()); // lane K1: ggth_futures_mom
    extra.extend(futures_raw); // lane F1: the unadjusted futures series (RAW.*), per futures ticker
    // lane F3 (R4 #294 (2)): Norgate US indices / Nasdaq breadth next to the US price file; an extra_data file of the same name wins
    if data.contains_key("SPX") { for (k, v) in futures::load_indices(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-indices-20200908")) { extra.entry(k).or_insert(v); } }
    // lane PF: the T-bond back-adjusted close for Meyers' T-bond & breadth system (dmtbb)
    if data.contains_key("SPX") { if let Some(m) = futures::load_tbond(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-20200908")) { extra.entry(("*".to_string(), futures::TBOND_SERIES.to_string())).or_insert(m); } }
    if data.contains_key("SPX") { for (k, v) in futures::load_index_highs(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-indices-20200908")) { extra.entry(k).or_insert(v); } } // lane PG: Dow averages' highs (stad7_dow)
    if data.contains_key("NIFTY 50") { for t in &books::rbhetf::UNIVERSE[1..] { if let Some(rows) = data.get(*t) { extra.insert(("NIFTY 50".to_string(), books::rbhetf::idx_key(t)), rows.iter().map(|r| (r.date.clone(), r.close)).collect()); } } } // lane K3 (rbhetf): the other NSE indices ranked by ReIS, on the NIFTY 50 calendar
    if let (Some(_), Some(rows)) = (data.get("SPY"), data.get("IWM")) { extra.insert(("SPY".to_string(), books::hljei::IWM.to_string()), rows.iter().map(|r| (r.date.clone(), r.close)).collect()); } // lane K4 (hljei): IWM on the SPY calendar, the small-cap leg of the January spread
    if let Some(rows) = data.get("GLD") { for t in ["SPX", "SPY"] { extra.insert((t.to_string(), "GLD".to_string()), rows.iter().map(|r| (r.date.clone(), r.close)).collect()); } } // lane K2 (rhvix_gld_vix): GLD closes on the S&P calendar
    futures::leg2_series(data, &mut extra); // lane P1: the second leg of a two-contract spread (&NQ on the &ES context)
    // lane P1: Chan's GLD/GDX pair reads GDX (Norgate, futures/norgate-us-etfs-20200908 next to the US price file) on the GLD context
    if data.contains_key("GLD") { if let Some(m)=books::ecqt::gdx_series(&std::path::Path::new(&csv).parent().unwrap_or(std::path::Path::new(".")).join("futures/norgate-us-etfs-20200908/GDX.csv")) {extra.entry(("GLD".into(),books::ecqt::GDX.into())).or_insert(m);} }
    let baskets=std::env::var("VAULT_BASKET_DATA_DIR").ok().map_or_else(baskets::Catalogue::default,|directory|baskets::Catalogue::load(std::path::Path::new(&directory)).unwrap_or_else(|error|{eprintln!("warning: basket admission unavailable: {error}");baskets::Catalogue::default()}));
    // lane K40 (scaim): Chan & Lin's Advance Issues Momentum, counted once from the US Dow basket's own closes; absent elsewhere
    if let Some(m)=books::scaim::aim_series(&baskets) {extra.entry(("*".into(),books::scaim::SERIES.into())).or_insert(m);}
    if let Some(spy) = data.get("SPY") { // oneils row 956: SPY follow-through days, the market card's defaults
        let col = |f: fn(&Row) -> f64| spy.iter().map(f).collect::<Vec<_>>();
        let (state, ftd) = books::oneils::market(&col(|r| r.low), &col(|r| r.close), &col(|r| r.volume.unwrap_or(f64::NAN)), 4, 20, 0.001);
        extra.entry(("*".into(), books::oneils::FTD.into())).or_insert_with(|| spy.iter().zip(ftd).map(|(r, f)| (r.date.clone(), f64::from(u8::from(f)))).collect());
        extra.entry(("*".into(), books::oneils::BEAR.into())).or_insert_with(|| spy.iter().zip(state).map(|(r, s)| (r.date.clone(), f64::from(u8::from(s == 0)))).collect()); // row 1529
        // kmtld row 1496: the market card on SPY
        extra.entry(("*".into(), books::kmtld::SPYC.into())).or_insert_with(|| spy.iter().map(|r| (r.date.clone(), r.close)).collect()); // row 1503
        extra.entry(("*".into(), books::kmtld::MDM_STATE.into())).or_insert_with(|| spy.iter().zip(books::kmtld::state_series(spy)).map(|(r, f)| (r.date.clone(), f)).collect());
    }
    for (k, m) in books::mptae::breadth(data) { extra.entry(("*".into(), k.into())).or_insert(m); } // Pring p.592-595, p.714-715
    if let Ok(r) = baskets.adjusted_rows("basket:us_sp500_past:INTC") { extra.entry(("*".into(), books::kbttm::INTC.into())).or_insert_with(|| r.iter().map(|r| (r.date.clone(), r.close)).collect()); } // lane K4: kbttm_pilot signal 4
    for (k,m) in books::kdta::stock_series(&baskets) {extra.entry(("*".into(),k.into())).or_insert(m);} // lane K5: Kirkpatrick p.164-169, S&P 500 stock-group breadth
    if let Some(m)=books::pnf::pct_above_series(&baskets) {extra.entry(("*".into(),books::pnf::PCT.into())).or_insert(m);} // lane K2: percent of S&P 500 members above 10 weeks
    for (k,m) in books::pnf::bullish_series(&baskets) {extra.entry(("*".into(),k)).or_insert(m);}
    for (n,key) in [(50,books::cmtl2::ABOVE50),(200,books::cmtl2::ABOVE200)] { if let Some(m)=books::cmtl2::above_series(&baskets,n) {extra.entry(("*".into(),key.into())).or_insert(m);} }
    for (k,m) in books::vanvliet::pair_series(&baskets) {extra.entry(k).or_insert(m);}
    for (k,m) in books::aqfin::pair_series(&baskets) {extra.entry(k).or_insert(m);} // lane K5: the voting / non-voting share classes of the aqfin pairs rule // lane P1: the declared pairs' stock closes on the SPY / NIFTY 50 calendar
    for (k,m) in books::revdk::dow_series(&baskets) {extra.entry(k).or_insert(m);} // lane K4: the eight stocks of Reverre's five Dow pairs
    for (k,m) in books::pliuqt::pair_series(&baskets) {extra.entry(k).or_insert(m);} // lane K6: Google and Microsoft closes of the pliuqt z-score pairs rule
    for (k,m) in books::kfatsp::pair_series(&baskets) {extra.entry(k).or_insert(m);} // lane K4: Kaufman Alpha Trading stock pairs
    books::kfatsp::commodity_series(data, &mut extra); // lane K4: the commodity legs of the Kaufman stress pairs on the SPY calendar
    for (k,m) in books::polesa::pair_series(&baskets) {extra.entry(k).or_insert(m);} // lane K6: Pole's Continental / AMR pair
    // R4 #933: every market-wide series whole, and this server's volatility index under the names the cards read
    let mut full: BTreeMap<String, BTreeMap<String, f64>> = extra.iter().filter(|((t, _), _)| t == "*").map(|((_, k), v)| (k.clone(), v.clone())).collect();
    for (name, f) in [("Open", 0), ("High", 1), ("Low", 2), ("Close", 3)] { full.insert(format!("VIX.{name}"), vix.iter().map(|r| (r.date.clone(), [r.open, r.high, r.low, r.close][f])).collect()); }
    let _ = books::FULL.set(full);
    println!("extra data: {} series from {extra_dir}", extra.len());
    // intraday phase 1: optional arg 5 = folder of <TICKER>.m1.csv / .m1idx.csv; missing = no minute data (results unchanged)
    let intraday_dir = args.get(5).cloned();
    if let Some(d) = &intraday_dir { println!("intraday minutes: {d}"); }
    // options phase 2: optional arg 6 = folder of <TICKER>.opt.csv / .optidx.csv; missing = no option prices (option rules report a data gap)
    let options_dir = args.get(6).cloned();
    if let Some(d) = &options_dir { println!("option chains: {d}"); }
    if data.contains_key("NIFTY 50") { if let Some(d) = &options_dir { let n = nse_expiry::install(&std::path::Path::new(d).join("NIFTY_50.opt.csv")); println!("NSE monthly expiries derived from the NIFTY chain: {n}"); } } // lane CV6
    // lane F2 (R4 #293): the weekly 1-minute option store sits beside the option chains (<options>/../weekly1m); missing = data gap
    if let Some(w) = options_dir.as_deref().and_then(|d| std::path::Path::new(d).parent()).map(|p| p.join("weekly1m")).filter(|p| p.is_dir()) {
        println!("weekly 1-minute options: {}", w.display());
        let _ = optw1::DIR.set(w.to_string_lossy().into_owned());
    }
    let ctxs = data
        .iter()
        .map(|(t, rows)| {
            let market=preloaded_market(t);
            let bench=market.and_then(|m|data.get(native_benchmark(m))).map(Vec::as_slice).unwrap_or(&[]);
            let (source_vix,volatility_source)=market_vix(&vix,market);
            let mut c = Ctx::new(rows, bench, source_vix);
            // intraday phase 1: index only; days are read on demand
            c.minutes = intraday_dir.as_deref().and_then(|d| intraday::Minutes::load(d, t)).map(|m| &*Box::leak(Box::new(m.with_daily(rows)))); // Q18 (R4 #361 (2))
            if t.starts_with("NIFTY") { c.fut = intraday_dir.as_deref().and_then(|d| intraday::Minutes::scan_fut(&format!("{d}/{}.FUT1.m1.csv", t.replace(' ', "_")))).map(|m| &*Box::leak(Box::new(m))); } // lane M1
            c.options = options_dir.as_deref().and_then(|d| options::Chain::load(d, t)).map(|m| &*Box::leak(Box::new(m)));
            // the VIX's own daily OHLC as built-in series (VIX.Open/High/Low/Close), aligned by date
            let vx: BTreeMap<&str, &Row> = source_vix.iter().map(|v| (v.date.as_str(), v)).collect();
            for (k, f) in [("Open", 0), ("High", 1), ("Low", 2), ("Close", 3)] {
                let pick = |v: &Row| [v.open, v.high, v.low, v.close][f];
                let col: Vec<f64> = rows.iter().map(|r| vx.get(r.date.as_str()).map_or(f64::NAN, |v| pick(v))).collect();
                c.extra.insert(format!("VIX_OHLC.{k}"), col.clone()); // name used by the book modules
                c.extra.insert(format!("VIX.{k}"), col);
            }
            for ((tk, key), m) in &extra {
                if is_vix_series(key)&&volatility_source.is_none(){continue;}
                if tk == "*" || tk == t {
                    c.extra.insert(key.clone(), release::column(key, rows.iter().map(|r| r.date.as_str()), m));
                    if key == "DGS10" || key == "DTB3" { c.extra.insert(format!("{key}_PREV"), release::prior(rows.iter().map(|r| r.date.as_str()), m)); }
                }
            }
            // lane IN2 (R4 #340): NIFTY / BANKNIFTY futures daily volume (days DI blanked stay NaN), read only by the cards that opt in (Ctx::fut_vol)
            if t.starts_with("NIFTY") { if let Some(d) = intraday_dir.as_deref() {
                let v = intraday::fut_daily_volume(&format!("{d}/{}.FUT1.m1.csv", t.replace(' ', "_")));
                if !v.is_empty() { c.extra.insert(connors::FUT_VOL.to_string(), rows.iter().map(|r| v.get(r.date.as_str()).copied().unwrap_or(f64::NAN)).collect()); }
            } }
            // lane K75 (R4 #279 (2)): first-hour / last-hour series from this ticker's real 1-minute bars; an extra_data file
            // of the same name takes precedence
            if let Some(m) = c.minutes {
                let dates: Vec<&str> = rows.iter().map(|r| r.date.as_str()).collect();
                for (k, v) in intraday::SESSION_SERIES.iter().zip(intraday::session_series(m, t, &dates)) { c.extra.entry(k.to_string()).or_insert(v); }
            }
            // EP4 (K51, #223): second series aligned by date from this file (hfm NDX-SPX unchanged: exact, NaN holes).
            // An extra_data file of the same name takes precedence.
            second::inject(&mut c, data);
            (t.clone(), c)
        })
        .collect();
    let st = Arc::new(State { ctxs,baskets,vix,market_extra:extra });
    if let Ok(root)=std::env::var("VAULT_CAPTURE_DIR") {
        println!("{}",summary_store::init(&root,if data.contains_key("SPX"){"us"}else{"in"},startup_stamp.clone()));
    }
    let _=DATA_FILES.set(collect_data_files(Some(&csv),&[Some(&vix_dir),Some(&extra_dir),intraday_dir.as_deref(),options_dir.as_deref()],std::env::var("VAULT_BASKET_DATA_DIR").ok().map(|d|std::path::Path::new(&d).join("index.csv"))));
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).expect("bind");
    // PERF-2: build the static catalogue bodies in the background so the first visitor does not wait for them (a request that
    // arrives first simply builds or waits on the same OnceLock).
    std::thread::spawn(|| for r in STATIC_CATALOGUE_ROUTES { let _ = static_catalogue_body(r.0); });
    println!("Guru API on http://localhost:{port}/api/gurus  ({} tickers from {csv})", data.len());
    for s in listener.incoming().flatten() {
        let st = st.clone();
        std::thread::spawn(move || handle(s, st));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_price_scale_note_and_a_standing_note_are_both_sent(){ // R4 #926
        let a=super::Auto{scale:Some("Scale."),standing:Some("Standing.".into()),..Default::default()};
        assert_eq!(a.json(),",\"price_scale\":\"Scale. Standing.\"");
    }
    #[test]
    fn quote_bar_note_needs_twenty_in_a_row_inside_the_window(){
        // test fixture, not market data: flag = a quote-style bar (both forms alternate), else a normal bar
        let rows=|flags:&[bool]|flags.iter().enumerate().map(|(i,&q)|{let (open,high,low,close)=if !q{(10.,11.,9.,10.5)}else if i%2==0{(10.,11.,10.,10.)}else{(10.,10.,9.,10.)};Row{ticker:"T".into(),date:format!("d{i:03}"),open,high,low,close,volume:None}}).collect::<Vec<_>>();
        let mut f=vec![false;5];f.extend([true;19]);f.push(false);
        assert!(super::quote_bar_note(&rows(&f),0,f.len()-1).is_none());
        f.extend([true;20]);f.push(false);
        let r=rows(&f);
        assert!(super::quote_bar_note(&r,0,r.len()-1).unwrap().starts_with("Between d025 and d044 "));
        assert!(super::quote_bar_note(&r,30,40).unwrap().starts_with("Between d030 and d040 "));
        assert!(super::quote_bar_note(&r,0,24).is_none()&&super::quote_bar_note(&r,45,45).is_none());
    }
    #[test]
    fn unit_allocation_is_added_only_for_a_units_account() {
        assert_eq!(super::with_unit_allocation("{\"a\":1}".into(),None),"{\"a\":1}");
        let j=super::with_unit_allocation("{\"a\":1}".into(),Some(1.5));
        assert!(j.starts_with("{\"a\":1,\"allocation\":1.5,") && j.ends_with('}'),"{j}");
    }


    #[test]
    fn esc_escapes_quotes_backslashes_and_control_characters() { // 20 Nov 2026: newline in a card note broke the strategies JSON
        assert_eq!(super::esc("a\"b\\c\nd\te\r\u{1}"), "a\\\"b\\\\c\\nd\\te\\r\\u0001");
    }
    use super::*;
    #[test]
    fn hv_exit_diagnostic_uses_actual_open_date_without_future_close_indicators() {
        let rows=vec![Row{ticker:"AAPL".into(),date:"2024-04-01".into(),open:100.,high:110.,low:99.,close:109.,volume:None},Row{ticker:"AAPL".into(),date:"2024-04-02".into(),open:112.,high:120.,low:110.,close:119.,volume:None}];
        let ctx=Ctx::new(&rows,&[],&[]);let mut t=Trade{dir:1.,legs:vec![connors::Leg{i:0,px:109.,w:1.}],exit_i:1,exit_px:112.,reason:"next open".into(),entry_kind:"close",signal_i:0,open:false,exits:vec![]};
        let s=hv_exit_snapshot(&ctx,&t);assert!(s.contains("2024-04-02"));assert!(s.contains("\"execution_px\":112"));assert!(s.contains("\"close\":null"));assert!(!s.contains("119"));
        t.open=true;assert_eq!(hv_exit_snapshot(&ctx,&t),"null");
    }
    #[test]
    fn hv_queries_reject_raw_unknown_nonfinite_alternate_and_unreviewed_grids() {
        let base=BTreeMap::from([("id".into(),books::kfsc::HV_ID.into())]);assert!(checked_params_of(&base).is_ok());
        for setting in books::kfsc::params(books::kfsc::HV_ID).unwrap() {
            for prefix in ["p.","g."] {let mut q=base.clone();q.insert(format!("{prefix}{}",setting.key),setting.def.to_string());assert!(checked_params_of(&q).is_ok());
                for raw in ["garbage".into(),"".into(),"NaN".into(),"inf".into(),format!("{:.12}",setting.def+1e-10)] {q.insert(format!("{prefix}{}",setting.key),raw);assert!(checked_params_of(&q).is_err(),"{q:?}");}}
            for raw in ["0:inf:1","0:1:1e-300","-1e308:1e308:1","0:1:inf","0:0:0","0:0:-1","0:0:1:1"] {let mut q=base.clone();q.insert(format!("g.{}",setting.key),raw.into());assert!(checked_params_of(&q).is_err());}
        }
        for key in ["p.unknown","g.unknown","p.fill","p.kind"] {let mut q=base.clone();q.insert(key.into(),"0".into());assert!(checked_params_of(&q).is_err());}
        for (key,raw) in [("p.atr","65.00000000000000000001"),("p.atr_lag","1e-400"),("g.atr","65.00000000000000000001"),("g.atr_lag","0:1e-400:1"),("g.zone",".10000000000000000001")] {let mut q=base.clone();q.insert(key.into(),raw.into());assert!(checked_params_of(&q).is_err(),"{q:?}");}
        for (key,raw) in [("p.atr","6.5e1"),("p.zone","1e-1"),("p.atr_lag","-0.000"),("g.factor","2.00:20e-1:0.1")] {let mut q=base.clone();q.insert(key.into(),raw.into());assert!(checked_params_of(&q).is_ok(),"{q:?}");}
    }
    #[test]
    fn reviewed_momentum_queries_reject_legacy_constants_and_raw_grid_overflow() {
        for &id in books::kfsc::MOMENTUM_STOCK_IDS {
            let base=BTreeMap::from([("id".into(),id.into())]);assert!(checked_params_of(&base).is_ok());
            for s in books::kfsc::params(id).unwrap() {
                for prefix in ["p.","g."] {
                    let mut q=base.clone();q.insert(format!("{prefix}{}",s.key),s.def.to_string());assert!(checked_params_of(&q).is_ok());
                    for raw in ["garbage".to_string(),"".into(),"NaN".into(),"inf".into(),format!("{:.12}",s.def+1e-10)] {
                        q.insert(format!("{prefix}{}",s.key),raw);assert!(checked_params_of(&q).is_err(),"{q:?}");
                    }
                }
                let mut q=base.clone();q.insert(format!("g.{}",s.key),format!("{}:{}:1e-300",s.def,s.def));assert!(checked_params_of(&q).is_ok());
                for raw in ["0:inf:1","0:1:1e-300","-1e308:1e308:1","0:1:inf","0:0:0","0:0:-1","0:0:1:1"] {
                    q.insert(format!("g.{}",s.key),raw.into());assert!(checked_params_of(&q).is_err(),"{q:?}");
                }
            }
            for key in ["p.unknown","g.unknown","p.kind","p.fill"] {let mut q=base.clone();q.insert(key.into(),"0".into());assert!(checked_params_of(&q).is_err());}
        }
        let legacy=BTreeMap::from([("id".into(),"kfsc_stoch".into()),("p.atr".into(),"garbage".into())]);assert!(checked_params_of(&legacy).is_ok());
    }
    #[test]
    fn reviewed_short_course_raw_values_and_grids_reject_rounded_or_unbounded_variants() {
        for &id in books::kfsc::REVIEWED_STOCK_IDS {
            let base=BTreeMap::from([("id".into(),id.into())]);assert!(checked_params_of(&base).is_ok());
            for s in books::kfsc::params(id).unwrap() {
                for prefix in ["p.","g."] {
                    let mut q=base.clone();q.insert(format!("{prefix}{}",s.key),s.def.to_string());assert!(checked_params_of(&q).is_ok());
                    for raw in ["garbage".to_string(),"".into(),"NaN".into(),"inf".into(),format!("{:.11}",s.def+1e-10)] {
                        q.insert(format!("{prefix}{}",s.key),raw);assert!(checked_params_of(&q).is_err(),"{q:?}");
                    }
                }
                let mut q=base.clone();q.insert(format!("g.{}",s.key),format!("{}:{}:0.1",s.def,s.def));assert!(checked_params_of(&q).is_ok());
                for raw in ["0:inf:1","0:1:1e-300","-1e308:1e308:1","0:1:inf","0:0:0","0:0:-1","0:0:1:1"] {
                    q.insert(format!("g.{}",s.key),raw.into());assert!(checked_params_of(&q).is_err(),"{q:?}");
                }
            }
            for key in ["p.unknown","g.unknown"] {let mut q=base.clone();q.insert(key.into(),"0".into());assert!(checked_params_of(&q).is_err());}
        }
        let legacy=BTreeMap::from([("id".into(),"kfsc_stoch".into()),("p.atr".into(),"garbage".into())]);assert!(checked_params_of(&legacy).is_ok());
    }
    #[test]
    fn reviewed_four_burns_queries_and_grids_fail_closed_without_changing_legacy() {
        for id in books::sbma::FOUR_REVIEWED_STOCK_IDS {
            let defaults=BTreeMap::from([("id".into(),(*id).into())]);
            assert!(checked_params_of(&defaults).is_ok());
            for (key,value) in [("p.fast","garbage"),("p.fast",""),("p.fast","NaN"),("p.slow","inf"),("p.always_in","1"),("p.fill","0.5"),("p.unknown","garbage"),("p.unknown","0"),("g.fast","1:2:1"),("g.always_in","0:1:1"),("g.fill","0:1:0.5"),("g.fill","NaN"),("g.fill","0:inf:1"),("g.fill","0:1:1e-300"),("g.fill","-1e308:1e308:1"),("g.fill","0:1:inf"),("g.fill","0.00000000001"),("g.unknown","0")] {
                let mut bad=defaults.clone();bad.insert(key.into(),value.into());
                assert!(checked_params_of(&bad).is_err(),"{id}: {key}={value}");
            }
            let mut fills=defaults.clone();fills.insert("g.fill".into(),"0:1:1".into());assert!(checked_params_of(&fills).is_ok());
            for setting in books::sbma::params(id).unwrap() {
                let mut exact=defaults.clone();exact.insert(format!("p.{}",setting.key),setting.def.to_string());assert!(checked_params_of(&exact).is_ok());
                if setting.key!="fill" {exact.insert(format!("g.{}",setting.key),setting.def.to_string());assert!(checked_params_of(&exact).is_ok());}
            }
        }
        let old=BTreeMap::from([("id".into(),"sbma_x_5e50s".into()),("p.fast".into(),"garbage".into())]);
        assert!(checked_params_of(&old).unwrap().is_empty());
    }
    #[test]
    fn protected_elder_raw_grid_validation_precedes_legacy_grid_rounding_and_counts() {
        let base=BTreeMap::from([("id".into(),books::elcim_account::ID.into())]);
        for (key,value) in [("g.ema","0:inf:1"),("g.ema","0:1:1e-300"),("g.ema","13.00000000001"),("g.ema","13:13.00000000001:0.00000000001"),("g.ema","NaN"),("g.ema","-inf"),("g.ema","-1e308:1e308:1"),("g.ema","0:1:inf"),("g.ema","0:1:0"),("g.ema","13:13:-1"),("g.ema","bad"),("g.unknown","0"),("g.unknown","bad"),("p.ema","13.00000000001"),("p.ema","bad"),("p.unknown","0")] {
            let mut q=base.clone();q.insert(key.into(),value.into());assert!(checked_params_of(&q).is_err(),"{key}={value}");
        }
        assert!(checked_params_of(&base).is_ok());
        for setting in books::elcim::params(books::elcim_account::ID).unwrap() {
            for (key,value) in [(format!("p.{}",setting.key),setting.def.to_string()),(format!("g.{}",setting.key),setting.def.to_string()),(format!("g.{}",setting.key),format!("{}:{}:1",setting.def,setting.def))] {
                let mut q=base.clone();q.insert(key,value);assert!(checked_params_of(&q).is_ok());
            }
        }
        let legacy=BTreeMap::from([("id".into(),"f1a".into()),("p.ema".into(),"bad".into()),("g.ema".into(),"0:inf:1".into())]);
        assert!(checked_params_of(&legacy).unwrap().is_empty());
    }
    #[test]
    fn reviewed_ehlers_queries_reject_malformed_alternate_and_unknown_settings() {
        for (id,cp,mbb) in [("ehrs_sinetrend_trend","1","50"),("ehrs_sinetrend_cp115","1.15","57"),("ehrs_sinetrend_cp115_trend","1.15","57")] {
            let defaults=BTreeMap::from([("id".into(),id.into()),("p.cyc_part".into(),cp.into()),("p.max_bars_back".into(),mbb.into())]);
            assert!(checked_params_of(&defaults).is_ok());
            for (key,value) in [("p.cyc_part","garbage"),("p.cyc_part",""),("p.cyc_part","NaN"),("p.cyc_part","inf"),("p.cyc_part","1.10"),("p.max_bars_back","60"),("p.unknown","garbage"),("g.cyc_part","1.10"),("g.max_bars_back","60"),("g.unknown","1")] {
                let mut bad=defaults.clone();bad.insert(key.into(),value.into());
                assert!(checked_params_of(&bad).is_err(),"{id}: {key}={value}");
            }
            let mut exact_grid=defaults.clone();exact_grid.insert("g.cyc_part".into(),cp.into());assert!(checked_params_of(&exact_grid).is_ok());
        }
        let legacy=BTreeMap::from([("id".into(),"ehrs_sinetrend_cp110".into()),("p.cyc_part".into(),"garbage".into())]);
        assert!(checked_params_of(&legacy).unwrap().is_empty());
    }

    #[test]
    fn reviewed_ehlers_grid_overflow_inputs_return_errors_without_panicking() {
        for id in ["ehrs_sinetrend_trend","ehrs_sinetrend_cp115","ehrs_sinetrend_cp115_trend"] {
            for spec in ["0:inf:1","0:1:1e-300","-1e308:1e308:1","NaN","1:1:inf","1:1:1e-400","1:1001:1"] {
                let query=BTreeMap::from([("id".into(),id.into()),("g.cyc_part".into(),spec.into())]);
                assert!(checked_params_of(&query).is_err(),"{id}: {spec}");
            }
            let cp=if id=="ehrs_sinetrend_trend" {"1"} else {"1.15"};
            for spec in [cp.to_string(),format!("{cp}:{cp}:0.05"),format!("{cp}:{cp}:1e-300")] {
                let query=BTreeMap::from([("id".into(),id.into()),("g.cyc_part".into(),spec)]);
                assert!(checked_params_of(&query).is_ok());
            }
        }
    }

    #[test]
    fn reviewed_ehlers_grid_rejects_raw_values_that_only_round_to_defaults() {
        for id in ["ehrs_sinetrend_trend","ehrs_sinetrend_cp115","ehrs_sinetrend_cp115_trend"] {
            let cp=if id=="ehrs_sinetrend_trend" {"1.00000000001"} else {"1.15000000001"};
            let mbb=if id=="ehrs_sinetrend_trend" {"50.00000000001"} else {"57.00000000001"};
            for (key,value) in [("g.cyc_part",cp.to_string()),("g.cyc_part",format!("{cp}:{cp}:0.05")),("g.max_bars_back",mbb.to_string())] {
                let query=BTreeMap::from([("id".into(),id.into()),(key.into(),value)]);
                assert!(checked_params_of(&query).is_err(),"{id}: {key}");
            }
        }
    }

    #[test]
    fn held_text_does_not_hide_a_futures_listed_card() { // R4 #588
        let mut changed: Vec<String>=connors::catalogue().iter().filter(|d|d.status==connors::Status::Live && instrument_policy::held_reason(d.id).is_some()).filter_map(|d|{
            let m=futures::card_markets(d.id);let v=gate::get(d.id).map_or("none",|g|g.verdict);
            (!m.is_empty() && v!="withheld").then(||{eprintln!("{}\t{v}\t{}",d.id,m.join(" "));d.id.to_string()})
        }).collect();
        changed.sort();
        assert_eq!(changed,/* #588 list + case2 wired after it; wdowf_commodity is withheld (29 Dec 2026) */["atm10_sma30_soy","atm10_soy_extended","ch_bta2_adx30","ch_bta2_adx_burst","ch_bta2_adx_rising","ch_bta2_bottom_fish_case2","ch_bta2_cbo_20tick","ch_bta2_cbo_inside","ch_bta2_cbo_ref","ch_bta2_cbo_trail5","ch_bta2_cbo_volexit","ch_bta2_long_bomb","ch_bta2_pullback","ch_bta2_vol2x","ch_ntt_vidya_cmo","dmst2_noisechannel2","ftm2_rg_corn_seas","ftm2_rg_seasonal_fut","ftm2_rg_tnote_seas","jb30d_cot_mac","jb30d_rev_sell_fpo","jb624_cot","jkbwts_gettess30","lebcafm_envelope","lg3k_tb_rev","ptjmt_cvr4","ptjmt_cvr4_friday","rgc_6j_tb_mom","rgc_cl_dx_corr","rgc_cl_dx_div","rgc_cl_dx_ma40","rgc_cl_xoi_div","rgc_cot","rgc_dark_cloud","rgc_ga1197","rgc_ga1909","rgc_ga2329","rgc_gc_xau_dm","rgc_mon_tb26","rgc_tb_ed_div","rgc_tb_hg_div","rgc_tb_uty_div","rgc_tb_xau_div"]);
        let all:String=["connors","ross","chande","meyers"].iter().map(|g|catalogue_json(g)).collect();
        for id in &changed {assert!(all.contains(&format!("\"id\":\"{id}\"")) ,"{id}");}
        let status=|id:&str|{let i=all.find(&format!("\"id\":\"{id}\",")).unwrap();let a=&all[i..];let k=a.find("\"status\":\"").unwrap()+10;a[k..].split('"').next().unwrap().to_string()};
        for id in &changed {assert_eq!(status(id),"live","{id}");}
        let row=gate::get("ch_bta2_adx30");
        assert!(opens_on_futures(true,row) && !opens_on_futures(false,row) && !opens_on_futures(true,None));
        let held=connors::catalogue().into_iter().find(|d|d.status==connors::Status::Live && instrument_policy::held_reason(d.id).is_some() && futures::card_markets(d.id).is_empty()).unwrap();
        assert_eq!(status(held.id),"not_testable","{}",held.id);
    }
    #[test]
    fn reviewed_index_methods_keep_distinct_open_and_close_data_windows() {
        let r:Vec<Row>=["2013-12-30","2013-12-31","2014-01-02","2014-01-03"].into_iter().map(|date|Row {
            ticker:"SPX".into(),date:date.into(),open:100.,high:101.,low:99.,close:100.,volume:None,
        }).collect();
        let ctx=Ctx::new(&r,&r,&[]);
        let cat=connors::catalogue();
        let radge=cat.iter().find(|d|d.id=="radge_oc_long").unwrap();
        assert_eq!(window_start(&ctx,radge,0,&connors::Params::new()),Some(2));
        for id in ["bllstr_vma_1_50_0","bllstr_fma_1_50_0"] {
            let d=cat.iter().find(|d|d.id==id).unwrap();
            assert_eq!(window_start(&ctx,d,0,&connors::Params::new()),Some(0));
            assert!(instrument_policy::reviewed_cash_rule(d));
        }
        let swing=cat.iter().find(|d|d.id=="kftsm_swing").unwrap(); // R4 #948: only the next-open option is cut
        assert_eq!(window_start(&ctx,swing,0,&connors::Params::new()),Some(0));
        assert_eq!(window_start(&ctx,swing,0,&connors::Params::from([("active".to_string(),1.)])),Some(2));
        let metadata=catalogue_json("connors");
        for id in ["radge_oc_long","bllstr_vma_1_50_0","bllstr_fma_1_50_0"] {assert!(metadata.contains(id));}
        for id in ["radge_oc_long_stop","radge_oc_short_stop"] {
            let d=cat.iter().find(|d|d.id==id).unwrap();
            assert!(!instrument_policy::reviewed_cash_rule(d));
            assert!(readiness::check(&ctx,d,0,3,&Params::new()).is_some());
        }
    }

    #[test]
    fn diagnostic_snapshot_burns_schema_default_is_independent_of_fill_query_presence() {
        let (_fixture,state,q)=native_us_fixture();let selected=select_context(&state,&q).unwrap();let ctx=selected.context(&state);
        let base=diagnostic_series(&ctx,"sbma_sma50_long",&Params::new());
        let fill=diagnostic_series(&ctx,"sbma_sma50_long",&Params::from([("fill".into(),1.)]));
        let explicit=diagnostic_series(&ctx,"sbma_sma50_long",&Params::from([("ma".into(),50.),("fill".into(),1.)]));
        assert_eq!(base.ma.as_ref().unwrap().0,50);assert!(base.rsi.is_none()&&base.trend.is_none());
        assert_eq!(snapshot(&ctx,210,&base),snapshot(&ctx,210,&fill));assert_eq!(snapshot(&ctx,210,&base),snapshot(&ctx,210,&explicit));
        let expected=ctx.c[161..=210].iter().sum::<f64>()/50.;assert!((base.ma.as_ref().unwrap().1[210]-expected).abs()<1e-10);
        let json=snapshot(&ctx,210,&base);assert!(json.contains("\"ma_period\":50,")&&json.contains("\"ma_kind\":\"SMA\"")&&json.contains("\"date\":"));
    }
    #[test]
    fn margin_cards_report_when_the_rates_start_inside_the_window() {
        const T:&str="S&P 500 Index (Norgate $SPX)";
        let r:&'static [Row]=Box::leak((0..20*12*28).map(|i|{let c=100.+i as f64*0.01;Row{ticker:T.into(),date:format!("{:04}-{:02}-{:02}",1950+i/336,i%336/28+1,i%28+1),open:c,high:c,low:c,close:c,volume:None}}).collect::<Vec<_>>().into_boxed_slice());
        let mut ctx=Ctx::new(r,r,&[]);
        for (k,v) in [("DPRIME",4.0),("DTB3",2.0)] {ctx.extra.insert(k.into(),r.iter().map(|x|if x.date.as_str()<"1955" {f64::NAN} else {v}).collect());}
        let state=State{ctxs:BTreeMap::from([(T.to_string(),ctx)]),baskets:baskets::Catalogue::default(),vix:vec![],market_extra:BTreeMap::new()};
        for id in books::masmt::LEVERED {
            let q=BTreeMap::from([("id".to_string(),id.to_string()),("ticker".to_string(),T.to_string())]);
            let out=detail(&state,&q).unwrap_or_else(|e|panic!("{id}: {e}"));
            assert!(out.contains("\"dates\":[\"1955-01-"),"{id}");
        }
    }
    #[test]
    fn diagnostic_snapshot_held_short_has_200_period_without_opening_admission() {
        let (_fixture,state,mut q)=native_us_fixture();let selected=select_context(&state,&q).unwrap();let ctx=selected.context(&state);
        let base=diagnostic_series(&ctx,"sbma_sma200_short",&Params::new());
        let explicit=diagnostic_series(&ctx,"sbma_sma200_short",&Params::from([("ma".into(),200.)]));
        assert_eq!(base.ma.as_ref().unwrap().0,200);assert_eq!(snapshot(&ctx,210,&base),snapshot(&ctx,210,&explicit));
        let expected=ctx.c[11..=210].iter().sum::<f64>()/200.;assert!((base.ma.as_ref().unwrap().1[210]-expected).abs()<1e-10);
        q.insert("id".into(),"sbma_sma200_short".into());assert!(detail(&state,&q).is_err());
    }
    #[test]
    fn diagnostic_snapshot_labels_rsi_and_sma_overrides_and_excludes_unknown_keys() {
        let (_fixture,state,q)=native_us_fixture();let selected=select_context(&state,&q).unwrap();let ctx=selected.context(&state);
        let custom=diagnostic_series(&ctx,"rsi2_5d",&Params::from([("rsi_n".into(),4.),("ma".into(),10.),("trend".into(),100.)]));
        assert_eq!(custom.rsi.as_ref().unwrap().0,4);assert_eq!(custom.ma.as_ref().unwrap().0,10);assert_eq!(custom.trend.as_ref().unwrap().0,100);
        let json=snapshot(&ctx,210,&custom);assert!(json.contains("\"rsi_period\":4,")&&json.contains("\"rsi_kind\":\"Wilder\""));
        let unrelated=diagnostic_series(&ctx,"sbma_x_5s20s",&Params::from([("ma".into(),50.),("rsi_n".into(),14.)]));
        assert!(unrelated.ma.is_none()&&unrelated.rsi.is_none()&&unrelated.trend.is_none());
    }
    #[test]
    fn diagnostic_snapshot_invalid_periods_and_unavailable_dates_fail_closed() {
        let (_fixture,state,q)=native_us_fixture();let selected=select_context(&state,&q).unwrap();let ctx=selected.context(&state);
        for ma in [f64::NAN,f64::INFINITY,0.,-1.,10001.] {assert!(diagnostic_series(&ctx,"sbma_sma50_long",&Params::from([("ma".into(),ma)])).ma.is_none());}
        let series=diagnostic_series(&ctx,"sbma_sma50_long",&Params::new());
        assert_eq!(snapshot(&ctx,ctx.r.len(),&series),"null");assert!(snapshot(&ctx,0,&series).contains("\"vs_ma_p\":null,"));
    }


    #[test]
    fn protected_elder_raw_parameters_never_fall_back_from_invalid_values(){
        for raw in ["","bad","NaN","inf","-inf","13.5","14"] {
            let q=BTreeMap::from([("id".into(),books::elcim_account::ID.into()),("p.ema".into(),raw.into())]);assert!(books::elcim_account::validate(&params_of(&q)).is_some(),"{raw}");
        }
        let q=BTreeMap::from([("id".into(),books::elcim_account::ID.into()),("p.typo".into(),"bad".into())]);assert!(books::elcim_account::validate(&params_of(&q)).is_some());
        let q=BTreeMap::from([("id".into(),books::elcim_account::ID.into()),("p.ema".into(),"13".into())]);assert!(books::elcim_account::validate(&params_of(&q)).is_none());
    }

    /// Opt-in actual supplied prices; output stays in a caller-selected private
    /// directory. This is candidate/reference comparison, not self-admission.
    #[test]
    #[ignore]
    fn elder_actual_account_evidence(){
        let path=std::env::var("ELDER_ACTUAL_CSV").expect("ELDER_ACTUAL_CSV required");
        let symbol=std::env::var("ELDER_ACTUAL_SYMBOL").unwrap();let dir=std::env::var("ELDER_EVIDENCE_DIR").unwrap();
        let start=std::env::var("ELDER_ACTUAL_FROM").unwrap_or("2010-01-01".into());let end=std::env::var("ELDER_ACTUAL_TO").unwrap_or("2020-09-11".into());
        let text=std::fs::read_to_string(path).unwrap();let mut r=vec![];
        for line in text.lines().skip(1){let f=parse_csv_fields(line);if f[0]>end{break;}let v=|i:usize|f[i].parse::<f64>().unwrap();r.push(Row{ticker:symbol.clone(),date:f[0].clone(),open:v(1),high:v(2),low:v(3),close:v(4),volume:Some(v(5))});}
        let from=r.partition_point(|r|r.date<start);let to=r.len()-1;let x=Ctx::new(&r,&r,&[]);let st=books::elcim_account::states(&x);
        let mut states="date,ema13,histogram,weekly_direction_at_open,safezone_long_at_open,safezone_short_at_open,green,red\n".to_string();
        for i in 0..r.len(){let _=writeln!(states,"{},{},{},{},{},{},{},{}",r[i].date,st.ema13[i],st.histogram[i],st.weekly[i],st.long_stop[i],st.short_stop[i],st.green[i],st.red[i]);}
        std::fs::create_dir_all(&dir).unwrap();std::fs::write(format!("{dir}/{symbol}-states.csv"),states).unwrap();
        for bps in [0.,5.] {
            let costs=accounting::Costs{fees_bps:0.,slippage_bps:bps,rollover_bps:0.};let run=backtest(&x,books::elcim_account::ID,from,to,costs.side_rate(),&Params::new()).unwrap();let a=run.source_account.as_ref().unwrap();
            let mut curve="date,net_equity,gross_same_quantity_equity,costs_paid,free_cash,reserved_short_principal,restricted_short_proceeds,quantity,direction,stop,reference,monthly_realized_loss,outstanding_planned_risk,halted,liquidation_pending\n".to_string();
            for d in &a.days{let _=writeln!(curve,"{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",r[d.i].date,d.equity,d.gross,d.costs,d.cash,d.reserve,d.proceeds,d.quantity,d.direction,d.stop,d.reference,d.losses,d.outstanding,d.halted,d.pending);}
            let mut ledger="entry_date,exit_date,direction,entry_price,exit_price,entry_weight,entry_equity,quantity,notional,initial_stop,final_stop,planned_risk,risk_budget,month_reference,entry_fee,exit_fee,gross_account_contribution,net_account_contribution,net_fraction_of_entry_equity,open,exit_reason\n".to_string();
            for (t,audit) in a.trades.iter().zip(&a.trade_audit){let _=writeln!(ledger,"{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",r[t.legs[0].i].date,r[t.exit_i].date,t.dir,t.legs[0].px,t.exit_px,t.legs[0].w,audit.entry_equity,audit.quantity,audit.notional,audit.initial_stop,audit.final_stop,audit.planned_risk,audit.risk_budget,audit.month_reference,audit.entry_fee,audit.exit_fee,audit.gross,audit.net,audit.net/audit.entry_equity,t.open,t.reason);}
            let s=financial_stats(&x,&run,costs);assert!((s["ledger_gross_return"]-s["fee_return"]-s["slippage_return"]-s["total_return"]).abs()<1e-9);assert!((s["avg_net_pnl"]*s["trades"]-s["net_profit"]).abs()<1e-10);
            std::fs::write(format!("{dir}/{symbol}-cost{bps}-equity.csv"),curve).unwrap();std::fs::write(format!("{dir}/{symbol}-cost{bps}-trades.csv"),ledger).unwrap();std::fs::write(format!("{dir}/{symbol}-cost{bps}-stats.json"),stats_json(&s)).unwrap();std::fs::write(format!("{dir}/{symbol}-cost{bps}-account.json"),a.json(&x)).unwrap();
            eprintln!("Elder actual{symbol} bps{bps}:{} closed{} open;final{}",a.trades.iter().filter(|t|!t.open).count(),a.trades.iter().filter(|t|t.open).count(),run.equity.last().unwrap());
        }
    }

    struct NativeFixture(std::path::PathBuf);
    impl Drop for NativeFixture{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    fn native_us_fixture()->(NativeFixture,State,BTreeMap<String,String>){
        let dir=std::env::temp_dir().join(format!("vault-us-context-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));std::fs::create_dir_all(&dir).unwrap();
        let mut csv="date,open,high,low,close,volume\n".to_string();
        for i in 0..220 {let c=100.+i as f64/2.;let _=writeln!(csv,"2020-{:02}-{:02},{},{},{},{},1000",i/28+1,i%28+1,c,c+1.,c-1.,c);}
        std::fs::write(dir.join("quote.csv"),&csv).unwrap();
        let mut hash=std::process::Command::new("sha256sum").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();hash.stdin.take().unwrap().write_all(csv.as_bytes()).unwrap();let out=hash.wait_with_output().unwrap();assert!(out.status.success());let sha=String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap().to_string();
        std::fs::write(dir.join("index.csv"),format!("basket,ticker,path,first,last,bars,source,source_sha256,csv_sha256,membership,status,has_volume,trusted_market,currency,asset_type,timeframe,adjustment_status,source_price_units_verified,membership_kind,membership_source,membership_source_sha256,mapped_index\nus_sp500,AAPL,quote.csv,2020-01-01,2020-08-24,220,Test stock source,{}, {},Test current snapshot,ready,true,us,USD,individual_stock,D,not_independently_verified,false,current_snapshot,Exact test list,{},SPX\n","a".repeat(64),sha,"b".repeat(64))).unwrap();
        let benchmark=|ticker:&str,c:f64|->&'static [Row]{Box::leak((0..220).map(|i|Row{ticker:ticker.into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:c,high:c+1.,low:c-1.,close:c,volume:Some(1000.)}).collect::<Vec<_>>().into_boxed_slice())};
        let spx=benchmark("SPX",200.);let nifty=benchmark("NIFTY 50",9999.);
        let india_vix=spx.iter().map(|r|Row{ticker:"INDIA VIX".into(),date:r.date.clone(),open:20.,high:21.,low:19.,close:20.,volume:None}).collect();
        let extras=BTreeMap::from([(("*".into(),"VIX.Close".into()),spx.iter().map(|r|(r.date.clone(),999999.)).collect())]);
        let state=State{ctxs:BTreeMap::from([("SPX".into(),Ctx::new(spx,spx,&[])),("NIFTY 50".into(),Ctx::new(nifty,nifty,&[]))]),baskets:baskets::Catalogue::load(&dir).unwrap(),vix:india_vix,market_extra:extras};
        let q=BTreeMap::from([("ticker".into(),"basket:us_sp500:AAPL".into()),("id".into(),"f1a".into()),("cost".into(),"3".into()),("slippage".into(),"2".into())]);
        (NativeFixture(dir),state,q)
    }
    #[test]
    fn native_us_context_uses_spx_and_never_india_vix_or_client_currency(){
        let (_fixture,state,mut q)=native_us_fixture();q.insert("currency".into(),"INR".into());q.insert("native".into(),"false".into());
        let selected=select_context(&state,&q).unwrap();assert_eq!(selected.evidence().unwrap().currency(),"USD");let held=selected.context(&state);
        // SMA20(close*1000), divided by actual SPX's SMA65(200*1000).
        let stock_mean=(81..=100).map(|i|100.+i as f64/2.).sum::<f64>()/20.;let expected=1_000_000.*stock_mean/200.;assert!((held.lf[100]-expected).abs()<1e-9);
        assert!(held.vix.first.is_none());assert!(held.extra["VIX.Close"].iter().all(|v|!v.is_finite()),"Generic extra VIX values cannot restore a rejected market source");
        assert!(readiness_json(&state,&q).unwrap().contains("\"status\":\"ready\""));
        let run=detail(&state,&q).unwrap();assert!(run.contains("\"currency\":\"USD\"")&&run.contains("\"benchmark_symbol\":\"AAPL\""));assert!(!run.contains("999999"));
        q.insert("id".into(),"r3".into());assert!(detail(&state,&q).unwrap_err().contains("index"));
        q.insert("id".into(),"hpetf_3dhl_long".into());assert!(detail(&state,&q).is_ok(),"Opened 22 Oct 2026: ETF rule also runs on an actual stock");
    }
    #[test]
    fn detail_publishes_full_trade_return_precision_without_changing_legacy_rounding(){
        let (_fixture,state,q)=native_us_fixture();let selected=select_context(&state,&q).unwrap();let held=selected.context(&state);let (ctx,from,to,cost)=resolve_context(&held,&q).unwrap();
        let run=backtest(ctx,"f1a",from,to,cost,&Params::new()).unwrap();let t=run.trades.iter().find(|t|!t.open).expect("fixture needs a closed actual source trade");let value=t.ret(cost);
        assert_ne!(num(value),value.to_string(),"fixture must exercise rounding loss");let body=detail(&state,&q).unwrap();
        assert!(body.contains(&format!("\"ret\":{},\"ret_full_precision\":{}",num(value),value)));
        assert_eq!(full_precision_trade_return(f64::NAN),"null");assert_eq!(full_precision_trade_return(f64::INFINITY),"null");
    }
    #[test]
    fn native_requested_coverage_is_not_silently_extended_or_shortened(){
        let (_fixture,state,mut q)=native_us_fixture();
        // auto-start (2026-10-23): an earlier start begins at the first actual bar and says so; a later end is still refused
        q.insert("from".into(),"2019-12-31".into());assert!(readiness_json(&state,&q).unwrap().contains("\"status\":\"ready\""));
        let body=detail(&state,&q).unwrap();assert!(body.contains("\"auto_start\":\"Started ")&&body.contains("requested start 2019-12-31 is earlier"));q.remove("from");
        for (key,value,reason) in [("to","2020-08-25","exceeds")] {
            q.insert(key.into(),value.into());let assessment=readiness_json(&state,&q).unwrap();assert!(assessment.contains("needs_data")&&assessment.contains(reason));
            assert!(detail(&state,&q).unwrap_err().contains(reason));assert!(optimize(&state,&q).unwrap_err().contains(reason));
            assert!(!summary(&state,&q).unwrap().contains("\"stats\""));q.remove(key);
        }
        for (key,value) in [("from","2020-02-31"),("to","2020-99-01")] {q.insert(key.into(),value.into());assert!(readiness_json(&state,&q).unwrap_err().contains("valid YYYY-MM-DD"));q.remove(key);}
        q.insert("from".into(),"2020-01-01".into());q.insert("to".into(),"2020-08-24".into());assert!(detail(&state,&q).is_ok());
        q.insert("g.hold".into(),"4:5:1".into());let result=optimize(&state,&q).unwrap();assert!(result.contains("\"combos\":2"));assert!(result.contains("\"slippage_bps\":2"));
    }
    #[test]
    fn native_us_liquidity_filter_cannot_fall_back_to_nifty_or_missing_spx_volume(){
        let (_fixture,mut state,mut q)=native_us_fixture();q.insert("id".into(),"tps_stocks".into());q.insert("from".into(),"2020-04-01".into());
        assert!(readiness_json(&state,&q).unwrap().contains("\"status\":\"ready\""));
        state.ctxs.remove("SPX");let assessment=readiness_json(&state,&q).unwrap();assert!(assessment.contains("needs_data")&&assessment.contains("SPX"));assert!(detail(&state,&q).unwrap_err().contains("SPX"));
        let mut missing=state.ctxs["NIFTY 50"].r.to_vec();for row in &mut missing{row.ticker="SPX".into();row.volume=None;}
        let rows=Box::leak(missing.into_boxed_slice());state.ctxs.insert("SPX".into(),Ctx::new(rows,rows,&[]));
        assert!(detail(&state,&q).unwrap_err().contains("Benchmark volume/coverage"));
    }
    #[test]
    fn every_nse_index_in_idx_data_has_the_india_market(){
        // #227 / K58: NIFTYMIDCAPSELECT had no market, so its second series (second.rs parent = NIFTY 50), India VIX and benchmark were missing
        for t in ["NIFTY 50","NIFTYBANK","NIFTYIT","NIFTYMIDCAP100","NIFTYMIDCAPSELECT"] {assert!(matches!(preloaded_market(t),Some(baskets::Market::India)),"{t}");}
    }
    #[test]
    fn volatility_loader_preserves_actual_identity_and_market_mismatch_is_withheld(){
        let (fixture,state,_q)=native_us_fixture();
        std::fs::write(fixture.0.join("vix.csv"),"Ticker,Date,Time,Open,High,Low,Close\nVIX,2020-01-01,15:00:00,20,20,20,20\nVIX,2020-01-02,15:00:00,21,21,21,21\n").unwrap();
        let rows=load_vix_dir(fixture.0.to_str().unwrap());assert_eq!(rows[0].ticker,"VIX","A generic source label must not be renamed India/CBOE VIX");
        assert!(market_vix(&rows,Some(baskets::Market::UnitedStates)).0.is_empty());assert!(market_vix(&state.vix,Some(baskets::Market::UnitedStates)).0.is_empty());
        assert_eq!(market_vix(&state.vix,Some(baskets::Market::India)).1,Some("INDIA VIX"));
        let c=Ctx::new(state.ctxs["SPX"].r,state.ctxs["SPX"].r,market_vix(&state.vix,preloaded_market("SPX")).0);let def=connors::catalogue().into_iter().find(|d|d.id=="vix2").unwrap();
        assert_eq!(readiness::check(&c,&def,0,c.r.len()-1,&Params::new()).unwrap().status,"needs_data");
        std::fs::write(fixture.0.join("vix.csv"),"Ticker,Date,Time,Open,High,Low,Close\nINDIA VIX,2020-01-01,15:00:00,20,21,19,20\nVIX,2020-01-02,15:00:00,21,22,20,21\n").unwrap();assert!(load_vix_dir(fixture.0.to_str().unwrap()).is_empty(),"Mixed instruments cannot be stitched into one VIX source");
    }

    fn accounting_state()->State {
        let rows:&'static [Row]=Box::leak((0..80).map(|i|{let close=100.+i as f64;Row{ticker:"SPX".into(),date:format!("2020-{:02}-{:02}",i/28+1,i%28+1),open:close+0.5,high:close+2.,low:close-1.,close,volume:Some(100.)}}).collect::<Vec<_>>().into_boxed_slice());
        State{ctxs:BTreeMap::from([("SPX".into(),Ctx::new(rows,rows,&[]))]),baskets:Default::default(),vix:vec![],market_extra:Default::default()}
    }
    fn accounting_query()->BTreeMap<String,String>{
        BTreeMap::from([("ticker".into(),"SPX".into()),("id".into(),"ch_65sma3cc".into()),("_guru".into(),"chande".into()),("cost".into(),"3".into()),("slippage".into(),"2".into())])
    }
    /// Lane E6: split a run body into (text before the trade array, its rows, text after it). Skips brackets inside strings.
    fn split_trades(body:&str)->(String,Vec<String>,String){
        let start=body.find(",\"trades\":[").unwrap()+10;
        let (mut depth,mut in_str,mut esc_next,mut rows,mut row_start)=(0i32,false,false,vec![],start+1);
        for (k,ch) in body[start..].char_indices().map(|(k,c)|(k+start,c)) {
            if in_str {if esc_next {esc_next=false} else if ch=='\\' {esc_next=true} else if ch=='"' {in_str=false} continue;}
            match ch {
                '"'=>in_str=true,
                '['|'{'=>depth+=1,
                ']'|'}'=>{depth-=1;if depth==1&&ch=='}'{rows.push(body[row_start..=k].to_string());}if depth==0{return (body[..start].into(),rows,body[k+1..].into());}},
                ','=>if depth==1 {row_start=k+1;},
                _=>{}
            }
        }
        panic!("unterminated trade array")
    }
    #[test]
    fn e6_trade_pages_slice_the_full_list_and_keep_every_other_field(){
        // a 400-session sine around 100 (period 50) so the 65-day rule trades many times
        let bars:&'static [Row]=Box::leak((0..400).map(|i|{let close=100.+10.*(i as f64*std::f64::consts::TAU/50.).sin();Row{ticker:"SPX".into(),date:format!("{}-{:02}-{:02}",2014+i/336,(i%336)/28+1,i%28+1),open:close+0.3,high:close+1.,low:close-1.,close,volume:Some(100.)}}).collect::<Vec<_>>().into_boxed_slice());
        let state=State{ctxs:BTreeMap::from([("SPX".into(),Ctx::new(bars,bars,&[]))]),baskets:Default::default(),vix:vec![],market_extra:Default::default()};let q=accounting_query();
        let full=detail(&state,&q).unwrap();
        let (head,rows,tail)=split_trades(&full);
        assert!(rows.len()>=2,"fixture needs two trades, got {}",rows.len());assert!(!full.contains("trades_page"));
        let with=|extra:&[(&str,&str)]|{let mut q=q.clone();for (k,v) in extra {q.insert((*k).into(),(*v).into());}detail(&state,&q)};
        let page_block=|o:usize,l:usize|format!(",\"trades_page\":{{\"offset\":{o},\"limit\":{l},\"total\":{},\"cap\":{TRADE_CAP}}}",rows.len());
        // summary-only: same stats, equity and every other field; no rows
        let summary=with(&[("trades_limit","0")]).unwrap();let (h,r,t)=split_trades(&summary);
        assert_eq!((h.as_str(),r.len()),(head.as_str(),0));assert_eq!(t.replacen(&page_block(0,0),"",1),tail);
        // a page is exactly the matching rows of the full list (the allocation still compounds every earlier trade)
        for (o,l) in [(0,1),(1,1),(1,rows.len()),(rows.len(),5)] {
            let page=with(&[("trades_offset",&o.to_string()),("trades_limit",&l.to_string())]).unwrap();let (h,r,t)=split_trades(&page);
            assert_eq!(h,head);assert_eq!(r,rows[o.min(rows.len())..(o+l).min(rows.len())].to_vec(),"offset {o} limit {l}");
            assert_eq!(t.replacen(&page_block(o.min(rows.len()),l),"",1),tail);
        }
        assert!(with(&[("trades_limit",&(TRADE_CAP+1).to_string())]).unwrap_err().contains("at most"));
        assert!(with(&[("trades_offset","-1")]).unwrap_err().contains("whole number"));
        // over the cap with no page asked for: summary-only
        assert_eq!(trade_page(&BTreeMap::new(),TRADE_CAP,true).unwrap(),None);assert_eq!(trade_page(&BTreeMap::new(),TRADE_CAP+1,true).unwrap(),Some((0,0)));
        assert_eq!(trade_page(&BTreeMap::new(),TRADE_CAP+1,false).unwrap(),None);
        assert!(trade_page(&BTreeMap::from([("trades_limit".into(),"0".into())]),5,false).is_err());
    }
    #[test]
    fn chart_ohlc_keeps_full_admitted_warmup_and_rejects_unknown_symbols(){
        let state=accounting_state();let mut q=accounting_query();
        q.insert("from".into(),"2020-03-01".into());
        q.insert("to".into(),"2020-03-10".into());
        let full=chart_ohlc_json(&state,&q).unwrap();
        assert!(full.contains("\"full_history\":true"));
        assert!(full.contains("2020-01-01"));
        assert!(full.contains("2020-03-24"));
        assert!(full.contains("\"ticker\":\"SPX\""));
        assert!(full.contains("\"o\":[100.5,101.5"));
        q.insert("ticker".into(),"../../unknown.csv".into());
        assert!(chart_ohlc_json(&state,&q).is_err());
    }
    #[test]
    fn chart_source_prices_preserve_indicator_precision(){
        let rows:&'static [Row]=Box::leak((1..=3).map(|i|Row{ticker:"SPX".into(),date:format!("2020-01-0{i}"),open:100.123456789,high:101.,low:99.,close:100.234567891,volume:None}).collect::<Vec<_>>().into_boxed_slice());
        let mut state=accounting_state();state.ctxs.insert("SPX".into(),Ctx::new(rows,rows,&[]));
        let json=chart_ohlc_json(&state,&accounting_query()).unwrap();
        assert!(json.contains("100.123456789"));assert!(json.contains("100.234567891"));
        assert!(json.contains("\"v\":[null,null,null]"));
    }
    #[test]
    fn execution_costs_are_validated_consistently_at_every_endpoint(){
        let state=accounting_state();let mut q=accounting_query();
        assert!((resolve(&state,&q).unwrap().3-0.0005).abs()<1e-15);
        for key in ["cost","slippage","rollover"]{
            q.insert(key.into(),"NaN".into());
            assert!(detail(&state,&q).is_err());assert!(summary(&state,&q).is_err());assert!(optimize(&state,&q).is_err());assert!(readiness_json(&state,&q).is_err());
            q=accounting_query();
        }
        q.insert("rollover".into(),"1".into());
        assert!(readiness_json(&state,&q).unwrap().contains("\"status\":\"needs_data\""));
        for error in [detail(&state,&q).unwrap_err(),summary(&state,&q).unwrap_err(),optimize(&state,&q).unwrap_err()]{assert!(error.contains("needs_data")&&error.contains("contract"),"{error}");}
        q.insert("id".into(),"jr_hook_l".into());q.insert("_guru".into(),"ross".into());
        let assessment=readiness_json(&state,&q).unwrap();assert!(assessment.contains("not_testable")&&assessment.contains("Rollover costs"));
        assert!(detail(&state,&q).unwrap_err().starts_with("not_testable"));
    }
    #[test]
    fn additive_returns_keep_old_statistics_and_reconcile_fees_without_money(){
        let state=accounting_state();let ctx=&state.ctxs["SPX"];
        let trade=Trade{dir:1.,legs:vec![connors::Leg{i:0,px:100.,w:1.}],exit_i:5,exit_px:110.,reason:"arithmetic close".into(),entry_kind:"close",signal_i:5,open:false,exits:vec![]};
        let costs=accounting::Costs::parse(&accounting_query()).unwrap();
        let run=Run{trades:vec![trade],from:0,to:5,equity:equity_curve(&ctx.c,&[Trade{dir:1.,legs:vec![connors::Leg{i:0,px:100.,w:1.}],exit_i:5,exit_px:110.,reason:String::new(),entry_kind:"close",signal_i:5,open:false,exits:vec![]}],0,5,costs.side_rate()),bh:vec![1.;6],source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
        let legacy=stats(ctx,&run,costs.side_rate());let added=financial_stats(ctx,&run,costs);
        for (key,value) in legacy {assert!(added[key].to_bits()==value.to_bits(),"Legacy statistic {key} changed");}
        assert!((added["ledger_gross_return"]-added["fee_return"]-added["slippage_return"]-added["total_return"]).abs()<1e-12);
        assert_eq!(added["avg_net_pnl"],added["avg_trade"]);
        let payload=detail(&state,&accounting_query()).unwrap();
        assert!(payload.contains("\"benchmark_symbol\":\"SPX\""));assert!(payload.contains("\"taxes\":null"));assert!(!payload.contains("\"initial_capital\""));
        assert!(payload.contains("\"gross_equity\""));
    }

    #[test]
    fn closed_return_sum_is_not_compounding_or_an_open_mark(){
        let state=accounting_state();let ctx=&state.ctxs["SPX"];
        let make=|start,end,exit_px,open|Trade{dir:1.,legs:vec![connors::Leg{i:start,px:100.,w:1.}],exit_i:end,exit_px,reason:String::new(),entry_kind:"close",signal_i:start,open,exits:vec![]};
        let trades=vec![make(0,2,110.,false),make(3,5,80.,false),make(6,7,150.,true)];
        let run=Run{equity:equity_curve(&ctx.c,&trades,0,7,0.),trades,from:0,to:7,bh:vec![1.;8],source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
        let s=financial_stats(ctx,&run,accounting::Costs{fees_bps:0.,slippage_bps:0.,rollover_bps:0.});
        assert_eq!(s["trades"],2.);
        assert!((s["net_profit"]+0.1).abs()<1e-12);
        assert!((s["net_profit"]-s["avg_net_pnl"]*s["trades"]).abs()<1e-12);
        assert!((s["compounded_return"]-0.32).abs()<1e-12);
        assert_eq!(s["total_return"],s["compounded_return"]);
    }
    #[test]
    fn initial_loss_or_fee_is_in_daily_risk_and_drawdown(){
        let state=accounting_state();let ctx=&state.ctxs["SPX"];
        let run=Run{trades:vec![],from:0,to:2,equity:vec![0.9,0.99,0.98],bh:vec![1.;3],source_account:None,bandy_account:None,fut_marks:None,unit_exposure_report:None,option_account:None};
        let s=stats(ctx,&run,0.);
        assert!((s["total_return"]+0.02).abs()<1e-12);
        assert!((s["max_dd"]+0.1).abs()<1e-12);
        assert!((s["sharpe"]+0.5335886135030962).abs()<1e-6);
        assert!((s["sortino"]+0.9210858546307442).abs()<1e-6);
        assert_eq!(max_dd(&[0.9,0.99,0.98]).1,3);
        assert_eq!(max_dd(&[1.,1.,1.]),(0.,0));
        assert!((max_dd(&[1.1,0.99]).0+0.1).abs()<1e-12);
    }
    #[test]
    fn day_count_and_years() {
        assert_eq!(day_number("1970-01-01"), 0);
        assert_eq!(day_number("2000-03-01") - day_number("2000-02-28"), 2); // leap year
        assert_eq!(day_number("2026-01-01") - day_number("2025-01-01"), 365);
    }

    #[test]
    fn conclusion_rank_prefers_all_round_combos() {
        // cols: trades, then the five rank stats. Row 0 is best on CAGR only and worst elsewhere;
        // row 1 is second-best on everything; row 3 has too few trades and must be ignored.
        let rows = vec![
            vec![50.0, 0.30, 0.1, 0.1, 0.1, 0.1],
            vec![50.0, 0.20, 1.9, 1.9, 1.9, 1.9],
            vec![50.0, 0.10, 2.0, 2.0, 2.0, 2.0],
            vec![5.0, 9.00, 9.0, 9.0, 9.0, 9.0],
            vec![50.0, 0.05, 0.5, 0.5, 0.5, 0.5],
        ];
        let (j, _) = conclude_rank(&rows, 0, &[1, 2, 3, 4, 5], 10.0, 1.0, &[]);
        assert!(j.contains("\"eligible\":4"), "{j}");
        let top = &j[j.find("\"top3\":[").unwrap()..];
        // scores (mean percentile): row 2 86.7, row 1 66.7, row 4 26.7, row 0 20 (CAGR leader, worst elsewhere); row 3 excluded
        let order: Vec<usize> = top.match_indices("\"row\":").map(|(i, _)| top[i + 6..].split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap()).collect();
        assert_eq!(order, vec![2, 1, 4], "{j}");
    }

    #[test]
    fn conclusion_rank_collapses_identical_outcomes() {
        // cols: param, trades, five stats. Rows 0 and 1 have identical results; row 1 is the book value (param 4) and must represent them.
        let rows = vec![vec![9.0, 50.0, 0.3, 2.0, 2.0, 2.0, 2.0], vec![4.0, 50.0, 0.3, 2.0, 2.0, 2.0, 2.0], vec![5.0, 50.0, 0.1, 1.0, 1.0, 1.0, 1.0]];
        let (j, _) = conclude_rank(&rows, 1, &[2, 3, 4, 5, 6], 10.0, 1.0, &[4.0]);
        assert!(j.contains("\"eligible\":2"), "{j}");
        let top = &j[j.find("\"top3\":[").unwrap()..];
        assert!(top.starts_with("\"top3\":[{\"row\":1,"), "{j}");
    }

    #[test]
    fn additive_accounting_columns_do_not_change_legacy_ranking(){
        let original=vec![vec![9.,50.,0.3,2.,2.,2.,2.],vec![4.,50.,0.3,2.,2.,2.,2.],vec![5.,50.,0.1,1.,1.,1.,1.]];
        let mut added=original.clone();added[0].push(123.);added[1].push(456.);added[2].push(789.);
        let before=conclude_rank(&original,1,&[2,3,4,5,6],10.,1.,&[4.]);
        let after=conclude_rank_with_outcomes(&added,1,&[2,3,4,5,6],10.,1.,&[4.],Some(&[1,2,3,4,5,6]));
        assert_eq!(before,after);
    }

    #[test]
    fn scale_out_piece_is_banked_mid_trade() {
        // long 1 @100 on bar 0; half out @110 on bar 1; rest out @90 on bar 3 (exit_px 100)
        let t = Trade { dir: 1.0, legs: vec![connors::Leg { i: 0, px: 100.0, w: 1.0 }], exit_i: 3, exit_px: 100.0, reason: String::new(),
            entry_kind: "close", signal_i: 3, open: false, exits: vec![(1, 110.0, 0.5), (3, 90.0, 0.5)] };
        let close = [100.0, 108.0, 120.0, 95.0];
        let eq = equity_curve(&close, std::slice::from_ref(&t), 0, 3, 0.0);
        // bar 1: 0.5*110 + 0.5*108 = 109; bar 2: 0.5*110 + 0.5*120 = 115; bar 3: exit_px
        let want = [1.0, 1.09, 1.15, 1.0];
        assert!(eq.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12), "{eq:?}");
        assert_eq!(*eq.last().unwrap(), 1.0 + t.ret(0.0));
        // no pieces: bar 2 marked to the close (old behaviour)
        let one = Trade { exits: Vec::new(), ..t };
        assert!((equity_curve(&close, &[one], 0, 3, 0.0)[2] - 1.2).abs() < 1e-12);
    }

    #[test]
    fn phantom_nyse_closure_bar_is_skipped_only_when_flat_without_volume() {
        assert!(super::phantom_closure_bar("SPX", "2001-09-11", [1092.54; 4], None));
        assert!(!super::phantom_closure_bar("SPX", "2001-09-11", [1092.54, 1093.0, 1092.0, 1092.54], None));
        assert!(!super::phantom_closure_bar("SPX", "2001-09-11", [1092.54; 4], Some(1e6)));
        assert!(!super::phantom_closure_bar("SPX", "2001-09-10", [1092.54; 4], None));
        assert!(!super::phantom_closure_bar("SPY", "2001-09-11", [1092.54; 4], None));
    }
    #[test]
    fn ruin_stops_the_run_at_the_wiping_trade() {
        // closes 100 for 10 bars, 300 on bars 10-12 (a short from 100 loses 200%), back to 100 after
        let rows:Vec<Row>=(0..30).map(|i|{let c=if (10..13).contains(&i){300.}else{100.+i as f64*0.1};Row{ticker:"SPY".into(),date:format!("2020-01-{:02}",i+1),open:c,high:c,low:c,close:c,volume:None}}).collect();
        let ctx=Ctx::new(&rows,&rows,&[]);
        let t=|dir:f64,a:usize,b:usize|Trade{dir,legs:vec![connors::Leg{i:a,px:ctx.c[a],w:1.}],exit_i:b,exit_px:ctx.c[b],reason:"close".into(),entry_kind:"close",signal_i:a,open:false,exits:vec![]};
        let raw=vec![t(1.,1,4),t(-1.,8,12),t(1.,15,20),t(1.,22,25)];
        let run=normalized_run(&ctx,raw.clone(),0,29,0.001).unwrap();
        assert_eq!(run.trades,raw[..2].to_vec(),"pre-ruin trades unchanged, nothing after the ruin trade");
        assert_eq!(run.to,12);assert_eq!(run.equity.len(),13);
        assert!(run.equity.iter().all(|v|*v>=0.) && run.equity[10..].iter().all(|v|*v==0.) && run.equity[..10].iter().all(|v|*v>0.));
        let s=stats(&ctx,&run,0.001);
        assert_eq!(s["total_return"],-1.);assert_eq!(s["max_dd"],-1.);assert_eq!(s["trades"],2.);
        assert!(s["sharpe"].is_finite() && s["vol"].is_finite());
        assert!((s["worst"]-raw[1].ret(0.001)).abs()<1e-12 && s["worst"]< -1.);
        let j=ruin_json(&ctx,&run);
        assert!(j.contains("\"date\":\"2020-01-11\",\"trade\":2,\"end\":\"2020-01-13\"") && j.contains("Account wiped out on 2020-01-11 (trade 2 lost more than the remaining equity); the run stops there."),"{j}");
        // a run that is never wiped out is unchanged and has no flag
        let safe=normalized_run(&ctx,vec![raw[0].clone(),raw[2].clone()],0,29,0.001).unwrap();
        assert_eq!(safe.to,29);assert!(ruin_json(&ctx,&safe).is_empty());
    }
    #[test]
    fn ruin_lists_the_same_day_trade_that_wiped_the_account() { // R4 #905
        // bar 10 opens at 100 and closes at 300; a short from that open loses 200%
        let rows:Vec<Row>=(0..30).map(|i|{let (o,c)=match i{10=>(100.,300.),11|12=>(300.,300.),_=>(100.,100.)};Row{ticker:"SPY".into(),date:format!("2020-01-{:02}",i+1),open:o,high:f64::max(o,c)+10.,low:100.,close:c,volume:None}}).collect();
        let ctx=Ctx::new(&rows,&rows,&[]);
        let t=|dir:f64,a:usize,px:f64,b:usize,exit_px:f64|Trade{dir,legs:vec![connors::Leg{i:a,px,w:1.}],exit_i:b,exit_px,reason:"next open".into(),entry_kind:"open",signal_i:a,open:false,exits:vec![]};
        let long=t(1.,8,100.,10,100.);
        for raw in [vec![long.clone(),t(-1.,10,100.,12,300.)], vec![long.clone(),t(1.,10,100.,10,110.),t(-1.,10,100.,12,300.)]] {
            let mut all=raw.clone();all.push(t(1.,20,100.,22,100.));
            let run=normalized_run(&ctx,all,0,29,0.).unwrap();
            assert_eq!(run.trades,raw);assert_eq!(run.to,12);assert!(run.equity[10..].iter().all(|v|*v==0.));
            assert!(ruin_json(&ctx,&run).contains(&format!("trade {} lost",raw.len())));
        }
        // the trade closing on day k emptied the account itself: a later one that day is still cut
        let run=normalized_run(&ctx,vec![t(-1.,8,100.,10,300.),t(1.,10,300.,12,300.)],0,29,0.).unwrap();
        assert_eq!((run.trades.len(),run.to),(1,10));
    }
    #[test]
    fn dead_stock_and_penny_settings() {
        // closes 5 on bars 0-9, then 20: a trade signalled at 5 is a penny trade at a 10 limit
        let rows:Vec<Row>=(0..30).map(|i|{let c=if i<10{5.+i as f64*0.01}else{20.+i as f64*0.1};Row{ticker:"X".into(),date:format!("2020-01-{:02}",i+1),open:c,high:c,low:c,close:c,volume:None}}).collect();
        let ctx=Ctx::new(&rows,&rows,&[]);
        let t=|a:usize,b:usize,open:bool|Trade{dir:1.,legs:vec![connors::Leg{i:a,px:ctx.c[a],w:1.}],exit_i:b,exit_px:ctx.c[b],reason:if open{"open".into()}else{"close".into()},entry_kind:"close",signal_i:b,open,exits:vec![]};
        let raw=vec![t(2,6,false),t(12,20,false),t(25,29,true)];
        let base=normalized_run(&ctx,raw.clone(),0,29,0.001).unwrap();
        let q=|k:&str,v:&str|BTreeMap::from([(k.to_string(),v.to_string())]);
        assert_eq!(trade_filters(&BTreeMap::new()).unwrap(),(0.,false));
        assert!(trade_filters(&q("dead_stock","2")).is_err() && trade_filters(&q("penny","-1")).is_err());
        let off=apply_trade_filters(&ctx,normalized_run(&ctx,raw.clone(),0,29,0.001).unwrap(),(0.,false),0.001).unwrap();
        assert_eq!((off.trades,off.equity),(base.trades.clone(),base.equity.clone()),"off = the run unchanged");
        let penny=apply_trade_filters(&ctx,normalized_run(&ctx,raw.clone(),0,29,0.001).unwrap(),trade_filters(&q("penny","10")).unwrap(),0.001).unwrap();
        assert_eq!(penny.trades,raw[1..].to_vec(),"the trade signalled at a close of 5 is dropped");
        let dead=apply_trade_filters(&ctx,normalized_run(&ctx,raw.clone(),0,29,0.001).unwrap(),(0.,true),0.001).unwrap();
        assert!(!dead.trades[2].open && dead.trades[2].reason=="dead stock: sold at the last close" && dead.trades[2].exit_i==29);
        assert_eq!(dead.equity,base.equity,"selling at the last close is the open mark");
        let last=apply_trade_filters(&ctx,normalized_run(&ctx,vec![raw[0].clone(),t(29,29,true)],0,29,0.001).unwrap(),(0.,true),0.001).unwrap();
        assert_eq!(last.trades.len(),1,"no entry on the last bar");
    }
    #[test]
    fn load_csv_reads_32_bit_prices_as_the_price_they_stand_for() {
        let path = std::env::temp_dir().join(format!("f32_price_{}.csv", std::process::id()));
        std::fs::write(&path, "Ticker,Date,Open,High,Low,Close,Volume\nEFA,02-01-2020,102.58999633789062,102.58999633789062,61.1234567,61.12345,32.400001525878906\n").unwrap();
        let data = load_csv(path.to_str().unwrap()).unwrap();
        std::fs::remove_file(&path).unwrap();
        let r = &data["EFA"][0];
        assert_eq!((r.open, r.high), (102.59, 102.59));
        assert_eq!((r.low, r.close), (61.1234567, 61.12345), "a value that is not a 32-bit 4-decimal price stays");
        assert_eq!(r.volume, Some(32.400001525878906), "volume is not a price");
        // Above 1,024 several 4-decimal numbers share one 32-bit value: the shortest decimal is the price.
        assert_eq!((f32_price(1045.18994140625), f32_price(2065.85009765625), f32_price(25000.05078125)), (1045.19, 2065.85, 25000.05));
    }

    #[test]
    fn equity_equals_compounded_trade_returns() {
        // Every live strategy on real data: the final equity must
        // equal the product of (1 + trade return). Catches any drift between trade P&L and the curve.
        // VAULT_IDX gives the data path (the file is outside Git, so worktrees have no default). A missing file is a failure, never a skip.
        let path = std::env::var("VAULT_IDX").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../idx_data.csv").into());
        let data = load_csv(&path).unwrap_or_else(|e| panic!("this test needs real data: set VAULT_IDX to idx_data.csv ({e})"));
        let rows = &data["NIFTY 50"];
        let ctx = Ctx::new(rows, rows, &[]);
        let (mut compared, mut other_path) = (0, 0); // other_path: refused by design, ruin or invalid trades, each asserted below
        for d in connors::catalogue().iter().filter(|d| d.status == Status::Live && !d.needs_vix) {
            if d.id == "atrio_ratio_range" {
                // Active Trader May 2001 workbook (lane C4): runs on DJI / SPX / NDX only; any other instrument has no run (refused)
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none(),"{}",d.id);
                assert_eq!(backtest_costs(&ctx,d.id,0,rows.len()-1,accounting::Costs::default(),&Params::new()).unwrap_err(), "Strategy implementation unavailable"); // as apta_nhnl: refused off DJI/SPX/NDX
                other_path += 1;
                continue;
            }
            if d.id == "apta_nhnl_nse" {
                // lane Q3: admitted on the NIFTY contexts, but the NSE_NHNL series is installed by the lead (not in the test price file):
                // with no series there is no run and readiness says needs_data, never a fill.
                assert!(instrument_policy::check(d,"NIFTY 50",false).is_none());
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none());
                assert_eq!(readiness::check(&ctx,d,20,rows.len()-1,&Params::new()).unwrap().status,"needs_data");
                other_path += 1;
                continue;
            }
            if matches!(d.id, "apbtm_weekly_breadth" | "capttm_haurlan" | "clmkb_breadth_turn" | "apta_monetary" | "lkqts_rate_timing" | "cgscy_yield_curve" | "hbqts_fvx" | "hbqts_diffusion" | "hbqts_zscore_diffusion" | "maetf_rising_rates" | "maetf_yield_curve" | "maetf_composite_rates" | "vkyld_cash" | "jbtywr_wheat_0901" | "jbtywr_tbond_0418" | "jbtywr_hogs_1030" | "jb624_kd_hogs_0702" | "jb624_kd_htgoil_0725" | "jb624_kd_soy_0714" | "jb624_kd_cad_0717" | "jbeft_gold_kd" | "jb30d_kd_crude_0127") || d.book==books::jbstb::BOOK || matches!(d.id,"jbssf_kd_zs_1026"|"jbssf_kd_zb_1028"|"jbssf_kd_gc_0414"|"jbssf_crude_feb_aug"|"jbssf_fueloil_aug") { // jbstb: lane K2 D015923, same RAW.Close need as the 6-2-4 key dates
                // lane K3: read FRED DGS10/DTB3/DGS30 (published series, R4 #372) or the unadjusted futures series (RAW.Close), which the NIFTY test price file does not hold:
                // with no series there is no run, and the instrument policy admits SPX/SPY/DJI/DIA only, so readiness refuses NIFTY (not_testable).
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none(),"{}",d.id);
                assert_eq!(readiness::check(&ctx,d,20,rows.len()-1,&Params::new()).unwrap().status,"not_testable","{}",d.id);
                other_path += 1;
                continue;
            }
            if d.id == "cmtl2_breadth_thrust" {
                // R4 #1005: NYSE advances / declines are not in the test price file: no run, never a fill.
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none(),"{}",d.id);
                assert_ne!(readiness::check(&ctx,d,20,rows.len()-1,&Params::new()).unwrap().status,"ready","{}",d.id);
                other_path += 1;
                continue;
            }
            if d.id == "apta_nhnl" {
                // This source-specific NYSE breadth method is admitted only on SPX,
                // not on this Nifty context without count inputs. Its SPX ledger
                // has separate book-first reference comparisons; assert refusal here.
                assert!(instrument_policy::check(d,"NIFTY 50",false).is_some());
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none());
                assert_eq!(backtest_costs(&ctx,d.id,0,rows.len()-1,accounting::Costs::default(),&Params::new()).unwrap_err(), "Strategy implementation unavailable"); // bare calculator; HTTP readiness gives the instrument reason
                other_path += 1;
                continue;
            }
            if d.book==books::bstar_candidate::BOOK && d.id==books::bstar_candidate::ID {
                let start=35;
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none());
                for cost in [0.0, 0.0005] {
                    let run=backtest(&ctx,d.id,start,rows.len()-1,cost,&Params::new()).unwrap();
                    let want:f64=run.trades.iter().map(|t|1.0+t.ret(cost)).product();
                    let got=*run.equity.last().unwrap();
                    assert!((got / want - 1.0).abs()<1e-9,"{} cost {}: equity {} vs trades {}",d.id,cost,got,want);
                    compared+=1;
                }
                continue;
            }
            if d.book==books::nkms2::BOOK && d.id==books::nkms2::CHAIKIN_ID {
                // The real prefix is needed for the first ROC comparison. Keep the
                // normal accounting assertion, starting at its first eligible bar.
                let start=20;
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none());
                for cost in [0.0, 0.0005] {
                    let run=backtest(&ctx,d.id,start,rows.len()-1,cost,&Params::new()).unwrap();
                    let want:f64=run.trades.iter().map(|t|1.0+t.ret(cost)).product();
                    let got=*run.equity.last().unwrap();
                    assert!((got / want - 1.0).abs()<1e-9,"{} cost {}: equity {} vs trades {}",d.id,cost,got,want);
                    compared+=1;
                }
                continue;
            }
            if books::lkqts::macs_candidate(d.id) {
                // MACS needs the selected server-qualified RAW native series, so the generic path refuses it by design.
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none());
                assert!(backtest_costs(&ctx,d.id,0,rows.len()-1,accounting::Costs::default(),&Params::new()).unwrap_err().starts_with("needs_data"));
                other_path += 1;
                continue;
            }
            if d.id==books::elcim_account::ID || (d.book=="hbiab" && books::hbiab_reviewed::reviewed(d.id)) {
                // These source cash accounts exclude cash indices and use
                // independently checked actual-stock/ETF account conservation.
                // This source account requires actual stocks plus real weekly
                // warmup. Its opt-in AAPL/RELIANCE evidence test covers account
                // conservation; a Nifty/from-zero corpus shortcut cannot do so.
                // Elder Impulse is opened to indices as a declared application (22 Oct 2026); the hbiab accounts stay stock-only.
                assert_eq!(instrument_policy::check(d,"NIFTY 50",false).is_none(),d.id==books::elcim_account::ID);
                other_path += 1;
                continue;
            }
            if d.id=="prap1_raptor10" {
                // lane K51: reads BENCH_HV100 (EP4); NIFTY 50 is its own benchmark, so there is no series and no run (books::prap1 tests)
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none());
                other_path += 1;
                continue;
            }
            if (matches!(d.book,"ltbvo"|"cmtl1") && !d.needs_series.is_empty()) || matches!(d.id,"whder_reverse_crush"|"kfsc_dow_theory"|"ch_cbpb_dollar"|"mptae_kst_rel"|"mptae_discount_low"|"mptae_yield_ema"|"mptae_yield_pt"|"mptae_secular_dev"|"mptae_udvol_line"|"mptae_udvol_kst"|"mptae_arms150"|"mptae_nnh_line"|"mptae_staples"|"mptae_govt_baa"|"mptae_comm_nnh"|"mptae_comm_diff"|"mptae_ctry_diff"|"mptae_dow_line"|"ch_cbpb_target"|"ch_cbpb_trail"|"cmtl1_ad_3day"|"jsdow_capitulation"|"jsdow_yield_exit"|"tdwrb_1x"|"tdwrb_15x"|"tdwrb_2x"|"putg_sp_daytrade"|"rbifx_mom"|"schdt_official"|"schdt_jan_feb"|"ticbt_ma_sar"|"stdow_primary"|"lwrsr_fund_timing"|"awsw_20pt"|"lbdt_swing_stoch"|"migdt_explosion"|"mnsl_open30"|"lsgst_forceswing_long"|"lsgst_forceswing_short"|"mbpb_balance"|"scagf_calendar"|"gurnf_chimp"|"gtpsm_ma_sar"|"bscot_cot_ma"|"fidmm_ema04"|"lwpro_bond_opens"|"rgt_cbo_dollar"|"pbwts_my_rsi"|"pbwts_mom_rsi"|"pbwts_trail_pct") { // the three pbwts $-stop cards: futures contracts only // lwpro_bond_opens: needs the &ZB series, absent here; fidmm_ema04: needs DTB3 (K2 83e6aa20), absent here
                // lane K2: these cards cannot run on this context and must REFUSE, never return an empty trade list (a "0 trades" result would be false):
                // rbifx_mom needs the unadjusted futures close, schdt_official the SPX and DJI rows, ticbt_ma_sar the SPY minute bars, stdow_primary the Norgate Dow series (books::rbifx / schdt / ticbt / stdow)
                assert!(connors::run(d.id,&ctx,0,rows.len()-1,&Params::new()).is_none(),"{}",d.id);
                // the bare calculator says "Strategy implementation unavailable" (as apta_nhnl); the HTTP path reads readiness first, which must give the real reason
                let be=backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err();
                assert!(be=="Strategy implementation unavailable" || be.starts_with("needs_data") || be.starts_with("not_testable"),"{}: {be}",d.id);
                let iss=readiness::check(&ctx,d,0,rows.len()-1,&Params::new()).or_else(||instrument_policy::check(d,"NIFTY 50",false));
                assert!(iss.as_ref().is_some_and(|i|i.status=="needs_data"||i.status=="not_testable"),"{}: no readiness reason on this context: {:?}",d.id,iss.map(|i|i.note));
                other_path += 1;
                continue;
            }
            if spread::is_rule(d.id) {
                // lane P1: two-leg spread account (spread.rs, books::vanvliet / books::ecqt tests, P1-1113w/p1_ref.py); on NIFTY 50 the
                // pairs run only with the stock files loaded, the ES/NQ spread and GLD/GDX never
                match backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()) {
                    Ok(run) => assert!(matches!(d.id,"vvqmm_pairs"|"corlsh_gmf_pair"|"hmdma_pep_ko"|"zvts_pairs_zscore"|"aqfin_voting_pair"|"kfat_stoch_pairs"|"kfat_ratio_trend"|"kfat_stress_cross"|"kfat_stress_pairs"|"kfat_mn_builders"|"kfat_mn_dow"|"kfat_mn_rates"|"revdk_rdsc_pair"|"revdk_dow_pairs"|"pliuqt_zscore_pair"|"vidpt_pairs_delta") && run.option_account.is_some_and(|a|a.model==spread::MODEL) && run.equity.iter().all(|v|v.is_finite()),"{}",d.id),
                    Err(e) => assert!(e.starts_with("needs_data") || e.starts_with("not_testable"),"{}: {e}",d.id),
                }
                other_path += 1;
                continue;
            }
            if options::is_option_rule(d.id) {
                // options phase 2: own account (overlapping positions, held-contract marks; options::tests); no chain here
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().starts_with("needs_data"));
                other_path += 1;
                continue;
            }
            if books::masmt::LEVERED.contains(&d.id) {
                // R4 #727: margin account (books::masmt::margin_tests, K6/masmt_lev/ref.py); this chain has no rate series
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().starts_with("needs_data"),"{}",d.id);
                other_path += 1;
                continue;
            }
            if d.group == "Crabel open-to-close tables · other futures markets" {
                // lane K2: printed futures markets only (books::tcdt::tcdt_oc tests); NIFTY is refused
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().starts_with("not_testable"),"{}",d.id);
                other_path += 1;
                continue;
            }
            if books::units::is_units(d.id) {
                // lane K43: several units on one account (books::units tests, K43w/k43_ref.py); the trades are the units
                for cost in [0.0, 0.0005] {
                    let run=backtest(&ctx,d.id,0,rows.len()-1,cost,&Params::new()).unwrap_or_else(|e|panic!("{}: {e}",d.id));
                    let a=run.option_account.as_ref().unwrap();
                    assert!(a.model==books::units::MODEL && run.trades.len()==a.alloc.len() && run.equity.iter().all(|v|v.is_finite()),"{}",d.id);
                    if let Some(t)=run.trades.first() { // Q-1219a: the exported accounting of a real unit parses and carries its allocation
                        let j=with_unit_allocation(accounting::TradeLedger::new(&ctx,t,a.alloc[0],accounting::Costs::default()).json(),Some(a.alloc[0]));
                        assert!(summary_store::parse_json(j.as_bytes()).is_some() && j.contains("\"allocation\":"),"{}: {j}",d.id);
                    }
                }
                other_path += 1;
                continue;
            }
            if books::rotation::is_basket(d.id) {
                // lane K56 (EP5): stock-basket ranking on one account (books::rotation tests, K56w/k56_ref.py); India withheld (#239 (2))
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().contains("decision #239"),"{}",d.id);
                other_path += 1;
                continue;
            }
            if d.id.starts_with("tcdt_") && d.id.ends_with("_mkt") {
                // lane K5: Crabel tables for their printed futures markets only (books::tcdt::mkt tests); NIFTY is refused
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().starts_with("not_testable"),"{}",d.id);
                other_path += 1;
                continue;
            }
            if books::rotation::is_rotation(d.id) {
                // lane K28: several ETFs on one account (books::rotation tests, k28_ref.py); refused off the SPY calendar
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().starts_with("not_testable"),"{}",d.id);
                other_path += 1;
                continue;
            }
            if books::hbqts::reviewed::is_dema_index(d.id) {
                // Canonical factor rounding is separately source/ref checked;
                // this preserved legacy Trade::ret shortcut is not its model.
                assert!(instrument_policy::check(d,"NIFTY 50",false).is_none());
                assert!(backtest(&ctx,d.id,0,rows.len()-1,0.,&Params::new()).unwrap_err().contains("separate fee/slippage"));
                other_path += 1;
                continue;
            }
            for cost in [0.0, 0.0005] {
                let raw = connors::run(d.id, &ctx, 0, rows.len()-1, &Params::new()).unwrap_or_else(|| panic!("{} has no runner", d.id));
                let marks=equity_curve(&ctx.c,&raw,0,rows.len()-1,cost);
                if marks.iter().any(|v|*v<=0.) {
                    // ruin: published, stopped at the wiping trade (ruin_stops_the_run_at_the_wiping_trade)
                    let run=backtest(&ctx,d.id,0,rows.len()-1,cost,&Params::new()).unwrap();
                    assert!(*run.equity.last().unwrap()==0. && raw.starts_with(&run.trades),"{}",d.id);
                    other_path += 1;
                    continue;
                }
                if let Err(reason) = trade_validation::check(&raw,0,rows.len()-1,cost) {
                    if books::units::is_fallback(d.id) && books::units::refused_by_guard(&reason) {
                        // Q417 (lane K2): the guard's refusal is answered by the multi-unit account, never by a repaired trade list
                        let run=backtest(&ctx,d.id,0,rows.len()-1,cost,&Params::new()).unwrap_or_else(|e|panic!("{}: {e}",d.id));
                        let a=run.option_account.as_ref().unwrap();
                        assert!(a.model==books::units::MODEL && run.trades.len()==a.alloc.len() && run.equity.iter().all(|v|v.is_finite()),"{}",d.id);
                        other_path += 1;
                        continue;
                    }
                    assert!(backtest(&ctx,d.id,0,rows.len()-1,cost,&Params::new()).unwrap_err().contains(&reason),"{}",d.id);
                    other_path += 1;
                    continue;
                }
                if marks.iter().any(|v|!v.is_finite()) {
                    assert!(backtest(&ctx,d.id,0,rows.len()-1,cost,&Params::new()).unwrap_err().contains("nonfinite"),"{}",d.id);
                    other_path += 1;
                    continue;
                }
                let run = backtest(&ctx, d.id, 0, rows.len() - 1, cost, &Params::new()).unwrap();
                // an open trade is marked as if closed at the last close, exit cost included
                let want: f64 = run.trades.iter().map(|t| 1.0 + t.ret(cost)).product();
                let got = *run.equity.last().unwrap();
                assert!((got / want - 1.0).abs() < 1e-9, "{} cost {}: equity {} vs trades {}", d.id, cost, got, want);
                compared += 1;
            }
        }
        println!("equity_equals_compounded_trade_returns: {compared} runs compared on {} bars, {other_path} on other asserted paths",rows.len());
        assert!(compared>2000,"only {compared} runs compared: the test has stopped testing"); // two costs per strategy; today about 5,000
    }
}

#[cfg(test)] mod hbiab_verification;

#[cfg(test)] mod dema_verification;

#[cfg(test)] mod kestner_verification;

#[cfg(test)] mod kestner_next_verification;

// Private proposal: opt-in evidence only; never a production startup job.
#[cfg(test)] mod sob_integration_tests;

#[cfg(test)] mod tiar_integration_tests;

#[cfg(test)] mod macs_integration_tests;

#[cfg(test)]
mod optimizer_rank_minimum_tests {
    use super::*;

    #[test]
    fn interior_even_and_odd_counts_use_integer_half_count_ceiling() {
        let cases: [(f64, f64, f64); 8] = [
            (22.0, 5.3, 11.0), (23.0, 5.3, 12.0),
            (58.0, 9.7, 29.0), (59.0, 9.7, 30.0),
            (80.0, 12.4, 40.0), (81.0, 12.4, 41.0),
            (120.0, 20.25, 60.0), (121.0, 20.25, 61.0),
        ];
        for (closed, yrs, required) in cases {
            assert_eq!(optimizer_trade_requirement(closed, yrs).1, required,
                       "closed={closed}, years={yrs}");
        }
        // Independent integer oracle in the unclamped region. The expected
        // count does not divide by years or multiply an annual rate back.
        for closed in 22usize..=160 {
            for yrs in [3.3_f64, 4.0, 7.9, 9.7, 12.25, 20.5] {
                let half_count = closed as f64 * 0.5;
                if half_count > yrs && half_count < 5.0 * yrs {
                    assert_eq!(optimizer_trade_requirement(closed as f64, yrs).1,
                               ((closed + 1) / 2) as f64,
                               "closed={closed}, years={yrs}");
                }
            }
        }
    }

    #[test]
    fn displayed_per_year_is_bit_identical_to_existing_rate_policy() {
        let cases: [(f64, f64); 7] = [
            (0.0, 0.5), (2.0, 12.25), (22.0, 5.3), (59.0, 9.7),
            (81.0, 12.4), (100.0, 4.0), (100.0, 4.25),
        ];
        for (closed, yrs) in cases {
            // Backward-compatibility oracle: retain precisely the former
            // display calculation, independently of the new integer minimum.
            let old_book_tpy = closed / yrs;
            let old_display = (old_book_tpy * 0.5).clamp(MIN_PER_YEAR.0, MIN_PER_YEAR.1);
            assert_eq!(optimizer_trade_requirement(closed, yrs).0.to_bits(),
                       old_display.to_bits());
        }
    }

    #[test]
    fn exact_required_candidate_is_eligible_and_one_less_is_excluded() {
        let cases: [(f64, f64, f64); 5] = [
            (28.0, 4.0, 14.0), (29.0, 4.0, 15.0),
            (2.0, 12.0, 12.0), (100.0, 4.0, 20.0), (0.0, 0.5, 10.0),
        ];
        for (closed, yrs, required) in cases {
            let (per_year, minimum) = optimizer_trade_requirement(closed, yrs);
            assert_eq!(minimum, required);
            // The one-less row dominates all rank stats but must never enter
            // the eligible pool. Exactly the required count must qualify.
            let rows = vec![
                vec![required - 1.0, 9.0, 9.0, 9.0, 9.0, 9.0],
                vec![required, 1.0, 1.0, 1.0, 1.0, 1.0],
            ];
            let (json, pool) = conclude_rank(&rows, 0, &[1, 2, 3, 4, 5], minimum, per_year, &[]);
            assert_eq!(pool, vec![1], "{json}");
            assert!(json.contains("\"eligible\":1"), "{json}");
        }
    }

    #[test]
    fn lower_annual_clamp_and_fractional_year_ceiling_are_preserved() {
        assert_eq!(optimizer_trade_requirement(22.0, 12.0), (1.0, 12.0));
        assert_eq!(optimizer_trade_requirement(24.0, 12.0), (1.0, 12.0));
        assert_eq!(optimizer_trade_requirement(26.0, 12.0).1, 13.0);
        assert_eq!(optimizer_trade_requirement(0.0, 12.25), (1.0, 13.0));
    }

    #[test]
    fn upper_annual_clamp_and_fractional_year_ceiling_are_preserved() {
        assert_eq!(optimizer_trade_requirement(38.0, 4.0).1, 19.0);
        assert_eq!(optimizer_trade_requirement(40.0, 4.0), (5.0, 20.0));
        assert_eq!(optimizer_trade_requirement(42.0, 4.0), (5.0, 20.0));
        assert_eq!(optimizer_trade_requirement(100.0, 4.25), (5.0, 22.0));
    }

    #[test]
    fn global_ten_closed_trade_floor_still_applies() {
        for (closed, yrs) in [(0.0, 0.5), (2.0, 2.0), (100.0, 1.5), (100.0, 2.0)] {
            assert_eq!(optimizer_trade_requirement(closed, yrs).1, 10.0);
        }
        assert_eq!(optimizer_trade_requirement(100.0, 2.25).1, 12.0);
    }

    fn calendar_years(from: &str, to: &str) -> f64 {
        // Synthetic prices, only two observations: years must use real elapsed
        // calendar dates, never a row-count/trading-days approximation.
        let rows = [from, to].map(|date| Row {
            ticker: "RANK_TEST".into(), date: date.into(), open: 100.0,
            high: 101.0, low: 99.0, close: 100.0, volume: None,
        });
        let ctx = Ctx::new(&rows, &rows, &[]);
        years(&ctx, 0, 1)
    }

    #[test]
    fn calendar_years_and_exact_four_year_clamp_boundary_stay_explicit() {
        let before = calendar_years("2000-01-01", "2003-12-31");
        let exact = calendar_years("2000-01-01", "2004-01-01");
        let after = calendar_years("2000-01-01", "2004-01-02");
        assert_eq!(day_number("2004-01-01") - day_number("2000-01-01"), 1461);
        assert_eq!(exact, 4.0);
        assert!(before < 4.0 && after > 4.0);
        assert_eq!(optimizer_trade_requirement(100.0, before).1, 20.0);
        assert_eq!(optimizer_trade_requirement(100.0, exact).1, 20.0);
        // This increase is genuine elapsed-time clamp behavior, not the
        // artificial division/multiplication +1 that the helper removes.
        assert_eq!(optimizer_trade_requirement(100.0, after).1, 21.0);
        let decade = calendar_years("2001-01-01", "2010-12-31");
        assert_eq!(optimizer_trade_requirement(58.0, decade).1, 29.0);
        assert_eq!(optimizer_trade_requirement(59.0, decade).1, 30.0);
    }
}

#[cfg(test)]
mod connors_final_tests {
    use super::*;
    #[test]
    fn nhnl_longest_span_requires_nine_clean_days_after_gap() {
        let r:Vec<Row>=(0..900).map(|i|Row{ticker:"SPX".into(),date:format!("{:04}-{:02}-{:02}",2000+i/250,i%250/21+1,i%21+1),open:100.,high:110.,low:99.,close:100.,volume:Some(1e6)}).collect();
        let mut ctx=Ctx::new(&r,&r,&[]);
        let mut highs=vec![9.;900]; highs[100]=f64::NAN; highs[700]=f64::NAN;
        ctx.extra.insert("NYSE_NEW_HIGHS".into(),highs); ctx.extra.insert("NYSE_NEW_LOWS".into(),vec![1.;900]);
        let d=books::apta::catalogue().into_iter().find(|d|d.id=="apta_nhnl").unwrap(); let p=Params::new();
        let refuse=|f:usize,t:usize|readiness::check(&ctx,&d,f,t,&p);
        let (s,e,_)=longest_span(&ctx,&d,0,899,&p,&r[0].date,&refuse).unwrap();
        assert_eq!((s,e),(110,699)); // gap at 100, nine complete observations 101..109
        assert_eq!(books::apta::run("apta_nhnl",&ctx,s,e,&p).unwrap()[0].legs[0].i,s);
    }
    /// Longest gap-free span: NYSE-breadth style gaps inside the window move both ends to the longest stretch.
    #[test]
    fn longest_span_picks_the_longest_stretch_between_series_gaps() {
        let r:Vec<Row>=(0..900).map(|i|Row{ticker:"SPY".into(),date:format!("{:04}-{:02}-{:02}",2000+i/250,i%250/21+1,i%21+1),open:100.,high:110.,low:99.,close:100.+(i%7) as f64,volume:Some(1e6)}).collect();
        let mut ctx=Ctx::new(&r,&r,&[]);
        let mut trin=vec![1.0;r.len()];trin[100]=f64::NAN;trin[700]=f64::NAN;
        ctx.extra.insert("TRIN".into(),trin);
        let mut d=connors::catalogue().into_iter().find(|d|d.id=="trin4").unwrap();
        d.id="trin4_gap_sensitive_probe"; // trin4 itself is gap-tolerant (GAP_FIXED_WINDOW); the probe keeps the series-gap refusal under test
        let p=Params::new();
        let refuse=|f:usize,t:usize|readiness::check(&ctx,&d,f,t,&p);
        assert!(refuse(0,899).is_some(),"a gap inside the window refuses it");
        let (s,e,auto)=longest_span(&ctx,&d,0,899,&p,&r[0].date,&refuse).expect("a long gap-free stretch exists");
        assert_eq!((s,e),(101,699));
        assert!(auto.start.unwrap().contains("longest stretch") && auto.end.unwrap().contains(&r[700].date));
        // no gaps -> nothing to do; a stretch shorter than the floor -> refused
        assert!(longest_span(&ctx,&d,101,699,&p,&r[101].date,&refuse).is_none());
        let mut ctx2=Ctx::new(&r,&r,&[]);let mut t2=vec![1.0;r.len()];for g in (50..900).step_by(100){t2[g]=f64::NAN;}ctx2.extra.insert("TRIN".into(),t2);
        let refuse2=|f:usize,t:usize|readiness::check(&ctx2,&d,f,t,&p);
        assert!(longest_span(&ctx2,&d,0,899,&p,&r[0].date,&refuse2).is_none(),"99-day stretches are below the floor");
    }
}

#[cfg(test)]
mod perf1_parallel_tests {
    use super::*;
    #[test]
    fn ordered_parallel_map_keeps_index_order_with_uneven_work() {
        for workers in [1, 2, 3, 8, 64] {
            let got = ordered_parallel_map(257, workers, |k| { std::thread::sleep(std::time::Duration::from_micros(((k * 7919) % 13) as u64 * 150)); (k, k * k) });
            assert_eq!(got, (0..257).map(|k| (k, k * k)).collect::<Vec<_>>(), "workers={workers}");
        }
        // the first item is by far the slowest: every later index finishes first, the order is still the index order
        let got = ordered_parallel_map(16, 4, |k| { if k == 0 { std::thread::sleep(std::time::Duration::from_millis(60)); } format!("row{k}") });
        assert_eq!(got, (0..16).map(|k| format!("row{k}")).collect::<Vec<_>>());
        assert!(ordered_parallel_map(0, 8, |k| k).is_empty());
        assert_eq!(ordered_parallel_map(1, 8, |k| k + 1), vec![1]);
    }
}

#[cfg(test)]
mod discount_moves_tests {
    #[test]
    fn direction_carries_from_the_last_change() {
        let k = |n: &str| ("*".to_string(), n.to_string());
        let mut m = std::collections::BTreeMap::new();
        m.insert(k("BOU_DISCOUNT"), [("1980-01-01", 10.0), ("1981-01-01", 11.0), ("1982-01-01", 11.0), ("1983-01-01", 9.0)].iter().map(|(d, v)| (d.to_string(), *v)).collect());
        super::discount_moves(&mut m);
        assert_eq!(m[&k("BOU_DISCOUNT_MOVE")].values().copied().collect::<Vec<_>>(), vec![1.0, 1.0, -1.0]);
    }
}
