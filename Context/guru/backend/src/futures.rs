//! Norgate continuous futures (R4 #293, lane F1, 13 Nov 2026).
//!
//! Data: the user's share DATABASE/GLOBAL DATABASE/norgate data 8SEP2020/Continuous Futures, mirrored read-only
//! (SOURCES.csv norgate-continuous-futures-20200908, 222/222 sha256); the engine reads the copy `futures/norgate-20200908`
//! next to its price file (us_data.csv), one `&SYM.csv` (unadjusted, spliced at the roll) and one `&SYM_CCB.csv`
//! (back-adjusted) per market. Only the markets in `MARKETS` are loaded, and only by the US engine.
//!
//! #293 (2): a futures context's bars are the BACK-ADJUSTED series (signals, indicators and point P&L: point differences
//! survive Norgate's additive roll adjustment); the unadjusted series is attached as RAW.Open/High/Low/Close for rules that
//! compare absolute price levels. Days without an unadjusted bar (6J _CCB 1976-08..1979-04) are not loaded.
//! Returns: each trade is priced in the contract held at entry (back-adjusted price + that day's roll offset, i.e. the
//! unadjusted price), so its % = point P&L / unadjusted entry price (= the raw close on the entry date for close entries).
//! Labelled on every card: "Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor" (#293 (5)).
use crate::{connors::{Ctx, Trade}, Row};
use std::collections::BTreeMap;

/// One continuous-futures market. `usd` = (first date in force, US$ per 1.00 of the quoted price), oldest first.
/// `tick` = the minimum price move in the quote (TradeStation "points" in entry/stop offsets are ticks, #57).
pub struct Market { pub sym: &'static str, pub name: &'static str, pub tick: f64, pub usd: &'static [(&'static str, f64)], pub source: &'static str }

/// Contract multipliers (#293 (3)): exchange contract specifications (reference data, not market data). Norgate quotes
/// currencies in US$ per unit (yen per 100 yen), metals/energy in the exchange's quote unit, T-bonds in points of par.
pub const MARKETS: &[Market] = &[
    Market { sym: "&6J", name: "Japanese Yen", tick: 0.0001, usd: &[("1972-05-16", 125_000.)],
        source: "CME Japanese yen futures: 12,500,000 yen per contract; Norgate quotes US$ per 100 yen, so 1.00 = US$125,000 (0.0001 = US$12.50, the tick of the book era)" },
    Market { sym: "&6A", name: "Australian Dollar", tick: 0.0001, usd: &[("1987-01-13", 100_000.)],
        source: "CME Australian dollar futures: 100,000 Australian dollars per contract (1.00 = US$100,000; 0.0001 = US$10)" },
    Market { sym: "&6B", name: "British Pound", tick: 0.0002, usd: &[("1975-01-02", 62_500.)],
        source: "CME British pound futures: 62,500 pounds per contract (1.00 = US$62,500; 0.0002 = US$12.50, the tick of the book era); no earlier contract size was found, so 62,500 applies to the whole series (labelled)" },
    Market { sym: "&6C", name: "Canadian Dollar", tick: 0.0001, usd: &[("1972-05-16", 100_000.)],
        source: "CME Canadian dollar futures: 100,000 Canadian dollars per contract (1.00 = US$100,000; 0.0001 = US$10, the tick of the earlier era; the later 0.00005 half-tick is not used); no earlier contract size was found, so 100,000 applies to the whole series (labelled). Added for fxloop_loophole (I2, R4 #401); quoted in US$ per Canadian dollar" },
    Market { sym: "&GC", name: "Gold", tick: 0.1, usd: &[("1974-12-31", 100.)],
        source: "COMEX gold futures: 100 troy ounces per contract, quoted in US$ per ounce (US$1.00 = US$100; 0.10 = US$10)" },
    Market { sym: "&SP", name: "S&P 500", tick: 0.05, usd: &[("1982-04-21", 500.), ("1997-11-03", 250.)],
        source: "CME S&P 500 futures: US$500 x the index to 1997-11-02, US$250 x the index from 1997-11-03 (R4 #293 (3)); tick 0.05 of the book era" },
    Market { sym: "&6S", name: "Swiss Franc", tick: 0.0001, usd: &[("1972-05-16", 125_000.)],
        source: "CME Swiss franc futures: 125,000 francs per contract (1.00 = US$125,000; 0.0001 = US$12.50)" },
    Market { sym: "&CL", name: "Crude Oil", tick: 0.01, usd: &[("1983-03-30", 1_000.)],
        source: "NYMEX light sweet crude oil futures: 1,000 barrels per contract (US$1.00 = US$1,000; 0.01 = US$10)" },
    Market { sym: "&ZB", name: "US T-Bond", tick: 1. / 32., usd: &[("1977-08-22", 1_000.)],
        source: "CBOT U.S. Treasury bond futures: US$100,000 face value, quoted in points of par (1 point = US$1,000; 1/32 = US$31.25)" },
    // lane F3 (R4 #294 (1)): Harris's COMEX silver patterns
    Market { sym: "&SI", name: "Silver", tick: 0.5, usd: &[("1978-04-27", 50.)],
        source: "COMEX silver futures: 5,000 troy ounces per contract; Norgate quotes US cents per ounce, so 1.00 (one cent) = US$50; tick 0.5 cent = US$25 per the current CME contract specification (not used by the Harris patterns)" },
    // lane F1B (R4 #293 (3)): the rest of Chande's Table 5.1 / 5.15 markets (Beyond Technical Analysis ch.5)
    Market { sym: "&KC", name: "Coffee", tick: 0.05, usd: &[("1978-12-14", 375.)],
        source: "ICE (CSCE) Coffee \"C\" futures: 37,500 lb per contract, quoted in US cents per lb (1.00 cent = US$375; tick 0.05 cent = US$18.75)" },
    Market { sym: "&CT", name: "Cotton", tick: 0.01, usd: &[("1978-09-19", 500.)],
        source: "ICE (NYCE) Cotton No. 2 futures: 50,000 lb per contract, quoted in US cents per lb (1.00 cent = US$500; tick 0.01 cent = US$5)" },
    Market { sym: "&GE", name: "Eurodollar", tick: 0.01, usd: &[("1982-02-01", 2_500.)],
        source: "CME three-month Eurodollar futures: US$1,000,000 face value, quoted as an IMM index (100 - rate); 1.00 = US$2,500 (0.01 = one basis point = US$25)" },
    Market { sym: "&ZW", name: "Wheat", tick: 0.25, usd: &[("1978-01-05", 50.)],
        source: "CBOT soft red winter wheat futures: 5,000 bushels per contract, quoted in US cents per bushel (1.00 cent = US$50; tick 1/4 cent = US$12.50)" },
    Market { sym: "&HO", name: "Heating Oil", tick: 0.0001, usd: &[("1978-11-15", 42_000.)],
        source: "NYMEX No. 2 heating oil (now NY Harbor ULSD) futures: 42,000 US gallons per contract, quoted in US$ per gallon (1.00 = US$42,000; tick 0.0001 = US$4.20)" },
    Market { sym: "&HG", name: "Copper", tick: 0.05, usd: &[("1978-04-27", 250.)],
        source: "COMEX high grade copper futures: 25,000 lb per contract, quoted in US cents per lb (1.00 cent = US$250; tick 0.05 cent = US$12.50)" },
    Market { sym: "&ZS", name: "Soybeans", tick: 0.25, usd: &[("1977-11-21", 50.)],
        source: "CBOT soybean futures: 5,000 bushels per contract, quoted in US cents per bushel (1.00 cent = US$50; tick 1/4 cent = US$12.50)" },
    // lane P1 (vvbats_spread, Van Vliet BATS ch.46): the E-mini legs of the ES/NQ ratio spread
    Market { sym: "&ES", name: "E-mini S&P 500", tick: 0.25, usd: &[("1997-09-09", 50.)],
        source: "CME E-mini S&P 500 futures: US$50 x the S&P 500 index since launch (9 Sep 1997); tick 0.25 index point = US$12.50" },
    Market { sym: "&NQ", name: "E-mini Nasdaq-100", tick: 0.25, usd: &[("1999-06-21", 20.)],
        source: "CME E-mini Nasdaq-100 futures: US$20 x the Nasdaq-100 index since launch (21 Jun 1999); tick 0.25 index point = US$5" },
    // lane PB (Pee TDI, S&C V19:10 Figure 2 basket): contract sizes from the exchange specifications (reference data); the TDI
    // reads closes and fills at the open, so these multipliers only label the contract
    Market { sym: "&ZO", name: "Oats", tick: 0.25, usd: &[("1978-04-26", 50.)],
        source: "CBOT oats futures: 5,000 bushels per contract, quoted in US cents per bushel (1.00 = US$50; 0.25 = US$12.50)" },
    Market { sym: "&OJ", name: "Orange Juice", tick: 0.05, usd: &[("1978-08-08", 150.)],
        source: "ICE frozen concentrated orange juice futures: 15,000 lb per contract, quoted in US cents per lb (1.00 = US$150; 0.05 = US$7.50)" },
    // lane PA1 (Downs, S&C V.17:1 soybean gaps and equilateral quads)
    Market { sym: "&DX", name: "US Dollar Index", tick: 0.01, usd: &[("1985-11-20", 500.), ("1996-08-01", f64::NAN)],
        source: "FINEX/ICE US Dollar Index futures: Downs's printed P&L (V.17:1 Figure 15: +0.50 index points on 5 contracts = $875 after $375 costs) implies US$500 per index point in 1987-96 (R4 #323 (2)); the later US$1,000 contract's start date is not established, so from 1996-08-01 (after the article's last printed month) no multiplier is given and US$ amounts are refused (R4 #324 M1); tick 0.01 of the book era" },
    // lane PF (Abel, S&C V21:10 Figure 3 portfolio): contract sizes from the exchange specifications (reference data); the Abel
    // system's stops are standard-deviation distances, so these multipliers only label the contract
    // lane PF (Gibbs SPI day-of-week / breakout bond filters): SFE / ASX bond futures, quoted 100 - yield (A$; only their closes are read)
    Market { sym: "&YYT", name: "ASX 3 Year Treasury Bond", tick: 0.01, usd: &[("1988-05-17", f64::NAN)],
        source: "SFE/ASX 3-year Treasury bond futures, quoted 100 - yield; read only as a filter (closes), no US$ value is used" },
    Market { sym: "&YXT", name: "ASX 10 Year Treasury Bond", tick: 0.005, usd: &[("1984-12-05", f64::NAN)],
        source: "SFE/ASX 10-year Treasury bond futures, quoted 100 - yield; read only as a filter (closes), no US$ value is used" },
    // lane PF (Gibbs SPI systems, Guppy newsletters): the SPI contract (A$ per point; % returns do not depend on the currency)
    Market { sym: "&YAP", name: "ASX SPI 200", tick: 1., usd: &[("1983-02-16", 25.)],
        source: "SFE/ASX SPI 200 index futures, quoted in A$ (NOT US$: futures::NON_USD, so usd_per_point refuses it): the article's own A$25 per point ($1,500 = 60 points); the historic contract size (the 1983 All Ordinaries SPI may have been larger) is not checked (review PF2 M21); the 1983-2000 All Ordinaries SPI is spliced in by Norgate" },
    // lane PG (13 Nov 2026): Balsara's live cattle test (books::scnbps)
    Market { sym: "&LE", name: "Live Cattle", tick: 0.025, usd: &[("1978-10-23", 400.)],
        source: "CME live cattle futures: 40,000 pounds per contract, quoted in US cents per pound (1.00 = US$400; 0.025 = US$10, the tick of the book era)" },
    Market { sym: "&NG", name: "Natural Gas", tick: 0.001, usd: &[("1990-04-03", 10_000.)],
        source: "NYMEX Henry Hub natural gas futures: 10,000 MMBtu per contract, quoted in US$ per MMBtu (1.00 = US$10,000; 0.001 = US$10)" },
    Market { sym: "&RB", name: "RBOB Gasoline", tick: 0.0001, usd: &[("2005-10-03", 42_000.)],
        source: "NYMEX RBOB gasoline futures (the contract the book calls RB): 42,000 US gallons per contract, quoted in US$ per gallon (1.00 = US$42,000; 0.0001 = US$4.20); Norgate carries the RBOB series from 2005-10-03 (lane R1-1116)" },
    Market { sym: "&ZC", name: "Corn", tick: 0.25, usd: &[("1978-01-04", 50.)],
        source: "CBOT corn futures: 5,000 bushels per contract, quoted in US cents per bushel (1.00 = US$50; 0.25 = US$12.50)" },
    Market { sym: "&CC", name: "Cocoa", tick: 1., usd: &[("1979-12-19", 10.)],
        source: "ICE cocoa futures: 10 metric tonnes per contract, quoted in US$ per tonne (1.00 = US$10)" },
    Market { sym: "&SB", name: "Sugar No. 11", tick: 0.01, usd: &[("1978-10-17", 1_120.)],
        source: "ICE Sugar No. 11 futures: 112,000 lb per contract, quoted in US cents per lb (1.00 = US$1,120; 0.01 = US$11.20)" },
    Market { sym: "&ZN", name: "10-Year T-Note", tick: 1. / 64., usd: &[("1982-05-03", 1_000.)],
        source: "CBOT 10-year U.S. Treasury note futures: US$100,000 face value, quoted in points of par (1 point = US$1,000; 1/64 = US$15.625)" },
    // lane PH (Fischer double tops / bottoms, R4 #293 (4)): quoted in index points, EUR 10 per point (NOT US$: NON_USD)
    Market { sym: "&FESX", name: "EURO STOXX 50", tick: 1., usd: &[("1999-03-26", 10.)],
        source: "Eurex EURO STOXX 50 index futures: EUR 10 per index point, tick 1 point (EUR 10); the usd row is in EUR, so futures::NON_USD refuses any US$ conversion (the card's rules are in index points)" },
    // lane PH (WaveRider, the manual's 21-commodity portfolio)
    Market { sym: "&HE", name: "Lean Hogs", tick: 0.025, usd: &[("1978-11-14", 400.)],
        source: "CME lean hog futures: 40,000 lb per contract, quoted in US cents per lb (1.00 = US$400; 0.025 = US$10). Norgate quotes the whole series at the lean-hog price level (88.85 cents on 1990-06-01, when live hogs traded near 60), so the lean-hog contract size is applied throughout (the live-hog contract of the 1970s-90s is not held as quoted)" },
    Market { sym: "&ZM", name: "Soybean Meal", tick: 0.1, usd: &[("1978-01-25", 100.)],
        source: "CBOT soybean meal futures: 100 short tons per contract, quoted in US$ per short ton (1.00 = US$100; 0.10 = US$10)" },
    // lane D2 (16 Nov 2026, R4 #340): Euro FX, the hcta Euro seasonals (Norgate &6E starts with the euro in 1999)
    Market { sym: "&6E", name: "Euro FX", tick: 0.0001, usd: &[("1998-01-01", 125_000.)],
        source: "CME Euro FX futures: 125,000 euros per contract (1.00 = US$125,000; 0.0001 = US$12.50)" },
    // lane D3 (16 Nov 2026, R4 #340): Nikkei 225 USD futures (stad9_djnikkei Data1) and the foreign index futures that stad9_iic reads as Data2-Data7
    Market { sym: "&NKD", name: "Nikkei 225 (USD)", tick: 5., usd: &[("1990-09-25", 5.)],
        source: "CME Nikkei 225 futures (US$ denominated): US$5 x the Nikkei 225 index, tick 5 index points (US$25)" },
    Market { sym: "&SXF", name: "S&P/TSX 60", tick: 0.05, usd: &[("1999-09-07", f64::NAN)],
        source: "Montreal Exchange S&P/TSX 60 index futures, quoted in C$ index points; read only as Data2 closes by stad9_iic, no US$ value is used (futures::NON_USD)" },
    Market { sym: "&FCE", name: "CAC 40", tick: 0.5, usd: &[("1988-08-18", f64::NAN)],
        source: "Euronext Paris CAC 40 index futures, quoted in index points (EUR); read only as Data2 closes by stad9_iic, no US$ value is used (futures::NON_USD)" },
    Market { sym: "&FDAX", name: "DAX", tick: 0.5, usd: &[("1999-01-04", f64::NAN)],
        source: "Eurex DAX index futures, quoted in index points (EUR); read only as Data2 closes by stad9_iic, no US$ value is used (futures::NON_USD)" },
    Market { sym: "&LFT", name: "FTSE 100", tick: 0.5, usd: &[("1994-10-11", f64::NAN)],
        source: "ICE Futures Europe FTSE 100 index futures, quoted in index points (GBP); read only as Data2 closes by stad9_iic, no US$ value is used (futures::NON_USD)" },
];

pub fn ticker(m: &Market) -> String { format!("{} (Norgate {})", m.name, m.sym) }
/// The market of a futures context ticker ("US T-Bond (Norgate &ZB)").
pub fn of_ticker(t: &str) -> Option<&'static Market> {
    let sym = t.strip_suffix(')')?.rsplit_once(" (Norgate ")?.1;
    MARKETS.iter().find(|m| m.sym == sym)
}
pub fn is_futures(t: &str) -> bool { of_ticker(t).is_some() }
pub fn ctx_market(x: &Ctx) -> Option<&'static Market> { x.r.first().and_then(|r| of_ticker(&r.ticker)) }
/// US$ per 1.00 of the quote on `date` (the multiplier in force on the trade date, #293 (3)).
/// Contracts whose `usd` row is NOT in US$ (review PF2 ca66231c M20): no US$ conversion is made for them.
pub const NON_USD: &[&str] = &["&YAP", "&FESX", "&SXF", "&FCE", "&FDAX", "&LFT"];
/// A NaN entry ends a known period: from that date the multiplier is unknown (None), so US$ rules fail closed (R4 #324 M1).
pub fn usd_per_point(m: &Market, date: &str) -> Option<f64> {
    if NON_USD.contains(&m.sym) { return None; }
    m.usd.iter().rev().find(|(d, _)| *d <= date).map(|(_, v)| *v).filter(|v| v.is_finite())
}
/// A fixed US$ amount per contract in quote points on bar `i` of a futures context (None elsewhere).
pub fn usd_points(x: &Ctx, i: usize, usd: f64) -> Option<f64> { usd_per_point(ctx_market(x)?, &x.r[i].date).map(|v| usd / v) }

/// Loads the back-adjusted bars of every market in MARKETS from `dir` into `data` (key = ticker()) and returns the
/// unadjusted series as extra_data entries (ticker, RAW.Open/High/Low/Close). A missing folder loads nothing.
pub fn load(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) -> BTreeMap<(String, String), BTreeMap<String, f64>> {
    let mut extra = BTreeMap::new();
    for m in MARKETS {
        let (Some(adj), Some(raw)) = (read(&dir.join(format!("{}_CCB.csv", m.sym))), read(&dir.join(format!("{}.csv", m.sym)))) else {
            eprintln!("warning: futures {} not loaded from {}", m.sym, dir.display()); continue };
        let t = ticker(m);
        let raw: BTreeMap<String, Row> = raw.into_iter().map(|r| (r.date.clone(), r)).collect();
        let rows: Vec<Row> = adj.into_iter().filter(|r| raw.contains_key(&r.date)).map(|r| Row { ticker: t.clone(), ..r }).collect();
        // lead review of F3: a file that parsed to no common bars is not served (an empty context would break /api/tickers)
        if rows.is_empty() { eprintln!("warning: futures {} not loaded: 0 bars in both {}_CCB.csv and {}.csv", m.sym, m.sym, m.sym); continue; }
        for (k, f) in [("Open", 0), ("High", 1), ("Low", 2), ("Close", 3)] {
            extra.insert((t.clone(), format!("RAW.{k}")), rows.iter().map(|r| { let x = &raw[&r.date]; (r.date.clone(), [x.open, x.high, x.low, x.close][f]) }).collect());
        }
        println!("futures {t}: {} bars {} -> {}", rows.len(), rows.first().map_or("", |r| &r.date), rows.last().map_or("", |r| &r.date));
        data.insert(t, rows);
    }
    extra
}
fn read(path: &std::path::Path) -> Option<Vec<Row>> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut lines = text.lines();
    let head = crate::parse_csv_fields(lines.next()?);
    let col = |n: &str| head.iter().position(|h| h == n);
    let (di, oi, hi, li, ci, vi) = (col("Date")?, col("Open")?, col("High")?, col("Low")?, col("Close")?, col("Volume"));
    let mut out: Vec<Row> = lines.filter(|l| !l.trim().is_empty()).filter_map(|l| {
        let f = crate::parse_csv_fields(l);
        let num = |i: usize| f.get(i).and_then(|v| crate::parse_csv_number(v).ok()).filter(|v| v.is_finite());
        Some(Row { ticker: String::new(), date: crate::normalize_date(f.get(di)?).or_else(|| compact_date(f.get(di)?))?, open: num(oi)?, high: num(hi)?, low: num(li)?, close: num(ci)?, volume: vi.and_then(num).filter(|v| *v > 0.) })
    }).collect();
    out.sort_by(|a, b| a.date.cmp(&b.date));
    out.dedup_by(|a, b| a.date == b.date);
    Some(out)
}

/// Lane F3 (R4 #294 (2)): Norgate US indices and Nasdaq breadth, copied read-only to futures/norgate-us-indices-20200908 next to
/// us_data.csv (SOURCES.csv norgate-us-indices-20200908-f3). (file, series): each file's close becomes a series every US context
/// reads by date (NaN where the file has no bar). Other lanes add their US Indices files here.
pub const INDEX_SERIES: &[(&str, &str)] = &[("$COMP", "NASDAQ_COMP"), ("$NYA", "NYSE_COMP"), ("#NASHI", "NASDAQ_NEW_HIGHS"), ("#NASLO", "NASDAQ_NEW_LOWS"),
    // lane PB: NYSE 52-week new highs / lows 1932-2020 (SOURCES norgate-us-indices-20200908-pb)
    ("#NYSEHI", "NYSE_NEW_HIGHS"), ("#NYSELO", "NYSE_NEW_LOWS"), ("$DJU", "DJ_UTILITY"),
    // lane PF: the DJIA close for Meyers' DJstr/DJCstr (SOURCES norgate-us-indices-20200908-pf)
    ("$DJI", "DJ_INDUSTRIAL"),
    // lane H3b: the Dow Jones Transportation Average close for Aronson Table 8.2 input 4 (SOURCES norgate-us-indices-20200908-h3b)
    ("$DJT", "DJ_TRANSPORT")];
/// Lane PG (14 Nov 2026): daily HIGHS of the three Dow averages for stad7_dow (STAD Vol 7 Dow Theory: Data2-4 new highs).
/// $DJT mirrored by lane PG (SOURCES norgate-us-indices-20200908-pg); $DJI (PF) and $DJU (PB) were already mirrored.
pub const INDEX_HIGHS: &[(&str, &str)] = &[("$DJI", "DJ_IND_HIGH"), ("$DJT", "DJ_TRANS_HIGH"), ("$DJU", "DJ_UTIL_HIGH")];
pub fn load_index_highs(dir: &std::path::Path) -> BTreeMap<(String, String), BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for (file, name) in INDEX_HIGHS {
        let Ok(text) = std::fs::read_to_string(dir.join(format!("{file}.csv"))) else { eprintln!("warning: index {file} highs not loaded from {}", dir.display()); continue };
        let mut lines = text.lines();
        let head = crate::parse_csv_fields(lines.next().unwrap_or(""));
        let (Some(di), Some(hi)) = (head.iter().position(|h| h == "Date"), head.iter().position(|h| h == "High")) else { continue };
        let m: BTreeMap<String, f64> = lines.filter_map(|l| {
            let f = crate::parse_csv_fields(l);
            let d = f.get(di)?;
            let date = (d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]))?;
            Some((date, crate::parse_csv_number(f.get(hi)?).ok().filter(|v| v.is_finite())?))
        }).collect();
        println!("index {file} highs -> {name}: {} days", m.len());
        out.insert(("*".to_string(), name.to_string()), m);
    }
    out
}
pub fn load_indices(dir: &std::path::Path) -> BTreeMap<(String, String), BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for (file, name) in INDEX_SERIES {
        let Ok(text) = std::fs::read_to_string(dir.join(format!("{file}.csv"))) else { eprintln!("warning: index {file} not loaded from {}", dir.display()); continue };
        let mut lines = text.lines();
        let head = crate::parse_csv_fields(lines.next().unwrap_or(""));
        let (Some(di), Some(ci)) = (head.iter().position(|h| h == "Date"), head.iter().position(|h| h == "Close")) else { continue };
        let m: BTreeMap<String, f64> = lines.filter_map(|l| {
            let f = crate::parse_csv_fields(l);
            let d = f.get(di)?; // Norgate compact yyyymmdd
            let date = (d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]))?;
            Some((date, crate::parse_csv_number(f.get(ci)?).ok().filter(|v| v.is_finite())?))
        }).collect();
        println!("index {file} -> {name}: {} days", m.len());
        out.insert(("*".to_string(), name.to_string()), m);
    }
    out
}

/// Lane PF (Meyers, S&C V15:11): the CBOT T-bond continuous future, back-adjusted close (Norgate &ZB_CCB in futures/norgate-20200908,
/// SOURCES norgate-continuous-futures-20200908; R4 #293 (2): indicators on the back-adjusted series) as a series every US context reads
/// by date. A missing file loads nothing.
pub const TBOND_SERIES: &str = "TBOND_CCB";
pub fn load_tbond(dir: &std::path::Path) -> Option<BTreeMap<String, f64>> {
    let rows = read(&dir.join("&ZB_CCB.csv")).filter(|r| !r.is_empty());
    if rows.is_none() { eprintln!("warning: {TBOND_SERIES} not loaded from {}", dir.display()); }
    Some(rows?.into_iter().map(|r| (r.date, r.close)).collect())
}

/// R4 #331 (audit authors/rev/ZB-OPEN.md, lane PF): the shared label for Norgate &ZB cards that read or fill at the open.
/// Text only: appended to the card notes (main.rs catalogue); no calculation reads it. Lanes adding &ZB open-readers (e.g. F1D)
/// add a row to ZB_OPEN_CARDS.
pub const ZB_OPEN_NOTE: &str = "On Norgate &ZB, from 1999-12 to 2000-10 the open sits at the previous close (median gap at most 1 tick, a third of days exactly equal), so open fills and open-based levels in those 11 months are not true opening prices (R4 #331; the whole history is kept, as for the NIFTY opens).";
/// (card id, trades affected in 1999-12..2000-10 = open fills, or trades held through a stop/target check or pattern that reads
/// the open, per ZB-OPEN.md; extra sentence when the card's SIGNAL reads the open).
pub const ZB_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("cwin_window_two_rule_exit_test", 4, " 4 of its &ZB trades are entered and held in those months; its fills are at stops and closes."), // Q455
    ("pbwts_dow_oc", 43, " It trades the open every Monday-Friday it is set for; 43 of its &ZB trades fall in those months and enter at the open."), // Q455
    ("rgc_ga1723", 8, " It buys at the open: 8 of its &ZB entries fall in those months (9 trades are held through them)."), // Q455
    // Q428 (K1, 27 Nov 2026): counts measured on the Norgate &ZB runs (fills at the raw open in 1999-12..2000-10; trades held through those months in the sentence)
    ("mrina_xstoch14", 4, " Its orders fill at the next open; 4 of its 4 trades held through those months fill at an open."), ("hwdti_ma_sar", 0, " 7 of its trades are held through those months; its fills are at closes."), ("krftj_pro", 4, " 46 of its trades are held through those months; its stop fills read the open."), ("scpanag_2close", 0, " 5 of its trades are held through those months; its fills are at week closes."),
    ("mhs_ua830406_1", 0, ""), ("mhs_ua830407_1", 2, ""), ("mhs_ua830826_1", 4, ""), ("mhs_ua830131_1", 3, ""), ("mhs_ua830304_1", 2, ""),
    ("mhs_ua830125_1", 0, ""),
    ("mhs_us800310_1", 3, " This pattern itself reads the open (O(0)-O(2)): 3 of its signals in those months are read from these opens."),
    ("mhs_us801701_1", 3, ""), ("mhs_us810220_1", 2, ""), ("mhs_us800111_1", 3, ""),
    ("mhs_hd_rt_long", 0, " This pattern itself reads the open (O(0)); none of its signals falls in those months."),
    ("mhs_sp830128_2", 0, ""), ("mhs_sp830107_2", 0, ""), ("mhs_sp830825_2", 3, ""), ("mhs_sp830405_2", 5, ""),
    ("jkbwts_ez_bonder", 11, ""), ("konwv_bond", 5, ""), ("mhptdi_tdi", 5, ""),
    ("scpee_tcf_zb", 4, ""), ("scpee_tii_zb", 4, ""), // lane PA1 (enabled at integration int-1114a)
    ("jcurt_jk20_usb", 18, " Its time exits fill at the next open and its stop entries at the open when gapped; 18 of its fills are at the open's price in those months."), // lane PH
    ("ltwr_waverider", 6, " They are held through those months (a stop that the open gaps through fills at the open); none of their fills is at an open there."), // lane PH
    ("lebfut_phoenix", 2, ""), ("lebfut_serendipity", 12, " Its entry stops are set from the day's open (open + 22/32, open - 16/32) and its profit exits fill at the next open."), ("lebfut_sidewinder", 6, ""), // lane I2 (R4 #392); counts = trades with an entry or exit in those months
    ("fot08_pretrend", 56, " Its stop entries fill at the open on a gap; 56 of its &ZB trades are entered in those months (57 touch them)."), // Q461 K3
    ("lebfut_bigdipper", 5, " Its entry stop is set from the next open (reads the open); 5 of its trades are entered or held in those months (R4 #331, K3 Q439)."), // REV-1128a
    ("lwicw_bond_month_day1", 11, ""), ("lwicw_bond_month_day1_gold", 7, ""), // lane F1D m6 (R4 #331), added at integration int-1114i2
];
/// Lane PF (F1C item 4): the same 1999-12..2000-10 open episode on Norgate &ZN (10-year T-note), measured the ZB-OPEN.md way
/// (median |open - previous close| 0.5-1.5 ticks of 1/32 and 10-48% zero gaps in those months, vs 3-4.5 ticks and 0-10% in 1995-99).
pub const ZN_OPEN_NOTE: &str = "On Norgate &ZN, from 1999-12 to 2000-10 the open sits at or near the previous close (median gap 0.5-1.5 ticks, 10-48% of days exactly equal), as on &ZB (R4 #331), so open fills in those 11 months are not true opening prices (the whole history is kept).";
pub const ZN_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ftm_rg_feedback", 0, " 3 of its trades are held through those months; none of its stop fills is at an open there."),
    ("ftm_rg_intermarket", 23, " All 23 lie inside the article's test period (1988-2002); the signals read closes only."),
    // review PF2 b9ca8ce8 M16: Abel's hard stop fills at the open when gapped; 4 of its 99 &ZN trades are held through those months
    ("scabeldiv_sma", 4, " They are held through those months; none of their exits fills at an open there."),
    ("andro_andromeda", 3, " Its orders all fill at the next open; signals read closes only."),
    ("ltwr_waverider", 4, " They are held through those months (a stop that the open gaps through fills at the open); none of their fills is at an open there."), // lane PH
];
/// Review PF2 e41b28c8 M17: Norgate &ZC (corn) has a longer episode of the same kind, 1999-12 to about 2006-12 (most months 15-82% of days
/// open exactly at the previous close and median gaps 0-12 bp, against 5-14% and 13-111 bp in 1999-06..11; mixed again from 2007).
pub const ZC_OPEN_NOTE: &str = "On Norgate &ZC, from 1999-12 to about 2006-12 the open often sits at the previous close (in most months 15-82% of days exactly equal, against 5-14% before), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
pub const ZC_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("slmma_delphic", 5, " 29 of its &ZC trades are held through 1999-12..2006-12; 5 fills (gapped stop orders) are at an open there."),
    ("jhbct_weekly_close", 0, " 70 of its trades are held through 1999-12..2006-12; none fills at an open there."), ("jhbct_weekly_close4", 1, " 136 of its trades are held through 1999-12..2006-12; 1 fills at an open there."),
    ("andro_andromeda", 30, " Its orders all fill at the next open; 7 of them fall inside The Trading Plan's 1980-2001 window and #168 passes without them."),
    ("scabeldiv_sma", 26, " They are held through those years; 2 of their exits fill at an open there."),
    ("ltwr_waverider", 24, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at an open there."), // lane PH
];
/// Lane PH (WaveRider): the same CBOT pattern on soybean meal and soybeans, measured as ZC (share of days whose open equals the previous close).
pub const ZM_OPEN_NOTE: &str = "On Norgate &ZM, from 1999-12 to about 2007-12 the open often sits at the previous close (in most months 15-57% of days exactly equal, against 0-15% in 1995-99 and 0-14% from 2008), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
pub const ZM_OPEN_CARDS: &[(&str, usize, &str)] = &[("ltwr_waverider", 42, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at an open there.")];
pub const ZS_OPEN_NOTE: &str = "On Norgate &ZS, from 1999-11 to about 2007-12 the open often sits at the previous close (13-41% of days exactly equal in most months to 2003, 5-24% to 2007, against 0-10% in 1995-99 and 0-14% from 2008), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
/// Lane PH (wdgig_pct3): Norgate &ZW (wheat), measured the same way: 27-30% of days open exactly at the previous close in 1998-07..2000,
/// 12-26% to 2005, against 4-10% in 1995-98 (11-14% in 2006-07, 9-10% in 2008).
pub const ZW_OPEN_NOTE: &str = "On Norgate &ZW, from 1998-07 to about 2005-12 the open often sits at the previous close (12-30% of days exactly equal in each half-year, against 4-10% in 1995-98), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
pub const ZW_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("sckzlun_delay", 186, " Its orders fill at the next open: 332 of its fills in 1998-07..2005-12 are at an open (186 trades touch those years)."),
    // R4 #336 (lane PH): every live &ZW card that reads or fills at the open; n = trades held through the episode; fills at the open's
    // price = back-adjusted open + the trade's entry roll offset (review 4d49d05d B1; authors/ph/w/open_cards2.out)
    ("wdgig_pct3", 118, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_adx30", 20, " They are held through those years (a stop that the open gaps through fills at the open); 21 of their fills are at the open's price there."),
    ("ch_bta2_adx_rising", 67, " They are held through those years (a stop that the open gaps through fills at the open); 104 of their fills are at the open's price there."),
    ("ch_bta2_cbo_inside", 95, " They are held through those years (a stop that the open gaps through fills at the open); 3 of their fills are at the open's price there."),
    ("ch_bta2_cbo_ref", 53, " They are held through those years (a stop that the open gaps through fills at the open); 0 of their fills are at the open's price there."),
    ("ch_bta2_cbo_trail5", 95, " They are held through those years (a stop that the open gaps through fills at the open); 6 of their fills are at the open's price there."),
    ("ch_bta2_cbo_volexit", 70, " They are held through those years (a stop that the open gaps through fills at the open); 3 of their fills are at the open's price there."),
    ("ch_bta2_cbo_20tick", 31, " They are held through those years (a stop that the open gaps through fills at the open); 3 of their fills are at the open's price there."),
    ("ch_bta2_pullback", 56, " They are held through those years (a stop that the open gaps through fills at the open); 57 of their fills are at the open's price there."),
    ("scabeldiv_sma", 22, " They are held through those years (a stop that the open gaps through fills at the open); 0 of their fills are at the open's price there.")];
/// R4 #336 (lane PH): Norgate &GE (Eurodollar) opens, measured with authors/ph/w/opencheck.py: the open equals the previous close on
/// 16-58% of days in every year from 1993 (under 15% to 1988; 15-27% in 1989-92). Closes-only cards (scnbps_cross, scpged_weekly) get none.
pub const GE_OPEN_NOTE: &str = "On Norgate &GE (Eurodollar), from 1993 the open equals the previous close on 16-58% of days in every year (under 15% to 1988), while the close repeats the previous close on about half as many days (e.g. 2016: 44% against 15%), so most of it is the vendor's open, not tick size, and open fills and open-based levels from 1993 may not be true opening prices (labelled, R4 #336; the whole history is kept, as R4 #331).";
pub const GE_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("lebfut_millennium", 205, " They have an entry or an exit from 1993 on (205 of its 302 trades); its stop entries and exits fill at the open when it gaps through, and its profit and time exits fill at the next open."), // lane I2 (R4 #392)
    ("ch_bta2_adx30", 85, " They are held through those years (a stop that the open gaps through fills at the open); 90 of their fills are at the open's price there."),
    ("ch_bta2_adx_rising", 230, " They are held through those years (a stop that the open gaps through fills at the open); 356 of their fills are at the open's price there."),
    ("ch_bta2_cbo_inside", 323, " They are held through those years (a stop that the open gaps through fills at the open); 51 of their fills are at the open's price there."),
    ("ch_bta2_cbo_ref", 125, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_cbo_trail5", 285, " They are held through those years (a stop that the open gaps through fills at the open); 19 of their fills are at the open's price there."),
    ("ch_bta2_cbo_volexit", 205, " They are held through those years (a stop that the open gaps through fills at the open); 15 of their fills are at the open's price there."),
    ("ch_bta2_cbo_20tick", 5, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_long_bomb", 36, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_pullback", 139, " They are held through those years (a stop that the open gaps through fills at the open); 151 of their fills are at the open's price there."),
    ("scabeldiv_sma", 73, " They are held through those years (a stop that the open gaps through fills at the open); 19 of their fills are at the open's price there."),
    ("andro_andromeda", 89, " Its orders all fill at the next open; 178 of its fills fall in those years."),
    ("mhptdi_tdi", 70, " Its orders all fill at the next open; 138 of its fills fall in those years.")];
pub const ZS_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("jscgf_runday_cc", 0, " 29 of its trades are held through 1999-11..2007-12; none fills at an open there."), ("slmma_delphic", 8, " 43 of its &ZS trades are held through those years; 8 fills (gapped stop orders) are at an open there."),("ltwr_waverider", 39, " They are held through those years (a stop that the open gaps through fills at the open); 7 of their fills are at an open there.")];
/// The card notes with every matching open-episode label appended (&ZB, &ZN, &ZC; unchanged for other cards).
pub fn zb_open_notes(id: &str, notes: &str) -> String {
    let mut s = notes.to_string();
    for (table, note, sym) in [(ZB_OPEN_CARDS, ZB_OPEN_NOTE, "&ZB"), (ZN_OPEN_CARDS, ZN_OPEN_NOTE, "&ZN"), (ZC_OPEN_CARDS, ZC_OPEN_NOTE, "&ZC"), (ZM_OPEN_CARDS, ZM_OPEN_NOTE, "&ZM"), (ZS_OPEN_CARDS, ZS_OPEN_NOTE, "&ZS"), (ZW_OPEN_CARDS, ZW_OPEN_NOTE, "&ZW"), (GE_OPEN_CARDS, GE_OPEN_NOTE, "&GE")] {
        if let Some((_, n, extra)) = table.iter().find(|c| c.0 == id) {
            if !s.is_empty() { s.push(' '); }
            s += &format!("{note} {n} of this card's {sym} trades are affected.{extra}");
        }
    }
    s
}

/// Norgate's compact yyyymmdd date (the US Indices files) as yyyy-mm-dd.
fn compact_date(d: &str) -> Option<String> { (d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..])) }

/// Lane PE (R4 #319): the NYSE Composite as its own context, from Norgate $NYA (futures/norgate-us-indices-20200908/$NYA.csv,
/// SOURCES.csv norgate-us-indices-20200908-f3), so Holt's NYSE Composite systems run on the index they were tested on. Close and
/// volume are real from 1970-01-05 (volume 0 before = no volume); Norgate's open/high/low equal the close before 1988-12-07, so
/// only the close(-and-volume) cards in NYA_CARDS are admitted (instrument_policy::check). A missing file loads nothing.
pub const NYA_TICKER: &str = "NYSE Composite (Norgate $NYA)";
pub const NYA_CARDS: &[&str] = &["scholt_obvdi", "scholt_nvdi",
    // lane PF: Appel & Hitschler's close-only NYSE Index systems (Stock Market Trading Systems, Tables 4-5, 4-6, 5-1, 6-2, 9-1)
    "apsmts_confirm", "apsmts_shift", "apsmts_mmacd", "apsmts_lead", "apsmts_channel", "apsmts_filter5",
    // lane U4 (Q30): Appel, Technical Analysis (2005) trades the NYSE Index for the breadth cards (p.144-145 trade list, Table 8.1 p.197-198)
    "apta_breadth_impulse", "apta_breadth_macd"];
pub fn load_nya(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$NYA", NYA_TICKER, data) }
/// Lane U4 (Q30): the Nasdaq Composite as its own context, from Norgate $COMP (same directory and loader as $NYA). Appel, Technical
/// Analysis (2005) p.59-61 trades the Nasdaq Composite (Triple Momentum, 15-day ROC). Close is real throughout; Norgate's open/high/low
/// equal the close in the early years, so only these close-only cards are admitted (instrument_policy::check).
pub const COMP_TICKER: &str = "Nasdaq Composite (Norgate $COMP)";
pub const COMP_CARDS: &[&str] = &["apta_roc15", "apta_triple_mom",
    // lane I2 (R4 #394): Masonson's Nasdaq Composite 1971-2002 moving-average SAR tests (All About Market Timing p.143-145), fills at the close
    "masmt_ma20_sar", "masmt_ma25w_sar",
    "kpss_ndx_nov_jun" /* lane K2, R4 #394: Kirkpatrick Table 8.4 OTC/NDX 1971-2007, close-to-close */,
    // lane I2 (R4 #394): Glen Larson, Nasdaq Composite 200-day band (p.294) and Mulloy, MACD-DEMA1 on the weekly Nasdaq Composite (S&C V.12:1 Figure 2)
    "sglr_nasdaq_ma200_band", "scpmdm_macd",
    "kbttm_donchian32" /* Q426d (K1, 28 Nov 2026): Brown, 32-day close Donchian on the Nasdaq Composite 12/29/95-12/23/05, next-close fills */];
/// Lane I2 (R4 #394): the S&P 500 index back to 1928 as its own context, from Norgate $SPX (same directory and loader as $NYA / $COMP).
/// Masonson's All About Market Timing (2004) tests its seasonal and presidential-cycle rules on the S&P 500 1950-1995 (p.100-126); the vault's
/// own SPX starts in 1983. Norgate's $SPX is the price index (no dividends); its open/high/low equal the close in the early years, so only these
/// close-fill cards are admitted (instrument_policy::check).
pub const SPX_TICKER: &str = "S&P 500 Index (Norgate $SPX)";
pub const SPX_CARDS: &[&str] = &["masmt_ndr_oct1_may3", "masmt_pres_best2", "masmt_pres_worst2", "masmt_vakkur_switch",
    "mbhfe_upvol77" /* Q443 (K1, 28 Nov 2026): Norgate $SPX 1928+ with the NYSE breadth from 1965-03-01 */, "ftm2_rg_santa", "ftm2_rg_santa_up" /* lane K2, R4 #394: Ruggiero Futures Mag Feb 2002 pp.51-52, S&P 500 cash 1962-2001, fills at closes */];
pub fn load_spx(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$SPX", SPX_TICKER, data) }
pub fn load_comp(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$COMP", COMP_TICKER, data) }
/// Lane K2 (24 Nov 2026, R4 #394): the long Dow history as its own context, from Norgate $DJI (1896-05-26..2020-09-04, same directory and
/// loader as $NYA / $COMP). Kirkpatrick's seasonal-pattern book (kpss) prints Dow results from 1900-1938; the vault's own DJI starts
/// 1970. Closes are real; open/high/low equal the close in the early years, so only the close-to-close kpss cards are admitted.
pub const DOW_TICKER: &str = "Dow Jones Industrial Average (Norgate $DJI 1896-2020)";
pub fn dow_card(id: &str) -> bool { (id.starts_with("kpss_") && !id.starts_with("kpss_ndx")) || id.starts_with("bllstr_") /* Q426d (K1, 28 Nov 2026): Brock-Lakonishok-LeBaron: close-only rules printed on DJIA 1897-1986 */ }
pub fn load_dow(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$DJI", DOW_TICKER, data) }
fn load_index_ctx(dir: &std::path::Path, file: &str, ticker: &str, data: &mut BTreeMap<String, Vec<Row>>) {
    let Some(rows) = read(&dir.join(format!("{file}.csv"))).filter(|r| !r.is_empty()) else { eprintln!("warning: index {file} context not loaded from {}", dir.display()); return };
    println!("context {ticker}: {} bars {} -> {}", rows.len(), rows[0].date, rows[rows.len() - 1].date);
    data.insert(ticker.into(), rows.into_iter().map(|r| Row { ticker: ticker.into(), ..r }).collect());
}

/// The unadjusted close of a futures context (RAW.Close), aligned to its bars.
pub fn raw_close<'a>(x: &'a Ctx) -> Option<&'a [f64]> { ctx_market(x)?; x.series("RAW.Close") }

/// #293 (2) return basis. Each trade is shifted by the roll offset of its entry bar (unadjusted - back-adjusted close),
/// so its prices are those of the contract held at entry and point P&L is unchanged. Returns the shifted trades and the
/// close series the equity curve marks open trades with (back-adjusted close + the trade's offset, per trade window).
pub fn raw_basis(x: &Ctx, trades: Vec<Trade>) -> Result<(Vec<Trade>, Vec<f64>), String> {
    let raw = raw_close(x).ok_or("needs_data: the unadjusted futures series (RAW.Close) is not loaded")?;
    let mut close = x.c.clone();
    let out = trades.into_iter().map(|mut t| {
        let e = t.legs[0].i;
        let off = raw[e] - x.c[e]; // R4 #301: the % base is the unadjusted entry fill (the entry day's roll offset applied)
        if !off.is_finite() { return Err(format!("needs_data: no unadjusted futures close on {}", x.r[e].date)); }
        for l in &mut t.legs { l.px += off; }
        t.exit_px += off;
        for p in &mut t.exits { p.1 += off; }
        for k in e..=t.exit_i { close[k] = x.c[k] + off; }
        if t.legs.iter().any(|l| l.px <= 0.) { return Err(format!("calculation_unavailable: the unadjusted entry price on {} is not positive (the % return has no base); no result is published", x.r[e].date)); }
        Ok(t)
    }).collect::<Result<Vec<_>, String>>()?;
    Ok((out, close))
}
/// Lane F3 (lead review, shared-loader blocker): the roll offset a futures trade was shifted by (unadjusted - back-adjusted
/// close of its entry bar; raw_basis), so code that reads the context's back-adjusted bars against a shifted trade can put
/// them on the trade's prices (MAE/MFE path, entry-type checks). 0 elsewhere.
pub fn trade_offset(x: &Ctx, t: &Trade) -> f64 {
    let e = t.legs[0].i;
    raw_close(x).and_then(|r| r.get(e)).map_or(0., |r| r - x.c[e])
}
/// The close series an equity curve marks shifted futures trades with (back-adjusted close + each trade's offset over its
/// window), None on a non-futures context. Gross equity / gross statistics use it like normalized_run does.
pub fn marks(x: &Ctx, trades: &[Trade]) -> Option<Vec<f64>> {
    raw_close(x)?;
    let mut close = x.c.clone();
    for t in trades { let off = trade_offset(x, t); for k in t.legs[0].i..=t.exit_i.min(close.len() - 1) { close[k] = x.c[k] + off; } }
    Some(close)
}
/// Buy and hold on a futures context: point change of the back-adjusted close over the unadjusted close at the start.
pub fn buy_hold(x: &Ctx, from: usize, to: usize) -> Option<Vec<f64>> {
    let raw = raw_close(x)?;
    Some((from..=to).map(|k| 1. + (x.c[k] - x.c[from]) / raw[from]).collect())
}
/// Readiness: OHLC must be finite and ordered on the back-adjusted bars (which may be negative far back) and finite on
/// the unadjusted ones. false = valid.
pub fn invalid_bar(x: &Ctx, i: usize) -> bool {
    let r = &x.r[i];
    let ok = [r.open, r.high, r.low, r.close].iter().all(|v| v.is_finite()) && r.low <= r.high && r.open >= r.low && r.open <= r.high && r.close >= r.low && r.close <= r.high;
    // an unadjusted price may be negative (NYMEX crude settled at -37.63 on 2020-04-20); a trade entered on such a day has no
    // % base and is refused by raw_basis
    let raw_ok = ["RAW.Open", "RAW.High", "RAW.Low", "RAW.Close"].iter().all(|k| x.series(k).and_then(|s| s.get(i)).is_some_and(|v| v.is_finite()));
    !(ok && raw_ok)
}

/// R4 #316 (lane X4): cards whose published run ends the day before the first non-positive unadjusted price (NYMEX crude
/// settled at -37.63 on 2020-04-20, where a % return has no base); readiness::auto_end / check apply it. The series itself
/// stays whole for every other card (raw_basis refuses a trade whose unadjusted entry price is not positive).
/// Lane F1C (R4 #326): six Chande ch.5 systems on crude enter at the 2020-04-20 close (unadjusted -37.63), so on &CL their run
/// ends 2020-04-17 (ch_bta2_adx30 does not trade there and keeps the whole series).
const POSITIVE_RAW_ONLY: &[&str] = &["jscgf_runday_bo", "jscgf_runday_cc", "radge_ma220", "stad12_shifty", "jkbwts_ehrlich17", "lebfut_roughneck", "lebfut_wildcat", "kltmv_ema_band", "ch_bta2_cbo_trail5", "ch_bta2_cbo_volexit", "ch_bta2_cbo_inside", "ch_bta2_cbo_ref", "ch_bta2_cbo_20tick",
    "ch_bta2_adx_rising", "ch_bta2_pullback",
    "scpee_tcf_cl", "scpee_tii_cl" /* lane PA1, R4 #324 review 9af03996 B1 */,
    "scnbps_cross" /* lane PG: Balsara crossover on &CL (R4 #326) */,
    "hcta_crude_oil_feb_long", "hcta_crude_oil_apr_long" /* lane D2: Almanac crude seasonals hold across 2020-04-20 */,
    "hcta12m_02_l_cl_10" /* lane K3: the February long crude trade of 2020 is held across 2020-04-20, like hcta_crude_oil_feb_long */];
/// The first bar whose unadjusted open/high/low/close is <= 0, for a POSITIVE_RAW_ONLY card on a futures context.
pub fn first_nonpositive(id: &str, x: &Ctx) -> Option<usize> {
    if !POSITIVE_RAW_ONLY.contains(&id) { return None; }
    let s = ["RAW.Open", "RAW.High", "RAW.Low", "RAW.Close"].map(|k| x.series(k));
    if s.iter().any(|v| v.is_none()) { return None; }
    (0..x.c.len()).find(|&i| s.iter().flatten().any(|v| v.get(i).is_some_and(|p| *p <= 0.)))
}

/// Cards that run on one named continuous contract (#293 (1)): (strategy id, market symbol, instrument_policy basis).
pub const CARDS: &[(&str, &str, &str)] = &[
    ("lwdtfo_vb_close_cattle", "&LE", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Live cattle row: the always-in volatility breakout run on the Norgate live cattle continuous contract (&LE, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_cattle", "&LE", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Live cattle row: the always-in volatility breakout run on the Norgate live cattle continuous contract (&LE, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_cattle", "&LE", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Live cattle row: the always-in volatility breakout run on the Norgate live cattle continuous contract (&LE, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_cotton", "&CT", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Cotton row: the always-in volatility breakout run on the Norgate cotton continuous contract (&CT, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_cotton", "&CT", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Cotton row: the always-in volatility breakout run on the Norgate cotton continuous contract (&CT, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_cotton", "&CT", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Cotton row: the always-in volatility breakout run on the Norgate cotton continuous contract (&CT, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_coffee", "&KC", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Coffee row: the always-in volatility breakout run on the Norgate coffee continuous contract (&KC, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_coffee", "&KC", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Coffee row: the always-in volatility breakout run on the Norgate coffee continuous contract (&KC, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_coffee", "&KC", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Coffee row: the always-in volatility breakout run on the Norgate coffee continuous contract (&KC, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_oj", "&OJ", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Orange juice row: the always-in volatility breakout run on the Norgate orange juice continuous contract (&OJ, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_oj", "&OJ", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Orange juice row: the always-in volatility breakout run on the Norgate orange juice continuous contract (&OJ, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_oj", "&OJ", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Orange juice row: the always-in volatility breakout run on the Norgate orange juice continuous contract (&OJ, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_soy", "&ZS", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Soybeans row: the always-in volatility breakout run on the Norgate soybeans continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_soy", "&ZS", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Soybeans row: the always-in volatility breakout run on the Norgate soybeans continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_soy", "&ZS", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Soybeans row: the always-in volatility breakout run on the Norgate soybeans continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_gbp", "&6B", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, British pound row: the always-in volatility breakout run on the Norgate british pound continuous contract (&6B, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_gbp", "&6B", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, British pound row: the always-in volatility breakout run on the Norgate british pound continuous contract (&6B, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_gbp", "&6B", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, British pound row: the always-in volatility breakout run on the Norgate british pound continuous contract (&6B, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_gold", "&GC", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Gold row: the always-in volatility breakout run on the Norgate gold continuous contract (&GC, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_gold", "&GC", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Gold row: the always-in volatility breakout run on the Norgate gold continuous contract (&GC, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_gold", "&GC", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Gold row: the always-in volatility breakout run on the Norgate gold continuous contract (&GC, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_ho", "&HO", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, Heating oil row: the always-in volatility breakout run on the Norgate heating oil continuous contract (&HO, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_ho", "&HO", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, Heating oil row: the always-in volatility breakout run on the Norgate heating oil continuous contract (&HO, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_ho", "&HO", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, Heating oil row: the always-in volatility breakout run on the Norgate heating oil continuous contract (&HO, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_close_bonds", "&ZB", "Larry Williams, Day Trade Futures Online (2000) Table 4.1 p.76-77, T-bonds row: the always-in volatility breakout run on the Norgate t-bonds continuous contract (&ZB, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_hilo_bonds", "&ZB", "Larry Williams, Day Trade Futures Online (2000) Table 4.2 p.76-77, T-bonds row: the always-in volatility breakout run on the Norgate t-bonds continuous contract (&ZB, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("lwdtfo_vb_open_bonds", "&ZB", "Larry Williams, Day Trade Futures Online (2000) Table 4.3 p.76-77, T-bonds row: the always-in volatility breakout run on the Norgate t-bonds continuous contract (&ZB, back-adjusted daily bars; R4 #293 (1), #414); stops fill at the stop or at a gapped open, no costs, no amounts."),
    ("acbff_bean_dual", "&ZS", "Collins, Beating the Financial Futures Market (2006) Ch.4 p.11-12, Fading Closes - Dual Entries, daily soybeans: run on the Norgate soybean continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #414): entry stops at the previous close or high/low, one-night hold, Day-2 objective/stop at the Day-1 extremes, five unstated details labelled on the card, no costs"),
    ("stad13_cbi", "&6S", "Omega Research, STAD Vol 13 (2000) ch.8 p.87-98, Currency/Bonds/Dollar Index (CBI): the printed TradeStation code run on the Norgate Swiss franc continuous contract with the Norgate T-bond (Data2) and Dollar Index (Data3) contracts, each XAverage on its own bars carried to the currency's dates (R4 #293 (1), #414); book test 1/2/95-4/4/00 on Swiss franc (optimised inputs), no slippage or commission; $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("stad13_cbi", "&6J", "Omega Research, STAD Vol 13 (2000) ch.8 p.87-98, Currency/Bonds/Dollar Index (CBI): the printed TradeStation code run on the Norgate Japanese yen continuous contract with the Norgate T-bond (Data2) and Dollar Index (Data3) contracts, each XAverage on its own bars carried to the currency's dates (R4 #293 (1), #414); book test 1/2/95-4/4/00 on Japanese yen (optimised inputs), no slippage or commission; $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jbtywr_wheat_0901", "&ZW", "Bernstein, Trade Your Way to Riches Now! (1996) Seasonals Part II, Key Date Seasonals (December wheat): the printed entry and exit dates run on the Norgate wheat continuous contract (&ZW, back-adjusted daily bars; R4 #293 (1), #414), closing stop on the unadjusted close (R4 #301); the book's record is one contract month, so it is a declared adaptation; no costs."),
    ("jbtywr_tbond_0418", "&ZB", "Bernstein, Trade Your Way to Riches Now! (1996) Seasonals Part II, Key Date Seasonals (June T-bond): the printed entry and exit dates run on the Norgate T-bond continuous contract (&ZB, back-adjusted daily bars; R4 #293 (1), #414), closing stop on the unadjusted close (R4 #301); the book's record is one contract month, so it is a declared adaptation; no costs."),
    ("jbtywr_hogs_1030", "&HE", "Bernstein, Trade Your Way to Riches Now! (1996) Seasonals Part II, Key Date Seasonals (December live hogs): the printed entry and exit dates run on the Norgate live hogs continuous contract (&HE, back-adjusted daily bars; R4 #293 (1), #414), closing stop on the unadjusted close (R4 #301); the book's record is one contract month, so it is a declared adaptation; no costs."),
    ("rgc_corn_counterseasonal", "&ZC", "Ruggiero, Cybernetic Trading Strategies (1997) Ch.2 p.57, corn seasonal short and counterseasonal long: run on the Norgate corn continuous contract (&ZC, back-adjusted daily bars; R4 #293 (1), #414): calendar orders at the open of the dated bar, four unstated details labelled on the card, no costs"),
    ("ataa_moon", "&6A", "ATAA Journal Dec 1990 p.11-12 (Krastins, Sheer Lunacy): the moon-phase stop and reverse tested on AUD/USD IMM futures, run on the Norgate Australian dollar continuous contract (R4 #293 (1)); close fills, no amounts."),
    ("jkbwts_neeley31", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.22-23 Neeley31, Japanese Yen CME weekly: the printed Quick System sheet on weekly bars built from the Norgate continuous contract's daily bars (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_wagner31", "&GC", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.30-31 Wagner31, COMEX gold weekly: the printed Quick System sheet on weekly bars built from the Norgate continuous contract's daily bars (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("stad10_mwt", "&SP", "STAD Vol 10 p.11-17 (Joe Krutsinger, JK Monday We Trade): the printed code with SetStopLoss $1,500 per position, run on the Norgate S&P 500 continuous contract; $1,500 at the multiplier in force on the trade date ($500 per point to 1997-11-02, $250 after, R4 #293 (3))."),
    ("ch_bta2_vol2x", "&6S", "Chande, Beyond Technical Analysis (1997) p.236-239, Table 8.4: the 2x-range volatility system tested on Swiss franc continuous futures 6/30/89-6/30/95 with a $3,000 initial stop, run on the Norgate Swiss franc continuous contract (R4 #293 (1)); the $3,000 at $125,000 per 1.00."),
    ("jkbwts_bwilliams19", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.32-33 B Williams19, Japanese Yen CME daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_detrend", "&6S", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.24-25 DeTrend (Jeff Roy DeTrend Oscillator), Swiss Franc daily: the printed TradeStation code run on the Norgate continuous contract of the tested market (R4 #293 (1)); the 0.01 threshold is in the contract's own quote."),
    ("jkbwts_ehrlich17", "&CL", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.6-7 Ehrlich17, NY light crude oil daily: the printed TradeStation code run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_conner19", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.2-3 Conner 19, Japanese Yen CME daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_ez_bonder", "&ZB", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.20-21 EZ Bonder, Day T-Bonds daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_fox31", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.8-9 Fox31, Japanese Yen CME daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_kase30", "&6B", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.14-15 Kase30, British Pound daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_one_night_stand", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.16-17 One Night Stand, Japanese Yen CME daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_stuckey19", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.28-29 Stuckey19, Japanese Yen CME daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jkbwts_williams19", "&6J", "Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.34-35 Williams 19, Japanese Yen CME daily: the printed TradeStation code / Quick System sheet run on the Norgate continuous contract of the tested market (R4 #293 (1)); $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("lebfut_roughneck", "&CL", "LeBeau & Elden, Roughneck Crude Oil Trading System manual (System Traders Club, 1999) and its TradeStation code: run on the Norgate crude oil continuous contract (R4 #293 (1), R4 #392); stops and offsets in the quote's own points (0.01 = one point), the $1,000 money stop = 1.00 at $1,000 per point; the manual's printed 59-trade list is reproduced on the vendor's own data file by the module test, not on Norgate."),
    ("lebfut_phoenix", "&ZB", "Tan & LeBeau, Phoenix Bond Trading System (1998) (System Traders Club) and its TradeStation code: run on the Norgate T-bond continuous contract (R4 #293 (1), R4 #392); points are bond price points at $1,000 a point, tick 1/32; the $1,500 money stop = 1.5 points; the manual's printed list (made on the vendor's own bond file) is reproduced by the module test, not on Norgate."),
    ("lebfut_serendipity", "&ZB", "LeBeau & Elden, Serendipity 1.1 Bond Trading System (1999) (System Traders Club) and its TradeStation code: run on the Norgate T-bond continuous contract (R4 #293 (1), R4 #392); points are bond price points at $1,000 a point, tick 1/32; the $1,250 money stop = 1.25 points; the manual's printed list (made on the vendor's own bond file) is reproduced by the module test, not on Norgate."),
    ("lebfut_sidewinder", "&ZB", "LeBeau & Elden, Sidewinder Bond Trading System (1998) (System Traders Club) and its TradeStation code: run on the Norgate T-bond continuous contract (R4 #293 (1), R4 #392); points are bond price points at $1,000 a point, tick 1/32; the $2,500 money stop = 2.5 points; the manual's printed list (made on the vendor's own bond file) is reproduced by the module test, not on Norgate."),
    ("fxloop_loophole", "&6C", "The Forex Loophole (forexloophole.com, thefxloop.pdf, pp.11-19): the book's USD/CAD rule run on the Norgate Canadian dollar continuous contract through the exactly inverted series (R4 #401: close' = 1/close, high' = 1/low, low' = 1/high, long and short swapped); signals and pip levels on the back-adjusted inverted quote, % per trade on the unadjusted entry price; one pip = 0.0001 of the inverted quote (#380)."),
    ("lebfut_millennium", "&GE", "LeBeau, Millennium Eurodollar System (decompiled TradeStation 2000i code, MILLENNIUM_EURODOLLAR.ELD; no manual, no money-management setting and no printed result): run on the Norgate Eurodollar continuous contract (R4 #293 (1), R4 #392); price levels (0.16 / 0.08 breakeven) in the quote's own units, order prices exact."),
    ("lebfut_firstsword", "&6J", "LeBeau & Elden, First Sword Yen Trading System v2.0 manual (System Traders Club, 1998) and its TradeStation code: run on the Norgate Japanese yen continuous contract (R4 #293 (1), R4 #392); the manual's yen points are 0.01 of its price series = 0.0001 of the Norgate quote, so the $2,000 money stop = 0.016 and the tick = 0.0001 at $125,000 per unit; the manual's printed 85-trade list (made on the vendor's JY.LNG) is reproduced 83/85 by the module test, not on Norgate."),
    ("lebfut_strategic", "&6S", "LeBeau, Tan & Elden, Strategic Swiss Franc Trading System v1.0 manual (System Traders Club, 1999) and its TradeStation code: run on the Norgate Swiss franc continuous contract (R4 #293 (1), R4 #392); the manual's franc points are 0.01 of its price series = 0.0001 of the Norgate quote, so the $3,500 money stop = 0.028 and the tick = 0.0001 at $125,000 per unit; the manual's printed 54-trade list (made on the vendor's SF.LNG) is reproduced by the module test, not on Norgate."),
    ("lebfut_wildcat", "&CL", "LeBeau, Lucas & Elden, Wildcat Crude Oil Trading System v1.1 manual (System Traders Club, 1998) and its TradeStation code: run on the Norgate crude oil continuous contract (R4 #293 (1), R4 #392); the $900 money stop = 0.90 at $1,000 per point, ATR and channel offsets in the quote's own points; the manual's printed list (made on the vendor's Cl.txt) is reproduced by the module test, not on Norgate."),
];
/// Lane F3 (R4 #294): Harris's single-market patterns (books::mhstp), each on the contract its Pattern Library page names.
const CARDS_F3: &[(&str, &str, &str)] = &[
    ("mhs_ua830406_1", "&ZB", MHS_TB), ("mhs_ua830407_1", "&ZB", MHS_TB), ("mhs_ua830826_1", "&ZB", MHS_TB), ("mhs_ua830131_1", "&ZB", MHS_TB),
    ("mhs_ua830304_1", "&ZB", MHS_TB), ("mhs_ua830125_1", "&ZB", MHS_TB), ("mhs_ua830418_1", "&ZB", MHS_TB), ("mhs_us800310_1", "&ZB", MHS_TB),
    ("mhs_us801701_1", "&ZB", MHS_TB), ("mhs_us810220_1", "&ZB", MHS_TB), ("mhs_us800111_1", "&ZB", MHS_TB), ("mhs_hd_rt_long", "&ZB", MHS_TB),
    ("mhs_cl840221_1", "&CL", MHS_CL), ("mhs_cl850210_1", "&CL", MHS_CL), ("mhs_cl850919_1", "&CL", MHS_CL), ("mhs_cl841206_1", "&CL", MHS_CL),
    ("mhs_sf830520_1", "&6S", MHS_SF), ("mhs_sf831011_3", "&6S", MHS_SF), ("mhs_sf830519_1", "&6S", MHS_SF),
    ("mhs_si830520_1", "&SI", MHS_SI), ("mhs_si830630_1", "&SI", MHS_SI),
    // inter-market: the card runs on the TRADED contract; the pattern is read from the other market (books::mhstp::INTER)
    ("mhs_sp830128_2", "&ZB", MHS_INTER), ("mhs_sp830107_2", "&ZB", MHS_INTER), ("mhs_sp830825_2", "&ZB", MHS_INTER), ("mhs_sp830405_2", "&ZB", MHS_INTER),
    ("mhs_us881011_2", "&SP", MHS_INTER), ("mhs_sf850419_2", "&SI", MHS_INTER),
    ("rgc_im_sp_tbond", "&SP", "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.30-31 Table 1.4 (S&P500/T-Bond divergence, back-adjusted continuous contracts 4/21/82-2/7/96, $50 costs) and Table 7.5 p.117 (the rule as EasyLanguage, run without its MEM filter): run on the Norgate S&P 500 continuous contract with the Norgate T-bond contract as Data2 (R4 #293 (1), #294 (1)), lane F3."),
];
const MHS_INTER: &str = "Michael Harris, Short-Term Trading with Price Patterns (Traders Press 1998/2000) p.194-205 (inter-market patterns): the printed pattern logic on one contract (S&P 500, T-bond or Swiss franc futures), the position in another (T-bonds, S&P 500 or COMEX silver) at the Open of Tomorrow, fixed profit target / protective stop in the traded contract's points, good-til-cancelled (p.63); both Norgate continuous contracts, back-adjusted, joined by exact date (R4 #293 (1), #294 (1)), lane F3.";
const MHS_TB: &str = "Michael Harris, Short-Term Trading with Price Patterns (Traders Press 1998/2000) p.131-160 (T-Bond patterns), p.64-66 (H&D RT LONG): the printed pattern logic, entry (close or open of tomorrow) and fixed profit target / protective stop in T-bond points (1 point = 1.00 of par = $1,000), good-til-cancelled (p.63), one position per pattern; run on the Norgate continuous T-bond contract (R4 #293 (1), #294 (1)), lane F3. Norgate &ZB session coverage not stated.";
const MHS_CL: &str = "Michael Harris, Short-Term Trading with Price Patterns (Traders Press 1998/2000) p.162-170 (NYMEX crude oil patterns): the printed pattern logic, entry and fixed profit target / protective stop in crude points (1 point = $1.00 a barrel = $1,000), good-til-cancelled (p.63), one position per pattern; run on the Norgate continuous crude oil contract (R4 #293 (1), #294 (1)), lane F3.";
const MHS_SF: &str = "Michael Harris, Short-Term Trading with Price Patterns (Traders Press 1998/2000) p.172-178 (IMM Swiss franc patterns): the printed pattern logic, entry and fixed profit target / protective stop in franc points (1 point = 0.01 US$ per franc = $1,250), good-til-cancelled (p.63), one position per pattern; run on the Norgate continuous Swiss franc contract (R4 #293 (1), #294 (1)), lane F3.";
const MHS_SI: &str = "Michael Harris, Short-Term Trading with Price Patterns (Traders Press 1998/2000) p.188-190 (COMEX silver patterns): the printed pattern logic, entry and fixed profit target / protective stop in silver points (1 point = 1 cent an ounce = $50), good-til-cancelled (p.63), one position per pattern; run on the Norgate continuous silver contract (R4 #293 (1), #294 (1)), lane F3.";
pub const LABEL: &str = "Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
/// Lane F1B (R4 #293 (1)): cards whose source tests several named markets; one row per market (the card runs on each).
const CHANDE5: &str = "Chande, Beyond Technical Analysis (Wiley 1997) ch.5 p.148-173, Tables 5.1-5.13: tested on British pound, coffee, cotton, crude oil, Deutsche mark, Eurodollar, gold, Japanese yen, U.S. bond and wheat futures (1/75-7/95 or the market's first data) with a $1,500 initial stop and $100 slippage and commission; run on the Norgate continuous contract of each market Norgate carries (no Deutsche mark series), the $1,500 at the contract's $ per point (R4 #293 (1), (3)), lane F1B; on crude oil every system but the ADX crossover runs to 2020-04-17, the day before the unadjusted price turned negative (R4 #316, #326).";
const CHANDE_LB: &str = "Chande, Beyond Technical Analysis (Wiley 1997) p.173-177, Table 5.15 (the Long Bomb TradeStation code, 1/1/82-7/10/95): tested on British pound, coffee, cotton, Deutsche mark, Eurodollar, heating oil, Japanese yen, soybeans, Swiss franc and U.S. bond futures with a $1,500 stop; run on the Norgate continuous contract of each market Norgate carries (no Deutsche mark series) except coffee (12.2% of trades in the book window same-day order-dependent, #240); on heating oil and T-bond only inside the book's 1/1/82-7/10/95 window (R4 #314 (3)), one contract per signal (the book's NumC sizing is not modelled), \"1 point\" = one tick of the contract (#57), lane F1B.";
const CHANDE_IM: &str = "Chande, Beyond Technical Analysis (Wiley 1997) p.126-129, Tables 4.15 and 4.17: the gold-bond intermarket systems (gold, and soybeans or copper, signal the U.S. bond futures trade; continuous contracts 8/21/77-7/10/95, $5,000 initial stop, $100 slippage and commission); run on the Norgate T-bond continuous contract with the Norgate gold / soybean / copper contracts as Data2 joined by date (R4 #293 (1)), the $5,000 = 5.00 bond points, lane F1B.";
const LEB_25: &str = "LeBeau & Tan, 25 x 25 Bond System v2.0 manual (System Traders Club 1998): +DI(14) > -DI(14), ADX(14) > 20, RSI(4) < 50, buy stop 18/32 above the close, $2,500 money stop (2.5 points), 25-day-low stop that becomes the 2-day low after 25 days or once open profit exceeds 5 x the 45-day ATR (the module reproduces the manual's own Us.txt trade list exactly); run on the Norgate T-bond continuous contract (R4 #293 (1)); Norgate does not say which session its T-bond series is (the manual used day-session bonds), lane F1B.";
const LEB_CB: &str = "LeBeau & Elden, Crossbow Swiss Franc System v1.0 manual (System Traders Club 1999): ADX/ATR setups, buy stop at the 2-day high / sell stop at the prior low, ATR trailing stops, $2,500 money stop, stop and reverse (the module reproduces the manual's own SF.LNG trade list, 67/67); run on the Norgate Swiss franc continuous contract with the $2,500 at $125,000 per 1.00 (= 0.02) and the contract tick 0.0001 (R4 #293 (1), (3)), lane F1B.";
const STAD5: &str = "Omega Research, System/Strategy Trading and Development Club (STAD) Vol 5 (1998): the printed TradeStation code with the Format dialog stops in the book's contract dollars (T-bonds $1,000 per point: $1,000 money stop = 1.0, $200 breakeven = 0.2 for Channel Breakout with Pullback, ch.4 p.77-84; gold $100 per point: $200 money stop = 2.0, $400 $ risk trailing = 4.0 for Fibonacci .382, ch.3 p.34-41); run on the Norgate continuous contract of the book's test market (R4 #293 (1), (3)), lane F1B.";
const NFGU: &str = "Nelson Freeburg, Building a Mechanical Trading System from the Ground Up (TAG XVIII workbook, 1996): Pathfinder (formulas p.1, T-bond setup), Channel 25 (Fig. 27 TradeStation code) and CQIII (formulas p.4-5), tested on Deutsche mark, Swiss franc, British pound and Japanese yen futures 1/78-9/96 (10/96 for Pathfinder) with $2,000 stops; run on the Norgate continuous contract of each currency Norgate carries (no Deutsche mark series), the $2,000 at the contract's $ per point (R4 #293 (1), (3)); Pathfinder reads the Norgate T-bond contract as Data2, lane F1C.";
const LWTDM: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999) p.88-89, Table 6.7: buy the open of the trading day of the month shown, $1,500 stop from the entry day, exit on the close of the third day after entry, T-bond futures 1977-1998; run on the Norgate T-bond continuous contract ($1,500 = 1.5 points at $1,000 per point; R4 #293 (1), (3)), lane F1C.";
const CARDS_F1B: &[(&str, &str, &str)] = &[
    ("nfgu_channel25", "&6S", NFGU), ("nfgu_channel25", "&6B", NFGU), ("nfgu_channel25", "&6J", NFGU),
    ("nfgu_cqiii", "&6S", NFGU), ("nfgu_cqiii", "&6B", NFGU), ("nfgu_cqiii", "&6J", NFGU),
    ("nfgu_pathfinder", "&6S", NFGU), ("nfgu_pathfinder", "&6B", NFGU), ("nfgu_pathfinder", "&6J", NFGU),
    ("stad5_chbopb", "&ZB", STAD5), ("stad5_fib382", "&GC", STAD5),
    ("lwlts_tdm8_bonds", "&ZB", LWTDM),
    ("lwlts_tdm18_bonds", "&ZB", LWTDM),
    ("lwlts_tdm19_bonds", "&ZB", LWTDM),
    ("lwlts_tdm20_bonds", "&ZB", LWTDM),
    ("lwlts_tdm21_bonds", "&ZB", LWTDM),
    ("lwlts_tdm22_bonds", "&ZB", LWTDM),
    ("stad11_miser", "&SP", "Omega Research, STAD Vol 11 (2000) ch.3 p.45-56 and Appendix A, MISER: the printed TradeStation 2000i code (S&P 500 futures with T-bond futures as Data2, long side, ATR stops; test 2/92-11/99 with $50 per trade); run on the Norgate S&P 500 continuous contract with the Norgate T-bond contract as Data2 (R4 #293 (1)), lane F1C."),
    ("stad5_curbond", "&6S", "Omega Research, STAD Vol 5 (1998) ch.2 p.12-20, Currency/Bond System: the printed TradeStation code on the Swiss franc with T-bond futures as Data2 (book test 6/93-5/98, $1,000 StopAmt and $1,200 Format money-management stop, no costs); run on the Norgate Swiss franc continuous contract with the Norgate T-bond contract as Data2 (R4 #293 (1), (3)), $ amounts at $125,000 per 1.00, lane F1C."),
    ("lebtc_25x25", "&ZB", LEB_25), ("lebtc_crossbow", "&6S", LEB_CB),
    ("ch_bta2_goldbond_ma", "&ZB", CHANDE_IM), ("ch_bta2_goldbond_adx", "&ZB", CHANDE_IM), ("ch_bta2_intermarket_trio", "&ZB", CHANDE_IM),
    ("ch_bta2_cbo_trail5", "&6B", CHANDE5), ("ch_bta2_cbo_trail5", "&KC", CHANDE5), ("ch_bta2_cbo_trail5", "&CT", CHANDE5), ("ch_bta2_cbo_trail5", "&CL", CHANDE5), ("ch_bta2_cbo_trail5", "&GE", CHANDE5), ("ch_bta2_cbo_trail5", "&GC", CHANDE5), ("ch_bta2_cbo_trail5", "&6J", CHANDE5), ("ch_bta2_cbo_trail5", "&ZB", CHANDE5), ("ch_bta2_cbo_trail5", "&ZW", CHANDE5),
    ("ch_bta2_cbo_volexit", "&6B", CHANDE5), ("ch_bta2_cbo_volexit", "&KC", CHANDE5), ("ch_bta2_cbo_volexit", "&CT", CHANDE5), ("ch_bta2_cbo_volexit", "&CL", CHANDE5), ("ch_bta2_cbo_volexit", "&GE", CHANDE5), ("ch_bta2_cbo_volexit", "&GC", CHANDE5), ("ch_bta2_cbo_volexit", "&6J", CHANDE5), ("ch_bta2_cbo_volexit", "&ZB", CHANDE5), ("ch_bta2_cbo_volexit", "&ZW", CHANDE5),
    ("ch_bta2_cbo_inside", "&6B", CHANDE5), ("ch_bta2_cbo_inside", "&KC", CHANDE5), ("ch_bta2_cbo_inside", "&CT", CHANDE5), ("ch_bta2_cbo_inside", "&CL", CHANDE5), ("ch_bta2_cbo_inside", "&GE", CHANDE5), ("ch_bta2_cbo_inside", "&GC", CHANDE5), ("ch_bta2_cbo_inside", "&6J", CHANDE5), ("ch_bta2_cbo_inside", "&ZB", CHANDE5), ("ch_bta2_cbo_inside", "&ZW", CHANDE5),
    ("ch_bta2_cbo_ref", "&6B", CHANDE5), ("ch_bta2_cbo_ref", "&KC", CHANDE5), ("ch_bta2_cbo_ref", "&CT", CHANDE5), ("ch_bta2_cbo_ref", "&CL", CHANDE5), ("ch_bta2_cbo_ref", "&GE", CHANDE5), ("ch_bta2_cbo_ref", "&GC", CHANDE5), ("ch_bta2_cbo_ref", "&6J", CHANDE5), ("ch_bta2_cbo_ref", "&ZB", CHANDE5), ("ch_bta2_cbo_ref", "&ZW", CHANDE5),
    ("ch_bta2_cbo_20tick", "&6B", CHANDE5), ("ch_bta2_cbo_20tick", "&KC", CHANDE5), ("ch_bta2_cbo_20tick", "&CT", CHANDE5), ("ch_bta2_cbo_20tick", "&CL", CHANDE5), ("ch_bta2_cbo_20tick", "&GE", CHANDE5), ("ch_bta2_cbo_20tick", "&GC", CHANDE5), ("ch_bta2_cbo_20tick", "&6J", CHANDE5), ("ch_bta2_cbo_20tick", "&ZB", CHANDE5), ("ch_bta2_cbo_20tick", "&ZW", CHANDE5),
    ("ch_bta2_adx30", "&6B", CHANDE5), ("ch_bta2_adx30", "&KC", CHANDE5), ("ch_bta2_adx30", "&CT", CHANDE5), ("ch_bta2_adx30", "&CL", CHANDE5), ("ch_bta2_adx30", "&GE", CHANDE5), ("ch_bta2_adx30", "&GC", CHANDE5), ("ch_bta2_adx30", "&6J", CHANDE5), ("ch_bta2_adx30", "&ZB", CHANDE5), ("ch_bta2_adx30", "&ZW", CHANDE5),
    ("ch_bta2_adx_rising", "&6B", CHANDE5), ("ch_bta2_adx_rising", "&KC", CHANDE5), ("ch_bta2_adx_rising", "&CT", CHANDE5), ("ch_bta2_adx_rising", "&CL", CHANDE5), ("ch_bta2_adx_rising", "&GE", CHANDE5), ("ch_bta2_adx_rising", "&GC", CHANDE5), ("ch_bta2_adx_rising", "&6J", CHANDE5), ("ch_bta2_adx_rising", "&ZB", CHANDE5), ("ch_bta2_adx_rising", "&ZW", CHANDE5),
    ("ch_bta2_pullback", "&6B", CHANDE5), ("ch_bta2_pullback", "&KC", CHANDE5), ("ch_bta2_pullback", "&CT", CHANDE5), ("ch_bta2_pullback", "&CL", CHANDE5), ("ch_bta2_pullback", "&GE", CHANDE5), ("ch_bta2_pullback", "&GC", CHANDE5), ("ch_bta2_pullback", "&6J", CHANDE5), ("ch_bta2_pullback", "&ZB", CHANDE5), ("ch_bta2_pullback", "&ZW", CHANDE5),
    // R4 #240/#308/#314 (3): heating oil and T-bond only inside the book window (BOOK_WINDOW); coffee held (HELD)
    ("ch_bta2_long_bomb", "&6B", CHANDE_LB), ("ch_bta2_long_bomb", "&CT", CHANDE_LB), ("ch_bta2_long_bomb", "&GE", CHANDE_LB), ("ch_bta2_long_bomb", "&6J", CHANDE_LB), ("ch_bta2_long_bomb", "&ZS", CHANDE_LB), ("ch_bta2_long_bomb", "&6S", CHANDE_LB),
    ("ch_bta2_long_bomb", "&HO", CHANDE_LB), ("ch_bta2_long_bomb", "&ZB", CHANDE_LB),
];
/// R4 #314 (3) (as #294 (1)): over 1978-2020 more than 5% of these trades enter and reach the stop on one daily bar, which daily
/// bars cannot order and no futures minutes exist for (#240); inside the book's test window at most 5% do. Only that window
/// (first and last date, inclusive) is the published run period on that contract (readiness::check + auto_start / auto_end).
const BOOK_WINDOW: &[(&str, &str, &str, &str)] = &[
    // Table 5.15 "1/1/82-7/10/95" (p.176): T-bond 2.9% (5.2% 1978-2020), heating oil 0% (18.6% 1978-2020) order-dependent
    ("ch_bta2_long_bomb", "&ZB", "1982-01-01", "1995-07-10"), ("ch_bta2_long_bomb", "&HO", "1982-01-01", "1995-07-10"),
    // STAD Vol 5 p.16 "from June, 1993, to May, 1998": 4.5% of trades touch a bar with fills on both legs of its path (7.0% 1979-2020)
    ("stad5_curbond", "&6S", "1993-06-01", "1998-05-31"),
    // STAD Vol 13 p.95 "1/2/95 to 4/4/00" (Swiss franc, Japanese yen)
    ("stad13_cbi", "&6S", "1995-01-02", "2000-04-04"), ("stad13_cbi", "&6J", "1995-01-02", "2000-04-04"),
    // lane F1D: Commodity Timing Vol. 32 No. 5 "1988 to date" (May 1996): 4.1% order-dependent (10.3% 1978-2020)
    ("lwnl_bond_dowm_buy", "&ZB", "1988-01-01", "1996-04-30"),
    // lane PH: WaveRider manual Sec. VI "04/10/1970-6/30/2002": inside it 0.0-4.4% of trades give different fills in the two path orders
    // of a daily bar (1978-2020: CL 16.8%, CT 5.8%, GC 18.6%, HG 13.0%, NG 19.9%, 6S 6.2%, SI 24.7%)
    ("ltwr_waverider", "&CL", "1970-04-10", "2002-06-30"), ("ltwr_waverider", "&CT", "1970-04-10", "2002-06-30"), ("ltwr_waverider", "&GC", "1970-04-10", "2002-06-30"),
    ("ltwr_waverider", "&HG", "1970-04-10", "2002-06-30"), ("ltwr_waverider", "&NG", "1970-04-10", "2002-06-30"), ("ltwr_waverider", "&6S", "1970-04-10", "2002-06-30"),
    ("ltwr_waverider", "&SI", "1970-04-10", "2002-06-30"),
];
/// A market the source tests but the card is held on, with the reason the refusal gives (R4 #240).
const HELD: &[(&str, &str, &str)] = &[
    // lane F1D: Larry Williams bond stop-entry cards (no T-bond minute bars; limit 5%)
    ("lwnl_bond_dec_td7_sell", "&ZB", "held under R4 #297 (5): 3 unstated details (order type, stop, exit), more than two"),
    ("lwnl_bond_dec_td8_sell", "&ZB", "held under R4 #297 (5): 3 unstated details (order type, stop, exit), more than two"),
    ("lwmdc_bond_gold30", "&ZB", "held under R4 #297 (2) (review B5): the manual prints no exit for this study"),
    ("lwmdc_bond_gold30_vb", "&ZB", "held under R4 #297 (2) (review B5): the manual prints no exit for this study"),
    ("lwmdc_bond_gold30_vb_nr", "&ZB", "held under R4 #297 (2) (review B5): the manual prints no exit for this study"),
    ("lwnl_bond_projected", "&ZB", "held under R4 #240: 9.2% of its trades (8.6% in the letter's 1977-94 window) give different fills in the two path orders of a daily bar (the entry stop and its $750 stop), and no T-bond minute bars exist (limit 5%)"),
    ("lwnl_cti_bonds", "&ZB", "held under R4 #240: 49.4% of its trades give different fills in the two path orders of a daily bar (an entry and the $750 short stop, or both entries), and no T-bond minute bars exist (limit 5%)"),
    ("lwnl_bond_sp_9ma_1down", "&SP", "held under R4 #240: 7.5% of its trades on the published 1982-95 window give different fills in the two path orders of a daily bar (the buy stop and its $2,500 stop armed on the entry day, a reading), and no S&P futures minute bars exist (limit 5%)"),
    ("lwnl_bond_sp_9ma_2down", "&SP", "held under R4 #240: 6.4% of its trades on the published 1982-95 window give different fills in the two path orders of a daily bar, and no S&P futures minute bars exist (limit 5%)"),
    ("lwlts_talon_bondfilter", "&SP", "held under R4 #240 (review B3): 7.1% of its trades on the published 1982-95 window give different fills in the two path orders of a daily bar (an entry and its $1,750 stop, or both entries), and no S&P futures minute bars exist (limit 5%)"),
    ("lwlts_vb_bonds", "&ZB", "held under R4 #240: 87.4% of its trades (87.8% in the book's 1990-98 window) give different fills when the daily bar is run in its two possible path orders, and no T-bond minute bars exist (limit 5%)"),
    ("lwlts_vb_bonds_tdw", "&ZB", "held under R4 #240: 86.9% of its trades (86.0% in the book's 1990-98 window) give different fills in the two path orders of a daily bar, and no T-bond minute bars exist (limit 5%)"),
    // lane PH: WaveRider ($2,100 money stop on weekly orders, walked on daily bars; no futures minute bars)
    ("ltwr_waverider", "&6J", "held under R4 #240/#308: 9.6% of its trades in the manual's 1970-2002 window (11.3% over 1979-2020) give different fills in the two path orders of a daily bar (an entry stop and the $2,100 money stop or the opposite stop on one day), and no yen futures minute bars exist (limit 5%)"),
    ("ltwr_waverider", "&KC", "held under R4 #240/#308: 18.8% of its trades in the manual's 1970-2002 window (19.0% over 1978-2020) give different fills in the two path orders of a daily bar (an entry stop and the $2,100 money stop on one day), and no coffee futures minute bars exist (limit 5%)"),
    ("ltwr_waverider", "&GE", "held under R4 #240/#308: 7.3% of its trades in the manual's 1970-2002 window (9.0% over 1982-2020) give different fills in the two path orders of a daily bar, and no Eurodollar futures minute bars exist (limit 5%)"),
    ("ch_bta2_long_bomb", "&KC", "held on coffee under R4 #240: 12.2% of its trades in the book's 1982-95 window (15.7% over 1978-2020) enter and hit the stop on the same day, which daily bars cannot order, and no coffee futures minute bars exist (limit 5%, R4 #314 (3))"),
];
/// Why a card is held on a market its source tests (HELD), if it is.
pub fn held(id: &str, t: &str) -> Option<&'static str> { let s = of_ticker(t)?.sym; HELD.iter().find(|h| h.0 == id && h.1 == s).map(|h| h.2) }
/// The bars of a Norgate market as main loaded them (rotation::PRELOADED); tests supply them per thread (TEST_ROWS).
pub fn rows(sym: &str) -> Option<&'static [Row]> {
    #[cfg(test)]
    if let Some(r) = TEST_ROWS.with(|t| t.borrow().get(sym).copied()) { return Some(r); }
    let m = MARKETS.iter().find(|m| m.sym == sym)?;
    crate::books::rotation::PRELOADED.get()?.get(&ticker(m)).map(|v| v.as_slice())
}
#[cfg(test)]
thread_local! { pub static TEST_ROWS: std::cell::RefCell<BTreeMap<&'static str, &'static [Row]>> = Default::default(); }
/// Cards that read a second Norgate contract (Data2) and the contracts they read (lane F1C, review REV-F1B M3).
const DATA2: &[(&str, &[&str])] = &[("ftm2_rg_yen_tbill", &["&GE"]), ("mpasi_cp_sp_ma12", &["&GE"]), ("ch_bta2_goldbond_ma", &["&GC"]), ("ch_bta2_goldbond_adx", &["&GC"]), ("ch_bta2_intermarket_trio", &["&GC", "&ZS", "&HG"]),
    ("nfgu_pathfinder", &["&ZB"]), ("nfgu_r2_metals", &["&6S"]), ("stad5_curbond", &["&ZB"]), ("stad13_cbi", &["&ZB", "&DX"]), ("stad11_miser", &["&ZB"]),
    ("lwlts_talon_bondfilter", &["&ZB"]), ("lwlts_gsv_sp", &["&ZB"]), ("lwlts_gsv_sp_monday", &["&ZB"]), ("lwlts_month_day1_sp_bonds", &["&ZB"]),
    ("lwlts_bonds_channel_bstop", &["&ZB"]), ("lwlts_bonds_channel_sstop", &["&ZB"]),
    ("lwmdc_bond_gold30", &["&GC"]), ("lwmdc_bond_gold30_vb", &["&GC"]), ("lwmdc_bond_gold30_vb_nr", &["&GC"]),
    ("lwnl_sp_hornbrook_im", &["&6B", "&CL", "&GC"]), ("lwicw_sp_oops_bonds", &["&ZB"]), ("lwicw_sp_tdw_bonds", &["&ZB"]), ("lwicw_sp_tdom_bonds", &["&ZB"]), ("lwicw_sp_month_day1_bonds", &["&ZB"]), ("lwicw_bond_month_day1_gold", &["&GC"]), ("lwnl_bond_sp_9ma_1down", &["&ZB"]), ("lwnl_bond_sp_9ma_2down", &["&ZB"]), ("lwicw_bond_tdw_gold", &["&GC"]), ("lwicw_bond_tdom_gold", &["&GC"]),
    ("nfmt_quadram_tbond", &["&ZB"]), ("lebsp_piranha", &["&ZB"]), ("pbwts_intermarket", &["&ZB"]),
    ("lwlts_tdm18_gold_bonds", &["&GC"]), ("lwlts_tdm22_gold_bonds", &["&GC"]), ("lwlts_tdm12_sell_gold_bonds", &["&GC"]),
    ("stad9_iic", &["&SXF", "&FCE", "&FDAX", "&FESX", "&NKD", "&LFT"])];
/// readiness::check: a Data2 card whose second contract is not loaded is refused (needs_data), never shown as a 0-trade run.
pub fn data2_issue(id: &str, x: &Ctx) -> Option<String> {
    ctx_market(x)?;
    if id == "stad9_djnikkei" && x.series("DJ_INDUSTRIAL").is_none() { return Some("This card reads the Dow Jones Industrial Average close (Norgate $DJI) as a second data series, and it is not loaded; no result is published.".into()); }
    let (_, syms) = DATA2.iter().find(|d| d.0 == id)?;
    let miss: Vec<String> = syms.iter().filter(|s| rows(s).is_none()).filter_map(|s| MARKETS.iter().find(|m| m.sym == *s).map(ticker)).collect();
    (!miss.is_empty()).then(|| format!("This card reads {} as a second data series, and it is not loaded; no result is published.", miss.join(", ")))
}
/// R4 #334 (lane PF): a card whose US$ rules need the contract's multiplier, on a contract where it is known only for a period
/// (MARKETS NaN = unknown): only that period is published on that contract.
/// (card, contract, first, last, why) - lane PF also uses it for a source-era window (scchvid, R4 #293 (4)).
const USD_WINDOW: &[(&str, &str, &str, &str, &str)] = &[("tcdt_tb_orb2", "&ZB", "1979-01-02", "1987-12-31", TB2_WHY),("andro_andromeda", "&DX", "1985-11-20", "1996-07-31", USD_WHY),
    ("scchvid_ravi", "&SP", "1982-04-21", "1991-07-31", SCCHVID_WHY), ("ch_bta2_65sma_ravi", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("scgusper_4_5_8", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwnl_tg_close", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("acbff_moy", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("acbff_rx15", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("dmast_kalman_ghk", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ss_study_gap_failure_buy", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rgc_tdom17_long", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rgc_runaway_gap", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rgc_runaway_gap_f5", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("tcdt_idp1", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("tcdt_idp2", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY)];
const SCCHVID_WHY: &str = "the article's reference deviations (6 and 4 S&P points, 'a 10-year average' of 1980s weekly data) are used literally on the S&P contract (R4 #293 (4)); they belong to the article's period (to July 1991), and later the smoothing constant 0.15 x s10 / 4 exceeds 1 on more and more weeks, so only that period is published";
const USD_WHY: &str = "the contract's US$ per point is known only to 1996-07-31 (R4 #323/#324: US$500 per index point 1985-11..1996-07; the start of the later US$1,000 contract is not established), and this card's $4,000 risk limit and $10,000 profit exit need it (R4 #334)";
/// The published run period of a card on ticker `t`, if it is limited to the book's window (BOOK_WINDOW) or to a known multiplier (USD_WINDOW).
pub fn window(id: &str, t: &str) -> Option<(&'static str, &'static str)> {
    let s = of_ticker(t)?.sym;
    BOOK_WINDOW.iter().map(|w| (w.0, w.1, w.2, w.3)).chain(USD_WINDOW.iter().map(|w| (w.0, w.1, w.2, w.3))).chain(WINDOW_Q430.iter().map(|w| (w.0, w.1, w.2, w.3))).chain(WINDOW_Q455.iter().map(|w| (w.0, w.1, w.2, w.3))).find(|w| w.0 == id && w.1 == s).map(|w| (w.2, w.3))
}
/// Why `window` limits the run (for readiness::auto_end's label and the refusal).
pub fn window_why(id: &str, t: &str) -> &'static str {
    of_ticker(t).and_then(|m| USD_WINDOW.iter().chain(WINDOW_Q430.iter()).chain(WINDOW_Q455.iter()).find(|w| w.0 == id && w.1 == m.sym)).map_or("the book's test window on this contract, R4 #314 (3)", |w| w.4)
}
/// readiness::check: the run must lie inside `window` (auto_start / auto_end move it there).
pub fn window_issue(id: &str, x: &Ctx, from: usize, to: usize) -> Option<String> {
    let t = &x.r.first()?.ticker;
    let (a, b) = window(id, t)?;
    let (f, e) = (x.r.get(from)?.date.as_str(), x.r.get(to)?.date.as_str());
    if f < a || e > b {
        let why = window_why(id, t);
        if !why.starts_with("the book's test window") { return Some(format!("Results are published only from {a} to {b} on {t}: {why}.")); }
    }
    window_issue_book(id, x, from, to)
}
fn window_issue_book(id: &str, x: &Ctx, from: usize, to: usize) -> Option<String> {
    let (a, b) = window(id, &x.r.first()?.ticker)?;
    let (f, t) = (x.r.get(from)?.date.as_str(), x.r.get(to)?.date.as_str());
    (f < a || t > b).then(|| format!("Results are published only from {a} to {b} on {}: outside the book's test window more than 5% of its trades depend on the order of fills inside one daily bar, which daily bars cannot settle (R4 #240, #314 (3)).", x.r[0].ticker))
}
/// Lane PG (13 Nov 2026): Sweeney's and Saitta's S&C T-bond tests (books::scswrl, books::scsarf), on the contract they name.
const CARDS_PG: &[(&str, &str, &str)] = &[("scswrl_underlying", "&ZB", SWRL), ("scswrl_reverse", "&ZB", SWRL), ("scsarf_hs", "&ZB", SARF), ("scsarf_dt", "&ZB", SARF) /* lane R2, 16 Nov 2026: 4 unstated details are allowed by R4 #339, so the double top/bottom is un-held, UNVERIFIED */,
    ("scpged_weekly", "&GE", PGED), ("tswtc_coffee", "&KC", WTC), ("scnbps_cross", "&GE", NBPS), ("scnbps_cross", "&6S", NBPS), ("scnbps_cross", "&SP", NBPS), ("scnbps_cross", "&LE", NBPS), ("scnbps_cross", "&CL", NBPS)];
const PGED: &str = "George Panagakis, 'Trading The Eurodollar', Technical Analysis of Stocks & Commodities V.13:3 (1995) p.102-106 (Figure 5: June/December Eurodollar contracts, fiscal years 1982-1993): run on the Norgate Eurodollar continuous contract only (R4 #293 (1))";
const NBPS: &str = "Nauzer Balsara, 'Using Probability Stops In Trading', Technical Analysis of Stocks & Commodities V.10:5 (1992) p.225-228 (Figures 1-5: Eurodollar, Swiss franc, S&P 500, live cattle and crude oil futures, 1988-1991, closing prices): run on those five Norgate continuous contracts only (R4 #293 (1))";
const SWRL: &str = "John Sweeney, 'Reversing Your Losses', Technical Analysis of Stocks & Commodities V.10:4 (1992) p.184-186 (Figure 5: December 1986 T-bond contract), with the underlying system's printed rules from V.10:1 (1992) p.43-45 Figure 1: run on the Norgate T-bond continuous contract only (R4 #293 (1))";
const WTC: &str = "Market Analytics, William Tell Coffee Trading System (WT Coffe Strategy.txt + Manual.pdf; Manual performance summaries 1/2/80-4/2/97 on coffee futures): run on the Norgate coffee continuous contract only (R4 #293 (1); lane PG moved the live card here from its declared index application)";
const SARF: &str = "Alex Saitta, 'Reversal Formations: Predictive Power?', Technical Analysis of Stocks & Commodities V.16:11 (1998) p.513-517 (Figures 4 and 7: continuous T-bond contract 1977-1998, one contract, no costs): run on the Norgate T-bond continuous contract only (R4 #293 (1))";
/// Every lane's card list (R4 #329): card(), card_markets() and home() read only this, and the refresh builds its futures contexts
/// from these tuples, so a new lane list is added here once.
fn cards() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> { CARDS.iter().chain(CARDS_F3).chain(CARDS_P1).chain(CARDS_F1B).chain(CARDS_PB).chain(CARDS_PA1).chain(CARDS_PA2).chain(CARDS_K3H).chain(CARDS_PF).chain(CARDS_PG).chain(CARDS_F1D).chain(CARDS_PH).chain(CARDS_D2).chain(CARDS_R1).chain(CARDS_D3).chain(CARDS_S1).chain(CARDS_M3).chain(CARDS_C6).chain(CARDS_CV3).chain(CARDS_V5).chain(CARDS_H2C).chain(CARDS_F2).chain(CARDS_C1).chain(CARDS_K1T6).chain(CARDS_K1KM).chain(CARDS_K1G).chain(CARDS_Q428).chain(CARDS_Q429).chain(CARDS_Q430).chain(CARDS_Q431).chain(CARDS_Q431B).chain(CARDS_Q433).chain(CARDS_Q426D).chain(CARDS_Q443).chain(CARDS_Q455) }
fn card(id: &str) -> Option<&'static (&'static str, &'static str, &'static str)> { cards().find(|c| c.0 == id) }
/// The continuous contracts a futures card runs on (one for most cards; every tested market for CARDS_F1B).
pub fn card_markets(id: &str) -> Vec<&'static str> { cards().filter(|c| c.0 == id).map(|c| c.1).collect() }
/// Lane F1D (continues F1B/F1C).
/// Lane F1D: Larry Williams's printed T-bond rules (Long-Term Secrets to Short-Term Trading ch.4, 6, 7, 8).
const LWB: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999): the T-bond rules of ch.4 (p.61-65), ch.6 (p.86-87), ch.7 (p.98, 116-118) and ch.8 (p.124-126), tested on CSI \"DAY T-BONDS\" back-adjusted data with System Writer/TradeStation; run on the Norgate T-bond continuous contract with the book's dollar stops at $1,000 per point (R4 #293 (1), (3)), lane F1D.";
const LWB10: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999) ch.10 p.150-157, Figs. 10.2, 10.6, 10.8-10.10: T-bond first trading day of the month, TDM 18 / 22 buys with the gold downtrend filter and TDM 12 sells (with and without the gold uptrend filter), DAY T-BONDS 01/01/86-08/28/98; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 for the gold filters ($ stops at $1,000 per point; R4 #293 (1), (3)), lane F1D.";
const LWSPB: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999): S&P 500 rules filtered or triggered by T-bonds (Fig. 4.21 p.72-73, Figs. 8.3-8.4 p.125-128, ch.10 p.148-149, Figs. 15.1-15.2 p.236-237), S&P 500 IND-9967 with $250 per point; run on the Norgate S&P 500 continuous contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D.";
/// Lane K1 (R4 #398 tier 6): Kleinman's TMVTT systems on the Norgate continuous contracts of the markets the books' examples show; close signals filled at the next close.
const KL: &str = "George Kleinman, The Most Valuable Technical Tool (TMVTT), Commodity Futures and Options (2004) ch.10 pp.193-206 and Trading Commodities and Financial Futures 3rd ed. (2005) ch.10 pp.187-196 (scans, RapidOCR text in authors/conv-1123/K1/rc): run on the Norgate continuous contract of the market the book's examples use (R4 #398, #340 labelled adaptation: back-adjusted series in points against the books' per-delivery-contract dollar results); signals at a close, fills at the next close, no opens used.";
const CARDS_K1T6: &[(&str, &str, &str)] = &[("kltmv_wma", "&LE", KL), ("kltmv_wma", "&ZW", KL), ("kltmv_ema_band", "&CL", KL), ("kltmv_ema_band", "&ZS", KL), ("kltmv_ema_band", "&6E", KL)];
const KMCD: &str = "Darren Kimoto, Currency Trader Online (InvesTools 2006 Mega Event manual) pp.71-77, the MACD system (21-EMA, 8-17-9 MACD) whose printed backtest is a pound-dollar series: run on the Norgate British pound continuous contract (R4 #398, #340 labelled adaptation: futures against the manual's spot series); signals at a close, fills at the next close, no opens used.";
/// Q414a (K1, R4 #414, 25 Nov 2026): the four Almanac gold seasonals and the Blackman gold season ALSO run on the Norgate Gold continuous contract (&GC); their GLD admission is unchanged (DUAL).
const HCTAG: &str = "Jeffrey A. Hirsch & John L. Person, Commodity Trader's Almanac 2010 p.126-127 (Top Percentage Plays, gold: enter at the close of the Nth trading day of the month, exit at the close a fixed number of trading days later): declared adaptation (R4 #340, #414) on the Norgate Gold continuous contract (&GC, COMEX gold futures, the vault holds it from 1978 to 2020-09-11) instead of the named contract month (R4 #293 (1)); the card also keeps its GLD run (R4 #277 (5), #278 (3))";
const BLKG: &str = "Matt Blackman, 'Mining For Maximum Shine', Technical Analysis of Stocks & Commodities V.25:2 (2007) p.41-42 (buy gold on or after July 23, sell on or after December 23; Figure 4 uses weekly Engelhard spot gold 1995-2005): declared adaptation (R4 #340, #414) on the Norgate Gold continuous contract (&GC, daily COMEX futures) in place of weekly spot gold; the card also keeps its GLD run (#207 (2))";
const CARDS_K1G: &[(&str, &str, &str)] = &[("hcta_gold_jan_short", "&GC", HCTAG), ("hcta_gold_aug_long", "&GC", HCTAG), ("hcta_gold_oct_short", "&GC", HCTAG), ("hcta_gold_nov_long", "&GC", HCTAG), ("scblack_gold", "&GC", BLKG)];
const CARDS_K1KM: &[(&str, &str, &str)] = &[("kmcd_macd_ema21", "&6B", KMCD)];
const CARDS_F1D: &[(&str, &str, &str)] = &[
    ("lwnl_cattle_jul_td18", "&LE", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 29 No. 7 p.3 live cattle): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_coffee_aug_td12_open", "&KC", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 29 No. 8 p.3 coffee): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_coffee_aug_td12_limit", "&KC", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 29 No. 8 p.3 coffee): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_corn_jul_td2_short", "&ZC", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 29 No. 7 p.3 corn): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_gold_nov_td16", "&GC", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 33 No. 11 p.4 gold): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_yen_apr_td4", "&6J", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 34 No. 3 p.3 yen): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_yen_nov_td10", "&6J", "Larry Williams, Commodity Timing newsletters 1995-1997 (Vol. 33 No. 11 p.3 yen): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O2."),
    ("lwnl_gold_13x13", "&GC", "Larry Williams, Commodity Timing newsletters 1992-1995 (Vol. 28 No. 5 p.1-2 gold 13x13; Vol. 29 No. 3 p.3-4 gold first trading day): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O1."),
    ("lwnl_gold_tdom1_4d", "&GC", "Larry Williams, Commodity Timing newsletters 1992-1995 (Vol. 28 No. 5 p.1-2 gold 13x13; Vol. 29 No. 3 p.3-4 gold first trading day): run on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O1."),
    ("lwlts_vb_bonds", "&ZB", LWB),
    ("lwlts_vb_bonds_tdw", "&ZB", LWB),
    ("lwlts_tdw_bonds", "&ZB", LWB),
    ("lwlts_outside_down_bonds", "&ZB", LWB),
    ("lwlts_outside_down_bonds_xthu", "&ZB", LWB),
    ("lwlts_3up_thu_sell_bonds", "&ZB", LWB),
    ("lwnl_bond_sp_9ma_1down", "&SP", "Larry Williams, Commodity Timing Vol. 28 No. 9 (September 1994 by its volume number; archive folder '1995') p.3-4: the S&P bought at the open + 20% of the down day's range after one or two down closes while the T-bond 9-day average rises, $2,500 stop or the close two days later; run on the Norgate S&P 500 continuous contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwnl_bond_sp_9ma_2down", "&SP", "Larry Williams, Commodity Timing Vol. 28 No. 9 (September 1994 by its volume number; archive folder '1995') p.3-4: the S&P bought at the open + 20% of the down day's range after one or two down closes while the T-bond 9-day average rises, $2,500 stop or the close two days later; run on the Norgate S&P 500 continuous contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwnl_bond_memorial_buy", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_labor_buy", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_sep_td9_sell", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_sep_td19_buy", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_jul_td12_sell", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_dec_td14_buy", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_dec_td22_buy", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_dec_td7_sell", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_dec_td8_sell", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_sep_td4_sell", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_sep_td20_buy", "&ZB", "Larry Williams, Commodity Timing letters 1995-1997 (Vol. 29 No. 5, Vol. 33 No. 8, Vol. 34 Nos. 7, 9, 12): T-bond holiday and trading-day-of-month seasonal trades with their printed stops and exits; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwmdc_bond_tdom20", "&ZB", "Larry Williams, Million Dollar Challenge seminar manual (2005-06) p.46-47: T-bond rules (TDOM 20 breakout with a $1,500 stop; buys while gold's 30-day average falls, with down-close, 20% breakout and small-range filters), DAY T-BONDS 1988-1999; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), (3)), lane F1D."),
    ("lwmdc_bond_gold30", "&ZB", "Larry Williams, Million Dollar Challenge seminar manual (2005-06) p.46-47: T-bond rules (TDOM 20 breakout with a $1,500 stop; buys while gold's 30-day average falls, with down-close, 20% breakout and small-range filters), DAY T-BONDS 1988-1999; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), (3)), lane F1D."),
    ("lwmdc_bond_gold30_vb", "&ZB", "Larry Williams, Million Dollar Challenge seminar manual (2005-06) p.46-47: T-bond rules (TDOM 20 breakout with a $1,500 stop; buys while gold's 30-day average falls, with down-close, 20% breakout and small-range filters), DAY T-BONDS 1988-1999; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), (3)), lane F1D."),
    ("lwmdc_bond_gold30_vb_nr", "&ZB", "Larry Williams, Million Dollar Challenge seminar manual (2005-06) p.46-47: T-bond rules (TDOM 20 breakout with a $1,500 stop; buys while gold's 30-day average falls, with down-close, 20% breakout and small-range filters), DAY T-BONDS 1988-1999; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_sp_hornbrook_im", "&SP", "Larry Williams, Commodity Timing Vol. 32 No. 5 (archive folder 1996) p.3, Ken Hornbrook's intermarket study: buy the S&P open when the British pound closes above its close 8 days earlier, crude oil closes up and gold closes below its close 5 days earlier, exit on the close; run on the Norgate S&P 500 contract with the Norgate pound, crude and gold contracts as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwnl_bond_dowm_buy", "&ZB", "Larry Williams, Commodity Timing Vol. 32 No. 5 (archive folder 1996) p.2: Ken Hornbrook's day-of-week-of-month bond buys (a limit 3 ticks under the open after the 4th Monday, Tuesday and Thursday/Friday and the 5th Monday and Tuesday), $1,000 stop, $2,250 target or the close 3 days later, 1988-1996; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_xmas_buy", "&ZB", "Larry Williams, Commodity Timing Vol. 34 No. 12 (December 1997) p.4: buy T-bonds 5 trading days before Christmas and sell on the opening after the holiday; sell T-bonds 5 trading days before New Year's and exit on the first opening of the new year; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_newyear_sell", "&ZB", "Larry Williams, Commodity Timing Vol. 34 No. 12 (December 1997) p.4: buy T-bonds 5 trading days before Christmas and sell on the opening after the holiday; sell T-bonds 5 trading days before New Year's and exit on the first opening of the new year; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_bond_projected", "&ZB", "Larry Williams, Commodity Timing Vol. 29 No. 9 (September 1995 by its volume number) p.2-3: buy at the projected low when the open is below it (any day), sell at the projected high when the open is above it (Mon/Wed/Thu), bailout and a $750 stop, bonds 1977-1994; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwnl_cti_bonds", "&ZB", "Larry Williams, Commodity Timing letter Jun 1992 p.2-3, \"Building a bond system\": buy stop at the high + 60% of the day's range, sell stop at the low - 90%, always long or short, $3,250 / $750 stops, $50 per trade; run on the Norgate T-bond continuous contract (R4 #293 (1), (3)), lane F1D."),
    ("lwicw_bond_tdw", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.33-35: T-bond trade-day-of-week and trade-day-of-month studies (buy the open, first profitable opening), with and without the gold filter (gold below its close 25 days earlier); run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), review B2), lane F1D."),
    ("lwicw_bond_tdw_gold", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.33-35: T-bond trade-day-of-week and trade-day-of-month studies (buy the open, first profitable opening), with and without the gold filter (gold below its close 25 days earlier); run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), review B2), lane F1D."),
    ("lwicw_bond_tdom", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.33-35: T-bond trade-day-of-week and trade-day-of-month studies (buy the open, first profitable opening), with and without the gold filter (gold below its close 25 days earlier); run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), review B2), lane F1D."),
    ("lwicw_bond_tdom_gold", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.33-35: T-bond trade-day-of-week and trade-day-of-month studies (buy the open, first profitable opening), with and without the gold filter (gold below its close 25 days earlier); run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), review B2), lane F1D."),
    ("lwicw_sp_first_of_month", "&SP", "Larry Williams, Inner Circle Workshop notes (2000) p.43: buy the S&P open of the first trading day of every month, 2-day exit, 90%-of-range stop (open entry and next-day stop from LTS p.148); run on the Norgate S&P 500 contract, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwicw_sp_oops_bonds", "&SP", "Larry Williams, Inner Circle Workshop Book1 (2000) p.54, Oops! revisited: S&P Oops! buys and sells with trend and T-bond filters, bailout and a $3,500 stop from the day after entry, 01/01/83-12/23/98; run on the Norgate S&P 500 contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwicw_sp_tdw_bonds", "&SP", "Larry Williams, Inner Circle Workshop notes (2000) p.38-43: S&P trade-day-of-week / trade-day-of-month studies and first-of-month trades filtered by the T-bond trend; run on the Norgate S&P 500 contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwicw_sp_tdom_bonds", "&SP", "Larry Williams, Inner Circle Workshop notes (2000) p.38-43: S&P trade-day-of-week / trade-day-of-month studies and first-of-month trades filtered by the T-bond trend; run on the Norgate S&P 500 contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwicw_sp_month_day1_bonds", "&SP", "Larry Williams, Inner Circle Workshop notes (2000) p.38-43: S&P trade-day-of-week / trade-day-of-month studies and first-of-month trades filtered by the T-bond trend; run on the Norgate S&P 500 contract with the Norgate T-bond contract as Data2, published 1982-04-21..1995-07-31 (R4 #293 (1), #330), lane F1D."),
    ("lwicw_bond_month_day1", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.43: T-bond first-trading-day-of-the-month trades (3-day exit, $1,400 stop), with and without the gold filter; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), (3)), lane F1D."),
    ("lwicw_bond_month_day1_gold", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.43: T-bond first-trading-day-of-the-month trades (3-day exit, $1,400 stop), with and without the gold filter; run on the Norgate T-bond continuous contract with the Norgate gold contract as Data2 (R4 #293 (1), (3)), lane F1D."),
    ("lwicw_bond_holidays", "&ZB", "Larry Williams, Inner Circle Workshop notes (2000) p.34-35: the T-bond holiday trades (open or close entries a set number of trading days before or after 8 US holidays, $1,400 stop, first profitable opening), DAY T-BONDS 01/10/78-07/06/99; run on the Norgate T-bond continuous contract ($1,400 = 1.4 points; R4 #293 (1), (3)), lane F1D."),
    ("lwlts_oops_buy_bonds", "&ZB", LWB),
    ("lwlts_oops_sell_bonds_wed", "&ZB", LWB),
    ("lwlts_oops_buy_bonds_ma9", "&ZB", LWB),
    ("lwlts_oops_sell_bonds_ma9", "&ZB", LWB),
    ("lwlts_gsv_bonds", "&ZB", LWB),
    ("lwlts_month_day1_bonds", "&ZB", LWB10),
    ("lwlts_tdm18_gold_bonds", "&ZB", LWB10),
    ("lwlts_tdm22_gold_bonds", "&ZB", LWB10),
    ("lwlts_tdm12_sell_bonds", "&ZB", LWB10),
    ("lwlts_tdm12_sell_gold_bonds", "&ZB", LWB10),
    ("lwlts_talon_bondfilter", "&SP", LWSPB),
    ("lwlts_gsv_sp", "&SP", LWSPB),
    ("lwlts_gsv_sp_monday", "&SP", LWSPB),
    ("lwlts_month_day1_sp_bonds", "&SP", LWSPB),
    ("lwlts_bonds_channel_bstop", "&SP", LWSPB),
    ("lwlts_bonds_channel_sstop", "&SP", LWSPB),
    ("lwlts_bonds_8day", "&ZB", "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999) p.212-213, the August 1997 letter: buy the close when it is above the close 8 days ago, $850 stop, $3,500 target, T-bond futures since 1977 with $50 commission and slippage; run on the Norgate T-bond continuous contract ($850 = 0.85 point, $3,500 = 3.5 points at $1,000 per point; R4 #293 (1), (3)), lane F1D."),
    ("lwnl_jan97_list", "&KC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jan97_list", "&GC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jan97_list", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jan97_list", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jan97_list", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jan97_list", "&ZW", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jan97_bonds", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&KC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&GC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&6J", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr96_list", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_wheat_sep_td1_5_buy", "&ZW", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_ho_mar_buy", "&HO", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_bonds_oct", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&LE", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&CC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&CT", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&KC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&SI", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&ZS", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&SB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&HO", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&ZW", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_apr97_7day", "&GC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&LE", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&CT", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&ZC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&KC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&SI", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&ZS", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&SB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&ZW", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&GC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&HO", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&CC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_may97", "&6J", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&LE", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&CT", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&SB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&CC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&ZC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&KC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jul97_7day", "&ZS", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&CC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&CT", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&SB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_sep97_7day", "&ZS", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&LE", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&CC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&CT", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&ZC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&SI", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&ZS", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&SB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&ZW", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&GC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&6J", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&HO", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_jun97_7day", "&KC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&LE", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&CC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&CT", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&GC", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_nov97_7day", "&SB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&LE", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&HG", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&6S", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&6B", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&HO", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&ZB", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&OJ", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&SI", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
    ("lwnl_dec97_7day", "&6J", "Larry Williams, Commodity Timing newsletters 1993-1997 (monthly seasonal trading-day table, see the card): each row runs on the Norgate continuous contract of the market the letter traded, as a labelled #340 adaptation (back-adjusted series vs the CSI contract file; R4 #367 (2)), the letter's dollar stops at the market's own US$ per point, lane O5 (R4 #375: one card per printed table)."),
];
/// Lane P1: two-leg spreads on two continuous contracts, run in the first contract's context.
const CARDS_P1: &[(&str, &str, &str)] = &[("vvbats_spread", "&ES", "Benjamin Van Vliet, Building Automated Trading Systems (Academic Press 2007) ch.46 p.290-301 (Spreader_Example: spread = -1 x ES + 2 x NQ, z of the last 30 spread prices, |z| > 2 entry, target z = 0, stop 4 ES ticks): run on the Norgate E-mini S&P 500 continuous contract with the Norgate E-mini Nasdaq-100 contract as the second leg, joined by exact date, daily closes instead of bid/ask quotes (R4 #293 (1), #297), lane P1.")];
/// (traded contract, second leg): the second leg's back-adjusted and unadjusted closes are attached to the traded contract's
/// context as `<sym>.Close` / `<sym>.RAW.Close` (extra series: exact date, NaN where it has no bar).
pub const LEG2: &[(&str, &str)] = &[("&ES", "&NQ")];
pub fn leg2_series(data: &BTreeMap<String, Vec<Row>>, extra: &mut BTreeMap<(String, String), BTreeMap<String, f64>>) {
    for (a, b) in LEG2 {
        let (Some(ma), Some(mb)) = (MARKETS.iter().find(|m| m.sym == *a), MARKETS.iter().find(|m| m.sym == *b)) else { continue };
        let (ta, tb) = (ticker(ma), ticker(mb));
        let Some(rows) = data.get(&tb) else { continue };
        extra.insert((ta.clone(), format!("{b}.Close")), rows.iter().map(|r| (r.date.clone(), r.close)).collect());
        if let Some(raw) = extra.get(&(tb, "RAW.Close".to_string())).cloned() { extra.insert((ta, format!("{b}.RAW.Close")), raw); }
    }
}
/// Lane PF: Saitta (S&C V14:3) on the T-bond; Abel (S&C V21:10) on each Figure 3 contract held (the regular Nasdaq-100 contract is
/// not held: its E-mini, which the article names, stands in).
const ABEL: &str = "Phil Abel, Diversification And Your Portfolio, S&C V21:10 p.20-31 (Figure 3: 16 US futures, 1995-2002): the printed SMA 25/50/100 system with the 4-standard-deviation hard stop on this Norgate continuous contract (R4 #293 (1)), lane PF.";
const ANDRO: &str = "Andromeda (andromedafutures.com), Open Code.txt + The Trading Plan (2002): the vendor's TradeStation code on this Norgate continuous contract of the recommended 8-market portfolio (back-adjusted daily bars, BigPointValue = the contract's US$ per point on the bar's date, R4 #293 (1), (3)), lane PF.";
const CARDS_PF: &[(&str, &str, &str)] = &[
    ("scbrower_long", "&SP", "William Brower, The S&P 500 Seasonal Day Trade, S&C V14:8 p.338-342: the buy patterns with their DoWinMo filters on the Norgate continuous S&P 500 contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("scbrower_short", "&SP", "William Brower, The S&P 500 Seasonal Day Trade, S&C V14:8 p.338-342: the sell patterns with their DoWinMo filters on the Norgate continuous S&P 500 contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("andro_andromeda", "&6S", ANDRO), ("andro_andromeda", "&CL", ANDRO), ("andro_andromeda", "&ZN", ANDRO), ("andro_andromeda", "&ZC", ANDRO),
    ("andro_andromeda", "&6J", ANDRO), ("andro_andromeda", "&DX", ANDRO), ("andro_andromeda", "&GE", ANDRO), ("andro_andromeda", "&CT", ANDRO),
    ("dgnl_spi_12_10", "&YAP", "A. Gibbs in Daryl Guppy's newsletter 01/09/2000 p.5-6 (Testing SPI Breakouts, 12-day high / 10-day low): run on the Norgate continuous SPI contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("dgnl_spi_seasonal_q1", "&YAP", "A. Gibbs in Daryl Guppy's newsletter 29/09/2000 p.13-14 (Seasonality And Trading, January-March dates): run on the Norgate continuous SPI contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("nfhp_quadram_ct", "&SP", "Nelson Freeburg, Quadram (Ground-Up / TAG XVIII 2000, Fig. 44-46): countertrend mode with the book's $500 stops at its own $250 per point, on the Norgate continuous S&P 500 contract (R4 #293 (1), (4)), lane PF."),
    ("nfmt_quadram_tbond", "&SP", "Nelson Freeburg, Mechanical Timing Systems (TAG 21, 1999) Fig. 41-43: the Quadram system with the T-Bond filter on the Norgate continuous S&P 500 contract, Norgate T-bonds as the filter market (R4 #293 (1), (4)), lane PF."),
    ("scchvid_ravi", "&SP", "Tushar Chande, Adapting Moving Averages To Market Volatility, S&C V.10:3 p.108-114: RAVI on weekly S&P closes with the article's 1980s reference deviations used literally on the Norgate continuous S&P 500 contract (R4 #293 (1), (4)), lane PF."),
    ("dgnl_spi_dow_bonds", "&YAP", "A. Gibbs in Daryl Guppy's newsletter 18/08/2000 p.25-26 (Disproving Random Walk In The SPI): the day-of-week open-to-close study with the 3-year / 10-year bond 5-day-high filter options, on the Norgate continuous SPI contract (R4 #293 (1)), lane PF."),
    ("dgnl_spi_breakout", "&YAP", "A. Gibbs in Daryl Guppy's newsletter 25/08/2000 p.8-9 (SPI Breakouts): run on the Norgate continuous SPI contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("dgnl_spi_dom", "&YAP", "A. Gibbs in Daryl Guppy's newsletter 08/09/2000 p.20-22 (Day of the Month SPI rules): run on the Norgate continuous SPI contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("ftm_rg_intermarket", "&ZN", "Murray Ruggiero, What makes a system a winner, Futures Magazine May 2002 p.59: the silver / 10-year T-note intermarket rule on the Norgate continuous 10-year T-note contract with Norgate silver as the second market (R4 #293 (1)), lane PF."),
    ("scsaitta_volma", "&ZB", "Alex Saitta, A Price- And Volume-Based System, S&C V14:3 p.103-105: the T-bond 20-day moving average with the volume condition on the Norgate continuous T-bond contract, back-adjusted daily bars (R4 #293 (1)), lane PF."),
    ("scabeldiv_sma", "&6J", ABEL),
    ("scabeldiv_sma", "&6S", ABEL),
    ("scabeldiv_sma", "&GC", ABEL),
    ("scabeldiv_sma", "&SI", ABEL),
    ("scabeldiv_sma", "&SP", ABEL),
    ("scabeldiv_sma", "&NQ", ABEL),
    // ("scabeldiv_sma", "&CL"): not run: a crude trade held through 2020-04-20 (the short of 2020-02-27 at 47.09) is priced below zero in the contract held at entry (its mark is -38.32 on 2020-04-20, exit -15.84), so the engine's trade validation refuses the whole run
    ("scabeldiv_sma", "&NG", ABEL),
    ("scabeldiv_sma", "&ZC", ABEL),
    ("scabeldiv_sma", "&ZW", ABEL),
    ("scabeldiv_sma", "&CC", ABEL),
    ("scabeldiv_sma", "&SB", ABEL),
    ("scabeldiv_sma", "&CT", ABEL),
    ("scabeldiv_sma", "&KC", ABEL),
    ("scabeldiv_sma", "&ZN", ABEL),
    ("scabeldiv_sma", "&GE", ABEL),
];
/// Lane PH: WaveRider on the manual's portfolio; CL CT GC HG NG 6S SI only inside the manual's window (BOOK_WINDOW), 6J KC GE held (HELD).
const WR: &str = "longtermtrading.com (Alan Pryor), WaveRider System Manual v1.02a (2002) Sec. V-VI with the vendor's weekly trade lists (MoneyManagement/WR-W-*.xls, 21 commodities 1970-2002): run on this Norgate continuous contract of the manual's portfolio, weekly bars from the back-adjusted daily bars, US$ stops at the contract's US$ per point on the trade date (R4 #293 (1), (3), (4)), lane PH.";
const JC: &str = "J. Curtis package of TradeStation systems (USB HDD 1/TradeStation Systems & Indicators/J.Curtis Package of Systems for TS/Codes.rar -> Codes.txt): the block's code on the Norgate continuous contract of the market it is named for, back-adjusted daily bars (R4 #293 (1)), lane PH.";
/// Lane D2 (16 Nov 2026, R4 #340): Hirsch & Person's Top Percentage Plays on the Norgate continuous contract of each market.
const HCTA: &str = "Jeffrey A. Hirsch & John L. Person, Commodity Trader's Almanac 2010 p.126-127 (Top Percentage Plays: enter at the close of the Nth trading day of a month in the named contract month, exit at the close a fixed number of trading days later): declared adaptation (R4 #340) on the Norgate continuous contract of the same market instead of the named contract month (R4 #293 (1))";
const AZTL: &str = "Keith Fitschen, Aztec (Open Code.txt, TradeStation code from the research share 'TradeStation Systems & Indicators'): the code names no market; declared adaptation (R4 #340) on the Norgate E-mini S&P 500 continuous contract, BigPointValue US$50 (R4 #293 (1), (3))";
const PRCP: &str = "Martin J. Pring, The All-Season Investor (1992) p.101: the printed two-leg rule (3-month commercial-paper yield below its 12-month average and the S&P Composite above its 12-month average); declared adaptation (R4 #340) on the Norgate S&P 500 continuous contract with the Norgate Eurodollar contract (&GE) as the money-market rate, 100 minus its close (R4 #293 (1))";
const RGYT: &str = "Futures Magazine, Nov-Dec 2001, Ruggiero 'Game theory' (200111 PDF 64 p.62; code 200112 PDF 56 p.56): the yen / T-bill intermarket rule (yen close below its 4-day average and Data2 above its 20-day average: buy at the open; mirror: sell short); declared adaptation (R4 #340) on the Norgate yen continuous contract with the Norgate Eurodollar contract (&GE) as Data2 in place of T-bill futures (R4 #293 (1))";
const KFFX: &str = "Vivanti & Kaufman, Global Equity Investing (1997) Ch.4 p.121 (hedge the currency when its price moves above the 10-week high, lift the hedge below the 10-week low): declared adaptation (R4 #340) on the Norgate US Dollar Index continuous contract (&DX) in place of the book's foreign-exchange rates per dollar (R4 #293 (1))";
const CARDS_D2: &[(&str, &str, &str)] = &[("kfgei_fx_hedge", "&DX", KFFX), ("ftm2_rg_yen_tbill", "&6J", RGYT), ("mpasi_cp_sp_ma12", "&SP", PRCP), ("tscom_aztec", "&ES", AZTL), ("hcta_30_year_bond_feb_short", "&ZB", HCTA), ("hcta_30_year_bond_apr_long", "&ZB", HCTA), ("hcta_30_year_bond_jun_long", "&ZB", HCTA), ("hcta_30_year_bond_nov_short", "&ZB", HCTA), ("hcta_british_pound_mar_long", "&6B", HCTA), ("hcta_british_pound_may_short", "&6B", HCTA), ("hcta_british_pound_jun_long", "&6B", HCTA), ("hcta_british_pound_sep_long", "&6B", HCTA), ("hcta_british_pound_dec_short", "&6B", HCTA), ("hcta_cattle_may_short", "&LE", HCTA), ("hcta_cattle_jun_long", "&LE", HCTA), ("hcta_cocoa_mar_short", "&CC", HCTA), ("hcta_cocoa_jun_long", "&CC", HCTA), ("hcta_cocoa_jul_short", "&CC", HCTA), ("hcta_cocoa_aug_long", "&CC", HCTA), ("hcta_cocoa_sep_short", "&CC", HCTA), ("hcta_cocoa_nov_long", "&CC", HCTA), ("hcta_coffee_may_short", "&KC", HCTA), ("hcta_coffee_aug_long", "&KC", HCTA), ("hcta_copper_may_short", "&HG", HCTA), ("hcta_copper_dec_long", "&HG", HCTA), ("hcta_corn_jun_short", "&ZC", HCTA), ("hcta_corn_oct_long", "&ZC", HCTA), ("hcta_crude_oil_feb_long", "&CL", HCTA), ("hcta_crude_oil_apr_long", "&CL", HCTA), ("hcta_crude_oil_sep_short", "&CL", HCTA), ("hcta_euro_jan_short", "&6E", HCTA), ("hcta_euro_mar_short", "&6E", HCTA), ("hcta_euro_sep_long", "&6E", HCTA), ("hcta_euro_oct_long", "&6E", HCTA), ("hcta_lean_hogs_nov_long", "&HE", HCTA), ("hcta_natural_gas_feb_long", "&NG", HCTA), ("hcta_natural_gas_jul_long", "&NG", HCTA), ("hcta_silver_feb_short", "&SI", HCTA), ("hcta_silver_may_short", "&SI", HCTA), ("hcta_silver_oct_short", "&SI", HCTA), ("hcta_soybeans_feb_long", "&ZS", HCTA), ("hcta_soybeans_jun_short", "&ZS", HCTA), ("hcta_soybeans_oct_long", "&ZS", HCTA), ("hcta_sugar_feb_short", "&SB", HCTA), ("hcta_sugar_nov_short", "&SB", HCTA), ("hcta_swiss_franc_aug_long", "&6S", HCTA), ("hcta_swiss_franc_nov_long", "&6S", HCTA), ("hcta_swiss_franc_dec_short", "&6S", HCTA), ("hcta_wheat_jan_short", "&ZW", HCTA), ("hcta_wheat_jun_long", "&ZW", HCTA), ("hcta_yen_feb_long", "&6J", HCTA), ("hcta_yen_mar_short", "&6J", HCTA), ("hcta_yen_oct_short", "&6J", HCTA)];
const STAD9N: &str = "Omega Research, STAD Vol 9 (1999) ch.7 p.82-84 (Hans Stimming, DJ vs. Nikkei): the printed signal 'If Close[1] of Data2 < Close of Data2 Then Buy Next Bar at Open Else Sell Next Bar at Open', always in the market. DECLARED ADAPTATION (R4 #340), UNVERIFIED: the book trades the Nikkei 225 index (Data1) with the Dow Jones (Data2) from 1/1/98; the vault holds no Nikkei cash index, so this card trades the Norgate Nikkei 225 Dollar continuous futures (&NKD, the same index, 1990-2020, back-adjusted daily bars) and reads the Dow Jones Industrial Average close from Norgate $DJI as Data2. Four unstated details (honest count, R4 #339/#343), each a labelled reading: (1) a contract date without a Dow bar keeps the last Dow bar and Close[1] stays the Dow bar before it (TradeStation Data2; 8 of 7,558 dates are holidays, and the 4 dates after the Dow file ends on 2020-09-04 are excluded: no signal); (2) a Dow bar older than 5 contract bars is missing data: no signal; (3) the run starts at the first bar with two Dow bars; (4) one unit, no costs. The reversal fills at the next &NKD session open (US$ Globex hours, not the Tokyo open): part of the adaptation. The book prints no trade count or profit (61% profitable only, from an image), so there is no #168 comparison. Market entries at the open with no stop: no same-day order question (#240 = 0).";
const STAD12S: &str = "Omega Research, STAD Vol 12 (1999) ch.6 p.97-106, Seems Kinda Shifty: the printed TradeStation code (Price > SlowAvg: Buy next bar at FastAvg + 1 point stop; Price < SlowAvg: Sell at FastAvg - 1 point stop; the cross-comparison exits; Dllr Risk Trailing) with the book's own crude-oil inputs (p.105: fast 40, slow 80, dollar risk stop $1,000 for longs and $500 for shorts, daily 1/4/88-1/27/00, no costs), run on the Norgate crude oil continuous contract (back-adjusted daily bars; US$1,000 per 1.00, so $1,000 = 1.0 and $500 = 0.5). DECLARED ADAPTATION (R4 #340), UNVERIFIED. Four unstated details (honest count, R4 #339/#343), each a labelled reading: (1) '1 point' = one tick of the contract (0.01, decision #57); (2) SetDollarTrailing is read as a stop at the entry fill plus the maximum favourable excursion (bar highs for longs, lows for shorts) minus the amount; (3) that excursion counts from the entry bar after the fill and the stop is active the next bar; (4) window: the Norgate history 1983-03-30 to 2020-04-17 (the run ends before the negative WTI settlement of 2020-04-20, futures::POSITIVE_RAW_ONLY) is run and the book's window 1/4/88-1/27/00 is compared. #168 (book window 1/4/88-1/27/00, no costs): our run gives 549 trades against the book's 200, 38.3% winners against 29%, $76,015 against $58,959: it does not reproduce the book, so the reading of the trailing stop may differ from the book's. #240: a stop entry and the trailing stop can fall on one daily bar; measured with the two bar paths, 60 of 3,354 trades (1.8%) over 1983-2020-04-17 and 23 of 549 (4.2%) in the book window differ, under the 5% limit; no crude minute bars exist.";
const JKGT: &str = "Joe Krutsinger, Building Winning Trading Systems (seminar manual, Dec 1997) p.12-13, Quick System Gettess30 (printed TradeStation code: If MRO(Close >= Close[1], LEConsec 2, 1) = -1 and O of tomorrow < C Then Buy at Market; If MarketPosition = 1 and O of tomorrow > EntryPrice Then ExitLong at Market; Money Management stop $4,000; long only, no costs entered here), run on the Norgate S&P 500 continuous contract (back-adjusted daily bars). The book tests S&P 500 futures 01/05/87-12/26/97, which spans the contract change from US$500 to US$250 a point (Nov 1997) and the Norgate &SP open that stops being the pit open in 1995 (R4 #330), so only 1982-04-21..1995-07-31 is published (mhstp::OPEN_WINDOW, as stad10_mwt), where the stop is exactly 8.0 points. DECLARED ADAPTATION (R4 #340), UNVERIFIED. Four card-specific unstated details (honest count, R4 #339/#343), each a labelled reading: (1) the $4,000 money-management stop is converted at the contract's US$500 per point (8.0 points), which holds throughout the published window; (2) the stop is armed from the entry fill, also on the entry bar; (3) 'O of tomorrow' in the entry and exit tests is read as the next bar's open, known when the market order fills there; (4) positions open and close inside the selected window (an open trade is marked at the last close). Engine conventions (labelled, not counted): a stop the bar opens through fills at that open; market orders fill at the open. #240: entries and the signal exit are market orders at the open and the only other order is one stop below the entry, so no bar has two orders whose order the daily bar cannot settle (0%).";
const STAD6B: &str = "Omega Research, STAD Vol 6 (1998) ch.2 p.34-41, DMA Channel & Range Leaders: the printed TradeStation code (UpperAvg = Average(High,20)[5], LowerAvg = Average(Low,20)[5], ExitAvg = Average(MedianPrice,20)[5]; Range Leader buy or sell on the close beyond the channel; ExitAvg stop for the first 5 bars, then the channel stop) with the book's own British Pound inputs (p.38: $900 money-management stop, $100 breakeven, $600 dollar-risk trailing, daily 10/96-10/98, one contract), run on the Norgate British pound continuous contract (back-adjusted daily bars; US$62,500 per 1.00, so $900 = 0.0144, $100 = 0.0016, $600 = 0.0096). DECLARED ADAPTATION (R4 #340), UNVERIFIED. Four unstated details (honest count, R4 #339/#343), each a labelled reading: (1) '1 point' in 'UpperAvg - 1 point' = one tick of the contract (decision #57); (2) the breakeven floor and the dollar-risk trailing stop are read from the maximum favourable excursion (bar highs for longs, lows for shorts), evaluated at each close; (3) stop timing: the money-management stop is live from the entry fill on the entry bar, the excursion counts the entry bar and the breakeven and trailing stops act from the next bar; (4) window: the Norgate history 1979-03-20 to 2020-09-11 is run and the book window 10/96-10/98 is compared. Entry on the close of the signal bar is the vault's default fill convention. Engine vs the independent reference (authors/relax-339/S1/w/dm_ref.py: the TradeStation bar-path simulator of authors/stad/admission/stad_ref.py plus the system written from the printed code, reading the Norgate CSVs): 0 mismatches in 2,111 trades over three windows. #240 (two bar paths, no minute bars): 0 of 1,301 trades over 1979-2020 and 0 of 69 in the book window. #168 (book window, no costs): our run gives 69 trades, 32% winners, $2,432 against the book's 59 trades, 86% winners, $13,637: it does not reproduce the book, so the reading of the stops may differ from the book's.";
const STAD13K: &str = "Omega Research, STAD Vol 13 (2000) ch.5 p.47-58, DMA and Range Leaders (revisited): the printed TradeStation code (UpperBand = Average(High,50)[10], LowerBand = Average(Low,50)[10]; Range Leader and Close beyond the band: Buy next bar at High + 1 point stop, Sell next bar at Low - 1 point stop) with the book's own optimised Coffee inputs (p.56: StopLoss $3,000, BreakevenFloor $3,000, DllrRiskTrailing $5,000, DMAvgLength 50, Displacement 10), run on the Norgate coffee continuous contract (back-adjusted daily bars; US$375 per 1.00 = one cent a pound, so $3,000 = 8.0 and $5,000 = 13.33). DECLARED ADAPTATION (R4 #340), UNVERIFIED. Four unstated details (honest count, R4 #339/#343), each a labelled reading: (1) '1 point' = one tick of the contract (0.05, decision #57); (2) the breakeven floor and the dollar-risk trailing stop are read from the maximum favourable excursion (bar highs for longs, lows for shorts), evaluated at each close; (3) stop timing: the stop loss is live from the entry fill on the entry bar, the excursion counts the entry bar and the breakeven and trailing stops act from the next bar; (4) window: the book prints no dates for its coffee test (the 1/95-4/00 coffee range printed for MRTS in the same volume is another system), so the whole Norgate history 1978-12-14 to 2020-09-11 is run. Engine vs the independent reference (authors/relax-339/S1/w/kc_ref.py, same simulator as dm_ref.py): 0 mismatches in 529 trades over three windows. #240 (two bar paths, no coffee minute bars): 4 of 322 trades (1.2%) over 1978-2020, 2 of 47 (4.3%) in 1995-2000, under the 5% limit. #168: not testable, no window is printed; for information the book's 81 trades, 52% winners, $91,152 against our 322 trades, 34% winners, $149,756 over the whole history: it does not reproduce the book.";
/// Lane S1 (17 Nov 2026, R4 #339/#340/#343 second opinion): the book's own futures tests of two held Stad cards.
const CARDS_S1: &[(&str, &str, &str)] = &[("stad6_dmachan", "&6B", STAD6B), ("stad13_dmarl", "&KC", STAD13K)];
/// Lane V5 (19 Nov 2026, R4 #367 (2)): four cards the book tested on a futures market, admitted on the Norgate continuous contract of that market.
const V5_TN: &str = "Futures & Options Trader, Jan 2009 p.9 (Tables 1-2, Fig 3): T-note pullback on 10-year T-note futures 2001-12-31..2009-01-02, long 7 days / short 2 days, close fills; run on the Norgate 10-Year T-Note continuous contract (&ZN), no point thresholds. Printed trades and win rate only (no dollars). DECLARED ADAPTATION (R4 #340, #367 (2)), UNVERIFIED unless the whole printed result passes: continuous back-adjusted contract in place of the magazine's contract file.";
const V5_RAVI: &str = "Tushar Chande, Beyond Technical Analysis (1997) Table 4.4 p.98: 65sma-3cc with RAVI 0.5 and a $1,000 stop on S&P 500 futures 4/82-7/95; run on the Norgate S&P 500 continuous contract (&SP), whose first bar is 1982-04-21. The $1,000 stop is 2.0 index points at the contract's own US$500 a point (p.stop_pts=2, chbta2 note), printed settings are NOT the card defaults (RAVI 1.0, no stop). Published only to 1995-07-31: from August 1995 Norgate's &SP open is not the pit open (R4 #330) and this card enters at the next open. DECLARED ADAPTATION (R4 #340, #367 (2)), UNVERIFIED unless the whole printed result passes.";
const V5_FPS: &str = "Omega Research, STAD Vol 6 (1998) ch.4 p.70-79, First Pullback (after Linda Raschke): the printed TradeStation code (MACD 4/10, signal 16, ATR 10, 1.25 ATR entry stop, 2.0 ATR stop, CTrendLow - 1 point stop) on the book's own British pound test 6/93-11/98; run on the Norgate British pound continuous contract (&6B, US$62,500 per 1.00, '1 point' = one tick 0.0002). The Format-dialog stops the book enabled are not printed and not modelled. DECLARED ADAPTATION (R4 #340, #367 (2)), UNVERIFIED unless the whole printed result passes.";
const V5_SPI: &str = "Michael Johnson, Sign Post Trading, in Stephen Pierce (ed.), Amazing Trading Plans (2004) PDF p.60-69: the 3-day moving-average changeover on SPI 200 futures, 30 Mar-28 Apr 2004; run on the Norgate ASX SPI 200 continuous contract (&YAP, SPI points, no USD value). The printed +25 / -20 SPI-point target and stop are in the market's own points but the card does not model them (held), so the printed T1..T6 points (+25, +25, -20, +1, -4, +25) cannot be reproduced by the stop-and-reverse reading. DECLARED ADAPTATION (R4 #340, #367 (2)), UNVERIFIED.";
const V5_PIT_WHY: &str = "from August 1995 Norgate's &SP open is not the pit open (R4 #330) and this card enters at the next open, so only the 1982-04-21..1995-07-31 part of the book's 4/82-7/95 test is published";
/// Q430 (K3, R4 #340/#367 (2)/#368, 27 Nov 2026): cards whose source trades a futures market the vault holds (Norgate continuous contracts) that were not admitted to the futures tickers (stale 'futures not held' blockers; list authors/verify-1127/Q428-extra.tsv). Same method as CARDS_Q428: they keep every admission they already had and ALSO run on their one futures contract; entries and stops that read the open are limited to the pit-open window (WINDOW_Q430).
const CARDS_Q430: &[(&str, &str, &str)] = &[
    ("lwcmc_turtle_20_10", "&SP", "Larry Williams, Long-Term Secrets / Commodity Cycles Workshop p.7.4-7.5: the 20-day breakout / 10-day exit (all signals, no stop, no filter) on S&P 500 futures 'since the inception of trading in 1982' (226 trades, 33% winners, net -$142,670; end of window not printed); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); stop fills read the open, so only the pit-open part to 1995-07-31 is published."),
    ("ss_study_channel_2period_sar", "&SP", "Street Smarts Appendix A.20 (Moore Research Center): the two-bar channel stop-and-reverse study on S&P futures 86H-95U (705 trades, 39%, $79 a contract); run on the Norgate S&P 500 continuous contract (&SP); stop fills read the open, so only the pit-open part to 1995-07-31 is published."),
    ("stwds_obv30_75", "&SP", "Sullivan, Timmermann and White, Data-Snooping, Technical Trading Rule Performance, and the Bootstrap (1997/1999) Table VI p.13: the on-balance-volume moving-average rule on S&P 500 futures 1984-1996 (43 trades, 22 long / 21 short, 22 of 43 winners, 3.00% per trade, 9.4% a year); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21; its own volume), close-only, so no pit-open limit."),
    ("btp_triple_day_pullback_adx25", "&SP", "Connors, Best Trading Patterns I & II (PTJ 1998/1999), Test 1: the triple-day pullback with the ADX 25 filter, one row per market of 15 futures 'this decade' (~1990-98); the S&P row (42 trades, 57%) is the market run here on the Norgate S&P 500 continuous contract (&SP); close entries and a 2-day exit, so no pit-open limit; the window is not printed exactly."),
    ("btp_triple_day_pullback_adx30", "&SP", "Connors, Best Trading Patterns I & II (PTJ 1998/1999): the triple-day pullback with the ADX 30 filter, one row per market; the S&P row (32 trades, 56%) is the market run here on the Norgate S&P 500 continuous contract (&SP); close entries and a 2-day exit, so no pit-open limit; the window is not printed exactly."),
];
const WINDOW_Q430: &[(&str, &str, &str, &str, &str)] = &[("hfm_chadtp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ptjmt_trin_thrusts", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ats_padi", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ats_trin_thrust", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwcmc_turtle_20_10", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ss_study_channel_2period_sar", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY)];
/// R4 #423 (Q433): cards whose percent-of-price levels are taken on the entry contract's raw price on a Norgate futures context (fut1::norgate_scope sets the offsets for them only).
pub const PERCENT_RAW: &[&str] = &["lebfut_bigdipper", "ptjmt_trin_thrusts", "ats_trin_thrust", "ats_padi", "ts247_long", "ts247_short", "ts247_oct_apr", "mhp_ftse_3_20040712", "mhp_ftse_10_20040730", "mhp_ftse_5_20040922", "mhp_ftse_5_20041019", "mhp_ftse_12_20040917", "mhp_ftse_3_20041007", "mhp_ftse_12_20040930", "mhp_ftse_12_20040728"];
pub fn percent_raw(id: &str) -> bool { PERCENT_RAW.contains(&id) }
pub fn is_dual(id: &str) -> bool { DUAL.contains(&id) || DUAL_Q430.contains(&id) || PERCENT_RAW.contains(&id) || DUAL_Q455.contains(&id) }
pub const DUAL_Q430: &[&str] = &["lebfut_bigdipper", "hfm_chadtp", "lwcmc_turtle_20_10", "ss_study_channel_2period_sar", "stwds_obv30_75", "btp_triple_day_pullback_adx25", "btp_triple_day_pullback_adx30"];
/// Q455 (K3, R4 #430 (c), 30 Nov 2026): cards whose book prints results on S&P 500 / US T-bond futures, admitted to that Norgate contract
/// (Q428 method: every existing admission is kept, DUAL). List authors/verify-1127/Q455-K3.tsv.
const CARDS_Q455: &[(&str, &str, &str)] = &[
    ("agtsic_expiry", "&SP", "Ruggiero Ch.4 p.41: the options-expiry disturbance trade on S&P 500 futures 4/1982-4/1997 (66 trades, net $122,530); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21), closes only, so no pit-open limit; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ch_65sma3cc", "&SP", "Chande, Beyond Technical Analysis Table 4.2 p.81: 65sma-3cc on S&P 500 futures 9/82-7/95 (101 trades, 24%); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("cwin_window_two_rule_exit_test", "&ZB", "Connors window two-rule exit test p.32: US T-Bond futures 01/05/1990-09/09/2002 (47 trades, 81%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("fot08_3bar", "&ES", "Futures & Options Trader Aug 2008 p.11: the improved three-bar pullback on E-mini S&P futures (55 trades, 60%); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997-09-09); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("fot08_nerves", "&ES", "Futures & Options Trader Oct 2008 p.27: Nerves of Steel on E-mini S&P futures Sep 1997-Sep 2003; run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997-09-09); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("pbwts_dow_oc", "&ZB", "Pardo/Brown Tables 8.4/8.5 p.178-179: open-to-close day-of-week trades on US bond futures 1982-3/2000 and 4/2000-4/2002; run on the Norgate US T-Bond continuous contract (&ZB); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("rgc_ga1723", "&ZB", "Ruggiero Table 20.5 p.304: genetic rule 1723 on T-bond futures 1986-94 (74 trades, 66%); run on the Norgate US T-Bond continuous contract (&ZB); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("scdkdmi_adx", "&SP", "Kaufman/D. K. DMI-ADX, S&C V.3:6: average of six S&P 500 futures contracts 1983-84; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21) (continuous, not the six single contracts); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jkbk_buy_monday_ts83", "&SP", "Krutsinger/TradeStation interview p.3-4: buy the Monday open, SetStopLoss $1,000, exit on close, @SP.P daily 04/21/82-04/15/08 (1,310 trades, 38.63%, net $323,375); the $1,000 stop is 2.0 points at the $500 per point of the pit era (the book quotes $250 after 1997); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jk36k_jk1_buy_monday", "&SP", "Krutsinger BWTS p.46: buy Monday open, $1,250 stop (2.5 points at $500 per point), exit at the close, S&P 500 futures 07/25/90-07/24/97, $55 commission (351 trades, 53%, net $102,795); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jkbwts_buymon1400", "&SP", "Krutsinger BWTS p.18-19: buy Monday open, $1,400 stop (2.8 points at $500), exit at the close, S&P 500 futures 01/05/87-12/26/97, $55 commission (549 trades, 52%, net $147,480); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("bab80_novapr", "&SP", "Babcock, The 80% Solution p.16-17: buy the Monday open of the first full week of November, hold to the last April Friday close, S&P futures Nov 1982-Apr 1997 (15 trades, 12 winners, $209,000, no costs); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("putg_gap", "&SP", "Table 3.15 p.74: gap-pullback day trade on 29 futures 1/1/77-6/30/99, S&P 500 row 44 trades a year, 56.2%, $30,113 total, no costs; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwpro_after_down", "&SP", "Larry Williams, Profits workbook p.57: buy the open after a down close, exit on the first profitable open or a $4,500 stop (9 points at $500) on S&P futures 1982-2002; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwpro_after_up", "&SP", "Larry Williams, Profits workbook p.57: buy the open after an up close, exit on the first profitable open or a $4,500 stop (9 points at $500) on S&P futures 1982-2002; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwpro_open_down", "&SP", "Larry Williams, Profits workbook p.57: buy the open on days that open below the prior close, exit on the first profitable open or a $4,500 stop (9 points at $500) on S&P futures 1982-2002; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwpro_open_up", "&SP", "Larry Williams, Profits workbook p.57: buy the open on days that open above the prior close, exit on the first profitable open or a $4,500 stop (9 points at $500) on S&P futures 1982-2002; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("fobisse_max", "&SP", "Futures & Options Trader Aug 2009 pp.10-12 (Table 1): the MAX weighted moving average with the S&P 500 set (85 bars, power 1.0), always in the market, next-open fills, no stops, optimised in-sample 1985-2000 (+$32,950) and out of sample 2000-2005 (-$36,750); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwicw_sp_tdom", "&SP", "Larry Williams, Inner Circle Workshop 2000 p.38 (S&P 500 Trading Rules): buy the open, TDOM 1 (buy the open of trading day 1 of the month), exit on the first profitable open/close or a $3,500 stop (7 points at $500, armed on the entry day), S&P futures, window not printed; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwicw_sp_tdw_tue", "&SP", "Larry Williams, Inner Circle Workshop 2000 p.38 (S&P 500 Trading Rules): buy the open, Tuesday, exit on the first profitable open/close or a $3,500 stop (7 points at $500, armed on the entry day), S&P futures, window not printed; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwicw_sp_tdw_wed", "&SP", "Larry Williams, Inner Circle Workshop 2000 p.38 (S&P 500 Trading Rules): buy the open, Wednesday, exit on the first profitable open/close or a $3,500 stop (7 points at $500, armed on the entry day), S&P futures, window not printed; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwicw_sp_tdw_thu", "&SP", "Larry Williams, Inner Circle Workshop 2000 p.38 (S&P 500 Trading Rules): buy the open, Thursday, exit on the first profitable open/close or a $3,500 stop (7 points at $500, armed on the entry day), S&P futures, window not printed; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwicw_sp_tdw_fri", "&SP", "Larry Williams, Inner Circle Workshop 2000 p.38 (S&P 500 Trading Rules): buy the open, Friday, exit on the first profitable open/close or a $3,500 stop (7 points at $500, armed on the entry day), S&P futures, window not printed; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwfc10_tdlm", "&SP", "Larry Williams, Forecast 2010 p.11-12: buy the open on the trading days left in the month 2/10/12/19/22/23 with the 200-day average rising and no outside day, exit on the first profitable open or a $3,500 stop, S&P 500 futures 1983-2009; the stop is 7 points at the pit-era $500 per point (the card default uses $250, 14 points); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("scwhite_weekly", "&SP", "Adam White, A Weekly S&P Trading System, S&C V.13:6 (June 1995) pp.233-237 and its MetaStock sidebar: weekly bars, buy a 5-week high while the 5-week low is above the 13-week low, exit on a retracement of the book's 0.5% from the 13-week highest low while the TAI is under 1.2, long or cash, next week's open; the article tested the S&P 500 weekly 4/1982-11/1991; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("scvks_ex_sep", "&SP", "Vakkur, Seasonality And The S&P 500, S&C V.14:6 p.242: avoid September (out at the August close, back at the September close), switches at the month-end close, cash earns nothing; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21), close fills so the whole series is published; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("scvks_nov_apr", "&SP", "Vakkur, Seasonality And The S&P 500, S&C V.14:6 p.242: in from the October close to the April close, switches at the month-end close, cash earns nothing; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21), close fills so the whole series is published; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("rgc_mom_first", "&6J", "Ruggiero, Cybernetic Trading Strategies ch.4 Table 4.13-4.14 pp.84-85: momentum precedes price (3-10 close oscillator, 32-bar high/low, next-open entry that reverses, 12-bar channel stop) on the Japanese yen, 8/2/76-6/28/96 (192 trades, 43%, avg $705.99, $50 costs); run on the Norgate yen continuous contract (&6J, from 1976-08-02); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lsfb_clincher", "&6S", "Stephens, Trading the 4 Bar Fact & THE CLINCHER, PDF pp.47-53: sign change of the square root of high x low, one-way trade at the next open and out at that day's close, Swiss franc (S6H7 1/24-2/12/2007 signals); run on the Norgate Swiss franc continuous contract (&6S); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("pbwts_ghost_trader", "&6E", "Krutsinger, Building Winning Trading Systems with TradeStation ch.6 pp.150-152: Ghost Trader (EMA 9/19 filter, RSI(9) crosses 70 / 30, trade only after a ghost loser, 20-bar channel stops), Euro FX 12/1/2000-5/1/2002 (4 closed trades, 50%, +$2,378); run on the Norgate Euro FX continuous contract (&6E); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("lwlts_mon_3day", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading (2nd ed.) ch.6 Table 6.5 pp.85-86: buy the Monday open and exit at the close three trading days later, no stop, S&P since 1982 (57% winners, avg $212); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("atmcsa_donchian_counter", "&6E", "CSA (Commodity Systems / Active Trader) binder Oct 2005 pp.21-22: Donchian counter-channel, long the next open when the 20-day lower channel line turns up, short when the upper line turns down, stop at the opposite channel line, Euro FX 1/1999-1/2005, one contract; run on the Norgate Euro FX continuous contract (&6E); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("atmcsa_tct_trend", "&6B", "CSA binder Dec 2005 pp.26-28: trend part of the trend/countertrend system (20-day stop breakout, reverse at the opposite 20-day channel, 3 x ATR(10) loss stop), the article tests BP/EC/JY/SF futures; run on the Norgate British pound continuous contract (&6B); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("atmcsa_tct_trend", "&6E", "CSA binder Dec 2005 pp.26-28: trend part of the trend/countertrend system (20-day stop breakout, reverse at the opposite 20-day channel, 3 x ATR(10) loss stop), the article tests BP/EC/JY/SF futures; run on the Norgate Euro FX continuous contract (&6E); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("atmcsa_tct_trend", "&6J", "CSA binder Dec 2005 pp.26-28: trend part of the trend/countertrend system (20-day stop breakout, reverse at the opposite 20-day channel, 3 x ATR(10) loss stop), the article tests BP/EC/JY/SF futures; run on the Norgate Japanese yen continuous contract (&6J); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("atmcsa_tct_trend", "&6S", "CSA binder Dec 2005 pp.26-28: trend part of the trend/countertrend system (20-day stop breakout, reverse at the opposite 20-day channel, 3 x ATR(10) loss stop), the article tests BP/EC/JY/SF futures; run on the Norgate Swiss franc continuous contract (&6S); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hh2", "&6B", "Currency Trader Jan 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Narrowing breakout channels, stop and reverse at the second-highest high / second-lowest low of 20 days, tested on BP, EC, JY and SF futures; run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hh2", "&6E", "Currency Trader Jan 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Narrowing breakout channels, stop and reverse at the second-highest high / second-lowest low of 20 days, tested on BP, EC, JY and SF futures; run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hh2", "&6J", "Currency Trader Jan 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Narrowing breakout channels, stop and reverse at the second-highest high / second-lowest low of 20 days, tested on BP, EC, JY and SF futures; run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hh2", "&6S", "Currency Trader Jan 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Narrowing breakout channels, stop and reverse at the second-highest high / second-lowest low of 20 days, tested on BP, EC, JY and SF futures; run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mid_cross", "&6B", "Currency Trader CT May 2006 pp.30-32 (Wealth-Lab column, J. Cruset): Channel Midpoint, the 150-day midpoint crossing the 250-day midpoint reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mid_cross", "&6E", "Currency Trader CT May 2006 pp.30-32 (Wealth-Lab column, J. Cruset): Channel Midpoint, the 150-day midpoint crossing the 250-day midpoint reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mid_cross", "&6J", "Currency Trader CT May 2006 pp.30-32 (Wealth-Lab column, J. Cruset): Channel Midpoint, the 150-day midpoint crossing the 250-day midpoint reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mid_cross", "&6S", "Currency Trader CT May 2006 pp.30-32 (Wealth-Lab column, J. Cruset): Channel Midpoint, the 150-day midpoint crossing the 250-day midpoint reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hlr40", "&6B", "Currency Trader CT Aug 2006 pp.28-30 (Wealth-Lab column, J. Cruset): HLR breakout, the 40-day high-low range position above 0.8 / below 0.2 reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hlr40", "&6E", "Currency Trader CT Aug 2006 pp.28-30 (Wealth-Lab column, J. Cruset): HLR breakout, the 40-day high-low range position above 0.8 / below 0.2 reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hlr40", "&6J", "Currency Trader CT Aug 2006 pp.28-30 (Wealth-Lab column, J. Cruset): HLR breakout, the 40-day high-low range position above 0.8 / below 0.2 reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_hlr40", "&6S", "Currency Trader CT Aug 2006 pp.28-30 (Wealth-Lab column, J. Cruset): HLR breakout, the 40-day high-low range position above 0.8 / below 0.2 reverses at the next open, tested on BP, EC, JY and SF futures; run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_trend_str", "&6B", "Currency Trader Mar 2006 pp.28-30 (Wealth-Lab column, J. Cruset): Trend Strength indicator (six SMAs 10-60; +100 buys, -100 sells, exit when TS crosses zero or at the signal-day SMA stop, lowest SMA for longs per lead decision 89), tested on BP, EC, JY and SF futures; run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_trend_str", "&6E", "Currency Trader Mar 2006 pp.28-30 (Wealth-Lab column, J. Cruset): Trend Strength indicator (six SMAs 10-60; +100 buys, -100 sells, exit when TS crosses zero or at the signal-day SMA stop, lowest SMA for longs per lead decision 89), tested on BP, EC, JY and SF futures; run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_trend_str", "&6J", "Currency Trader Mar 2006 pp.28-30 (Wealth-Lab column, J. Cruset): Trend Strength indicator (six SMAs 10-60; +100 buys, -100 sells, exit when TS crosses zero or at the signal-day SMA stop, lowest SMA for longs per lead decision 89), tested on BP, EC, JY and SF futures; run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_trend_str", "&6S", "Currency Trader Mar 2006 pp.28-30 (Wealth-Lab column, J. Cruset): Trend Strength indicator (six SMAs 10-60; +100 buys, -100 sells, exit when TS crosses zero or at the signal-day SMA stop, lowest SMA for longs per lead decision 89), tested on BP, EC, JY and SF futures; run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ts_cross", "&6B", "Currency Trader Apr 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Trend Strength Crossover (20-day sum of the daily count of ten-SMA crossovers, buy above zero, short below zero, 3 x ATR(10) stop), tested on BP, EC, JY and SF futures; run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ts_cross", "&6E", "Currency Trader Apr 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Trend Strength Crossover (20-day sum of the daily count of ten-SMA crossovers, buy above zero, short below zero, 3 x ATR(10) stop), tested on BP, EC, JY and SF futures; run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ts_cross", "&6J", "Currency Trader Apr 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Trend Strength Crossover (20-day sum of the daily count of ten-SMA crossovers, buy above zero, short below zero, 3 x ATR(10) stop), tested on BP, EC, JY and SF futures; run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ts_cross", "&6S", "Currency Trader Apr 2006 pp.36-38 (Wealth-Lab column, J. Cruset): Trend Strength Crossover (20-day sum of the daily count of ten-SMA crossovers, buy above zero, short below zero, 3 x ATR(10) stop), tested on BP, EC, JY and SF futures; run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad10_refdev", "&6J", "Omega Research, Super Strategies / STAD Vol 10 (2000) ch.9 pp.95-102 (William Brower): Reference Deviation, RDV = 100 x sum(close - 15-day average) / sum(abs) over 15 days, buy above +5 and sell below -5 at the next open, exit when RDV crosses zero; the book tests a 1980-98 futures portfolio (Yen MA 15 in-sample 73 trades, 48%); run on the Norgate Japanese yen continuous contract (&6J), one contract; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("rinadz_rsi9_fixed", "&SP", "Rinad Z., S&C V.15:7 (July 1997) p.307: fixed-zone RSI(9), buy when RSI crosses above 30, sell and reverse when it crosses below 70, always in the market, S&P 500 cash 1/5/70-11/27/96 (133 trades, 73.68%, avg $649); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("hsta25_thanks_santa", "&SP", "Hirsch, Stock Trader's Almanac 2025 p.165: buy the Tuesday before Thanksgiving close, sell at the close of the 2nd trading day of the New Year (Russell 2000 1979-2023 45 trades, 77.8% up, +3.3%; S&P 500 74 years, 59 up, +2.6%); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21), close-to-close fills so the whole series is published; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_bb_futures", "&6E", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 1.2 p.358: Bollinger Band system, 60 days / 2 SD, buy at the upper band and sell short at the lower band (stop orders), exit at the 60-day average, tested on seven futures 08/1994-09/2005 incl. Euro and Swiss franc (portfolio 261 trades, 42.15%, PF 1.96); run on the Norgate Euro FX continuous contract (&6E), one contract; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_bb_futures", "&6S", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 1.2 p.358: Bollinger Band system, 60 days / 2 SD, buy at the upper band and sell short at the lower band (stop orders), exit at the 60-day average, tested on seven futures 08/1994-09/2005 incl. Euro and Swiss franc (portfolio 261 trades, 42.15%, PF 1.96); run on the Norgate Swiss franc continuous contract (&6S), one contract; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("fot08_pretrend", "&ZB", "Futures & Options Trader Jul 2008 pp.8-9 (Krutsinger): pre-trend reversal, after a quiet bar against the two-day move buy (sell short) at the bar's close as a stop, time exit after Walk bars (code default Walk 1; the article's Table 1 uses a per-market Walk, T-bonds 32 trades +8.20%); run on the Norgate T-bond continuous contract (&ZB), Walk 1, one contract; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_luxor_daily", "&ES", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 3 pp.375-377: LUXOR on daily bars (7/26 moving-average crossover, entry stop 1 point and chase limit 5 points beyond the crossover bar, exit at the 26-day average -/+ 1 point), tested on 12 bond futures and a six-market portfolio (Bund, T-Note, Mini S&P, Gold, Crude, Euro) 05/1972-04/2006 (portfolio 3,168 trades, 37%); run on the Norgate E-mini S&P 500 continuous contract (&ES), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_luxor_daily", "&ZN", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 3 pp.375-377: LUXOR on daily bars (7/26 moving-average crossover, entry stop 1 point and chase limit 5 points beyond the crossover bar, exit at the 26-day average -/+ 1 point), tested on 12 bond futures and a six-market portfolio (Bund, T-Note, Mini S&P, Gold, Crude, Euro) 05/1972-04/2006 (portfolio 3,168 trades, 37%); run on the Norgate 10-year T-note continuous contract (&ZN), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_luxor_daily", "&GC", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 3 pp.375-377: LUXOR on daily bars (7/26 moving-average crossover, entry stop 1 point and chase limit 5 points beyond the crossover bar, exit at the 26-day average -/+ 1 point), tested on 12 bond futures and a six-market portfolio (Bund, T-Note, Mini S&P, Gold, Crude, Euro) 05/1972-04/2006 (portfolio 3,168 trades, 37%); run on the Norgate gold continuous contract (&GC), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_luxor_daily", "&CL", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 3 pp.375-377: LUXOR on daily bars (7/26 moving-average crossover, entry stop 1 point and chase limit 5 points beyond the crossover bar, exit at the 26-day average -/+ 1 point), tested on 12 bond futures and a six-market portfolio (Bund, T-Note, Mini S&P, Gold, Crude, Euro) 05/1972-04/2006 (portfolio 3,168 trades, 37%); run on the Norgate crude oil continuous contract (&CL), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("jt_luxor_daily", "&6E", "Jaekle and Tomasini, Trading Systems (2nd ed.) Appendix 3 pp.375-377: LUXOR on daily bars (7/26 moving-average crossover, entry stop 1 point and chase limit 5 points beyond the crossover bar, exit at the 26-day average -/+ 1 point), tested on 12 bond futures and a six-market portfolio (Bund, T-Note, Mini S&P, Gold, Crude, Euro) 05/1972-04/2006 (portfolio 3,168 trades, 37%); run on the Norgate Euro FX continuous contract (&6E), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad9_obvrev", "&6B", "Omega Research, Super Strategies / STAD Vol 9 (1999) ch.4 pp.49-60: OBV Revisited (weighted OBV crossing its 25-day average, stop entry at the crossover bar's high/low +/- 1 point, ATR protective / breakeven / trailing exits 4 x ATR(20)); the book tests the British pound (227 trades, 37%) and weekly J&J; run on the Norgate British pound continuous contract (&6B), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad9_dyf", "&6B", "Omega Research, Super Strategies / STAD Vol 9 (1999) ch.1 pp.11-27 (Joe DiNapoli): Double Your Fun, close crossing the 5-day average displaced 5 bars, stop entry at the setup bar's high/low +1 point, exit at the displaced average -/+ 1 point or a 5-bar trailing stop; the book tests the British pound (97 trades, 43%, optimised) and Sears; run on the Norgate British pound continuous contract (&6B), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad8_stampede", "&6B", "Omega Research, Super Strategies / STAD Vol 8 (1999) ch.8 pp.89-99: Stampede, pyramiding 20-day channel breakout stops (up to 10 entries) with ATR protective / trailing / volatility / big-profit exits; the book tests markets optimised per market 1/84-3/99 (British pound 1,056 trades 42.7%, crude oil 772 trades 52.7%); run on the Norgate British pound continuous contract (&6B), one unit per entry, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad8_stampede", "&CL", "Omega Research, Super Strategies / STAD Vol 8 (1999) ch.8 pp.89-99: Stampede, pyramiding 20-day channel breakout stops (up to 10 entries) with ATR protective / trailing / volatility / big-profit exits; the book tests markets optimised per market 1/84-3/99 (British pound 1,056 trades 42.7%, crude oil 772 trades 52.7%); run on the Norgate crude oil continuous contract (&CL), one unit per entry, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430).")];
pub const DUAL_Q455: &[&str] = &["agtsic_expiry", "ch_65sma3cc", "cwin_window_two_rule_exit_test", "fot08_3bar", "fot08_nerves", "pbwts_dow_oc", "rgc_ga1723", "scdkdmi_adx", "jkbk_buy_monday_ts83", "jk36k_jk1_buy_monday", "jkbwts_buymon1400", "bab80_novapr", "putg_gap", "lwpro_after_down", "lwpro_after_up", "lwpro_open_down", "lwpro_open_up", "fobisse_max", "lwicw_sp_tdom", "lwicw_sp_tdw_tue", "lwicw_sp_tdw_wed", "lwicw_sp_tdw_thu", "lwicw_sp_tdw_fri", "lwfc10_tdlm", "scwhite_weekly", "scvks_ex_sep", "scvks_nov_apr", "rgc_mom_first", "lsfb_clincher", "pbwts_ghost_trader", "lwlts_mon_3day", "atmcsa_donchian_counter", "atmcsa_tct_trend", "ctm_hh2", "ctm_mid_cross", "ctm_hlr40", "ctm_trend_str", "ctm_ts_cross", "stad10_refdev", "rinadz_rsi9_fixed", "hsta25_thanks_santa", "jt_bb_futures", "fot08_pretrend", "jt_luxor_daily", "stad9_obvrev", "stad9_dyf", "stad8_stampede"];
const WINDOW_Q455: &[(&str, &str, &str, &str, &str)] = &[("ch_65sma3cc", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("scdkdmi_adx", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jkbk_buy_monday_ts83", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jk36k_jk1_buy_monday", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jkbwts_buymon1400", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("bab80_novapr", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("putg_gap", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_after_down", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_after_up", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_open_down", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_open_up", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("fobisse_max", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdom", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_tue", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_wed", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_thu", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_fri", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwfc10_tdlm", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("scwhite_weekly", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_mon_3day", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rinadz_rsi9_fixed", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY)];
/// Q428 (K1, R4 #340/#367 (2)/#368, 27 Nov 2026): cards whose source trades a futures market the vault holds (Norgate continuous contracts) but that were not admitted to the futures tickers (stale 'futures not held' blockers). They keep every admission they had (DUAL) and ALSO run on the source's contract(s); a labelled adaptation where the source's instrument is spot.
const CARDS_Q428: &[(&str, &str, &str)] = &[
    ("radge_ma220", "&CL", "Radge (Example 50): the 2/20 breakout with the 220-day average run on crude oil futures, Oct 1998-Mar 2000 (51 trades, 49.02%, $6,000); run on the Norgate crude oil continuous contract (&CL), the market the example trades."),
    ("jt_bb_forex", "&6B", "Table 5.1: the Bollinger-band system on daily GBP/USD 2002-2008 (69 trades, $78,000 in training); GBP/USD spot is not held, so the card runs on the Norgate British pound futures contract (&6B) as a declared #340 adaptation (futures daily bars for the spot pair)."),
    ("mkits_dax_ma", "&FDAX", "Table 13.2 p.210 (Kuepper?, Mastering Trading Systems): the DAX-futures system 1/19/04-11/2/07 (51 trades, 51.0%, EUR 1,156 a trade); run on the Norgate DAX continuous contract (&FDAX, 1999-01-04..2020-09-11), the market the book tests."),
    ("mkits_euro_ma", "&6E", "Table 17.6 p.284: the EUR/USD system 1/22/03-1/21/08 (62 trades, 45%); EUR/USD spot is not held, so the card runs on the Norgate Euro FX continuous contract (&6E, from 1999-01-04) as a declared #340 adaptation."),
    ("jhbct_weekly_close", "&ZC", "Hallinan/Hirsch weekly-close rule, p.122 examples (Sept 82 corn, July 82 coffee): run on the Norgate corn (&ZC) and coffee (&KC) continuous contracts, the example markets; the book prints examples only, no statistics."),
    ("jhbct_weekly_close", "&KC", "Hallinan/Hirsch weekly-close rule, p.122 examples (Sept 82 corn, July 82 coffee): run on the Norgate corn (&ZC) and coffee (&KC) continuous contracts, the example markets; the book prints examples only, no statistics."),
    ("jhbct_weekly_close4", "&ZC", "Weekly-close rule with the 4-week variant, p.122-124 examples (corn, coffee): run on the Norgate corn (&ZC) and coffee (&KC) continuous contracts; the book prints examples only, no statistics."),
    ("jhbct_weekly_close4", "&KC", "Weekly-close rule with the 4-week variant, p.122-124 examples (corn, coffee): run on the Norgate corn (&ZC) and coffee (&KC) continuous contracts; the book prints examples only, no statistics."),
    ("jscgf_wrd", "&HG", "p.268: the wide-range-day rule walked through on a copper chart; run on the Norgate copper continuous contract (&HG); the book prints a chart walk-through only, no statistics."),
    ("atm00_bear_claw", "&6E", "TSL p.52: the bear-claw pattern on currency futures (euro, yen, A$, C$) 1981-1999 (1,088 trades, 48.44%, average $34, 3-day hold); run on the Norgate Euro FX (&6E, from 1999), yen (&6J), Australian dollar (&6A) and Canadian dollar (&6C) continuous contracts."),
    ("atm00_bear_claw", "&6J", "TSL p.52: the bear-claw pattern on currency futures (euro, yen, A$, C$) 1981-1999 (1,088 trades, 48.44%, average $34, 3-day hold); run on the Norgate Euro FX (&6E, from 1999), yen (&6J), Australian dollar (&6A) and Canadian dollar (&6C) continuous contracts."),
    ("atm00_bear_claw", "&6A", "TSL p.52: the bear-claw pattern on currency futures (euro, yen, A$, C$) 1981-1999 (1,088 trades, 48.44%, average $34, 3-day hold); run on the Norgate Euro FX (&6E, from 1999), yen (&6J), Australian dollar (&6A) and Canadian dollar (&6C) continuous contracts."),
    ("atm00_bear_claw", "&6C", "TSL p.52: the bear-claw pattern on currency futures (euro, yen, A$, C$) 1981-1999 (1,088 trades, 48.44%, average $34, 3-day hold); run on the Norgate Euro FX (&6E, from 1999), yen (&6J), Australian dollar (&6A) and Canadian dollar (&6C) continuous contracts."),
    ("ftm_rg_feedback", "&GC", "Futures Magazine Aug 2003 p.56: the feedback breakout on a basket of gold, yen, T-note and coffee futures 1980-2003 (329 trades, 46.81%, average $1,241.63); run on each of the Norgate Gold (&GC), Yen (&6J), 10-Year T-Note (&ZN, from 1982) and Coffee (&KC) continuous contracts separately."),
    ("ftm_rg_feedback", "&6J", "Futures Magazine Aug 2003 p.56: the feedback breakout on a basket of gold, yen, T-note and coffee futures 1980-2003 (329 trades, 46.81%, average $1,241.63); run on each of the Norgate Gold (&GC), Yen (&6J), 10-Year T-Note (&ZN, from 1982) and Coffee (&KC) continuous contracts separately."),
    ("ftm_rg_feedback", "&ZN", "Futures Magazine Aug 2003 p.56: the feedback breakout on a basket of gold, yen, T-note and coffee futures 1980-2003 (329 trades, 46.81%, average $1,241.63); run on each of the Norgate Gold (&GC), Yen (&6J), 10-Year T-Note (&ZN, from 1982) and Coffee (&KC) continuous contracts separately."),
    ("ftm_rg_feedback", "&KC", "Futures Magazine Aug 2003 p.56: the feedback breakout on a basket of gold, yen, T-note and coffee futures 1980-2003 (329 trades, 46.81%, average $1,241.63); run on each of the Norgate Gold (&GC), Yen (&6J), 10-Year T-Note (&ZN, from 1982) and Coffee (&KC) continuous contracts separately."),
    ("mrina_xstoch14", "&ZB", "Mrina source p.5: the 14-bar stochastic cross on T-bond futures 1/1/86-11/10/96 (37 trades, 84%, $203.38 a trade, net $7,525); run on the Norgate US T-Bond continuous contract (&ZB)."),
    ("hwdti_ma_sar", "&ZB", "Helweg & Stendahl, Dynamic Trading Indicators Table 6.1 p.137: the moving-average / SAR system on T-bond futures 22 Aug 1977-31 Dec 1999 (105 trades, 38.1%, average +$603.88); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10)."),
    ("jfeot_stoch", "&6B", "Table 8.8 p.219: the stochastic system on daily GBP/USD Jan 2002-May 2004 (84 trades, 44%, +0.2672 points); GBP/USD spot is not held, so the card runs on the Norgate British pound futures contract (&6B) as a declared #340 adaptation."),
    ("adbld_es_daily", "&ES", "Builder-BonusStrategies.pdf p.6: the daily system on E-mini S&P futures 3/17/2000-3/15/2010 ($146,763; one contract, $25 a trade); run on the Norgate E-mini S&P 500 continuous contract (&ES), the market the source trades."),
    ("krftj_pro", "&ZB", "FTJ03 p.5: the journal plan on daily T-bond futures 1 Jan-7 Oct 1998 (three contracts, 30 trades, 19 winners, +$26,437.50); run on the Norgate US T-Bond continuous contract (&ZB)."),
    ("scgusper_4_5_8", "&SP", "V.20:1 PDF p.4: the 4-5-8 system on S&P 500 futures 4/1982-6/2001 (102 trades, 76.5% profitable, profit factor 3.49); run on the Norgate S&P 500 continuous contract (&SP, 1982-04-21..1995-07-31: the card enters at the next open and the &SP open is not the pit open from August 1995, R4 #330)."),
    ("sckzlun_delay", "&ZW", "V.15:6 Figure 1: the delayed lunar rule on wheat futures 1/1990-2/1997 (delay 1: 170 trades, 56%, +$20,600); run on the Norgate wheat continuous contract (&ZW); the NYFE test is not held."),
    ("scpanag_2close", "&ZB", "Panagiotis weekly two-close rule, Figure 10: T-bonds and yen 1980-1994, one contract each, $20,000 account (48% average yearly return; yen fiscal 1982 +777 points); run on the Norgate US T-Bond (&ZB) and Yen (&6J) continuous contracts."),
    ("scpanag_2close", "&6J", "Panagiotis weekly two-close rule, Figure 10: T-bonds and yen 1980-1994, one contract each, $20,000 account (48% average yearly return; yen fiscal 1982 +777 points); run on the Norgate US T-Bond (&ZB) and Yen (&6J) continuous contracts."),
    ("sczon_hotzone", "&FDAX", "Scorpio sample system pp.30-31: DAX futures 8/16/91-9/20/02 (115 trades, +28,045 EUR, profit factor 2.20); run on the Norgate DAX continuous contract (&FDAX, from 1999-01-04 only, so the 1991-98 part of the printed window is not covered).")];
/// Q429 (K1, 27 Nov 2026, resolving Q428 HELD): same DUAL mechanism as CARDS_Q428.
const CARDS_Q429: &[(&str, &str, &str)] = &[
    ("jscgf_runday_bo", "&CL", "Schwager, A Complete Guide to the Futures Market (2nd ed.) Ch.17 pp.270-271, Figures 17.6-17.9: the run-day breakout (N1 5, N2 4) illustrated on WTI crude oil continuous futures 2013-2015; run on the Norgate crude oil continuous contract (&CL); the book prints charts only, no statistics."),
    ("jscgf_runday_cc", "&ZS", "Schwager, A Complete Guide to the Futures Market (2nd ed.) Ch.17 pp.275-277, Figures 17.10-17.14: the run-day consecutive-count system (N1 5, N2 3) illustrated on soybean continuous futures; run on the Norgate soybean continuous contract (&ZS); the book prints charts only, no statistics."),
    ("slmma_delphic", "&ZS", "Scot Lowry, The Magic of Moving Averages (c.1998) Ch.3 (PDF 14-17): the Delphic Phenomenon on US commodity futures (the book's 1997 charts: soybeans, live cattle, corn, cocoa, coffee); run on the Norgate soybean continuous contract (&ZS); charts only, no statistics."),
    ("slmma_delphic", "&LE", "Scot Lowry, The Magic of Moving Averages (c.1998) Ch.3 (PDF 14-17): the Delphic Phenomenon on US commodity futures (the book's 1997 charts: soybeans, live cattle, corn, cocoa, coffee); run on the Norgate live cattle continuous contract (&LE); charts only, no statistics."),
    ("slmma_delphic", "&ZC", "Scot Lowry, The Magic of Moving Averages (c.1998) Ch.3 (PDF 14-17): the Delphic Phenomenon on US commodity futures (the book's 1997 charts: soybeans, live cattle, corn, cocoa, coffee); run on the Norgate corn continuous contract (&ZC); charts only, no statistics."),
    ("slmma_delphic", "&CC", "Scot Lowry, The Magic of Moving Averages (c.1998) Ch.3 (PDF 14-17): the Delphic Phenomenon on US commodity futures (the book's 1997 charts: soybeans, live cattle, corn, cocoa, coffee); run on the Norgate cocoa continuous contract (&CC); charts only, no statistics."),
    ("slmma_delphic", "&KC", "Scot Lowry, The Magic of Moving Averages (c.1998) Ch.3 (PDF 14-17): the Delphic Phenomenon on US commodity futures (the book's 1997 charts: soybeans, live cattle, corn, cocoa, coffee); run on the Norgate coffee continuous contract (&KC); charts only, no statistics.")];
/// Q433 (K3, R4 #423, 27 Nov 2026): percent-rule futures cards admitted with raw-price percent levels (PERCENT_RAW). Same method as CARDS_Q430.
const CARDS_Q433: &[(&str, &str, &str)] = &[
    ("mhp_ftse_3_20040712", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.169, APS file FTSE.txt: the SHORT price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 0} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_10_20040730", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.170, APS file FTSE.txt: the SHORT price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 1} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_5_20040922", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.170, APS file FTSE.txt: the SHORT price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 0} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_5_20041019", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.171, APS file FTSE.txt: the SHORT price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 2} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_12_20040917", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.171, APS file FTSE.txt: the SHORT price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 2} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_3_20041007", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.172, APS file FTSE.txt: the LONG price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 3} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_12_20040930", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.172, APS file FTSE.txt: the LONG price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 3} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("mhp_ftse_12_20040728", "&LFT", "Michael Harris, Profitability and Systematic Trading (Wiley 2008) p.172, APS file FTSE.txt: the SHORT price pattern with the header {%, TARGET 2, STOP 4, ENTRY PRICE OPEN, DELAY 2} on FTSE 100 index futures (search period not printed); run on the Norgate FTSE 100 continuous contract (&LFT, 1994-10-11..2020-09-11) as a declared futures-contract adaptation; the 2% target and 4% stop are taken on the entry contract's raw price (R4 #423, futures::PERCENT_RAW), the pattern on the back-adjusted bars."),
    ("ts247_long", "&LFT", "24-7 system (FTSE spread-betting guide, S3/S5): long on the window days (date > 24th or < 7th) with a 0.5% stop of the index value re-set at each close, FTSE cash index 1998-2006 (890 trades, 45.1%); the cash index is not held, so the card runs on the Norgate FTSE 100 continuous contract (&LFT) as a declared #340 adaptation; the 0.5% stop is taken on the entry contract's raw close (R4 #423, futures::PERCENT_RAW)."),
    ("ts247_short", "&LFT", "24-7 system short side (date > 7th and < 25th), 0.5% stop re-set at each close; the FTSE cash index is not held, so the card runs on the Norgate FTSE 100 continuous contract (&LFT) as a declared #340 adaptation; the 0.5% stop is taken on the entry contract's raw close (R4 #423)."),
    ("ts247_oct_apr", "&LFT", "24-7 variant: long every day October-April with the 0.5% stop re-set at each close; the FTSE cash index is not held, so the card runs on the Norgate FTSE 100 continuous contract (&LFT) as a declared #340 adaptation; the stop is taken on the entry contract's raw close (R4 #423)."),
    ("ats_trin_thrust", "&SP", "Connors on Advanced Trading Strategies (1998) ch.3 TRIN thrust: buy (sell) at the close when the NYSE TRIN is 30% below (above) yesterday's, exit at the close two days later, 1.5% protective stop; the book's published test is S&P 500 futures 01/03/90-10/01/97 (764 trades, 51%, $244.10 per contract); run on the Norgate S&P 500 continuous contract (&SP); stop fills read the open and Norgate's &SP open is the pit open only to 1995-07-31 (R4 #330), so only the part to 1995-07-31 is published; the 1.5% stop is taken on the entry contract's raw close (R4 #423)."),
    ("ats_padi", "&SP", "Connors on Advanced Trading Strategies (1998), PADI: sell (buy) at the close when yesterday's six-day advancing (declining) average was at or above 40% and today's is lower, with the 100-day average filter, exit after five days or on an opposite signal, 1.5% protective stop; the book's published test is S&P 500 futures 01/01/90-10/03/97 (109 trades, 61%, $1,311.31 per contract); run on the Norgate S&P 500 continuous contract (&SP); stop fills read the open and Norgate's &SP open is the pit open only to 1995-07-31 (R4 #330), so only the part to 1995-07-31 is published; the 1.5% stop is taken on the entry contract's raw close (R4 #423)."),
    ("ptjmt_trin_thrusts", "&SP", "Connors, The Best of the Professional Traders Journal: Market Timing (1997-98) pp.33-37, TRIN Thrusts: buy (sell) at the close when the NYSE TRIN is 30% below (above) yesterday's, exit at the close two days later, 1.5% protective stop; the book's test: S&P 500 futures 01/03/90-10/01/97 (764 trades, 51%, $244.10 per contract); run on the Norgate S&P 500 continuous contract (&SP); stop fills read the open and Norgate's &SP open is the pit open only to 1995-07-31 (R4 #330), so only the part to 1995-07-31 is published; the 1.5% stop is taken on the entry contract's raw price (R4 #423)."),
    ("hfm_chadtp", "&SP", "Connors & Hayward, Investment Secrets of a Hedge Fund Manager (1995) CHADTP: after a close with the five-day mean of NYSE advancing minus declining issues at +400 or more, sell once the S&P trades .10 points below the previous day's low; at -400 or less buy .10 points above the previous day's high; exit on the close of the sixth trading day; the book's test is S&P futures 1/1/88-11/29/94 (74% winners); run on the Norgate S&P 500 continuous contract (&SP) with the book's literal .10 points; the trigger fills at its level or at the open on a gap and Norgate's &SP open is the pit open only to 1995-07-31 (R4 #330), so the published run is 1982-04-21..1995-07-31."),
];
/// Q431 (K1, 27 Nov 2026): the FUT1 cards whose books print results on US index futures, admitted on the held counterpart so the printed figures can be compared (DUAL).
const CARDS_Q431: &[(&str, &str, &str)] = &[
    ("acbff_eight_stop33", "&ES", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Table 18.4: the printed S&P futures test 2001-2005 (578 trades, 55.54%, net $137,100); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997; its 2002-2012 open artefact is labelled) as the printed contract's held counterpart (a declared #340 adaptation of the contract size)."),
    ("acbff_eight_stop66", "&ES", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Table 20.3: the printed S&P futures test 2001-2005 (908 trades, 53.3%, net $276,038); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997; its 2002-2012 open artefact is labelled) as the printed contract's held counterpart (a declared #340 adaptation of the contract size)."),
    ("acbff_six_q66", "&ES", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Table 44.2: the printed S&P futures test 2001-2005 (522 trades, 57.66%, net $277,188); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997; its 2002-2012 open artefact is labelled) as the printed contract's held counterpart (a declared #340 adaptation of the contract size)."),
    ("acbff_six_q66_v2", "&ES", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Table 44.3: the printed S&P futures test 2001-2005 (897 trades, 54.07%, net $303,538); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997; its 2002-2012 open artefact is labelled) as the printed contract's held counterpart (a declared #340 adaptation of the contract size)."),
    ("acbff_six_stop66", "&ES", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Table 42.3: the printed S&P futures test 2001-2005 (666 trades, 57.81%, net $242,263); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997; its 2002-2012 open artefact is labelled) as the printed contract's held counterpart (a declared #340 adaptation of the contract size)."),
    ("rgc_runaway_gap", "&SP", "Ruggiero, Cybernetic Trading Strategies (1997) Table 4.3 p.75: the runaway-gap rule on S&P futures 4/21/82-5/31/96 (384 trades, 55%, average $208.72, $80,150); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: the card enters at the open and the &SP open is not the pit open from August 1995)."),
    ("rgc_runaway_gap_f5", "&SP", "Ruggiero, Cybernetic Trading Strategies (1997) Table 4.4 p.75: the runaway-gap rule with the filter on S&P futures 4/21/82-5/31/96 (237 trades, 59%, average $363.50, $86,150); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330)."),
    ("tcdt_idp1", "&SP", "Crabel, Day Trading with Short-Term Price Patterns p.115: the S&P futures test 1982-87 (win 68%, profits $18,000 after $18 commission); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: the card trades the open)."),
    ("tcdt_idp2", "&SP", "Crabel, Day Trading with Short-Term Price Patterns p.115: the S&P futures test 1982-87 (44 trades, 74%, net $14,914); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: the card trades the open)."),
    ("lwmdc_open_up_oc", "&ES", "Larry Williams, Market Disciplines / MDC p.70: the open-up rule on futures (mostly S&P 500), 829 trades, average -$107 after $50, 'last 6 1/4 years' (~1998-2004); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997)."),
    ("bfmm_esl", "&ES", "MiniMax User's Guide (Breakout Futures 2001) Fig. 2 p.13: E-mini S&P 5/1/98-6/8/01 (87 trades, 54.0%, average $201.90); run on the Norgate E-mini S&P 500 continuous contract (&ES)."),
    ("bfmm_nql", "&NQ", "MiniMax User's Guide (Breakout Futures 2001) Fig. 5 p.15: E-mini Nasdaq 5/1/98-6/8/01 (91 trades, 53.85%, average $619.55); run on the Norgate E-mini Nasdaq-100 continuous contract (&NQ).")];
/// Q431b (K1, 27 Nov 2026): scdgamb_sma30 after the OCR re-count of its unstated choices (4).
const CARDS_Q431B: &[(&str, &str, &str)] = &[
    ("scdgamb_sma30", "&6E", "Walter T. Downs, The Forex Gambit, Technical Analysis of Stocks & Commodities June 2010 pp.22-25: the two-lower-lows / two-higher-highs correction with a close beyond the bar midpoint and the 30-day SMA, stop at the entry bar, 16-day limit, one trade at a time; the article says 'trade all available currency pairs' and charts EUR/USD and GBP/USD, so it runs on each held Norgate currency futures contract (&6E) as a declared #340 adaptation of spot pairs to futures (daily bars)."),
    ("scdgamb_sma30", "&6B", "Walter T. Downs, The Forex Gambit, Technical Analysis of Stocks & Commodities June 2010 pp.22-25: the two-lower-lows / two-higher-highs correction with a close beyond the bar midpoint and the 30-day SMA, stop at the entry bar, 16-day limit, one trade at a time; the article says 'trade all available currency pairs' and charts EUR/USD and GBP/USD, so it runs on each held Norgate currency futures contract (&6B) as a declared #340 adaptation of spot pairs to futures (daily bars)."),
    ("scdgamb_sma30", "&6J", "Walter T. Downs, The Forex Gambit, Technical Analysis of Stocks & Commodities June 2010 pp.22-25: the two-lower-lows / two-higher-highs correction with a close beyond the bar midpoint and the 30-day SMA, stop at the entry bar, 16-day limit, one trade at a time; the article says 'trade all available currency pairs' and charts EUR/USD and GBP/USD, so it runs on each held Norgate currency futures contract (&6J) as a declared #340 adaptation of spot pairs to futures (daily bars)."),
    ("scdgamb_sma30", "&6A", "Walter T. Downs, The Forex Gambit, Technical Analysis of Stocks & Commodities June 2010 pp.22-25: the two-lower-lows / two-higher-highs correction with a close beyond the bar midpoint and the 30-day SMA, stop at the entry bar, 16-day limit, one trade at a time; the article says 'trade all available currency pairs' and charts EUR/USD and GBP/USD, so it runs on each held Norgate currency futures contract (&6A) as a declared #340 adaptation of spot pairs to futures (daily bars)."),
    ("scdgamb_sma30", "&6C", "Walter T. Downs, The Forex Gambit, Technical Analysis of Stocks & Commodities June 2010 pp.22-25: the two-lower-lows / two-higher-highs correction with a close beyond the bar midpoint and the 30-day SMA, stop at the entry bar, 16-day limit, one trade at a time; the article says 'trade all available currency pairs' and charts EUR/USD and GBP/USD, so it runs on each held Norgate currency futures contract (&6C) as a declared #340 adaptation of spot pairs to futures (daily bars)."),
    ("scdgamb_sma30", "&6S", "Walter T. Downs, The Forex Gambit, Technical Analysis of Stocks & Commodities June 2010 pp.22-25: the two-lower-lows / two-higher-highs correction with a close beyond the bar midpoint and the 30-day SMA, stop at the entry bar, 16-day limit, one trade at a time; the article says 'trade all available currency pairs' and charts EUR/USD and GBP/USD, so it runs on each held Norgate currency futures contract (&6S) as a declared #340 adaptation of spot pairs to futures (daily bars)."),
    ("lebfut_bigdipper", "&ZB", "LeBeau & Tan, Big Dipper Bond Trading System manual (System Traders Club, 1998): the 200/35-day average and 9-day RSI pullback long on 30-year T-bond futures 1/1/87-1/27/98 (43 trades, 88%, $1,712.50 net of $100, $1,000 a point); run on the Norgate US T-Bond continuous contract (&ZB, from 1977-08-22) with the manual's units: the 8/10/30/5 ticks are the contract's 1/32 and the $2,000 money stop is 2.0 bond points ($1,000 a point)."),
];
/// Q426d (K1, R4 #426, 28 Nov 2026): K4's STALE 'no S&P futures' rows, admitted on &SP (DUAL; #330 windows for the open fillers).
const CARDS_Q426D: &[(&str, &str, &str)] = &[
    ("hcta12_sp_jan_short", "&SP", "Hirsch, Commodity Trader's Almanac 2012, trade box 'JANUARY SHORT S&P 500 MARCH, trading day 2, hold 12 days' (1983-2011: 16 of 29 years up, $82,700): run on the Norgate S&P 500 continuous contract (&SP), the market the box trades (close fills, so no #330 window)."),
    ("acbff_moy", "&SP", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Table 28.1: month-of-year system on S&P futures, open fills, life of contract to 2005-11-19 (46 trades, 54.35%, net $202,713); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: open fills)."),
    ("acbff_rx15", "&SP", "Art Collins, Beating the Financial Futures Market (Wiley 2006) Tables 25.4/25.5: 1.5 x range-expansion with open-relative stops on S&P futures to 2005-11-19 (229 trades, 36.24%, net $54,500); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330)."),
    ("dmast_kalman_ghk", "&SP", "Dmast (Kalman g-h-k filter system, VII) on S&P futures 1989-01-01..1998-11-06 (33 trades, 60.6%, profit factor 2.73); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: next-open entries)."),
    ("ss_study_gap_failure_buy", "&SP", "Moore, gap-failure buy (50%) on S&P futures 1986-1995 (about 113 trades, 62%); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: next-open exit)."),
    ("rgc_tdom17_long", "&SP", "Ruggiero, Cybernetic Trading Strategies (1997) Table 2.5 p.51: trading day of month 17, long, hold 5, S&P 500 from 4/21/82 (net $140,850, 68%, average $1,354.33); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: open fills).")];
/// Q443 (K1, 28 Nov 2026).
const CARDS_Q443: &[(&str, &str, &str)] = &[
    ("lwnl_tg_close", "&SP", "Larry Williams, Commodity Timing Vol. 27 No. 11 (Nov 1993) p.3: the Thanksgiving trade on the S&P since 1982 (10 trades, 6 won, +0.80 S&P points in all); run on the Norgate S&P 500 continuous contract (&SP) to 1995-07-31 (R4 #330: the rule enters or exits at the open).")];
/// R4 #367 (2): these cards keep every admission they already had (indices, ETFs, stocks, US and India) and ALSO run on their one futures contract; no existing run is refused.
pub const DUAL: &[&str] = &["lwnl_tg_close", "hcta12_sp_jan_short", "acbff_moy", "acbff_rx15", "dmast_kalman_ghk", "ss_study_gap_failure_buy", "rgc_tdom17_long", "scdgamb_sma30", "acbff_eight_stop33", "acbff_eight_stop66", "acbff_six_q66", "acbff_six_q66_v2", "acbff_six_stop66", "rgc_runaway_gap", "rgc_runaway_gap_f5", "tcdt_idp1", "tcdt_idp2", "lwmdc_open_up_oc", "bfmm_esl", "bfmm_nql", "jscgf_runday_bo", "jscgf_runday_cc", "slmma_delphic", "adbld_es_daily", "atm00_bear_claw", "ftm_rg_feedback", "hwdti_ma_sar", "jfeot_stoch", "jhbct_weekly_close", "jhbct_weekly_close4", "jscgf_wrd", "jt_bb_forex", "krftj_pro", "mkits_dax_ma", "mkits_euro_ma", "mrina_xstoch14", "radge_ma220", "scgusper_4_5_8", "sckzlun_delay", "scpanag_2close", "sczon_hotzone", "fot08_tnote", "ch_bta2_65sma_ravi", "stad6_fps", "mjspt_3dma", "hcta_gold_jan_short", "hcta_gold_aug_long", "hcta_gold_oct_short", "hcta_gold_nov_long", "scblack_gold"];
/// The policy source_basis of a DUAL card with the futures-contract adaptation label appended (cached: policy() returns &'static str).
pub fn dual_basis(id: &str, old: &'static str) -> &'static str {
    static C: std::sync::Mutex<BTreeMap<String, &'static str>> = std::sync::Mutex::new(BTreeMap::new());
    let Some(c) = card(id) else { return old };
    let mut m = C.lock().unwrap();
    m.entry(id.to_string()).or_insert_with(|| Box::leak(format!("{old} FUTURES CONTRACT ({}): {}", ticker_of_sym(c.1), c.2).into_boxed_str()))
}
fn ticker_of_sym(sym: &str) -> String { MARKETS.iter().find(|m| m.sym == sym).map(ticker).unwrap_or_default() }
/// Lane H2c (R4 #340): Katz & McCormick Test 11 (x09mod11.c) trades BP, DM, SF, JY, CD and ED; the vault holds BP, SF and JY (DM and CD: no held contract; ED: vendor opens, #336).
const H2C_CCY: &str = "Katz & McCormick, The Encyclopedia of Trading Strategies (2000) p.101 (Test 11, x09mod11.c): the printed Test 8 volatility-breakout rule on the currency markets only, run on each Norgate continuous currency contract the vault holds (British pound, Swiss franc, Japanese yen); Deutschemark, Canadian dollar and Eurodollar are not run (R4 #293 (1), #340). Daily bars, no costs, always UNVERIFIED.";
const CARDS_H2C: &[(&str, &str, &str)] = &[("kets_vb_limit_ccy", "&6B", H2C_CCY), ("kets_vb_limit_ccy", "&6S", H2C_CCY), ("kets_vb_limit_ccy", "&6J", H2C_CCY), ("kets_vb_limit_ccy", "&6C", H2C_CCY)];
/// Lane F2 (20 Nov 2026, R4 #340/#367 (2)/#368): LeBeau & Elden's Piranha S&P on the contract the manual trades, with the T-bond contract as Data2.
const LEB_PIR: &str = "LeBeau & Elden, Piranha S&P Trading System v1.0 manual (System Traders Club 1999; TradeStation code, Data1 S&P 500 futures, Data2 30-year T-bond futures, both continuous back-adjusted day session, 6/15/88-10/29/99, $250 a point, $150 a trade): run on the Norgate S&P 500 continuous contract (&SP) with the Norgate T-bond contract (&ZB) as Data2 (R4 #293, #340); the 6, 12, 8, 10 and 40 point stops are the manual's own S&P points on the traded contract, never converted to an index. Published only 1982-04-21..1995-07-31 (R4 #330): from August 1995 Norgate's &SP open is not the pit open its stop gap-fills read.";
const PB_COT: &str = "Pruitt & Hill, Building Winning Trading Systems with TradeStation (Wiley 2002) p.174-175, CotTrader: buy (sell short) at the next open when the commercials' long is above (below) their short, three bars after a COT report date, always in the market; run on the Norgate S&P 500 continuous contract (&SP) with the CFTC full-size S&P 500 commercial long and short (contract 138741), each report used only on bars on or after its ReleaseDate (R4 #372), so the order is one trading day later than the book's. Table 8.3 (68 trades, 1986-2001 CD data) has no printed window; published 1992-10-06..1995-07-31 only (first report with a release date; R4 #330 open policy). DECLARED READINGS, UNVERIFIED.";
const PB_IM: &str = "Pruitt & Hill, Building Winning Trading Systems with TradeStation (Wiley 2002) p.192-193, Bond-vs-S&P intermarket system: buy at yesterday's high (stop) when the 8-day average of the T-bond close crosses below its 24-day average, sell short at yesterday's low when it crosses above; exit at the 10-day low / high (stop); run on the Norgate S&P 500 continuous contract (&SP) with the Norgate T-bond contract (&ZB) as Data2 (R4 #340), the averages over the bond's own bars. Table 8.11: 5/3/1996-4/19/2002, 29 trades, $250 a point, no costs printed. UNVERIFIED.";
const CARDS_F2: &[(&str, &str, &str)] = &[("lebsp_piranha", "&SP", LEB_PIR), ("pbwts_cot", "&SP", PB_COT), ("pbwts_intermarket", "&SP", PB_IM)];
/// Lane C1 (R4 #367 (2)): Crabel's T-bond two-day pattern ORB tables, on the Norgate continuous T-bond (the book's market).
const CARDS_C1: &[(&str, &str, &str)] = &[("tcdt_tb_orb2", "&ZB", "Toby Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout (Traders Press 1990) pp.191-204, Tables E, G-L (T-bonds 1978-87, open +/-8 tics, exit on the close, no stops): run on the Norgate T-bond continuous contract only, from 1979-01-02 (R4 #340/#367 (2); declared adaptation, UNVERIFIED)")];
const TB2_WHY: &str = "Norgate's T-bond bars of 1978 are flat or zero-volume on a fifth of the days (an ORB cannot trigger on them), so the run starts 1979-01-02; the book's window is 1978-87";
const CARDS_V5: &[(&str, &str, &str)] = &[("fot08_tnote", "&ZN", V5_TN), ("ch_bta2_65sma_ravi", "&SP", V5_RAVI), ("stad6_fps", "&6B", V5_FPS), ("mjspt_3dma", "&YAP", V5_SPI)];
const STAD5I2: &str = "Omega Research, STAD Vol 5 (1998) ch.2 p.26-32, Intermarket II: the printed TradeStation code (prSteps counts the consecutive cuts of the US prime rate, Data3; buy on the close when prSteps >= 1 and rises; exit on the close when BarsSinceEntry > 100; $4,500 money-management stop) on the Norgate S&P 500 continuous contract (from 1982-04-21; the book's test starts 1/78) with the daily FRED prime rate (DPRIME) as Data3, $4,500 at $500 per point. published 1982-04-21..1995-07-31 (R4 #328/#330: the $4,500 stop fills at the open on gaps, and from August 1995 Norgate's &SP open is not the pit open). DECLARED READINGS (R4 #346), UNVERIFIED: the prime-rate span before 2008-12-16 is monthly-checked only (lane DA).";
/// Lane M3 (17 Nov 2026, R4 #346): futures cards that read a staged rate series.
const FTMCOT: &str = "Murray Ruggiero, What makes a system a winner, Futures Magazine April 2002 p.59: the COT commercials model on weekly S&P 500 bars (buy at the open when COTVal = the 50-week normalised net commercial position is above 0.80 and the close is below its close 3 weeks back; exit at the open when COTVal < 0.40), run on the Norgate S&P 500 continuous contract (R4 #346) with the CFTC full-size S&P 500 commercial long and short (contract 138741, each row used only on bars on or after its ReleaseDate); published 1992-10-06..1995-07-31 (R4 #330: from August 1995 Norgate's &SP open is not the pit open). DECLARED READINGS, UNVERIFIED.";
const NFR2: &str = "Nelson Freeburg, TAG XVIII formulas p.2 (1996 workbook PDF p.4) and the 2000 handout Fig. 24 p.11, R-Squared Silver/Gold system: long silver when silver is above its 12-day average, the real T-bill rate (3-month bill yield minus the 12-month change of the CPI-U, each CPI month used only from its ReleaseDate) is below 1.0% and the Swiss franc is above its 4-day average, short the reverse, $2,000 initial and $2,500 trailing stop; run on the Norgate silver continuous contract with the Norgate Swiss franc contract as Data2 (R4 #346). DECLARED READINGS, UNVERIFIED.";
const MOORE: &str = "Steve Moore (Moore Research Center), 'Speaking of Seasonals', S&C V.12:10 (1994) p.420-429, Figures 2, 4, 6 (December crude oil, S&P 500 and T-bond seasonal trades 1983-1993, printed entry and exit dates, protective stops $1,250 / $2,600 / $2,600): run on the Norgate continuous contract of the printed market only (the book's trades are in the December contract), lane C6 (R4 #293 (1), #339).";
const JBSEA: &str = "Jake Bernstein, Seasonality: Systems, Strategies, and Signals (Wiley 1998) ch.7 p.99-106, the critical month indicator (CMI): copper with the December high/low and gold with the January high/low, weekly closes (the book prints a year-by-year commentary, no trade list): run on the Norgate continuous contract of the named market, back-adjusted daily bars (R4 #293 (1)), lane CV3.";
const CARDS_CV3: &[(&str, &str, &str)] = &[("jbsea_cmi_copper", "&HG", JBSEA), ("jbsea_cmi_gold", "&GC", JBSEA)];
const CARDS_C6: &[(&str, &str, &str)] = &[("scmoore_crude", "&CL", MOORE), ("scmoore_sp", "&SP", MOORE), ("scmoore_zb", "&ZB", MOORE)];
const CARDS_M3: &[(&str, &str, &str)] = &[("stad5_im2", "&SP", STAD5I2), ("ftm_rg_cot", "&SP", FTMCOT), ("nfgu_r2_metals", "&SI", NFR2)];
const CARDS_D3: &[(&str, &str, &str)] = &[("stad9_djnikkei", "&NKD", STAD9N), ("stad12_shifty", "&CL", STAD12S), ("jkbwts_gettess30", "&SP", JKGT)];
/// Lane R1-1116 (R4 #297/#339): Chan's two printed seasonal futures trades, each on its own Norgate continuous contract.
const CARDS_R1: &[(&str, &str, &str)] = &[
    ("ecqt_rb_seasonal", "&RB", "Ernest Chan, Quantitative Trading (Wiley 2009) ch.7 p.149 (RB, buy at the close of April 13, sell at the close of April 25, per-year table 1995-2008): run on the Norgate RBOB gasoline continuous contract (from 2005-10-03), signals and point P&L on the back-adjusted series, 42,000 gallons per contract (R4 #293 (1)-(3)), lane R1-1116."),
    ("ecqt_ng_seasonal", "&NG", "Ernest Chan, Quantitative Trading (Wiley 2009) ch.7 p.150 (June NG, buy at the close of February 25, exit April 15, per-year table 1995-2008): run on the Norgate natural gas continuous (front-month) contract, signals and point P&L on the back-adjusted series, 10,000 MMBtu per contract (R4 #293 (1)-(3)), lane R1-1116."),
];
const CARDS_PH: &[(&str, &str, &str)] = &[("ch_ntt_vidya_cmo", "&6S", "Tushar Chande & Stanley Kroll, The New Technical Trader (Wiley 1994) ch.8 p.179-189 (Tables 8.2-8.3: Swiss franc, CSI #39 perpetual contract, 5/83-5/88 and 6/88-4/93, US$1,500 initial stop): run on the Norgate Swiss franc continuous contract with the US$1,500 stop and one tick (0.0001) literal, back-adjusted daily bars (R4 #293 (1), (3)), lane PH."),("jcurt_jk23_jy", "&6J", JC), ("jcurt_jk26_bp", "&6B", JC), ("jcurt_jk20_usb", "&ZB", JC), ("jcurt_jk29_bp_lw19", "&6B", JC),("wdgig_pct3", "&ZW", "William Dunnigan, Gains in Grains (1954; New Blueprints for Gains in Stocks and Grains Part IV p.107-111): the 1940 Percentage Wheat Method (3% swings, 1 1/4c penetration, stop-and-reverse as the book's March 1954 wheat record) on the Norgate wheat continuous contract, cents per bushel literal (R4 #293 (1), (4)), lane PH."),("rfcfcp_dtdb", "&FESX", "Robert Fischer, Jens Fischer, Candlesticks, Fibonacci, and Chart Pattern Trading Tools (Wiley 2003) ch.4 p.45-51 (DJ EuroStoxx 50 futures, daily, 300-point swing, Table 4.1 Aug 2001 - Aug 2002): run on the Norgate EURO STOXX 50 continuous contract with the 300 points literal, back-adjusted daily bars (R4 #293 (1), (4)), lane PH."),("ltwr_waverider", "&ZC", WR), ("ltwr_waverider", "&CC", WR), ("ltwr_waverider", "&LE", WR), ("ltwr_waverider", "&HE", WR),
    ("ltwr_waverider", "&ZS", WR), ("ltwr_waverider", "&SB", WR), ("ltwr_waverider", "&ZM", WR), ("ltwr_waverider", "&ZN", WR), ("ltwr_waverider", "&ZB", WR),
    ("ltwr_waverider", "&CL", WR), ("ltwr_waverider", "&CT", WR), ("ltwr_waverider", "&GC", WR), ("ltwr_waverider", "&HG", WR), ("ltwr_waverider", "&NG", WR),
    ("ltwr_waverider", "&6S", WR), ("ltwr_waverider", "&SI", WR)];
/// Lane PB: Konstenius wave 1 (S&C V14:12), each printed parameter set on its own contract.
const CARDS_PB: &[(&str, &str, &str)] = &[
    ("mhptdi_tdi", "&ZB", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&6B", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&KC", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    // ("mhptdi_tdi", "&CL"): not run: the 2020-04-20 negative crude settlement leaves a TDI trade without a % base (raw_basis refuses the whole run)
    ("mhptdi_tdi", "&HG", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&CT", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&GE", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&GC", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&HO", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&6J", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&ZO", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&OJ", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&6S", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("mhptdi_tdi", "&SI", "M.H. Pee, Trend Detection Index, S&C V19:10 p.54-61 and Figure 2 (15 futures, 16 years): the sidebar spreadsheet rule on this Norgate continuous contract (one of the 14 Figure 2 markets the vault holds; no Deutschemark), back-adjusted (R4 #293 (1)), lane PB."),
    ("konwv_yen", "&6J", "Jeremy G. Konstenius, Combining Trend And Oscillator Signals, S&C V14:12 p.520-525: the wave 1 model with the yen parameters (30/5/50 weeks) on the Norgate continuous Japanese yen contract, back-adjusted weekly bars (R4 #293 (1)), lane PB."),
    ("konwv_bond", "&ZB", "Jeremy G. Konstenius, Combining Trend And Oscillator Signals, S&C V14:12 p.520-525: the wave 1 model with the T-bond parameters (20/10/30 weeks) on the Norgate continuous T-bond contract, back-adjusted weekly bars (R4 #293 (1)), lane PB."),
];
/// Lane PA1: Downs's tactical patterns (books::scdtac), each on the contract the article tests (S&C V.17:1).
const DOWNS: &str = "Walter T. Downs, The Tactical Trader, Technical Analysis of Stocks & Commodities V.17:1 (Jan 1999) p.27-37: weekly soybean gaps and monthly equilateral quads, each tested by the author on one futures market (Omega back-adjusted continuous data); run on the Norgate continuous contract of that market (R4 #293 (1)), lane PA1.";
const PEE: &str = "M.H. Pee, Trend Continuation Factor (S&C V.20:3 p.58-64) and Trend Intensity Index (S&C V.20:6 p.32-35): reversal systems tested on continuous contracts of 15 futures 1/4/1982-12/31/1998; each card runs on the Norgate continuous contract of one market the article tested and the vault holds (R4 #293 (1), #323 (1)), lane PA1.";
const CARDS_PA1: &[(&str, &str, &str)] = &[("scdtac_gaps_zs", "&ZS", DOWNS), ("scpee_tcf_zb", "&ZB", PEE), ("scpee_tcf_6b", "&6B", PEE), ("scpee_tcf_cl", "&CL", PEE), ("scpee_tcf_gc", "&GC", PEE), ("scpee_tcf_6j", "&6J", PEE), ("scpee_tcf_6s", "&6S", PEE), ("scpee_tcf_si", "&SI", PEE), ("scpee_tii_zb", "&ZB", PEE), ("scpee_tii_6b", "&6B", PEE), ("scpee_tii_cl", "&CL", PEE), ("scpee_tii_gc", "&GC", PEE), ("scpee_tii_6j", "&6J", PEE), ("scpee_tii_6s", "&6S", PEE), ("scpee_tii_si", "&SI", PEE)];
/// Lane PA2 (13 Nov 2026): Barrie's CBOT T-bond tests (books::scsbqs), on the T-bond continuous contract the article names.
const SBQS: &str = "Scott Barrie, 'Quasi-Seasonal Tendencies in Bond Futures', Technical Analysis of Stocks & Commodities V.14:1 (1996) p.19-25 (Figures 4, 7, 10: CBOT long bond futures 1979-1994, close-to-close, no costs): run on the Norgate T-bond continuous contract only (R4 #293 (1))";
const JMCT: &str = "John L. Momsen, 'Trade Crude Now', Technical Analysis of Stocks & Commodities V.19:8 (2001) p.53-56, sidebar 'Crude oil seasonal trade #2' (TradeStation code; November crude oil futures 1983-1999): run on the Norgate crude-oil continuous contract only (R4 #293 (1))";
const JMSB: &str = "John L. Momsen, 'Seasonal Trades And The Channel Breakout System', Technical Analysis of Stocks & Commodities V.18:2 (2000) p.36-43, sidebar 'Soybean seasonal trade' (TradeStation code; November soybean futures 1977-1999): run on the Norgate soybean continuous contract only (lane K3, 23 Nov 2026)";
const HC12M: &str = "Jeffrey A. Hirsch & John L. Person, Commodity Trader's Almanac 2012, seasonal trade boxes (ch.1-12): each card runs on the Norgate continuous contract of its own market (a labelled adaptation of the contract month the box names; lane K3, 24 Nov 2026)";
const CARDS_K3H: &[(&str, &str, &str)] = &[("hcta12m_02_l_cl_10", "&CL", HC12M), ("hcta12m_06_l_sb_11", "&SB", HC12M), ("hcta12m_12_l_zw_5", "&ZW", HC12M)];
const CARDS_PA2: &[(&str, &str, &str)] = &[("scsbqs_tuesday", "&ZB", SBQS), ("scsbqs_month_end", "&ZB", SBQS), ("scsbqs_april15", "&ZB", SBQS), ("scjmct_crude2", "&CL", JMCT), ("scjmsb_soy", "&ZS", JMSB), ("scasrb_breakout", "&ZB", ASRB)];
const ASRB: &str = "Alex Saitta, 'Range Breakout Trading in Treasury Bonds', Technical Analysis of Stocks & Commodities V.13:4 (1995) p.149-152 (Figure 4: one T-bond contract 1984-1994, closes, no costs; Morris's MetaStock transcription msws_gm9_range_breakout is held as NotTestable): run on the Norgate T-bond continuous contract only (R4 #293 (1))";
pub fn card_basis(def: &crate::connors::StrategyDef) -> Option<&'static str> { card(def.id).map(|c| c.2) }
/// Readiness: a futures card runs only on the continuous contract its source names (None = this is that contract, or not a futures card).
pub fn home(id: &str, t: &str) -> Option<String> {
    card(id)?;
    if is_dual(id) && of_ticker(t).is_none() { return None; } // R4 #367 (2): existing non-futures admissions are unchanged
    if id == "scsaitta_volma" && matches!(t, "NIFTY 50" | "NIFTYBANK") { return None; } // lane IN2 (R4 #340): the declared India index adaptation (futures volume as the volume proxy)
    let ms: Vec<&Market> = card_markets(id).into_iter().filter_map(|s| MARKETS.iter().find(|m| m.sym == s)).collect();
    let on = of_ticker(t).is_some_and(|m| ms.iter().any(|h| h.sym == m.sym));
    let names = |f: fn(&Market) -> String| ms.iter().map(|m| f(m)).collect::<Vec<_>>().join(", ");
    if let Some(h) = held(id, t) { return Some(format!("Not published on {t}: {h}; this card runs only on {} ({LABEL})", names(ticker))); }
    (!on).then(|| format!("Not published on {t}: the source trades {} futures; this card runs only on {} ({LABEL})", names(|m| m.name.to_string()), names(ticker)))
}

#[cfg(test)]
mod tests {
    #[test] fn non_usd_contract_has_no_usd_value() { let m = super::MARKETS.iter().find(|m| m.sym == "&YAP").unwrap(); assert!(super::usd_per_point(m, "2000-01-03").is_none()); } // review PF2 M20
    #[test] fn zb_open_label() { // R4 #331: every listed id is a live card; the label is appended only to them
        let ids: Vec<&str> = crate::books::catalogue().iter().map(|d| d.id).collect();
        for c in super::ZB_OPEN_CARDS.iter().chain(super::ZN_OPEN_CARDS).chain(super::ZC_OPEN_CARDS).chain(super::ZM_OPEN_CARDS).chain(super::ZS_OPEN_CARDS).chain(super::ZW_OPEN_CARDS).chain(super::GE_OPEN_CARDS) { assert!(ids.contains(&c.0), "{}", c.0); }
        let two = super::zb_open_notes("andro_andromeda", "x"); // a card on several contracts carries each label
        assert!(two.contains("this card's &ZN trades") && two.contains("this card's &ZC trades"));
        assert!(super::zb_open_notes("mhs_us800310_1", "x").starts_with("x On Norgate &ZB, from 1999-12 to 2000-10") && super::zb_open_notes("mhs_us800310_1", "x").contains("3 of this card's"));
        assert_eq!(super::zb_open_notes("dmadr_daily", "x"), "x");
    }
    #[test] fn v5_dual_cards_run_on_their_contract_and_keep_existing_admissions() { // R4 #367 (2) review follow-up
        for (id, own, other) in [("fot08_tnote", "10-Year T-Note (Norgate &ZN)", "Japanese Yen (Norgate &6J)"), ("ch_bta2_65sma_ravi", "S&P 500 (Norgate &SP)", "Japanese Yen (Norgate &6J)"), ("stad6_fps", "British Pound (Norgate &6B)", "Japanese Yen (Norgate &6J)"), ("mjspt_3dma", "ASX SPI 200 (Norgate &YAP)", "Japanese Yen (Norgate &6J)")] {
            assert!(super::home(id, own).is_none() && super::home(id, other).is_some() && super::home(id, "SPY").is_none(), "{id}");
            let def = crate::books::catalogue().into_iter().find(|d| d.id == id).unwrap();
            assert!(crate::instrument_policy::check(&def, own, false).is_none() && crate::instrument_policy::check(&def, "SPY", false).is_none(), "{id}");
            assert!(crate::instrument_policy::policy(&def).source_basis.contains("FUTURES CONTRACT") && crate::instrument_policy::policy(&def).source_basis.contains("#367 (2)"), "{id}");
        }
    }
    #[test] fn k1_gold_dual_cards_run_on_gold_futures_and_keep_gld() { // R4 #414 (Q414a)
        for id in ["hcta_gold_jan_short", "hcta_gold_aug_long", "hcta_gold_oct_short", "hcta_gold_nov_long", "scblack_gold"] {
            let def = crate::books::catalogue().into_iter().find(|d| d.id == id).unwrap();
            assert!(super::home(id, "Gold (Norgate &GC)").is_none() && super::home(id, "Silver (Norgate &SI)").is_some(), "{id}");
            assert!(crate::books::hcta::home(id, "Gold (Norgate &GC)").is_none() && crate::books::scblack::home(id, "Gold (Norgate &GC)").is_none(), "{id}");
            assert!(crate::books::hcta::home(id, "GLD").is_none() && crate::books::scblack::home(id, "GLD").is_none(), "{id}");
            assert!(crate::instrument_policy::check(&def, "Gold (Norgate &GC)", false).is_none() && crate::instrument_policy::check(&def, "GLD", false).is_none(), "{id}");
            assert!(crate::books::hcta::home(id, "SPY").is_some() || crate::books::scblack::home(id, "SPY").is_some(), "{id}: other ETFs stay refused (readiness home)");
        }
    }
    #[test] fn market_symbols_unique() { let mut v: Vec<&str> = super::MARKETS.iter().map(|m| m.sym).collect(); let n = v.len(); v.sort(); v.dedup(); assert_eq!(v.len(), n, "duplicate MARKETS symbol (lane merge)"); } // lane PF (review PF2 M4)
    use super::*;
    /// Lane PE (R4 #319): $NYA loads as its own context from Norgate's compact dates (volume 0 = none); only Holt's cards run on it.
    #[test]
    fn nya_context_loads_compact_dates_and_admits_only_holt() {
        let dir = std::env::temp_dir().join(format!("pe-nya-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("$NYA.csv"), "\"Date\",\"Symbol\",\"Security Name\",\"Open\",\"High\",\"Low\",\"Close\",\"Volume\"\n\"19800102\",\"$NYA\",\"NYSE Composite Index\",\"61.6\",\"61.6\",\"61.6\",\"61.6\",\"0\"\n\"19800103\",\"$NYA\",\"NYSE Composite Index\",\"61.2\",\"61.2\",\"61.2\",\"61.2\",\"50480000\"\n").unwrap();
        let mut data = BTreeMap::new();
        load_nya(&dir, &mut data);
        let r = &data[NYA_TICKER];
        assert_eq!((r.len(), r[0].date.as_str(), r[0].volume, r[1].volume), (2, "1980-01-02", None, Some(50480000.)));
        let _ = std::fs::remove_dir_all(&dir);
        let cat = crate::books::scholt::catalogue();
        assert!(crate::instrument_policy::check(&cat[0], NYA_TICKER, false).is_none());
        let other = crate::books::scweiss::catalogue();
        assert!(crate::instrument_policy::check(&other[0], NYA_TICKER, false).is_some_and(|i| i.note.contains("Holt")));
    }
    /// Lane U4 (Q30): the four Appel cards run on the book's own NYSE Composite / Nasdaq Composite contexts; no other card does.
    #[test]
    fn u4_appel_cards_are_admitted_on_their_own_composite() {
        let cat = crate::books::catalogue();
        let get = |id: &str| cat.iter().find(|d| d.id == id).unwrap();
        for id in ["apta_breadth_impulse", "apta_breadth_macd"] { assert!(crate::instrument_policy::check(get(id), NYA_TICKER, false).is_none(), "{id}"); assert!(crate::instrument_policy::check(get(id), COMP_TICKER, false).is_some(), "{id}"); }
        for id in ["apta_roc15", "apta_triple_mom"] { assert!(crate::instrument_policy::check(get(id), COMP_TICKER, false).is_none(), "{id}"); assert!(crate::instrument_policy::check(get(id), NYA_TICKER, false).is_some(), "{id}"); }
        assert!(crate::instrument_policy::check(get("apta_ma200_dji"), COMP_TICKER, false).is_some_and(|i| i.note.contains("Nasdaq Composite")));
        assert!(crate::instrument_policy::check(get("kpss_santa"), DOW_TICKER, false).is_none() && crate::instrument_policy::check(get("apta_roc15"), DOW_TICKER, false).is_some() && crate::instrument_policy::check(get("kpss_ndx_nov_jun"), DOW_TICKER, false).is_some()); // lane K2 (R4 #394)
        assert!(crate::instrument_policy::check(get("bllstr_vma_1_200_1"), DOW_TICKER, false).is_none() && crate::instrument_policy::check(get("bllstr_fma_1_50_1"), DOW_TICKER, false).is_none(), "Q426d: the bllstr cards are reviewed on $DJI");
        assert!(crate::instrument_policy::check(get("apta_roc15"), DOW_TICKER, false).is_some_and(|i| i.note.contains("kpss") && i.note.contains("bllstr")), "the refusal names the reviewed card families");
        assert!(crate::instrument_policy::check(get("apta_roc15"), "SPY", false).is_none()); // existing route unchanged
    }
    #[test]
    fn f3_excursion_and_gross_marks_on_the_unadjusted_contract() {
        // back-adjusted bars around -11, unadjusted close = back-adjusted + 91.5 (one roll offset)
        let mk = |d: &str, o: f64, h: f64, l: f64, c: f64| Row { ticker: "US T-Bond (Norgate &ZB)".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        let r = vec![mk("1990-01-02", -11.7, -11.0, -12.7, -11.2), mk("1990-01-03", -11.2, -10.0, -11.5, -10.5)];
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("RAW.Close".into(), vec![80.3, 81.0]);
        // long at the open of bar 0, exit at bar 1's close
        let t = Trade { dir: 1., legs: vec![Leg { i: 0, px: -11.7, w: 1. }], exit_i: 1, exit_px: -10.5, reason: "x".into(), entry_kind: "open", signal_i: 1, open: false, exits: vec![] };
        let (out, close) = raw_basis(&x, vec![t]).unwrap();
        assert!((trade_offset(&x, &out[0]) - 91.5).abs() < 1e-9 && (out[0].legs[0].px - 79.8).abs() < 1e-9);
        let (mae, mfe, _) = crate::accounting::excursion(&x, &out[0]).unwrap();
        assert!((mae - (78.8 / 79.8 - 1.)).abs() < 1e-12 && (mfe - (81.5 / 79.8 - 1.)).abs() < 1e-12, "{mae} {mfe}");
        assert_eq!(marks(&x, &out).unwrap(), close);
        let plain = Ctx::new(&r, &[], &[]); // no RAW series: offset 0, no marks
        assert!(trade_offset(&plain, &out[0]) == 0. && marks(&plain, &out).is_none());
    }
    #[test]
    fn f3_index_series_from_norgate_compact_dates() {
        let dir = std::env::temp_dir().join(format!("f3idx{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("$COMP.csv"), "\"Date\",\"Symbol\",\"Security Name\",\"Open\",\"High\",\"Low\",\"Close\",\"Volume\"\n\"19710205\",\"$COMP\",\"Nasdaq Composite Index\",\"100\",\"100\",\"100\",\"100.5\",\"0\"\n").unwrap();
        let m = load_indices(&dir);
        assert_eq!(m.get(&("*".to_string(), "NASDAQ_COMP".to_string())).and_then(|v| v.get("1971-02-05")), Some(&100.5));
        assert!(!m.contains_key(&("*".to_string(), "NYSE_COMP".to_string()))); // a missing file loads nothing
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn x4_ehrlich17_run_ends_before_a_nonpositive_unadjusted_price() {
        // R4 #316: the &CL series stays whole; only jkbwts_ehrlich17's run is capped (auto_end) / refused (check)
        let r: Vec<Row> = (0..10).map(|i| Row { ticker: "Crude Oil (Norgate &CL)".into(), date: format!("2020-04-{:02}", i + 10), open: 20., high: 20., low: 20., close: 20., volume: None }).collect();
        let mut x = Ctx::new(&r, &[], &[]);
        for k in ["RAW.Open", "RAW.High", "RAW.Low"] { x.extra.insert(k.into(), vec![30.; 10]); }
        let mut c = vec![30.; 10]; c[6] = -37.63; x.extra.insert("RAW.Close".into(), c);
        assert_eq!(first_nonpositive("jkbwts_ehrlich17", &x), Some(6));
        assert_eq!(first_nonpositive("mhs_cl850210_1", &x), None);
        let d = crate::books::jkbwts::catalogue().into_iter().find(|d| d.id == "jkbwts_ehrlich17").unwrap();
        let p = crate::connors::Params::new();
        let (end, note) = crate::readiness::auto_end(&x, &d, 0, 9, &p);
        assert!(end == 5 && note.is_some_and(|n| n.contains("2020-04-16") && n.contains("R4 #316")));
        assert!(crate::readiness::check(&x, &d, 0, 5, &p).map_or(true, |i| !i.note.contains("R4 #316")));
        assert!(crate::readiness::check(&x, &d, 6, 9, &p).is_some_and(|i| i.note.contains("R4 #316")));
    }
    use crate::connors::Leg;
    fn row(d: &str, c: f64) -> Row { Row { ticker: "US T-Bond (Norgate &ZB)".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn ticker_names_and_multipliers() {
        let zb = of_ticker("US T-Bond (Norgate &ZB)").unwrap();
        assert_eq!(zb.sym, "&ZB");
        assert!(of_ticker("SPX").is_none() && of_ticker("US T-Bond (Norgate &XX)").is_none());
        assert_eq!(usd_per_point(zb, "1990-01-02"), Some(1000.));
        assert_eq!(usd_per_point(zb, "1970-01-02"), None);
        assert_eq!(ticker(zb), "US T-Bond (Norgate &ZB)");
    }
    #[test]
    fn raw_basis_keeps_points_and_prices_in_the_held_contract() {
        // back-adjusted -11.7 .. -9.7 with a roll offset of +91.5: a long from -11.7 to -9.7 = +2 points on a 79.8 contract
        let r = vec![row("1978-03-10", -11.7), row("1978-03-13", -10.7), row("1978-03-14", -9.7)];
        let mut x = Ctx::new(&r, &[], &[]);
        x.extra.insert("RAW.Close".into(), vec![79.8, 80.8, 81.8]);
        let t = Trade { dir: 1., legs: vec![Leg { i: 0, px: -11.7, w: 1. }], exit_i: 2, exit_px: -9.7, reason: "x".into(), entry_kind: "close", signal_i: 2, open: false, exits: vec![] };
        let (out, close) = raw_basis(&x, vec![t]).unwrap();
        assert!((out[0].legs[0].px - 79.8).abs() < 1e-9 && (out[0].exit_px - 81.8).abs() < 1e-9);
        assert!((out[0].ret(0.) - 2. / 79.8).abs() < 1e-12);
        assert!((close[1] - 80.8).abs() < 1e-9);
        assert!((buy_hold(&x, 0, 2).unwrap()[2] - (1. + 2. / 79.8)).abs() < 1e-12);
        assert!(!invalid_bar(&x, 0) || x.series("RAW.Open").is_none());
    }
    fn f1c_rows(t: &str, bars: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        bars.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: t.into(), date: format!("1990-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    fn f1c_bond(closes: &[f64]) -> &'static [Row] {
        let b: Vec<_> = closes.iter().map(|&c| (c, c, c, c)).collect();
        Box::leak(f1c_rows("US T-Bond (Norgate &ZB)", &b).into_boxed_slice())
    }
    #[test]
    fn f1c_miser_entry_bar_stop_and_data2_refusal() {
        // REV-F1C b5ac727b M2: S&P below its 14-day SMA while bonds close above their 40-day SMA -> buy the next open; the
        // Trailing LX "ATR eb" stop (signal bar's high - 5 x ATR(10)) protects that entry bar
        let mut sp = vec![(100., 100.5, 99.5, 100.); 59];
        sp.extend([(99.8, 100.3, 98.9, 99.), (99., 99.5, 90., 92.), (92., 92.5, 91.5, 92.)]);
        let r = f1c_rows("S&P 500 (Norgate &SP)", &sp);
        let x = Ctx::new(&r, &r, &[]);
        assert!(data2_issue("stad11_miser", &x).is_some() && data2_issue("ch_bta2_cbo_ref", &x).is_none()); // no T-bond loaded: refused
        let mut b = vec![100.; 62]; b[59] = 101.;
        TEST_ROWS.with(|t| t.borrow_mut().insert("&ZB", f1c_bond(&b)));
        assert!(data2_issue("stad11_miser", &x).is_none());
        let t = crate::books::stad2::run("stad11_miser", &x, 0, 61, &crate::connors::Params::new()).unwrap();
        let atr = (9. * 1. + 1.4) / 10.; // true ranges 1.0 x 9 and 1.4 on the signal bar
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 60, 60), "{t:?}");
        assert!((t[0].legs[0].px - 99.).abs() < 1e-9 && (t[0].exit_px - (100.3 - 5. * atr)).abs() < 1e-9 && t[0].reason.contains("eb"), "{t:?}");
        TEST_ROWS.with(|t| t.borrow_mut().clear());
    }
    #[test]
    fn f1c_curbond_entry_stop_lives_five_bars() {
        // a setup only on bar 40 (bond XAverage rises that day only): its buy stop is sent for bars 41-45, not 46
        let franc = |jump: usize| -> Vec<Row> {
            let bars: Vec<_> = (0..60).map(|i| { let c = 1. + 0.00005 * i as f64; (c, c + if i == jump { 0.01 } else { 0.0005 }, c - 0.0005, c) }).collect();
            f1c_rows("Swiss Franc (Norgate &6S)", &bars)
        };
        let mut b = vec![100.; 60]; b[40] = 101.;
        TEST_ROWS.with(|t| t.borrow_mut().insert("&ZB", f1c_bond(&b)));
        let run = |r: &Vec<Row>| crate::books::stad2::run("stad5_curbond", &Ctx::new(r, r, &[]), 20, 59, &crate::connors::Params::new()).unwrap();
        let (a, z) = (franc(45), franc(46));
        let ta = run(&a);
        assert!(ta.len() == 1 && ta[0].legs[0].i == 45 && ta[0].dir > 0., "{ta:?}");
        assert!(run(&z).is_empty());
        TEST_ROWS.with(|t| t.borrow_mut().clear());
    }
    #[test]
    fn f1d_tdm12_sell_gold_filter_reads_gold_bars() {
        // TDM 12 = bar 11 (the month starts on the 1st); gold's close on bar 10 is above its close 10 gold bars earlier -> sell
        // the open of bar 11, out on the close of bar 14; no gold loaded -> no trade (readiness refuses: data2_issue)
        let r = f1c_rows("US T-Bond (Norgate &ZB)", &vec![(100., 101., 99., 100.); 20]);
        let run = || crate::books::lwlts::run("lwlts_tdm12_sell_gold_bonds", &Ctx::new(&r, &r, &[]), 0, 19, &crate::connors::Params::new()).unwrap();
        assert!(run().is_empty());
        let gold: Vec<_> = (0..20).map(|k| (300. + k as f64, 300. + k as f64, 300. + k as f64, 300. + k as f64)).collect();
        TEST_ROWS.with(|t| t.borrow_mut().insert("&GC", Box::leak(f1c_rows("Gold (Norgate &GC)", &gold).into_boxed_slice())));
        let t = run();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i), (1, -1., 11, 14), "{t:?}");
        TEST_ROWS.with(|t| t.borrow_mut().clear());
    }
    #[test]
    fn f1d_bond_channel_buys_the_sp_close_and_exits_on_the_bond_low() {
        // the bond closes above its 14 prior highs on bar 15 -> buy the S&P close; its low breaks the 17 prior lows on bar 20 ->
        // out at that S&P close (Fig. 15.1); no bond data -> no trade
        let sp = f1c_rows("S&P 500 (Norgate &SP)", &vec![(400., 401., 399., 400.); 24]);
        let run = || crate::books::lwlts::run("lwlts_bonds_channel_bstop", &Ctx::new(&sp, &sp, &[]), 0, 23, &crate::connors::Params::new()).unwrap();
        assert!(run().is_empty());
        let mut b = vec![(100., 100.5, 99.5, 100.); 24];
        b[15] = (100., 101., 100., 101.); b[20] = (100., 100., 98., 98.5);
        TEST_ROWS.with(|t| t.borrow_mut().insert("&ZB", Box::leak(f1c_rows("US T-Bond (Norgate &ZB)", &b).into_boxed_slice())));
        let t = run();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].entry_kind), (1, 15, 20, "close"), "{t:?}");
        assert!(crate::books::mhstp::window("lwlts_bonds_channel_bstop").is_some_and(|w| w.1 == "1995-07-31"));
        TEST_ROWS.with(|t| t.borrow_mut().clear());
    }
    #[test]
    fn f1d_bond_tdom_skips_a_partial_first_month() {
        // review B2: the series starts mid-month (1990-01-03 is the 2nd bar of January), so January's TDOM 1 is unknown; February's
        // first bar (index 20) is TDOM 1 -> bought at its open, out at the first profitable opening (bar 21)
        let mut r = f1c_rows("US T-Bond (Norgate &ZB)", &vec![(100., 100.5, 99.5, 100.); 24]);
        for (k, b) in r.iter_mut().enumerate() { b.date = if k < 20 { format!("1990-01-{:02}", 3 + k) } else { format!("1990-02-{:02}", k - 19) }; }
        r[21].open = 100.2;
        let t = crate::books::lwicw::run("lwicw_bond_tdom", &Ctx::new(&r, &r, &[]), 0, 23, &crate::connors::Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 20, 21), "{t:?}");
    }
    #[test]
    fn f1d_bond_holidays_on_the_contract_only() {
        // Thanksgiving 1990-11-22: "Sell Close Sixth TD Before" (bar of 1990-11-14) then "Buy Close Fourth TD Before" (11-16) reverses
        let d = ["1990-11-12", "1990-11-13", "1990-11-14", "1990-11-15", "1990-11-16", "1990-11-19", "1990-11-20", "1990-11-21", "1990-11-23", "1990-11-26"];
        let r: Vec<Row> = d.iter().map(|d| Row { ticker: "US T-Bond (Norgate &ZB)".into(), date: d.to_string(), open: 100., high: 100.2, low: 99.8, close: 100., volume: None }).collect();
        let t = crate::books::lwicw::run("lwicw_bond_holidays", &Ctx::new(&r, &r, &[]), 0, 9, &crate::connors::Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[1].dir, t[1].legs[0].i), (-1., 2, 4, 1., 4), "{t:?}");
        assert!(home("lwicw_bond_holidays", "SPX").is_some());
    }
    #[test]
    fn f1d_lwicw_bond_filter_cards() {
        // review m5: (1) Oops! revisited sell: the open above the setup day's high, a sell stop at that high, stop not armed on the
        // entry day; (2) first of month (no filter): bought on the open of TDOM 1, out on the close two days later; (3) the bond
        // flag is read on bar i-1: lwicw_sp_tdw_bonds refuses without bond data
        let d: Vec<String> = (0..30).map(|k| if k < 22 { format!("1990-01-{:02}", 2 + k) } else { format!("1990-02-{:02}", k - 21) }).collect();
        let mk = |b: &[(f64, f64, f64, f64)]| -> Vec<Row> { b.iter().zip(&d).map(|(&(o, h, l, c), d)| Row { ticker: "S&P 500 (Norgate &SP)".into(), date: d.clone(), open: o, high: h, low: l, close: c, volume: None }).collect() };
        let mut b = vec![(100., 101., 99., 100.); 30];
        b[22] = (100., 102., 99.9, 101.); b[23] = (101., 101.5, 100.5, 101.2); b[24] = (101.2, 101.6, 100.8, 101.4);
        let r = mk(&b);
        let t = crate::books::lwicw::run("lwicw_sp_first_of_month", &Ctx::new(&r, &r, &[]), 0, 29, &crate::connors::Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i), (1, 22, 100., 24), "{t:?}");
        // bonds rising 2 bars, falling 4 bars: set up an Oops! sell on bar 15 (open above bar 14's high 101), bonds below 4 bars ago
        let mut b = vec![(100., 101., 99., 100.); 30];
        for k in 0..14 { b[k] = (90. + k as f64, 91. + k as f64, 89. + k as f64, 90. + k as f64); }
        b[14] = (103.5, 104., 103.2, 103.8); b[15] = (104.5, 104.6, 103.0, 103.1); b[16] = (102.9, 103.5, 102.5, 103.0);
        let r = mk(&b);
        let zb: Vec<_> = (0..30).map(|k| { let c = 100. - k as f64 * 0.1; (c, c, c, c) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(crate::books::lwicw::run("lwicw_sp_tdw_bonds", &x, 0, 29, &crate::connors::Params::new()).unwrap().is_empty());
        TEST_ROWS.with(|t| t.borrow_mut().insert("&ZB", Box::leak(f1c_rows("US T-Bond (Norgate &ZB)", &zb).into_boxed_slice())));
        let t = crate::books::lwicw::run("lwicw_sp_oops_bonds", &x, 0, 29, &crate::connors::Params::new()).unwrap();
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 15, 104., 16, 102.9), "{t:?}");
        TEST_ROWS.with(|t| t.borrow_mut().clear());
    }
    #[test]
    fn f1d_bond_cards_bail_delay_and_nearer_stop() {
        // 1990-01-03 is a Wednesday: it opens above Tuesday's high 101 and falls through it -> Oops! sell at 101; the "4-day
        // bailout" waits for the opening 4 bars after entry although bar 3 already opens profitable
        let mut b = vec![(100., 100.5, 99.5, 100.), (100., 101., 99.5, 100.5), (101.5, 101.5, 100.5, 100.7)];
        b.extend([(100.8, 101.2, 100.6, 100.8); 5]);
        let r = f1c_rows("US T-Bond (Norgate &ZB)", &b);
        let x = Ctx::new(&r, &r, &[]);
        let t = crate::books::lwlts::run("lwlts_oops_sell_bonds_wed", &x, 0, 7, &crate::connors::Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 2, 101., 6, 100.8), "{t:?}");
        // "$1,500 or 50 percent of the previous day's range": range 1.0 -> the nearer 0.5 stop (101.5 - 0.5 = 101) is hit on the
        // way to the close 100.9 after the buy stop 101.5 fills (open 100.5 nearer the low: O -> L -> H -> C)
        let r = f1c_rows("US T-Bond (Norgate &ZB)", &[(100., 101., 100., 100.5), (100.5, 102., 100.4, 100.9)]);
        let t = crate::books::lwlts::run("lwlts_vb_bonds", &Ctx::new(&r, &r, &[]), 0, 1, &crate::connors::Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 101.5, 1, 101.), "{t:?}");
        assert!(held("lwlts_vb_bonds", "US T-Bond (Norgate &ZB)").is_some() && held("lwlts_oops_buy_bonds", "US T-Bond (Norgate &ZB)").is_none() && held("lwlts_gsv_bonds", "US T-Bond (Norgate &ZB)").is_none()
            && held("lwlts_talon_bondfilter", "S&P 500 (Norgate &SP)").is_some());
    }
    #[test]
    fn f1d_bonds_8day_close_entry_stop_reentry_target() {
        // close 101 > close 8 bars ago -> long on that close; $850 = 0.85 stop hit on bar 11 at 100.15, the same close (100.2 >
        // 100 eight bars back) re-enters; $3,500 = 3.5 target 103.7 hit on bar 12
        let mut b = vec![(100., 100., 100., 100.); 9];
        b.extend([(100., 101., 100., 101.), (101., 101., 100.5, 100.6), (100.6, 100.6, 100.1, 100.2), (100.3, 103.8, 100.3, 103.)]);
        let r = f1c_rows("US T-Bond (Norgate &ZB)", &b);
        let t = crate::books::lwlts::run("lwlts_bonds_8day", &Ctx::new(&r, &r, &[]), 0, 12, &crate::connors::Params::new()).unwrap();
        let v: Vec<_> = t.iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, (t.exit_px * 100.).round() / 100., t.entry_kind)).collect();
        assert_eq!(v, vec![(9, 101., 11, 100.15, "close"), (11, 100.2, 12, 103.7, "close"), (12, 103., 12, 103., "close")], "{t:?}");
        assert!(t[2].open); // bar 12 closes above 8 bars back: re-entered on the target bar's close
        let sp: Vec<Row> = r.iter().map(|b| Row { ticker: "SPX".into(), ..b.clone() }).collect();
        assert!(crate::books::lwlts::run("lwlts_bonds_8day", &Ctx::new(&sp, &sp, &[]), 0, 12, &crate::connors::Params::new()).is_some_and(|t| t.is_empty()));
        assert!(home("lwlts_bonds_8day", "US T-Bond (Norgate &ZB)").is_none() && home("lwlts_bonds_8day", "SPX").is_some());
    }
    #[test]
    fn f1c_tdm_bonds_on_the_contract_only() {
        // REV-F1C 81cb0080 M2: TDM 8 = the 8th bar of a month that starts on the 1st; out at the close of the third day after
        let r = f1c_rows("US T-Bond (Norgate &ZB)", &vec![(100., 101., 99., 100.); 28]);
        let x = Ctx::new(&r, &r, &[]);
        let t = crate::books::lwlts::run("lwlts_tdm8_bonds", &x, 0, 27, &crate::connors::Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 7, 10), "{t:?}");
        let sp: Vec<Row> = r.iter().map(|b| Row { ticker: "SPX".into(), ..b.clone() }).collect();
        assert!(crate::books::lwlts::run("lwlts_tdm22_bonds", &Ctx::new(&sp, &sp, &[]), 0, 27, &crate::connors::Params::new()).is_some_and(|t| t.is_empty()));
        assert!(home("lwlts_tdm18_bonds", "US T-Bond (Norgate &ZB)").is_none() && home("lwlts_tdm18_bonds", "SPX").is_some());
    }
    #[test]
    fn f1b_cards_run_only_on_their_contracts() {
        // lane F1B (R4 #293): each card on the book's contract(s) only; $ amounts at the contract's $ per point
        for (id, t) in [("lebtc_25x25", "US T-Bond (Norgate &ZB)"), ("lebtc_crossbow", "Swiss Franc (Norgate &6S)"), ("stad5_chbopb", "US T-Bond (Norgate &ZB)"),
                        ("stad5_fib382", "Gold (Norgate &GC)"), ("ch_bta2_goldbond_ma", "US T-Bond (Norgate &ZB)"), ("ch_bta2_long_bomb", "Soybeans (Norgate &ZS)")] {
            assert!(home(id, t).is_none(), "{id} on {t}");
            assert!(home(id, "SPX").is_some() && home(id, "Silver (Norgate &SI)").is_some(), "{id}");
        }
        let sf = MARKETS.iter().find(|m| m.sym == "&6S").unwrap();
        assert!((2500. / usd_per_point(sf, "1990-01-02").unwrap() - 0.02).abs() < 1e-12); // Crossbow $2,500 money stop
        for s in ["&KC", "&CT", "&GE", "&ZW", "&HO", "&HG", "&ZS"] { assert!(MARKETS.iter().any(|m| m.sym == s && !m.source.is_empty())); }
    }
}
