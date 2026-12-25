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
    Market { sym: "&PL", name: "Platinum", tick: 0.1, usd: &[("1978-05-15", 50.)],
        source: "NYMEX platinum futures: 50 troy ounces per contract, quoted in US$ per ounce (US$1.00 = US$50; tick 0.10 = US$5); the Norgate file's 42,512 prices from 1978-05-15 to 2020-09-11 are all multiples of 0.1, which confirms the tick, and the 50-ounce contract is applied from the first row of the data" },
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
    Market { sym: "&LBS", name: "Lumber", tick: 0.1, usd: &[("1979-03-21", 80.), ("2000-01-01", 110.)],
        source: "CME random length lumber futures, quoted in US$ per 1,000 board feet: 80,000 board feet per contract until the 1999 change (Federal Register notice of 24 Feb 1999, document 99-4548: CME proposal 80,000 -> 110,000 from the January 2000 month; 1.00 = US$80), 110,000 from 2000 (1.00 = US$110; tick 0.10 = US$11). Dollar amounts only, the size before 1999 is taken from that notice and not checked against older CME rules" },
    Market { sym: "&HG", name: "Copper", tick: 0.05, usd: &[("1978-04-27", 250.)],
        source: "COMEX high grade copper futures: 25,000 lb per contract, quoted in US cents per lb (1.00 cent = US$250; tick 0.05 cent = US$12.50)" },
    Market { sym: "&ZL", name: "Soybean Oil", tick: 0.01, usd: &[("1978-01-17", 600.)],
        source: "CBOT soybean oil futures: 60,000 pounds per contract, quoted in US cents per pound (1.00 = US$600; 0.01 = US$6); registered by lane K2 for the ContiCommodity seasonal calendar (17 Dec 2026)" },
    Market { sym: "&GF", name: "Feeder Cattle", tick: 0.025, usd: &[("1979-01-22", 500.)],
        source: "CME feeder cattle futures: 50,000 pounds per contract, quoted in US cents per pound (1.00 = US$500; 0.025 = US$12.50); registered by lane K2 for the ContiCommodity seasonal calendar (17 Dec 2026)" },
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
    Market { sym: "&KE", name: "KC HRW Wheat", tick: 0.25, usd: &[("1979-04-23", 50.)],
        source: "KCBT (now CME) Hard Red Winter wheat futures: 5,000 bushels per contract, quoted in US cents per bushel (1.00 = US$50; 0.25 = US$12.50)" },
    Market { sym: "&ZC", name: "Corn", tick: 0.25, usd: &[("1978-01-04", 50.)],
        source: "CBOT corn futures: 5,000 bushels per contract, quoted in US cents per bushel (1.00 = US$50; 0.25 = US$12.50)" },
    Market { sym: "&CC", name: "Cocoa", tick: 1., usd: &[("1979-12-19", 10.)],
        source: "ICE cocoa futures: 10 metric tonnes per contract, quoted in US$ per tonne (1.00 = US$10)" },
    Market { sym: "&SB", name: "Sugar No. 11", tick: 0.01, usd: &[("1978-10-17", 1_120.)],
        source: "ICE Sugar No. 11 futures: 112,000 lb per contract, quoted in US cents per lb (1.00 = US$1,120; 0.01 = US$11.20)" },
    Market { sym: "&ZF", name: "5-Year T-Note", tick: 1. / 128., usd: &[("1988-05-20", 1_000.)],
        source: "CBOT 5-year U.S. Treasury note futures: US$100,000 face value, quoted in points of par (1 point = US$1,000; 1/32 = US$31.25)" },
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
    // lane K1 (23 Dec 2026): the four other contracts of ggth_futures_mom's 18; contract sizes are exchange specifications (the rule reads closes only)
    Market { sym: "&ZT", name: "2-Year T-Note", tick: 0.0078125, usd: &[("1990-06-22", 2_000.)],
        source: "CBOT 2-year U.S. Treasury note futures: US$200,000 face value, quoted in points of par (1 point = US$2,000)" },
    Market { sym: "&FSMI", name: "Swiss Market Index", tick: 1., usd: &[("1999-01-04", 10.)],
        source: "Eurex SMI index futures: CHF 10 per index point; the usd row is in CHF, so futures::NON_USD refuses any US$ conversion" },
    Market { sym: "&FGBL", name: "Euro-Bund", tick: 0.01, usd: &[("1999-01-04", 1_000.)],
        source: "Eurex Euro-Bund futures: EUR 100,000 face value (1 point = EUR 1,000); the usd row is in EUR (NON_USD)" },
    Market { sym: "&CGB", name: "Canada 10-Year Bond", tick: 0.01, usd: &[("1996-10-02", 1_000.)],
        source: "Montreal Exchange 10-year Government of Canada bond futures: C$100,000 face value (1 point = C$1,000); the usd row is in CAD (NON_USD)" },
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
    Market { sym: "&LLG", name: "Long Gilt", tick: 0.01, usd: &[("1988-02-23", f64::NAN)],
        source: "ICE Futures Europe long gilt futures, quoted in price points (GBP); run by kdifs_gar2 on its own closes, no US$ value is used (futures::NON_USD)" },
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
pub const NON_USD: &[&str] = &["&YAP", "&FESX", "&SXF", "&FCE", "&FDAX", "&LFT", "&LLG", "&FSMI", "&FGBL", "&CGB"];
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
    ("$DJT", "DJ_TRANSPORT"),
    // lane K1 (R4 #643): Dow/gold ratio, so mpts_crb_gold reads spot gold as DJ_INDUSTRIAL / ratio
    ("#DJIXAU", "DOW_GOLD_RATIO"),
    // lane K6: Value Line Geometric for Aronson input 8 (dates rewritten yyyymmdd; folder ADDED_INDICES)
    ("$VLIC", "VALUE_LINE_GEOM"),
    // lane K6: the indices Ruggiero ch.1 reads as second data (folder ADDED_INDICES)
    ("$XAU", "XAU_INDEX"), ("$UTY", "PHLX_UTILITY"), ("$XOI", "XOI_INDEX"),
    ("$CRB", "CRB_INDEX"),
    // NASDAQ breadth 1978-2020 for ndbrm_nasdaq_ad
    ("#NASADV", "NASDAQ_ADVANCES"), ("#NASDEC", "NASDAQ_DECLINES"),
    // lane K6: Norgate NYSE advances / declines for the Hindenburg Omen (the NYSE_ADV file has missing days; folder ADDED_INDICES)
    ("_NYSEADV", "NYSE_ADVANCES"), ("_NYSEDEC", "NYSE_DECLINES")];

/// Lane PG (14 Nov 2026): daily HIGHS of the three Dow averages for stad7_dow (STAD Vol 7 Dow Theory: Data2-4 new highs).
/// $DJT mirrored by lane PG (SOURCES norgate-us-indices-20200908-pg); $DJI (PF) and $DJU (PB) were already mirrored.
pub const INDEX_HIGHS: &[(&str, &str)] = &[("$DJI", "DJ_IND_HIGH"), ("$DJT", "DJ_TRANS_HIGH"), ("$DJU", "DJ_UTIL_HIGH"), ("$XAU", "XAU_HIGH")];
/// Lane K6: XAU lows, for the true range in Ruggiero GA rule 1909.
pub const INDEX_LOWS: &[(&str, &str)] = &[("$XAU", "XAU_LOW")];
pub fn load_index_highs(dir: &std::path::Path) -> BTreeMap<(String, String), BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for ((file, name), column) in INDEX_HIGHS.iter().map(|x| (x, "High")).chain(INDEX_LOWS.iter().map(|x| (x, "Low"))) {
        let Ok(text) = std::fs::read_to_string(dir.join(format!("{file}.csv"))).or_else(|_| std::fs::read_to_string(dir.with_file_name(ADDED_INDICES).join(format!("{file}.csv")))) else { eprintln!("warning: index {file} highs not loaded from {}", dir.display()); continue };
        let mut lines = text.lines();
        let head = crate::parse_csv_fields(lines.next().unwrap_or(""));
        let (Some(di), Some(hi)) = (head.iter().position(|h| h == "Date"), head.iter().position(|h| h == column)) else { continue };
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
/// Index files added after the 20200908 copy (that folder is a locked source copy), in a sibling folder; missing = no data.
pub const ADDED_INDICES: &str = "norgate-us-indices-added-20261224";
pub fn load_indices(dir: &std::path::Path) -> BTreeMap<(String, String), BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for (file, name) in INDEX_SERIES {
        let Ok(text) = std::fs::read_to_string(dir.join(format!("{file}.csv"))).or_else(|_| std::fs::read_to_string(dir.with_file_name(ADDED_INDICES).join(format!("{file}.csv")))) else { eprintln!("warning: index {file} not loaded from {}", dir.display()); continue };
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
/// (card id, n, extra sentence when useful). n in all seven tables (R4 #828): trades in the table's months that are not reproduced
/// when the opens of those months are moved to the day's low and to the day's high; 0 stays where the card reads the open.
pub const ZB_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ss_study_fresh_adx_buy", 19, " Its default entries fill at the next open."), ("ss_study_fresh_adx_sell", 0, " Its default entries fill at the next open."), // R4 #889
    ("ctcn_goldfarb", 73, " Every entry depends on which side of the pivot the day opened."),
    ("lwdg2_money_supply_bonds", 48, " It trades at the open: 48 of its &ZB trades fall in those months and enter at the open."),
    ("ch_bta2_adx_burst", 5, " 5 of its &ZB trades are held through those months and enter at the open; none leaves at one."),
    ("cwin_window_two_rule_exit_test", 4, " 4 of its &ZB trades are entered and held in those months; its fills are at stops and closes."), // Q455
    ("pbwts_dow_oc", 43, " It trades the open every Monday-Friday it is set for; 43 of its &ZB trades fall in those months and enter at the open."), // Q455
    ("rgc_ga1723", 9, " It buys at the open: 8 of its &ZB entries fall in those months (9 trades are held through them)."), // Q455
    ("mrina_im_groups", 0, " It fills at the open; 1 of its &ZB trades is held through those months and none enters or leaves in them."), // R4 #859
    ("rgc_cot", 5, " 4 of its &ZB trades are entered in those months (8 open fills) and 1 more is held into them."), // R4 #774
    ("dmst2_noisechannel2", 6, " 6 of its &ZB trades are held through those months; none fills at an open there."),
    // Q428 (K1, 27 Nov 2026): counts measured on the Norgate &ZB runs (fills at the raw open in 1999-12..2000-10; trades held through those months in the sentence)
    ("mrina_xstoch14", 4, " Its orders fill at the next open; 4 of its 4 trades held through those months fill at an open."), ("hwdti_ma_sar", 0, " 7 of its trades are held through those months; its fills are at closes."), ("krftj_pro", 46, " 46 of its trades are held through those months; its stop fills read the open."), ("scpanag_2close", 0, " 5 of its trades are held through those months; its fills are at week closes."),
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
    ("fot08_pretrend", 57, " Its stop entries fill at the open on a gap; 56 of its &ZB trades are entered in those months (57 touch them)."), // Q461 K3
    ("lebfut_bigdipper", 5, " Its entry stop is set from the next open (reads the open); 5 of its trades are entered or held in those months (R4 #331, K3 Q439)."), // REV-1128a
    ("lg3k_tb_rev", 19, ""),
    ("lwicw_bond_month_day1", 11, ""), ("lwicw_bond_month_day1_gold", 7, ""), // lane F1D m6 (R4 #331), added at integration int-1114i2,
    ("rjmil_bigtrend", 12, " 12 of its &ZB trades have a fill at the open in those months (19 fills): long entries and time exits fill at the open."),
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("ch_cbpb_dollar", 8, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_cbpb_target", 8, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_cbpb_trail", 5, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_bta2_adx30", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_bta2_adx_rising", 9, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_bta2_cbo_20tick", 3, ""),
    ("ch_bta2_cbo_inside", 4, ""),
    ("ch_bta2_cbo_ref", 2, ""),
    ("ch_bta2_cbo_trail5", 13, " 1 of its order fill there is at the open's price."),
    ("ch_bta2_cbo_volexit", 6, ""),
    ("ch_bta2_goldbond_adx", 13, " 24 of its order fills there are at the open's price."),
    ("ch_bta2_goldbond_ma", 5, " 7 of its order fills there are at the open's price."),
    ("ch_bta2_intermarket_trio", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_bta2_pullback", 8, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("eykpa_oops", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ftm_rg_reportday", 5, " 5 of its order fills there are at the open's price."),
    ("ftm_rg_rstoch", 11, " All of them enter and leave at the open."),
    ("ftm_rg_monster", 2, " Both enter at the open."),
    ("jcast_swing", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jcrtr_tr2", 3, ""),
    ("lebtc_25x25", 5, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwdtfo_vb_hilo_bonds", 13, ""),
    ("lwicw_bond_holidays", 9, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_3up_thu_sell_bonds", 4, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_bonds_8day", 13, ""),
    ("lwlts_gsv_bonds", 32, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_month_day1_bonds", 11, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_oops_buy_bonds", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_oops_buy_bonds_ma9", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_oops_sell_bonds_ma9", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_oops_sell_bonds_wed", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_outside_down_bonds", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_outside_down_bonds_xthu", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm12_sell_bonds", 11, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm12_sell_gold_bonds", 4, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm18_bonds", 11, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm18_gold_bonds", 8, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm19_bonds", 11, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm20_bonds", 10, " 10 of its order fills there are at the open's price."),
    ("lwlts_tdm21_bonds", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm22_bonds", 5, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm22_gold_bonds", 4, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdm8_bonds", 11, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwlts_tdw_bonds", 15, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwmdc_bond_tdom20", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_dec_td14_buy", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_dec_td22_buy", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_jul_td12_sell", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_labor_buy", 1, " 2 of its order fills there are at the open's price."),
    ("lwnl_bond_memorial_buy", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_newyear_sell", 1, " 2 of its order fills there are at the open's price."),
    ("lwnl_bond_sep_td19_buy", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_sep_td20_buy", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_sep_td4_sell", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_sep_td9_sell", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwnl_bond_xmas_buy", 1, " 2 of its order fills there are at the open's price."),
    ("lwnl_bonds_oct", 1, " 1 of its order fill there is at the open's price."),
    ("lwnl_jan97_bonds", 1, " 1 of its order fill there is at the open's price."),
    ("lwstc_ma18_two_bar", 6, ""),
    ("mbhfe_bond_bill_utility", 5, " 9 of its order fills there are at the open's price."),
    ("pattb_oops", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_mom_rsi", 9, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_my_rsi", 12, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_trail_pct", 7, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pfwlk_ma50_break", 8, " 1 of its order fill there is at the open's price."),
    ("rgc_ga1197", 9, " 8 of its order fills there are at the open's price."),
    ("rgc_ga1909", 14, " 14 of its order fills there are at the open's price."),
    ("rgc_ga2329", 14, " 14 of its order fills there are at the open's price."),
    ("rgc_tb_ed_div", 6, " 10 of its order fills there are at the open's price."),
    ("rgc_tb_hg_div", 19, " 36 of its order fills there are at the open's price."),
    ("rgc_tb_uty_div", 16, " 30 of its order fills there are at the open's price."),
    ("rgc_tb_xau_div", 13, " 24 of its order fills there are at the open's price."),
    ("scswrl_reverse", 8, ""),
    ("scswrl_underlying", 9, ""),
    ("stad5_chbopb", 37, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tcdt_ut1", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tcdt_ut2", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tcdt_ut3", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tcdt_ut4", 5, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tcdt_ut5", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tchic_test48", 7, ""),
    ("tpl301_three_closes", 14, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("utt302_chande_pb", 8, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("w59tw_bci", 115, " With a different open inside the day's range it would take or leave trades on other days in those months."),
];
/// Lane PF (F1C item 4): the same 1999-12..2000-10 open episode on Norgate &ZN (10-year T-note), measured the ZB-OPEN.md way
/// (median |open - previous close| 0.5-1.5 ticks of 1/32 and 10-48% zero gaps in those months, vs 3-4.5 ticks and 0-10% in 1995-99).
pub const ZN_OPEN_NOTE: &str = "On Norgate &ZN, from 1999-12 to 2000-10 the open sits at or near the previous close (median gap 0.5-1.5 ticks, 10-48% of days exactly equal), as on &ZB (R4 #331), so open fills in those 11 months are not true opening prices (the whole history is kept).";
pub const ZN_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ctcn_goldfarb", 64, " Every entry depends on which side of the pivot the day opened."),
    ("ftm_rg_feedback", 3, " 3 of its trades are held through those months; none of its stop fills is at an open there."),
    ("ftm_rg_intermarket", 23, " All 23 lie inside the article's test period (1988-2002); the signals read closes only."),
    // review PF2 b9ca8ce8 M16: Abel's hard stop fills at the open when gapped; 4 of its 99 &ZN trades are held through those months
    ("scabeldiv_sma", 1, " They are held through those months; none of their exits fills at an open there."),
    // lane K4: Ruggiero T-note dates; only the Oct 2 exit is at an open by default
    ("ftm2_rg_tnote_seas", 1, " It is the exit of 2 October 2000, which fills at the open; with the option fill=1 the 2000 opens of 2 February and 26 April fall in it too."),
    ("andro_andromeda", 3, " Its orders all fill at the next open; signals read closes only."),
    ("ltwr_waverider", 4, " They are held through those months (a stop that the open gaps through fills at the open); none of their fills is at an open there."), // lane PH,
    ("rjmil_bigtrend", 12, " 12 of its &ZN trades have a fill at the open in those months (20 fills): long entries and time exits fill at the open."),
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("ch_cbpb_dollar", 9, " 9 of its order fills there are at the open's price."),
    ("ch_cbpb_target", 11, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_cbpb_trail", 4, " 4 of its order fills there are at the open's price."),
    ("ftm_rg_reportday", 6, " 6 of its order fills there are at the open's price."),
    ("ftm_rg_rstoch", 11, " All of them enter and leave at the open."),
    ("ftm_rg_monster", 2, " Both enter at the open."),
    ("jmtwc_bearish_engulfing", 9, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bearish_harami", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bearish_spinning_top", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_abandoned_baby", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_engulfing", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_harami", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_spinning_top", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_dragonfly_doji", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_gravestone_doji", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_hammer", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_hanging_man", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_inverted_hammer", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_morning_star", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_piercing_line", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_shooting_star", 5, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_black_crows", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_black_crows_bought", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_white_soldiers", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_tweezer_bottom", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jt_luxor_daily", 10, " 3 of its order fills there are at the open's price."),
    ("pbwts_mom_rsi", 7, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_my_rsi", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_trail_pct", 4, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tchic_test48", 6, ""),
    ("tpl301_three_closes", 19, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("utt302_chande_pb", 9, " 9 of its order fills there are at the open's price."),
];
/// Review PF2 e41b28c8 M17: Norgate &ZC (corn) has a longer episode of the same kind, 1999-12 to about 2006-12 (most months 15-82% of days
/// open exactly at the previous close and median gaps 0-12 bp, against 5-14% and 13-111 bp in 1999-06..11; mixed again from 2007).
pub const ZC_OPEN_NOTE: &str = "On Norgate &ZC, from 1999-12 to about 2006-12 the open often sits at the previous close (in most months 15-82% of days exactly equal, against 5-14% before), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
pub const ZC_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ss_study_fresh_adx_buy", 36, " Its default entries fill at the next open."), ("ss_study_fresh_adx_sell", 24, " Its default entries fill at the next open."), // R4 #889
    ("lebcafm_envelope", 45, " Its orders fill at the next open; 88 of its fills in 1999-12..2006-12 are at an open."),
    // lane K4: Ruggiero corn dates fill at the close by default
    ("ftm2_rg_corn_seas", 0, " This holds for the default close fills; with the option fill=1 its opens of 1999-12 to 2006 fall in it."),
    ("ch_bta2_adx_burst", 33, " 33 of its &ZC trades are held through 1999-12..2006-12; they enter at the open and 1 also leaves at one."),
    ("ilmer_mom12", 10, " Its orders fill at the next open; 9 of its fills in 1999-12..2006-12 are at an open."),
    ("slmma_delphic", 29, " 29 of its &ZC trades are held through 1999-12..2006-12; 5 fills (gapped stop orders) are at an open there."),
    ("jhbct_weekly_close", 0, " 70 of its trades are held through 1999-12..2006-12; none fills at an open there."), ("jhbct_weekly_close4", 0, " 136 of its trades are held through 1999-12..2006-12; 1 fills at an open there."),
    ("andro_andromeda", 30, " Its orders all fill at the next open; 7 of them fall inside The Trading Plan's 1980-2001 window and #168 passes without them."),
    ("scabeldiv_sma", 16, " They are held through those years; 2 of their exits fill at an open there."),
    ("ltwr_waverider", 23, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at an open there."), // lane PH,
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("bmsos_dmac", 40, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jb624_cot", 17, " 32 of its order fills there are at the open's price."),
    ("jmtwc_bearish_engulfing", 17, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bearish_harami", 32, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bearish_kicker", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bearish_spinning_top", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_abandoned_baby", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_engulfing", 47, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_harami", 39, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_kicker", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_bullish_spinning_top", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_dark_cloud_cover", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_dragonfly_doji", 4, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_gravestone_doji", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_hammer", 21, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_hanging_man", 3, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_inverted_hammer", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_loose_kicker", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_piercing_line", 20, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_shooting_star", 14, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_black_crows", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_black_crows_bought", 0, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_line_strike", 1, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_three_white_soldiers", 2, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_tweezer_bottom", 13, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jmtwc_tweezer_top", 4, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("jpma_two_range", 88, " 174 of its order fills there are at the open's price."),
    ("lwmil_momentum", 344, " 686 of its order fills there are at the open's price."),
    ("lwnl_corn_jul_td2_short", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwstc_ma18_two_bar", 50, " 8 of its order fills there are at the open's price."),
    ("pbwts_mom_rsi", 31, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_my_rsi", 34, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_trail_pct", 8, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pfwlk_ma50_break", 86, " 21 of its order fills there are at the open's price."),
    ("rgc_corn_counterseasonal", 9, " 18 of its order fills there are at the open's price."),
    ("tchic_test48", 56, " 4 of its order fills there are at the open's price."),
    ("wdgig_thrust", 152, " With a different open inside the day's range it would take or leave trades on other days in those months."),
];
/// Lane PH (WaveRider): the same CBOT pattern on soybean meal and soybeans, measured as ZC (share of days whose open equals the previous close).
pub const ZM_OPEN_NOTE: &str = "On Norgate &ZM, from 1999-12 to about 2007-12 the open often sits at the previous close (in most months 15-57% of days exactly equal, against 0-15% in 1995-99 and 0-14% from 2008), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
pub const ZM_OPEN_CARDS: &[(&str, usize, &str)] = &[("ltwr_waverider", 42, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at an open there."),
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("jb624_cot", 25, " 48 of its order fills there are at the open's price."),
    ("lwmil_momentum", 348, " 694 of its order fills there are at the open's price."),
    ("pfwlk_ma50_break", 104, " 27 of its order fills there are at the open's price."),
    ("tpl301_three_closes", 155, " With a different open inside the day's range it would take or leave trades on other days in those months."),
];
pub const ZS_OPEN_NOTE: &str = "On Norgate &ZS, from 1999-11 to about 2007-12 the open often sits at the previous close (13-41% of days exactly equal in most months to 2003, 5-24% to 2007, against 0-10% in 1995-99 and 0-14% from 2008), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
/// Lane PH (wdgig_pct3): Norgate &ZW (wheat), measured the same way: 27-30% of days open exactly at the previous close in 1998-07..2000,
/// 12-26% to 2005, against 4-10% in 1995-98 (11-14% in 2006-07, 9-10% in 2008).
pub const ZW_OPEN_NOTE: &str = "On Norgate &ZW, from 1998-07 to about 2005-12 the open often sits at the previous close (12-30% of days exactly equal in each half-year, against 4-10% in 1995-98), so open fills in those years are not true opening prices (the whole history is kept, as R4 #331).";
pub const ZW_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ss_study_fresh_adx_buy", 24, " Its default entries fill at the next open."), ("ss_study_fresh_adx_sell", 44, " Its default entries fill at the next open."), // R4 #889
    ("lebcafm_envelope", 55, " Its orders fill at the next open; 108 of its fills in 1998-07..2005-12 are at an open."),
    ("sckzlun_delay", 186, " Its orders fill at the next open: 332 of its fills in 1998-07..2005-12 are at an open (186 trades touch those years)."),
    // R4 #336 (lane PH): every live &ZW card that reads or fills at the open; n = trades held through the episode; fills at the open's
    // price = back-adjusted open + the trade's entry roll offset (review 4d49d05d B1; authors/ph/w/open_cards2.out)
    ("wdgig_pct3", 118, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_adx30", 20, " They are held through those years (a stop that the open gaps through fills at the open); 21 of their fills are at the open's price there."),
    ("ch_bta2_adx_rising", 67, " They are held through those years (a stop that the open gaps through fills at the open); 104 of their fills are at the open's price there."),
    ("ch_bta2_cbo_inside", 74, " They are held through those years (a stop that the open gaps through fills at the open); 3 of their fills are at the open's price there."),
    ("ch_bta2_cbo_ref", 10, " They are held through those years (a stop that the open gaps through fills at the open); 0 of their fills are at the open's price there."),
    ("ch_bta2_cbo_trail5", 85, " They are held through those years (a stop that the open gaps through fills at the open); 6 of their fills are at the open's price there."),
    ("ch_bta2_cbo_volexit", 68, " They are held through those years (a stop that the open gaps through fills at the open); 3 of their fills are at the open's price there."),
    ("ch_bta2_cbo_20tick", 31, " They are held through those years (a stop that the open gaps through fills at the open); 3 of their fills are at the open's price there."),
    ("ch_bta2_pullback", 56, " They are held through those years (a stop that the open gaps through fills at the open); 57 of their fills are at the open's price there."),
    ("scabeldiv_sma", 12, " They are held through those years (a stop that the open gaps through fills at the open); 0 of their fills are at the open's price there."),
    ("rjmil_bigtrend", 83, " 83 of its &ZW trades are held through those years; 116 of its fills in them are at an open (long entries and time exits)."),
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("jb624_cot", 23, " 45 of its order fills there are at the open's price."),
    ("lwmil_momentum", 328, " 654 of its order fills there are at the open's price."),
    ("lwnl_wheat_sep_td1_5_buy", 7, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("lwstc_ma18_two_bar", 57, " 14 of its order fills there are at the open's price."),
    ("nctg_vftt_wheat", 40, " 2 of its order fills there are at the open's price."),
    ("pbwts_mom_rsi", 39, " 10 of its order fills there are at the open's price."),
    ("pbwts_my_rsi", 43, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_trail_pct", 10, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pfwlk_ma50_break", 97, " 27 of its order fills there are at the open's price."),
    ("tpl301_three_closes", 142, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("wdgig_thrust", 197, " With a different open inside the day's range it would take or leave trades on other days in those months."),
];
/// R4 #336 (lane PH): Norgate &GE (Eurodollar) opens, measured with authors/ph/w/opencheck.py: the open equals the previous close on
/// 16-58% of days in every year from 1993 (under 15% to 1988; 15-27% in 1989-92). Closes-only cards (scnbps_cross, scpged_weekly) get none.
pub const GE_OPEN_NOTE: &str = "On Norgate &GE (Eurodollar), from 1993 the open equals the previous close on 16-58% of days in every year (under 15% to 1988), while the close repeats the previous close on about half as many days (e.g. 2016: 44% against 15%), so most of it is the vendor's open, not tick size, and open fills and open-based levels from 1993 may not be true opening prices (labelled, R4 #336; the whole history is kept, as R4 #331).";
pub const GE_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ss_study_fresh_adx_buy", 195, " Its default entries fill at the next open."), ("ss_study_fresh_adx_sell", 119, " Its default entries fill at the next open."), // R4 #889
    ("jaeg_ed_ma20", 608, " Its orders all fill at the next open; 1214 of its fills fall in those years."),
    ("lebfut_millennium", 200, " They have an entry or an exit from 1993 on (205 of its 302 trades); its stop entries and exits fill at the open when it gaps through, and its profit and time exits fill at the next open."), // lane I2 (R4 #392)
    ("ch_bta2_adx30", 85, " They are held through those years (a stop that the open gaps through fills at the open); 90 of their fills are at the open's price there."),
    ("ch_bta2_adx_rising", 230, " They are held through those years (a stop that the open gaps through fills at the open); 356 of their fills are at the open's price there."),
    ("ch_bta2_cbo_inside", 270, " They are held through those years (a stop that the open gaps through fills at the open); 51 of their fills are at the open's price there."),
    ("ch_bta2_cbo_ref", 1, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_cbo_trail5", 206, " They are held through those years (a stop that the open gaps through fills at the open); 19 of their fills are at the open's price there."),
    ("ch_bta2_cbo_volexit", 202, " They are held through those years (a stop that the open gaps through fills at the open); 15 of their fills are at the open's price there."),
    ("ch_bta2_cbo_20tick", 5, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_long_bomb", 36, " They are held through those years (a stop that the open gaps through fills at the open); 2 of their fills are at the open's price there."),
    ("ch_bta2_pullback", 139, " They are held through those years (a stop that the open gaps through fills at the open); 151 of their fills are at the open's price there."),
    ("scabeldiv_sma", 41, " They are held through those years (a stop that the open gaps through fills at the open); 19 of their fills are at the open's price there."),
    ("andro_andromeda", 89, " Its orders all fill at the next open; 178 of its fills fall in those years."),
    ("mhptdi_tdi", 70, " Its orders all fill at the next open; 138 of its fills fall in those years."),
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("ch_cbpb_dollar", 222, " 220 of its order fills there are at the open's price."),
    ("ch_cbpb_target", 218, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("ch_cbpb_trail", 91, " 92 of its order fills there are at the open's price."),
    ("pbwts_mom_rsi", 79, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_my_rsi", 80, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tchic_test48", 165, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("tpl301_three_closes", 462, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("utt302_chande_pb", 214, " With a different open inside the day's range it would take or leave trades on other days in those months."),
];
pub const ZS_OPEN_CARDS: &[(&str, usize, &str)] = &[
    ("ss_study_fresh_adx_buy", 47, " Its default entries fill at the next open."), ("ss_study_fresh_adx_sell", 38, " Its default entries fill at the next open."), // R4 #889
    ("atm10_sma30_soy", 238, " Its orders fill at the next open (a gapped stop at that day's open); 448 of its fills in 1999-11..2007-12 are at an open."),
    ("lebcafm_envelope", 56, " Its orders fill at the next open; 110 of its fills in 1999-11..2007-12 are at an open."),
    ("acbff_bean_july", 9, " They enter at the open; 12 of the fills in 1999-11..2007-12 are at the open's price."),
    ("acbff_bean_march", 8, " They enter at the open; 10 of the fills in 1999-11..2007-12 are at the open's price."),
    ("ch_bta2_adx_burst", 36, " 36 of its &ZS trades are held through 1999-11..2007-12; they enter at the open and 2 also leave at one."),
    ("ilmer_mom12", 14, " Its orders fill at the next open; 13 of its fills in 1999-11..2007-12 are at an open."),
    ("jscgf_runday_cc", 0, " 29 of its trades are held through 1999-11..2007-12; none fills at an open there."), ("slmma_delphic", 43, " 43 of its &ZS trades are held through those years; 8 fills (gapped stop orders) are at an open there."),("ltwr_waverider", 39, " They are held through those years (a stop that the open gaps through fills at the open); 7 of their fills are at an open there."),
    // R4 #828: n = trades opened in 1999-11..2007-12; the signal reads the open.
    ("lebtcb_bean_gap", 249, " The signal itself reads the open, so both signals and fills of those months are unreliable: all 249 trades opened then change with another open inside the day's range."),
    // K8 scan 25 Dec (authors/rev/OPEN-CARDS-GAP-1225.tsv): n = trades in the months whose result changes when the opens of those months are moved to the low or the high.
    ("ch_bta2_long_bomb", 18, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("dtrdb_third_band", 92, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("gnhpc_swing7", 64, " 2 of its order fills there are at the open's price."),
    ("jb624_cot", 17, " 32 of its order fills there are at the open's price."),
    ("jpma_two_range", 100, " 198 of its order fills there are at the open's price."),
    ("lwlts_ma_soy2530", 105, " 208 of its order fills there are at the open's price."),
    ("lwlts_ma_soy525", 130, " 258 of its order fills there are at the open's price."),
    ("lwmil_momentum", 349, " 696 of its order fills there are at the open's price."),
    ("lwstc_ma18_two_bar", 58, " 8 of its order fills there are at the open's price."),
    ("lwstc_soy_oct30", 9, " 9 of its order fills there are at the open's price."),
    ("pbwts_mom_rsi", 42, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_my_rsi", 49, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pbwts_trail_pct", 35, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("pfwlk_ma50_break", 93, " 22 of its order fills there are at the open's price."),
    ("scdtac_gaps_zs", 6, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("scjmsb_soy", 14, " 1 of its order fill there is at the open's price."),
    ("tpl301_three_closes", 138, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("w59tw_bci", 414, " With a different open inside the day's range it would take or leave trades on other days in those months."),
    ("wdgig_thrust", 216, " With a different open inside the day's range it would take or leave trades on other days in those months."),
];
/// The card notes with every matching open-episode label appended (&ZB, &ZN, &ZC; unchanged for other cards).
pub fn zb_open_notes(id: &str, notes: &str) -> String {
    let mut s = notes.to_string();
    for (table, note, sym) in [(ZB_OPEN_CARDS, ZB_OPEN_NOTE, "&ZB"), (ZN_OPEN_CARDS, ZN_OPEN_NOTE, "&ZN"), (ZC_OPEN_CARDS, ZC_OPEN_NOTE, "&ZC"), (ZM_OPEN_CARDS, ZM_OPEN_NOTE, "&ZM"), (ZS_OPEN_CARDS, ZS_OPEN_NOTE, "&ZS"), (ZW_OPEN_CARDS, ZW_OPEN_NOTE, "&ZW"), (GE_OPEN_CARDS, GE_OPEN_NOTE, "&GE")] {
        if let Some((_, n, extra)) = table.iter().find(|c| c.0 == id) {
            if !s.is_empty() { s.push(' '); }
            let v = if *n == 1 { "differs" } else { "differ" };
            s += &format!("{note} {n} of this card's {sym} trades in those months {v} when the opens of those months are moved to the day's low or high.{extra}");
        }
    }
    s
}

/// R4 #801 (3): the live &ES / &NQ cards that read the open, fill at it or gap-fill stops and limits at it (authors/rev/SP-OPEN-1225.md, classes A-C).
const EVENING_OPEN_IDS: &[&str] = &[
    "jmtwc_bullish_kicker", "jmtwc_bearish_kicker",
    "lwmdc_open_up_oc", "acbff_eight_stop33", "acbff_eight_stop66", "acbff_six_stop66", "acbff_six_q66",
    "acbff_six_q66_v2", "tscom_aztec", "bfmm_esl", "adbld_es_daily", "brymc_es_breakout",
    "fot08_3bar", "lonr8_nr8", "tdexo_exit_one", "bfmm_nql", "jmtwc_hanging_man",
    "jmtwc_hammer", "jmtwc_inverted_hammer", "jmtwc_shooting_star", "jmtwc_morning_star", "jmtwc_evening_star",
    "jmtwc_gravestone_doji", "jmtwc_dragonfly_doji", "jmtwc_bullish_engulfing", "jmtwc_bearish_engulfing", "jmtwc_bullish_harami",
    "jmtwc_bearish_harami", "jmtwc_bullish_spinning_top", "jmtwc_bearish_spinning_top", "jmtwc_bullish_abandoned_baby", "jmtwc_bearish_abandoned_baby",
    "jmtwc_three_white_soldiers", "jmtwc_three_black_crows", "jmtwc_three_black_crows_bought", "jmtwc_three_line_strike", "jmtwc_piercing_line",
    "jmtwc_dark_cloud_cover", "jmtwc_tweezer_top", "jmtwc_tweezer_bottom", "jmtwc_loose_kicker", "jt_luxor_daily",
    "hkmmts_bb_fade", "hkmmts_bb_fade_2day", "dbwat_wfbo", "ehcat_stoch_anticipation", "fot08_nerves",
    "jcast_swing", "jcrtr_tr1", "jcrtr_tr2", "tlpro_ma50", "scabeldiv_sma",
];
/// Text only: no price or calculation changes.
pub fn evening_open_note(id: &str, ticker: &str) -> Option<&'static str> {
    if !(ticker.ends_with("(Norgate &ES)") || ticker.ends_with("(Norgate &NQ)")) || !EVENING_OPEN_IDS.contains(&id) { return None; }
    Some("On the E-mini index futures the stored open is the first price of the evening session, not the morning open a day-session chart shows. What this rule reads or fills at the open (opening gaps, candle bodies, levels measured from the open, gap fills of stops and limits) therefore differs from what a day-session trader saw.")
}

/// R4 #604: the one label for &ZB / &ZN results that begin before March 2000. Text only: no price or calculation changes.
pub fn price_scale_note(ticker: &str, from: &str) -> Option<&'static str> {
    if from >= "2000-03-01" { return None; }
    match ticker {
        "US T-Bond (Norgate &ZB)" => Some("Before 2000 the data vendor's 30-year bond prices are about one sixth lower than the prices printed at the time (checked on dated prices of 1988-1998). Dollar and point results of those years are smaller by about the same share, and a fixed dollar or point stop or target acts as if it were about 1.2 times as wide. Percentages and win rates of rules without fixed amounts are hardly affected."),
        "10-Year T-Note (Norgate &ZN)" => Some("Before 2000 the data vendor's 10-year note prices are about one tenth lower than the prices printed at the time (checked on three prices of mid-1998 only). Dollar and point results of those years are smaller by about the same share, and a fixed dollar or point stop or target acts as if it were about 1.1 times as wide. Percentages and win rates of rules without fixed amounts are hardly affected."),
        _ => None,
    }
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
/// Lane K6: the Northeast Investors Trust (high-yield mutual fund, NTHEX) as its own context, from extra_data/us/ADJ_NTHEX.csv
/// (NAV with distributions; one level a day). Only the two cards of the Appels that print a result for this fund are admitted.
pub const NTHEX_TICKER: &str = "Northeast Investors Trust (NTHEX, total return)";
pub const NTHEX_CARDS: &[&str] = &["apoi_hy_125_050", "mahrs_hy_stops"];
pub fn load_nthex(path: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) {
    let rows: Vec<Row> = std::fs::read_to_string(path).unwrap_or_default().lines().skip(1).filter_map(|l| {
        let (d, v) = l.trim().split_once(',')?;
        let v: f64 = v.parse().ok().filter(|v| *v > 0.)?;
        if d < "1985-01-01" { return None; } // R4 #694: 1980-84 holds month-end NAVs carried forward; daily from Jan 1985
        Some(Row { ticker: NTHEX_TICKER.into(), date: d.into(), open: v, high: v, low: v, close: v, volume: None })
    }).collect();
    if rows.is_empty() { eprintln!("warning: NTHEX not loaded from {}", path.display()); return; }
    println!("context {NTHEX_TICKER}: {} bars {} -> {}", rows.len(), rows[0].date, rows[rows.len() - 1].date);
    data.insert(NTHEX_TICKER.into(), rows);
}
pub fn load_nya(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$NYA", NYA_TICKER, data) }
/// Lane U4 (Q30): the Nasdaq Composite as its own context, from Norgate $COMP (same directory and loader as $NYA). Appel, Technical
/// Analysis (2005) p.59-61 trades the Nasdaq Composite (Triple Momentum, 15-day ROC). Close is real throughout; Norgate's open/high/low
/// equal the close in the early years, so only these close-only cards are admitted (instrument_policy::check).
pub const COMP_TICKER: &str = "Nasdaq Composite (Norgate $COMP)";
pub const COMP_CARDS: &[&str] = &["ndbrm_nasdaq_ad" /* Ned Davis chart 2-30 */, "apta_roc15", "apta_triple_mom",
    // lane I2 (R4 #394): Masonson's Nasdaq Composite 1971-2002 moving-average SAR tests (All About Market Timing p.143-145), fills at the close
    "masmt_ma20_sar", "masmt_ma25w_sar",
    "kpss_ndx_nov_jun" /* lane K2, R4 #394: Kirkpatrick Table 8.4 OTC/NDX 1971-2007, close-to-close */,
    // lane I2 (R4 #394): Glen Larson, Nasdaq Composite 200-day band (p.294) and Mulloy, MACD-DEMA1 on the weekly Nasdaq Composite (S&C V.12:1 Figure 2)
    "sglr_nasdaq_ma200_band", "scpmdm_macd",
    "kbttm_donchian32" /* Q426d (K1, 28 Nov 2026): Brown, 32-day close Donchian on the Nasdaq Composite 12/29/95-12/23/05, next-close fills */];
/// Lane I2 (R4 #394): the S&P 500 index back to 1928 as its own context, from Norgate $SPX (same directory and loader as $NYA / $COMP).
/// Masonson's All About Market Timing (2004) tests its seasonal and presidential-cycle rules on the S&P 500 1950-1995 (p.100-126); the vault's
/// own SPX starts in 1983. Norgate's $SPX is the price index (no dividends); it has no real opens before 1962 (open = close) and mostly repeats the
/// previous close from 1962 to about 2005. Only the cards listed here are admitted (instrument_policy::check): close-fill cards and, since R4 #765, cards that
/// fill at the next open and say on the card what that means on this file.
pub const SPX_TICKER: &str = "S&P 500 Index (Norgate $SPX)";
pub const SPX_CARDS: &[&str] = &["mzwws_fed_indicator" /* lane K6: Tables 4-5 are on the S&P 500 from 1958 */, "hirsld_labor_week" /* lane K4, R4 #614 d: Hirsch Labor Day week */, "masmt_ndr_oct1_may3", "masmt_pres_best2", "masmt_pres_worst2", "masmt_vakkur_switch", "masmt_vakkur_lev_seasonal", "masmt_vakkur_lev_all", "masmt_pres_lev2", "masmt_pres_lbm", "masmt_pres_optimal",
    "mbsot_renshaw_divcon" /* K1: the book starts 1953; the vault S&P starts 1983 */,
    "mbsot_nhnl_tbill" /* K1: results from 1954; the vault S&P starts 1983 */,
    "gibson_shen_spread" /* K1: the book starts 1970; the vault S&P starts 1983 */,
    "hassett_pe_average" /* K1: the average starts 1928; the vault S&P starts 1983 */,
    "dent_decennial" /* K1: the print starts 1952; the vault S&P starts 1983 */,
    "sdytm_yield_15y_ma" /* K1: the yield timer needs the history from 1928 */,
    "winston_ma15m" /* K1: the S&P history from 1928 */,
    "brussee_price_dividend" /* K1: the holdings before 1983 need the Norgate file */,
    "mbsot_trim_yield" /* K1: NYSE breadth from 1965, the book starts 1982; the vault S&P starts 1983 */,
    "mpts_sp_cp_yield" /* K1: Pring Table 17-1 is since 1960; the vault S&P starts 1983 */,
    "mbhfe_upvol77" /* Q443 (K1, 28 Nov 2026): Norgate $SPX 1928+ with the NYSE breadth from 1965-03-01 */, "ftm2_rg_santa", "ftm2_rg_santa_up" /* lane K2, R4 #394: Ruggiero Futures Mag Feb 2002 pp.51-52, S&P 500 cash 1962-2001, fills at closes */, "mbhfe_cpi_fast_slow" /* K1, R4 #637: Boucher prints from 1943; Norgate $SPX 1928+ */, "mbhfe_unemployment" /* table from 1947 */, "mbhfe_ind_production" /* from 1945 */, "mbhfe_capacity_util" /* from 1948 */, "mbhfe_consumer_sentiment" /* from 1952 */, "mzwws_installment_debt" /* from 1944 */, "mzwws_monetary_model", "mzwws_super_model", "mzwws_double_barreled" /* K6: from 1954 */];
pub fn load_spx(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$SPX", SPX_TICKER, data) }
pub fn load_comp(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$COMP", COMP_TICKER, data) }
/// Lane K2 (24 Nov 2026, R4 #394): the long Dow history as its own context, from Norgate $DJI (1896-05-26..2020-09-04, same directory and
/// loader as $NYA / $COMP). Kirkpatrick's seasonal-pattern book (kpss) prints Dow results from 1900-1938; the vault's own DJI starts
/// 1970. Closes are real; open/high/low equal the close in the early years, so only close-to-close cards are admitted (kpss, bllstr, Hirsch's Labor Day week).
pub const DOW_TICKER: &str = "Dow Jones Industrial Average (Norgate $DJI 1896-2020)";
pub fn dow_card(id: &str) -> bool { id == "ndbrm_cpi_smoothing" /* lane K1: charts 2-23 / 3-5 time the Dow from 1966 */ || id == "ndbrm_prime_reversal" /* lane K1: chart 4-8 times the Dow from 1954 */ || id == crate::books::mrbpw::JL /* K1 R4 #749.3: Merrill counts the Dow from 1897, close fills */ || id == "stoken_dow_cycle" /* lane K6, R4 #748.2: Table 13-1 runs from 1896 */ || id == "hirsld_labor_week" /* lane K4, R4 #614 d: Table 68 is the Dow */ || (id.starts_with("kpss_") && !id.starts_with("kpss_ndx")) || id.starts_with("bllstr_") || id == crate::books::clasing::ID /* K1 D056695: Clasing trades the Dow Industrials from 1953 */ /* Q426d (K1, 28 Nov 2026): Brock-Lakonishok-LeBaron: close-only rules printed on DJIA 1897-1986 */ || id == crate::books::pspec::YEAR /* K1 R4 #746.1: Table 9.3 is a long-history year rule */ }
pub fn load_dow(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$DJI", DOW_TICKER, data) }
/// Lane K1 (R4 #643): the CRB index as its own context, from Norgate $CRB (1994-01..2020-09, same directory and loader as $NYA).
/// Pring (Trading Systems Explained Ch.18) tests on the CRB Composite itself; only mpts_crb_gold is admitted on it.
pub const CRB_TICKER: &str = "CRB Index (Norgate $CRB)";
pub fn load_crb(dir: &std::path::Path, data: &mut BTreeMap<String, Vec<Row>>) { load_index_ctx(dir, "$CRB", CRB_TICKER, data) }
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
    // Q561 (R4 #460): a FUT1 ledger view carries back-adjusted futures bars; the contract held at entry = adjusted - the entry bar's offset
    if let Some(o) = x.extra.get(crate::fut1::VIEW_OFF) { return o.get(e).map_or(0., |o| -o); }
    raw_close(x).and_then(|r| r.get(e)).map_or(0., |r| r - x.c[e])
}
/// The close series an equity curve marks shifted futures trades with (back-adjusted close + each trade's offset over its
/// window), None on a non-futures context. Gross equity / gross statistics use it like normalized_run does.
pub fn marks(x: &Ctx, trades: &[Trade]) -> Option<Vec<f64>> {
    if !x.extra.contains_key(crate::fut1::VIEW_OFF) { raw_close(x)?; }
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
const POSITIVE_RAW_ONLY: &[&str] = &["rjmil_bigtrend" /* lane K1 */, "dunci_ma100" /* lane K5: always-in 100-day trend rule on &CL, run ends 2020-04-17 */, "jscgf_runday_bo", "jscgf_runday_cc", "radge_ma220", "stad12_shifty", "jkbwts_ehrlich17", "lebfut_roughneck", "lebfut_wildcat", "kltmv_ema_band", "ch_bta2_cbo_trail5", "ch_bta2_cbo_volexit", "ch_bta2_cbo_inside", "ch_bta2_cbo_ref", "ch_bta2_cbo_20tick",
    "ch_bta2_adx_rising", "ch_bta2_pullback",
    "scpee_tcf_cl", "scpee_tii_cl" /* lane PA1, R4 #324 review 9af03996 B1 */,
    "scnbps_cross" /* lane PG: Balsara crossover on &CL (R4 #326) */,
    "hcta_crude_oil_feb_long", "hcta_crude_oil_apr_long" /* lane D2: Almanac crude seasonals hold across 2020-04-20 */,
    "svtvc_lsm7" /* lane K4: daily % input, p.173 */,
    "hcta12m_02_l_cl_10" /* lane K3: the February long crude trade of 2020 is held across 2020-04-20, like hcta_crude_oil_feb_long */,
    "mrina_im_groups" /* lane K6: stop-and-reverse on &CL, run ends 2020-04-17 */,
    "rgc_cl_dx_ma40", "rgc_cl_dx_corr", "rgc_cl_xoi_div", "rgc_cl_dx_div" /* lane K4: Ruggiero stop-and-reverse crude rules */];
/// The first bar whose unadjusted open/high/low/close is <= 0, for a POSITIVE_RAW_ONLY card on a futures context.
pub fn first_nonpositive(id: &str, x: &Ctx) -> Option<usize> {
    if !(POSITIVE_RAW_ONLY.contains(&id) || crate::books::jmtwc::is_card(id)) { return None; } // lane K1: all jmtwc cards on &CL end 2020-04-17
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
    ("acbff_bean_march", "&ZS", "Collins, Beating the Financial Futures Market (2006) Ch.41 p.183 and p.233, Table 41.8: buy soybeans in March, 1965-2005 (40 trades, 70%, net $31,725) on November futures; run on the Norgate front-month soybean continuous series (&ZS, back-adjusted, rolls inside some trades) as a declared #340 adaptation; $50 a cent, one contract, no costs."),
    ("acbff_bean_july", "&ZS", "Collins, Beating the Financial Futures Market (2006) Ch.41 p.185 and p.233, Table 41.10: sell soybeans short in July, 1965-2005 (40 trades, 60%, net $31,675) on November futures; run on the Norgate front-month soybean continuous series (&ZS, back-adjusted, rolls inside some trades) as a declared #340 adaptation; $50 a cent, one contract, no costs."),
    ("acbff_bean_dual", "&ZS", "Collins, Beating the Financial Futures Market (2006) Ch.4 p.11-12, Fading Closes - Dual Entries, daily soybeans: run on the Norgate soybean continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #414): entry stops at the previous close or high/low, one-night hold, Day-2 objective/stop at the Day-1 extremes, five unstated details labelled on the card, no costs"),
    ("stad13_cbi", "&6S", "Omega Research, STAD Vol 13 (2000) ch.8 p.87-98, Currency/Bonds/Dollar Index (CBI): the printed TradeStation code run on the Norgate Swiss franc continuous contract with the Norgate T-bond (Data2) and Dollar Index (Data3) contracts, each XAverage on its own bars carried to the currency's dates (R4 #293 (1), #414); book test 1/2/95-4/4/00 on Swiss franc (optimised inputs), no slippage or commission; $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("stad13_cbi", "&6J", "Omega Research, STAD Vol 13 (2000) ch.8 p.87-98, Currency/Bonds/Dollar Index (CBI): the printed TradeStation code run on the Norgate Japanese yen continuous contract with the Norgate T-bond (Data2) and Dollar Index (Data3) contracts, each XAverage on its own bars carried to the currency's dates (R4 #293 (1), #414); book test 1/2/95-4/4/00 on Japanese yen (optimised inputs), no slippage or commission; $ amounts at the contract's $ per point (futures::MARKETS)."),
    ("jbtywr_wheat_0901", "&ZW", "Bernstein, Trade Your Way to Riches Now! (1996) Seasonals Part II, Key Date Seasonals (December wheat): the printed entry and exit dates run on the Norgate wheat continuous contract (&ZW, back-adjusted daily bars; R4 #293 (1), #414), closing stop on the unadjusted close (R4 #301); the book's record is one contract month, so it is a declared adaptation; no costs."),
    ("jbtywr_tbond_0418", "&ZB", "Bernstein, Trade Your Way to Riches Now! (1996) Seasonals Part II, Key Date Seasonals (June T-bond): the printed entry and exit dates run on the Norgate T-bond continuous contract (&ZB, back-adjusted daily bars; R4 #293 (1), #414), closing stop on the unadjusted close (R4 #301); the book's record is one contract month, so it is a declared adaptation; no costs."),
    ("jbtywr_hogs_1030", "&HE", "Bernstein, Trade Your Way to Riches Now! (1996) Seasonals Part II, Key Date Seasonals (December live hogs): the printed entry and exit dates run on the Norgate live hogs continuous contract (&HE, back-adjusted daily bars; R4 #293 (1), #414), closing stop on the unadjusted close (R4 #301); the book's record is one contract month, so it is a declared adaptation; no costs."),
    ("jb624_kd_hogs_0702", "&HE", "Bernstein, 6-2-4 Winning Strategies and Systems (2006) pdf pp.60-64, Key Date Seasonals (lean hogs): the printed entry and exit dates and close-only % stop run on the Norgate lean hogs continuous contract (&HE, back-adjusted daily bars; R4 #293 (1), #277 (5)), the stop % on the unadjusted entry close (R4 #423); the report's record is one contract month, so it is a declared adaptation; no costs."),
    ("jb624_kd_htgoil_0725", "&HO", "Bernstein, 6-2-4 Winning Strategies and Systems (2006) pdf pp.60-64, Key Date Seasonals (heating oil): the printed entry and exit dates and close-only % stop run on the Norgate heating oil continuous contract (&HO, back-adjusted daily bars; R4 #293 (1), #277 (5)), the stop % on the unadjusted entry close (R4 #423); the report's record is one contract month, so it is a declared adaptation; no costs."),
    ("jb624_kd_soy_0714", "&ZS", "Bernstein, 6-2-4 Winning Strategies and Systems (2006) pdf pp.60-64, Key Date Seasonals (soybeans): the printed entry and exit dates and close-only % stop run on the Norgate soybeans continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #277 (5)), the stop % on the unadjusted entry close (R4 #423); the report's record is one contract month, so it is a declared adaptation; no costs."),
    ("jb624_kd_cad_0717", "&6C", "Bernstein, 6-2-4 Winning Strategies and Systems (2006) pdf pp.60-64, Key Date Seasonals (Canadian dollar): the printed entry and exit dates and close-only % stop run on the Norgate Canadian dollar continuous contract (&6C, back-adjusted daily bars; R4 #293 (1), #277 (5)), the stop % on the unadjusted entry close (R4 #423); the report's record is one contract month, so it is a declared adaptation; no costs."),
    ("rgc_corn_counterseasonal", "&ZC", "Ruggiero, Cybernetic Trading Strategies (1997) Ch.2 p.57, corn seasonal short and counterseasonal long: run on the Norgate corn continuous contract (&ZC, back-adjusted daily bars; R4 #293 (1), #414): calendar orders at the open of the dated bar, four unstated details labelled on the card, no costs"),
    ("nctg_vftt_wheat", "&ZW", "Kleinman, The New Commodity Trading Guide (2009) ch.4 Voice from the Tomb pdf p.55-58: the six printed wheat dates with a 15 cent stop and target run on the Norgate continuous wheat; the 15 cents is US$750 at US$50 a point (futures::MARKETS), the contract the book trades"),
    ("dvent_entry1", "&GC", "Davey, Entry and Exit Confessions of a Champion Trader, Entry #1 (printed TradeStation code, \"I have used this entry in the metals sector\"): run on the Norgate gold continuous contract (&GC, back-adjusted daily bars; R4 #293 (1), #414); the US$1,000 open-loss allowance at the contract's US$ per point (futures::MARKETS)."),
    ("dvent_entry1", "&SI", "Davey, Entry and Exit Confessions of a Champion Trader, Entry #1 (printed TradeStation code, \"I have used this entry in the metals sector\"): run on the Norgate silver continuous contract (&SI, back-adjusted daily bars; R4 #293 (1), #414); the US$1,000 open-loss allowance at the contract's US$ per point (futures::MARKETS)."),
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
const CHANDE_BURST: &str = "Chande, Beyond Technical Analysis (Wiley 1997) ch.4 p.111-116, Tables 4.12-4.13: the ADX burst system tested on 17 futures markets (1/75-7/95 or the market's first data) with a $5,000 initial stop and $100 costs; run on the Norgate continuous contract of each market Norgate carries (no Deutsche mark series), the $5,000 at the contract's $ per point (R4 #293 (1), (3)). The book's live hogs run on the Norgate lean hogs contract (&HE), $400 per point; the live-hog contract of the book's years is not held (R4 #340). In the book's window our share of winning trades is above Table 4.12's on 14 of the 16 markets (10 points on average); no single printed reading explains it.";
const CHANDE5: &str = "Chande, Beyond Technical Analysis (Wiley 1997) ch.5 p.148-173, Tables 5.1-5.13: tested on British pound, coffee, cotton, crude oil, Deutsche mark, Eurodollar, gold, Japanese yen, U.S. bond and wheat futures (1/75-7/95 or the market's first data) with a $1,500 initial stop and $100 slippage and commission; run on the Norgate continuous contract of each market Norgate carries (no Deutsche mark series), the $1,500 at the contract's $ per point (R4 #293 (1), (3)), lane F1B; on crude oil every system but the ADX crossover runs to 2020-04-17, the day before the unadjusted price turned negative (R4 #316, #326).";
const CHANDE_LB: &str = "Chande, Beyond Technical Analysis (Wiley 1997) p.173-177, Table 5.15 (the Long Bomb TradeStation code, 1/1/82-7/10/95): tested on British pound, coffee, cotton, Deutsche mark, Eurodollar, heating oil, Japanese yen, soybeans, Swiss franc and U.S. bond futures with a $1,500 stop; run on the Norgate continuous contract of each market Norgate carries (no Deutsche mark series) except coffee (12.2% of trades in the book window same-day order-dependent, #240); on heating oil and T-bond only inside the book's 1/1/82-7/10/95 window (R4 #314 (3)), one contract per signal (the book's NumC sizing is not modelled), \"1 point\" = one tick of the contract (#57), lane F1B.";
const CHANDE_IM: &str = "Chande, Beyond Technical Analysis (Wiley 1997) p.126-129, Tables 4.15 and 4.17: the gold-bond intermarket systems (gold, and soybeans or copper, signal the U.S. bond futures trade; continuous contracts 8/21/77-7/10/95, $5,000 initial stop, $100 slippage and commission); run on the Norgate T-bond continuous contract with the Norgate gold / soybean / copper contracts as Data2 joined by date (R4 #293 (1)), the $5,000 = 5.00 bond points, lane F1B.";
const LEB_25: &str = "LeBeau & Tan, 25 x 25 Bond System v2.0 manual (System Traders Club 1998): +DI(14) > -DI(14), ADX(14) > 20, RSI(4) < 50, buy stop 18/32 above the close, $2,500 money stop (2.5 points), 25-day-low stop that becomes the 2-day low after 25 days or once open profit exceeds 5 x the 45-day ATR (the module reproduces the manual's own Us.txt trade list exactly); run on the Norgate T-bond continuous contract (R4 #293 (1)); Norgate does not say which session its T-bond series is (the manual used day-session bonds), lane F1B.";
const LEB_CB: &str = "LeBeau & Elden, Crossbow Swiss Franc System v1.0 manual (System Traders Club 1999): ADX/ATR setups, buy stop at the 2-day high / sell stop at the prior low, ATR trailing stops, $2,500 money stop, stop and reverse (the module reproduces the manual's own SF.LNG trade list, 67/67); run on the Norgate Swiss franc continuous contract with the $2,500 at $125,000 per 1.00 (= 0.02) and the contract tick 0.0001 (R4 #293 (1), (3)), lane F1B.";
const STAD5: &str = "Omega Research, System/Strategy Trading and Development Club (STAD) Vol 5 (1998): the printed TradeStation code with the Format dialog stops in the book's contract dollars (T-bonds $1,000 per point: $1,000 money stop = 1.0, $200 breakeven = 0.2 for Channel Breakout with Pullback, ch.4 p.77-84; gold $100 per point: $200 money stop = 2.0, $400 $ risk trailing = 4.0 for Fibonacci .382, ch.3 p.34-41); run on the Norgate continuous contract of the book's test market (R4 #293 (1), (3)), lane F1B.";
const NFGU: &str = "Nelson Freeburg, Building a Mechanical Trading System from the Ground Up (TAG XVIII workbook, 1996): Pathfinder (formulas p.1, T-bond setup), Channel 25 (Fig. 27 TradeStation code) and CQIII (formulas p.4-5), tested on Deutsche mark, Swiss franc, British pound and Japanese yen futures 1/78-9/96 (10/96 for Pathfinder) with $2,000 stops; run on the Norgate continuous contract of each currency Norgate carries (no Deutsche mark series), the $2,000 at the contract's $ per point (R4 #293 (1), (3)); Pathfinder reads the Norgate T-bond contract as Data2, lane F1C.";
const LWDG2_WT: &str = "Larry Williams, The Definitive Guide to Futures Trading Vol. II, PDF 150-151: day trade T-Bonds (and T-Bills, not held) on Thursday in the direction of Wednesday's close; run on the Norgate T-bond continuous contract (&ZB, back-adjusted daily bars; R4 #293 (1)).";
const LWTDM: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999) p.88-89, Table 6.7: buy the open of the trading day of the month shown, $1,500 stop from the entry day, exit on the close of the third day after entry, T-bond futures 1977-1998; run on the Norgate T-bond continuous contract ($1,500 = 1.5 points at $1,000 per point; R4 #293 (1), (3)), lane F1C.";
const CARDS_F1B: &[(&str, &str, &str)] = &[
    ("nfgu_channel25", "&6S", NFGU), ("nfgu_channel25", "&6B", NFGU), ("nfgu_channel25", "&6J", NFGU),
    ("nfgu_cqiii", "&6S", NFGU), ("nfgu_cqiii", "&6B", NFGU), ("nfgu_cqiii", "&6J", NFGU),
    ("nfgu_pathfinder", "&6S", NFGU), ("nfgu_pathfinder", "&6B", NFGU), ("nfgu_pathfinder", "&6J", NFGU),
    ("stad5_chbopb", "&ZB", STAD5), ("stad5_fib382", "&GC", STAD5),
    ("lwdg2_money_supply_bonds", "&ZB", LWDG2_WT),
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
    ("ch_bta2_adx_burst", "&6B", CHANDE_BURST), ("ch_bta2_adx_burst", "&6C", CHANDE_BURST), ("ch_bta2_adx_burst", "&KC", CHANDE_BURST), ("ch_bta2_adx_burst", "&HG", CHANDE_BURST), ("ch_bta2_adx_burst", "&ZC", CHANDE_BURST), ("ch_bta2_adx_burst", "&CT", CHANDE_BURST), ("ch_bta2_adx_burst", "&CL", CHANDE_BURST), ("ch_bta2_adx_burst", "&GC", CHANDE_BURST), ("ch_bta2_adx_burst", "&HO", CHANDE_BURST), ("ch_bta2_adx_burst", "&6J", CHANDE_BURST), ("ch_bta2_adx_burst", "&HE", CHANDE_BURST), ("ch_bta2_adx_burst", "&OJ", CHANDE_BURST), ("ch_bta2_adx_burst", "&ZS", CHANDE_BURST), ("ch_bta2_adx_burst", "&SP", CHANDE_BURST), ("ch_bta2_adx_burst", "&6S", CHANDE_BURST), ("ch_bta2_adx_burst", "&ZB", CHANDE_BURST),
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
    ("nfmt_quadram_tbond", &["&ZB"]), ("lebsp_piranha", &["&ZB"]), ("pbwts_intermarket", &["&ZB"]), ("mcmil_tbond_sp", &["&ZB"]),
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
/// Also holds the &SP open-as-published caps (R4 #801), which are about the open, not a multiplier.
const USD_WINDOW: &[(&str, &str, &str, &str, &str)] = &[
    // R4 #889: Fresh ADX fills at the next open
    ("ss_study_fresh_adx_buy", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("ss_study_fresh_adx_sell", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    // R4 #801: the other &SP cards that enter or gap-fill at the open (rev/SP-OPEN-1225.md classes A, B, C); per contract, their other markets keep the whole history
    ("rgc_mon_tb26", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("stad11_miser", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("ehcat_stoch_anticipation", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("jctra_intermarket_ma", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("jctra_intermarket_three", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("kzex_countertrend", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("tpl301_three_closes", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("utt302_chande_pb", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("w59tw_bci", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("jcrtr_tr1", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("jcrtr_tr2", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("pfwlk_ma50_break", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("scabeldiv_sma", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    ("scmoore_sp", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY),
    // R4 #801 (2): the SPI open changes only this contract; the card's index, ETF and stock pages keep the whole history
    ("mjspt_3dma", "&YAP", "1983-02-16", "1991-12-31", crate::books::mhstp::YAP_WHY),
    ("tcdt_tb_orb2", "&ZB", "1979-01-02", "1987-12-31", TB2_WHY),("andro_andromeda", "&DX", "1985-11-20", "1996-07-31", USD_WHY),
    ("scchvid_ravi", "&SP", "1982-04-21", "1991-07-31", SCCHVID_WHY), ("ch_bta2_65sma_ravi", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("scgusper_4_5_8", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwnl_tg_close", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("acbff_moy", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("acbff_rx15", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("dmast_kalman_ghk", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ss_study_gap_failure_buy", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rgc_tdom17_long", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rgc_runaway_gap", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rgc_runaway_gap_f5", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("tcdt_idp1", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("tcdt_idp2", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY),
    // K3 review of ctcn_goldfarb (R4 #801 (1)): the entry reads which side of the pivot the day opened
    ("ctcn_goldfarb", "&SP", "1982-04-21", "1995-07-31", crate::books::mhstp::OPEN_WHY)];
const SCCHVID_WHY: &str = "the article's reference deviations (6 and 4 S&P points, 'a 10-year average' of 1980s weekly data) are used literally on the S&P contract (R4 #293 (4)); they belong to the article's period (to July 1991), and later the smoothing constant 0.15 x s10 / 4 exceeds 1 on more and more weeks, so only that period is published";
const USD_WHY: &str = "the contract's US$ per point is known only to 1996-07-31 (R4 #323/#324: US$500 per index point 1985-11..1996-07; the start of the later US$1,000 contract is not established), and this card's $4,000 risk limit and $10,000 profit exit need it (R4 #334)";
/// The published run period of a card on ticker `t`, if it is limited to the book's window (BOOK_WINDOW) or to a known multiplier (USD_WINDOW).
pub fn window(id: &str, t: &str) -> Option<(&'static str, &'static str)> {
    let s = of_ticker(t)?.sym;
    BOOK_WINDOW.iter().map(|w| (w.0, w.1, w.2, w.3)).chain(USD_WINDOW.iter().map(|w| (w.0, w.1, w.2, w.3))).chain(WINDOW_Q430.iter().map(|w| (w.0, w.1, w.2, w.3))).chain(WINDOW_Q455.iter().map(|w| (w.0, w.1, w.2, w.3))).chain(WINDOW_Q463.iter().map(|w| (w.0, w.1, w.2, w.3))).find(|w| w.0 == id && w.1 == s).map(|w| (w.2, w.3))
}
/// Why `window` limits the run (for readiness::auto_end's label and the refusal).
pub fn window_why(id: &str, t: &str) -> &'static str {
    of_ticker(t).and_then(|m| USD_WINDOW.iter().chain(WINDOW_Q430.iter()).chain(WINDOW_Q455.iter()).chain(WINDOW_Q463.iter()).find(|w| w.0 == id && w.1 == m.sym)).map_or("the book's test window on this contract, R4 #314 (3)", |w| w.4)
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
const NBTE: &str = "Grant Noble, The Trader's Edge (PDF p.21): the 18-day moving average standard system the book proposes for 'all the major futures'; run on this Norgate continuous contract (vendor roll instead of the book's 30-days-before-delivery switch, a declared #340 adaptation). Contracts whose open series carry an open-artefact label (&ZB, &ZN, &ZC, &ZM, &ZW, &ZS, &GE, &SP, &ES) are left out because the card fills at the open, and crude (&CL) because its back-adjusted series goes below zero in years the system trades, which the engine refuses to publish.";
/// Lane K1 (Q560, row Q558T1046).
const CARDS_Q560: &[(&str, &str, &str)] = &[("nbte_ma18", "&6A", NBTE), ("nbte_ma18", "&6B", NBTE), ("nbte_ma18", "&6C", NBTE), ("nbte_ma18", "&6E", NBTE), ("nbte_ma18", "&6J", NBTE), ("nbte_ma18", "&6S", NBTE), ("nbte_ma18", "&GC", NBTE), ("nbte_ma18", "&SI", NBTE), ("nbte_ma18", "&HG", NBTE), ("nbte_ma18", "&HO", NBTE), ("nbte_ma18", "&NG", NBTE), ("nbte_ma18", "&RB", NBTE), ("nbte_ma18", "&KC", NBTE), ("nbte_ma18", "&CT", NBTE), ("nbte_ma18", "&SB", NBTE), ("nbte_ma18", "&CC", NBTE), ("nbte_ma18", "&OJ", NBTE), ("nbte_ma18", "&LE", NBTE), ("nbte_ma18", "&HE", NBTE)];
/// Lane K1 (Q565, row 253).
const JYFXT: &str = "Jimmy Young, FXTE Trade Tactics Coaching Course Manual, Workbook pp.39-42 (daily EURUSD, 60-period average, 100-point filter, stop and reverse): run on the Norgate Euro FX continuous contract as the held euro series (R4 #340 adaptation).";
const CARDS_Q565: &[(&str, &str, &str)] = &[("jyfxt_sma60", "&6E", JYFXT)];
const DFWMA: &str = "Secret of DebtFreedom Forex, Chapter 6 pp.26-31 (WMA5 / WMA20 crossover, stop and reverse; the book names no pair or timeframe): run on the Norgate currency futures as the held currency series (R4 #340 adaptation).";
const HCSC: &str = "Doctrader, Harmonic Stock Clock, signal-line pages pdf p.47, 71-72 (daily 9/45/189 averages, cross of the green 9-day line; the book trades index futures): run on the Norgate S&P 500 and Nasdaq-100 index futures continuous contracts (&SP, &ES, &NQ; R4 #340 adaptation).";
const SSBCC: &str = "Gary Ford, Systems Trading for Spread Betting, Chapter 14 printed pp.150-152 (channel crossover: SMA of highs / lows 200, EMA 5/10 exit; the book runs 60-minute forex charts): run on daily closes of the Norgate currency futures as the held currency series (R4 #340 adaptation).";
const JBSTB: &str = "Jake Bernstein, Seasonal Trader's Bible, Keydate trade pages (pdf pp.36-178, 272-351, 488-500): the printed Enter / Exit / Stop setup run on the Norgate continuous contract of its market (R4 #277 (5), #293, #423).";
const FGCOM: &str = "Fontanills, Getting Started in Commodities, ch.12 pdf pp.436-439 (live cattle seasonal: long Jul 31 to Nov 30, short Mar 31 to Jun 30): run on the Norgate Live Cattle continuous contract (&LE, back-adjusted), a declared adaptation (the book names no contract month or roll, R4 #340/#277 (5)); UNVERIFIED";
const CARDS_FGCOM: &[(&str, &str, &str)] = &[("fgcom_le_long_0731_1130", "&LE", FGCOM), ("fgcom_le_short_0331_0630", "&LE", FGCOM)];
const CARDS_JBSTB: &[(&str, &str, &str)] = &[("jbstb_6b_0807_0812_s10", "&6B", JBSTB), ("jbstb_6b_1228_1231_s70", "&6B", JBSTB), ("jbstb_6c_0208_0212_s10", "&6C", JBSTB), ("jbstb_6c_0717_0725_s10", "&6C", JBSTB), ("jbstb_6c_0806_0824_s20", "&6C", JBSTB), ("jbstb_6c_0910_0914_s10", "&6C", JBSTB), ("jbstb_6j_0506_0520_s70", "&6J", JBSTB), ("jbstb_6j_0729_0802_s60", "&6J", JBSTB), ("jbstb_6j_0822_0826_s40", "&6J", JBSTB), ("jbstb_6j_1105_1109_s50", "&6J", JBSTB), ("jbstb_6s_0715_0718_s70", "&6S", JBSTB), ("jbstb_6s_0813_0822_s10", "&6S", JBSTB), ("jbstb_cc_0528_0601_s80", "&CC", JBSTB), ("jbstb_cc_0708_0712_s40", "&CC", JBSTB), ("jbstb_cc_1104_1109_s20", "&CC", JBSTB), ("jbstb_cl_0115_0121_s70", "&CL", JBSTB), ("jbstb_ct_0210_0226_s30", "&CT", JBSTB), ("jbstb_ct_0726_0925_s60", "&CT", JBSTB), ("jbstb_ct_0823_0827_s50", "&CT", JBSTB), ("jbstb_ct_1228_1231_s40", "&CT", JBSTB), ("jbstb_gc_0212_0215_s50", "&GC", JBSTB), ("jbstb_gc_0316_0319_s90", "&GC", JBSTB), ("jbstb_gc_0505_0514_s30", "&GC", JBSTB), ("jbstb_gc_0831_0924_s50", "&GC", JBSTB), ("jbstb_gc_0914_0918_s90", "&GC", JBSTB), ("jbstb_gc_1002_1007_s90", "&GC", JBSTB), ("jbstb_ge_0822_1030_s80", "&GE", JBSTB), ("jbstb_ge_1123_1127_s40", "&GE", JBSTB), ("jbstb_ge_1123_1127_s80", "&GE", JBSTB), ("jbstb_he_0228_0310_s90", "&HE", JBSTB), ("jbstb_he_0318_0330_s70", "&HE", JBSTB), ("jbstb_he_0401_0409_s40", "&HE", JBSTB), ("jbstb_he_0404_0408_s30", "&HE", JBSTB), ("jbstb_he_0714_0719_s30", "&HE", JBSTB), ("jbstb_he_0901_0905_s30", "&HE", JBSTB), ("jbstb_he_1104_1108_s20", "&HE", JBSTB), ("jbstb_he_1227_1231_s30", "&HE", JBSTB), ("jbstb_hg_0404_0430_s60", "&HG", JBSTB), ("jbstb_hg_0727_0730_s50", "&HG", JBSTB), ("jbstb_hg_1026_1031_s80", "&HG", JBSTB), ("jbstb_hg_1222_1224_s50", "&HG", JBSTB), ("jbstb_ho_0211_0212_s70", "&HO", JBSTB), ("jbstb_ho_0307_0408_s50", "&HO", JBSTB), ("jbstb_ho_0401_0410_s30", "&HO", JBSTB), ("jbstb_ho_0706_0720_s80", "&HO", JBSTB), ("jbstb_ho_0708_0711_s30", "&HO", JBSTB), ("jbstb_ho_0914_1009_s20", "&HO", JBSTB), ("jbstb_ho_1016_1023_s30", "&HO", JBSTB), ("jbstb_ho_1129_1208_s40", "&HO", JBSTB), ("jbstb_kc_0120_0124_s70", "&KC", JBSTB), ("jbstb_kc_0129_0213_s70", "&KC", JBSTB), ("jbstb_kc_0317_0322_s50", "&KC", JBSTB), ("jbstb_kc_0317_0323_s60", "&KC", JBSTB), ("jbstb_kc_0323_0406_s60", "&KC", JBSTB), ("jbstb_kc_0519_0624_s60", "&KC", JBSTB), ("jbstb_kc_0806_0829_s90", "&KC", JBSTB), ("jbstb_kc_0812_0816_s30", "&KC", JBSTB), ("jbstb_kc_0915_0920_s30", "&KC", JBSTB), ("jbstb_le_0229_0310_s50", "&LE", JBSTB), ("jbstb_le_1118_1122_s10", "&LE", JBSTB), ("jbstb_oj_0220_0223_s20", "&OJ", JBSTB), ("jbstb_oj_0703_0719_s40", "&OJ", JBSTB), ("jbstb_sb_0424_0427_s20", "&SB", JBSTB), ("jbstb_si_0501_0512_s70", "&SI", JBSTB), ("jbstb_si_1101_1104_s40", "&SI", JBSTB), ("jbstb_zb_0223_0228_s60", "&ZB", JBSTB), ("jbstb_zb_0329_0402_s30", "&ZB", JBSTB), ("jbstb_zb_0412_0503_s20", "&ZB", JBSTB), ("jbstb_zb_0727_0731_s50", "&ZB", JBSTB), ("jbstb_zb_0902_0924_s90", "&ZB", JBSTB), ("jbstb_zb_0913_0923_s30", "&ZB", JBSTB), ("jbstb_zb_1019_1027_s70", "&ZB", JBSTB), ("jbstb_zb_1022_1126_s50", "&ZB", JBSTB), ("jbstb_zb_1104_1116_s20", "&ZB", JBSTB), ("jbstb_zb_1107_1112_s20", "&ZB", JBSTB), ("jbstb_zb_1108_1112_s10", "&ZB", JBSTB), ("jbstb_zb_1206_1213_s30", "&ZB", JBSTB), ("jbstb_zc_0103_0107_s30", "&ZC", JBSTB), ("jbstb_zc_0117_0213_s60", "&ZC", JBSTB), ("jbstb_zc_0129_0202_s30", "&ZC", JBSTB), ("jbstb_zc_0620_0629_s90", "&ZC", JBSTB), ("jbstb_zc_0623_0627_s70", "&ZC", JBSTB), ("jbstb_zc_0703_0807_s50", "&ZC", JBSTB), ("jbstb_zm_0122_0126_s80", "&ZM", JBSTB), ("jbstb_zm_0310_0320_s90", "&ZM", JBSTB), ("jbstb_zm_0824_0827_s80", "&ZM", JBSTB), ("jbstb_zo_0319_0322_s30", "&ZO", JBSTB), ("jbstb_zo_0422_0429_s30", "&ZO", JBSTB), ("jbstb_zo_0523_0531_s20", "&ZO", JBSTB), ("jbstb_zo_0810_0814_s30", "&ZO", JBSTB), ("jbstb_zo_0828_0919_s70", "&ZO", JBSTB), ("jbstb_zo_1001_1011_s80", "&ZO", JBSTB), ("jbstb_zs_0213_0217_s50", "&ZS", JBSTB), ("jbstb_zs_0315_0319_s60", "&ZS", JBSTB), ("jbstb_zs_0415_0419_s40", "&ZS", JBSTB), ("jbstb_zs_0901_0905_s40", "&ZS", JBSTB), ("jbstb_zs_0903_1012_s70", "&ZS", JBSTB), ("jbstb_zs_1224_1229_s20", "&ZS", JBSTB), ("jbstb_zw_0113_0202_s80", "&ZW", JBSTB), ("jbstb_zw_0131_0203_s80", "&ZW", JBSTB), ("jbstb_zw_0215_0219_s90", "&ZW", JBSTB), ("jbstb_zw_0307_0311_s80", "&ZW", JBSTB), ("jbstb_zw_0910_1024_s40", "&ZW", JBSTB), ("jbstb_zw_1026_1105_s60", "&ZW", JBSTB)];
const HXIDX: &str = "Richard Hexton, Technical Analysis in the Options Market, Chapter 6 printed pp.103-105 (three moving averages 13/21/34 with a two-day signal delay; the book's examples are the FTSE 100): run on the Norgate FTSE 100 futures continuous contract (&LFT; R4 #340 adaptation).";
const FXMEB: &str = "James Dicks, FOREX Made Easy, Figure 9-9 (daily 10/25 EMA cross with an 89-day line, EUR/USD): run on the Norgate currency futures continuous contracts as the held currency series (R4 #340 adaptation, R4 #471).";
const UTTS: &str = "Leo and Temple, The Ultimate Technical Trading Software, Appendix 1 (Copsey 10/16 crossover, 25-bar stop, USD/JPY daily): run on the Norgate Japanese Yen continuous contract (&6J, dollars per yen, the inverse quote; R4 #340 adaptation, R4 #471).";
const PMFA: &str = "Jake Bernstein, Power Momentum Formula Advanced, ch.3 pp.67-68 (key reversal up with a close-above-high trigger, Swiss Franc futures 1974-2002): run on the Norgate Swiss Franc continuous contract (&6S, from 1979).";
const OKMM: &str = "Ryan O'Keefe, Making Money in Forex, Sitcom System pp.129-137 (daily EUR/USD and other majors): run on the Norgate Euro FX continuous contract (&6E; R4 #340 adaptation, R4 #471).";
const FXCAL: &str = "Anduril Analytics, Opportunities in Forex Calendar Trading Patterns (2006), pdf pp.8, 27, 62, 72, 179: run on the Norgate Japanese Yen / British Pound continuous contracts (&6J is dollars per yen, so short USD/JPY = long the yen future; R4 #340 adaptation, R4 #471).";
const RBIFX: &str = "Chiente Hsu, Rule Based Investing, ch.2 FX momentum pp.83-84: run on each Norgate currency future as the held currency series (six of the nine G10 currencies against USD that the engine lists; no NOK, SEK or NZD; R4 #340 adaptation, R4 #471).";
const LONR8: &str = "Larry Levin with Dan O'Brien, Secrets of an Electronic Futures Trader, Advanced Techniques (ll2) pp.37-39 (Smallest Day in 8 Days, S&P 500 futures daily): run on the Norgate E-mini S&P 500 continuous contract (&ES; the book trades the S&P 500 futures).";
const IBBB: &str = "Rishi K. Narang, Inside the Black Box (2009), pdf pp.143-144: Donchian's two-week closing-channel rule, run on the Norgate Corn, Soybeans, Wheat and Gold continuous contracts (a labelled choice of markets for 'a given market'; R4 #293 (1)); close fills, no amounts.";
const WSFC: &str = "Alex Wilson, The Secret Forex Code Trading System, System 2 SAO (pdf pp.29, 34-35): run on the Norgate Euro FX, British Pound, Swiss Franc and Japanese Yen continuous contracts (the book lists USD/CHF, USD/JPY, EUR/JPY, GBP/USD, EUR/USD; R4 #471); a pip is 0.0001 of the future's quote.";
const EVFV: &str = "Paul Evans, Forex Virtuoso, System 2 Forex Connoisseur (pdf pp.32-50): run on the Norgate Euro FX, British Pound, Swiss Franc and Japanese Yen continuous contracts (the book names EUR/USD, GBP/USD, EUR/JPY; R4 #471); a pip is 0.0001 of the future's quote.";
const MFTS: &str = "Buzby, Magical Forex Trading System (pdf pp.5-14): the book runs 15-minute GBP/USD and says any time frame works (p.5); run on the DAILY bars of the Norgate Euro FX, British Pound, Swiss Franc and Japanese Yen continuous contracts (R4 #471).";
const FPBD: &str = "Saunders, Forex Powerband Dominator, the B setup (pdf pp.21-36): the book trades 4-hour and daily FX charts (pp.43-45); run on the DAILY bars of the Norgate Euro FX, British Pound, Swiss Franc and Japanese Yen continuous contracts (R4 #471); a pip is 0.0001 of the future's quote.";
const FINV: &str = "Steven Lee Jones, Forex Invasion System (pdf pp.11-19): any time frame from 15 minutes up (p.11); run on the DAILY bars of the Norgate Euro FX, British Pound, Swiss Franc and Japanese Yen continuous contracts (R4 #471); a pip is 0.0001 of the future's quote.";
const ESTRD: &str = "EliteSwingTrader, Elite Swing Trader (pdf pp.3, 9-21): the book endorses 4-hour and daily charts (p.3, p.20); run on the DAILY bars of the Norgate Euro FX, British Pound, Swiss Franc and Japanese Yen continuous contracts (R4 #471); round levels are multiples of 0.0100 of the future's quote.";
const FXSAIL: &str = "Robert Borowski, Forex Sailing, Netless Teeny Day pp.133-137 (daily EUR/USD): run on the Norgate Euro FX continuous contract (&6E, back-adjusted; the daily range is unchanged by the adjustment) as the held euro series (R4 #340 adaptation, R4 #471).";
const JCAST: &str = "John Crane, Advanced Swing Trading ch.3 (printed pp.21-33): the Reaction swing trade on the markets of the book's three worked examples; run on the DAILY bars of the Norgate Live Cattle (&LE), T-Bond (&ZB) and E-mini S&P 500 (&ES) back-adjusted continuous contracts (R4 #340, #471); levels are the pivot closes of the series, unrounded.";
const GURSW: &str = "Michael Gur, The Symmetry Wave Trading Method (1993), the corn example of the trading rules (ATR retracement entry, ATR stops and targets): HELD; run on the DAILY bars of the Norgate corn (&ZC) back-adjusted continuous contract (R4 #340, #471).";
const ETFS: &str = "Louizos Alexander Louizos, Easy Trade Forex System (1-2-3-4 pattern, limit order at point 4): run on the DAILY bars of the Norgate euro (&6E) and yen (&6J) back-adjusted continuous contracts instead of the author's 4-hour spot charts (R4 #340, #471).";
const SCAGF: &str = "ContiCommodity Research, Seasonality in Agricultural Futures Markets (1983), Chapter Six outright trading records and the Trading Calendar: the seasonal low-to-high month calendar of each outright, run on the DAILY Norgate back-adjusted continuous contracts of the twelve markets the engine holds (R4 #340, #471).";
const LWGBP: &str = "Larry Williams, Trade Stocks and Commodities with the Insiders, Ch.7 British pound price and volume test (printed pp.88-91): 60-day moving averages of price and of volume against two days ago, exit 20 days after, no stop; run on the DAILY bars of the Norgate British Pound continuous contract (&6B, back-adjusted) with its volume column (R4 #340, #471); the book's dollar amounts are converted at the pound contract of 62,500 per quote unit.";
const DRTR: &str = "Charles Drummond, How to Make Money in Futures ... and Lots of It (1979), the T.R. system (pdf pp.250-254, p.598): stop-and-reverse one tick beyond the last isolated or phantom high or low; the book tabulates thirteen-odd markets for June to December 1975, a period before the Norgate files start; run on the DAILY bars of the Norgate back-adjusted continuous contracts of the markets the engine holds (R4 #340, #471); the tick is the engine market tick, phantom highs and lows are read from daily bars (declared adaptation).";
const TGBUT: &str = "T. G. Butaney, How to Forecast Prices and Winners in Horse-Races, pdf p.92 (Sun and Mars in 0-13 degrees Cancer, prices of all commodities rise): run on Norgate cotton (&CT), the first commodity of the book's Part III; planetary positions computed (R4 #502).";
const TCHIC: &str = "Neal T. Weintraub, Trading Chicago Style (1999), Ch.9 C.V. Test-48 system, printed p.99 (pdf p.56): buy stop at the 48-day high, sell stop at the 48-day low, trailing 12-day stop exit; run per market on Norgate futures for eight of the book's ten markets (not run: the Deutschemark, which is not held, and crude oil, whose negative April 2020 price makes the engine refuse a trade there; the seven other cards that run &CL had no trade on that day); the printed results are a ten-market equal-risk portfolio and are not compared.";
const MCMIL: &str = "Lawrence G. McMillan, Profit with Options (2002) pp.127-130 and Table 4.1 (T-Bonds Trending Opposite S&Ps; S&P 500 futures at the day session open): run on the Norgate big S&P 500 (&SP, covers Table 4.4: 3/20/96-1/26/98) and the E-mini (&ES) continuous contracts with the Norgate T-bond contract (&ZB) as the second series; the card is held, no results are published.";
const CARDS_K2CAT: &[(&str, &str, &str)] = &[("mcmil_tbond_sp", "&ES", MCMIL), ("mcmil_tbond_sp", "&SP", MCMIL), ("tchic_test48", "&GE", TCHIC), ("tchic_test48", "&ZN", TCHIC), ("tchic_test48", "&ZB", TCHIC), ("tchic_test48", "&6J", TCHIC), ("tchic_test48", "&6C", TCHIC), ("tchic_test48", "&NG", TCHIC), ("tchic_test48", "&ZC", TCHIC), ("tchic_test48", "&CT", TCHIC), ("tgbut_cancer", "&CT", TGBUT), ("drtr_tr_sar", "&SI", DRTR), ("drtr_tr_sar", "&KC", DRTR), ("drtr_tr_sar", "&ZC", DRTR), ("drtr_tr_sar", "&ZW", DRTR), ("drtr_tr_sar", "&ZS", DRTR), ("drtr_tr_sar", "&CC", DRTR), ("drtr_tr_sar", "&SB", DRTR), ("drtr_tr_sar", "&LE", DRTR), ("drtr_tr_sar", "&HE", DRTR), ("drtr_tr_sar", "&ZM", DRTR), ("drtr_tr_sar", "&ZL", DRTR), ("drtr_tr_sar", "&CT", DRTR), ("drtr_tr_sar", "&GC", DRTR), ("lwcot_gbp_pu_vu", "&6B", LWGBP), ("lwcot_gbp_pu_vd", "&6B", LWGBP), ("lwcot_gbp_pd_vd", "&6B", LWGBP), ("lwcot_gbp_pd_vu", "&6B", LWGBP), ("scagf_calendar", "&ZC", SCAGF), ("scagf_calendar", "&ZO", SCAGF), ("scagf_calendar", "&ZS", SCAGF), ("scagf_calendar", "&ZM", SCAGF), ("scagf_calendar", "&ZW", SCAGF), ("scagf_calendar", "&LE", SCAGF), ("scagf_calendar", "&HE", SCAGF), ("scagf_calendar", "&CC", SCAGF), ("scagf_calendar", "&KC", SCAGF), ("scagf_calendar", "&CT", SCAGF), ("scagf_calendar", "&OJ", SCAGF), ("scagf_calendar", "&SB", SCAGF), ("scagf_calendar", "&ZL", SCAGF), ("scagf_calendar", "&GF", SCAGF), ("etfs_1234", "&6E", ETFS), ("etfs_1234", "&6J", ETFS), ("gursw_atr_retrace", "&ZC", GURSW), ("jcast_swing", "&LE", JCAST), ("jcast_swing", "&ZB", JCAST), ("jcast_swing", "&ES", JCAST), ("fxsail_teeny", "&6E", FXSAIL), ("estrd_round_level", "&6E", ESTRD), ("estrd_round_level", "&6B", ESTRD), ("estrd_round_level", "&6S", ESTRD), ("estrd_round_level", "&6J", ESTRD), ("finv_double_bb", "&6E", FINV), ("finv_double_bb", "&6B", FINV), ("finv_double_bb", "&6S", FINV), ("finv_double_bb", "&6J", FINV), ("fpbd_bsetup", "&6E", FPBD), ("fpbd_bsetup", "&6B", FPBD), ("fpbd_bsetup", "&6S", FPBD), ("fpbd_bsetup", "&6J", FPBD), ("mfts_stochrsi", "&6E", MFTS), ("mfts_stochrsi", "&6B", MFTS), ("mfts_stochrsi", "&6S", MFTS), ("mfts_stochrsi", "&6J", MFTS), ("evfv_connoisseur", "&6E", EVFV), ("evfv_connoisseur", "&6B", EVFV), ("evfv_connoisseur", "&6S", EVFV), ("evfv_connoisseur", "&6J", EVFV), ("wsfc_sao", "&6E", WSFC), ("wsfc_sao", "&6B", WSFC), ("wsfc_sao", "&6S", WSFC), ("wsfc_sao", "&6J", WSFC), ("ibbb_donchian", "&ZC", IBBB), ("ibbb_donchian", "&ZS", IBBB), ("ibbb_donchian", "&ZW", IBBB), ("ibbb_donchian", "&GC", IBBB), ("lonr8_nr8", "&ES", LONR8), ("fxcal_aug_jpy", "&6J", FXCAL), ("fxcal_dec_mon_gbp", "&6B", FXCAL), ("rbifx_mom", "&6A", RBIFX), ("rbifx_mom", "&6B", RBIFX), ("rbifx_mom", "&6C", RBIFX), ("rbifx_mom", "&6E", RBIFX), ("rbifx_mom", "&6J", RBIFX), ("rbifx_mom", "&6S", RBIFX), ("fxmeb_ema1025", "&6E", FXMEB), ("fxmeb_ema1025", "&6B", FXMEB), ("fxmeb_ema1025", "&6J", FXMEB), ("fxmeb_ema1025", "&6S", FXMEB), ("fxmeb_ema1025", "&6A", FXMEB), ("fxmeb_ema1025", "&6C", FXMEB), ("utts_ma_cross", "&6J", UTTS), ("pmfa_krt", "&6S", PMFA), ("okmm_sitcom", "&6E", OKMM), ("dfwma_wma5_20", "&6A", DFWMA), ("dfwma_wma5_20", "&6B", DFWMA), ("dfwma_wma5_20", "&6C", DFWMA), ("dfwma_wma5_20", "&6E", DFWMA), ("dfwma_wma5_20", "&6J", DFWMA), ("dfwma_wma5_20", "&6S", DFWMA), ("hcsc_green_cross", "&ES", HCSC), ("hcsc_green_cross", "&NQ", HCSC), ("hcsc_green_cross", "&SP", HCSC), ("hxidx_3ma_delay", "&LFT", HXIDX), ("ssbcc_channel", "&6A", SSBCC), ("ssbcc_channel", "&6B", SSBCC), ("ssbcc_channel", "&6C", SSBCC), ("ssbcc_channel", "&6E", SSBCC), ("ssbcc_channel", "&6J", SSBCC), ("ssbcc_channel", "&6S", SSBCC)];
const KAAEP: &str = "Perry Kaufman, Alpha Trading (Wiley 2011) Chapter 4 energy pairs (pdf pp.111-131, Tables 4.3-4.5) with the Chapter 3 stochastic-difference rules: 10-day raw stochastic of each leg, entry when the difference passes +-60, exit at 0, leg 1 = 10 contracts and leg 2 sized by the ATR ratio; run on the Norgate continuous contracts (R4 #293 (1)), both legs at the same close on the two-leg spread account, lane K2.";
const CARDS_KAAEP: &[(&str, &str, &str)] = &[("kaaep_cl_ng", "&CL", KAAEP), ("kaaep_rb_ng", "&RB", KAAEP), ("kaaep_ng_ho", "&NG", KAAEP)];

/// Lane K1 (row Q558T3592).
const HNDCS: &str = "Callum Henderson, Currency Strategy (2002) sections 8.7.2 / 10.10.6: the 32 / 61 / 117-day trend hedge ratio on a currency pair; run on this Norgate currency futures continuous contract as the held series for the pair (R4 #340 adaptation).";
const CARDS_HNDCS: &[(&str, &str, &str)] = &[("hndcs_trend_hedge", "&6E", HNDCS), ("hndcs_trend_hedge", "&6J", HNDCS), ("hndcs_trend_hedge", "&6B", HNDCS), ("hndcs_trend_hedge", "&6S", HNDCS), ("hndcs_trend_hedge", "&6A", HNDCS), ("hndcs_trend_hedge", "&6C", HNDCS)];
const BRYMC: &str = "Michael R. Bryant, Position Sizing With Monte Carlo Simulation (S&C V19:2) Figure 2: the E-mini S&P 500 breakout system, 2 Jan 1997 - 20 Sep 2000 (71% winners, profit factor 1.65 with $75 slippage); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997-09-09).";
/// Lane K1 (Q560, row A2761).
/// Lane K1 (catalogue-1214, D015906).
const UTT302: &str = "Trend Dynamics, Unorthodox Trading Tactics 302 (1999) pp.33-34 and 37-38 (Donchian 4-week in / 2-week out with a 2N stop; Chande pullback with a $1,500 stop), daily futures: run on the Norgate continuous contracts of the markets of Tables 13 and 17 (R4 #340, #380).";
const KISSICH: &str = "Stavropoulou, KISS Forex: How to Trade Ichimoku (pp.41-42), the daily Kumo breakout: run on the Norgate currency futures (pip = 0.0001 of the quote; the yen pair is not run, R4 #340 / #471).";
const FXAVBB: &str = "David Curran, 5 Indicators (Forex Avenger), Bollinger Bands, A Conservative Trade (p.79): the daily Bollinger breakout run on the Norgate currency futures (pip = 0.0001 of the quote; the yen is not run, R4 #340 / #471).";
const PFWLK: &str = "Myles Wilson Walker, Profitable Forecasting (2004) pdf pp.172-175, the 50-day average entry with a two-day-range stop: run on the Norgate continuous contracts, the book market being soybeans (&ZS) and the others the standard futures routing (R4 #340).";
const CARDS_K1CAT: &[(&str, &str, &str)] = &[("jbscft_oats_0213", "&ZO", crate::books::jbscft::NOTE), ("jbscft_copper_0123", "&HG", crate::books::jbscft::NOTE_CU), ("jbcop_copper_0207", "&HG", crate::books::jbscft::NOTE_FEB), ("jbscft_lumber_1115", "&LBS", crate::books::jbscft::NOTE_LB), ("utt302_donchian_4w2w", "&ZW", UTT302), ("utt302_donchian_4w2w", "&ZC", UTT302), ("utt302_donchian_4w2w", "&ZS", UTT302), ("utt302_donchian_4w2w", "&ZM", UTT302), ("utt302_donchian_4w2w", "&6B", UTT302), ("utt302_donchian_4w2w", "&6C", UTT302), ("utt302_donchian_4w2w", "&6S", UTT302), ("utt302_donchian_4w2w", "&6J", UTT302), ("utt302_donchian_4w2w", "&GE", UTT302), ("utt302_donchian_4w2w", "&GC", UTT302), ("utt302_donchian_4w2w", "&SP", UTT302), ("utt302_donchian_4w2w", "&ZB", UTT302), ("utt302_donchian_4w2w", "&KC", UTT302), ("utt302_donchian_4w2w", "&CT", UTT302), ("utt302_donchian_4w2w", "&HO", UTT302), ("utt302_donchian_4w2w", "&SI", UTT302), ("utt302_donchian_4w2w", "&HG", UTT302), ("utt302_chande_pb", "&GE", UTT302), ("utt302_chande_pb", "&6J", UTT302), ("utt302_chande_pb", "&KC", UTT302), ("utt302_chande_pb", "&SP", UTT302), ("utt302_chande_pb", "&6S", UTT302), ("utt302_chande_pb", "&ZN", UTT302), ("utt302_chande_pb", "&ZB", UTT302), ("kissich_kumo_breakout", "&6E", KISSICH), ("kissich_kumo_breakout", "&6B", KISSICH), ("kissich_kumo_breakout", "&6A", KISSICH), ("kissich_kumo_breakout", "&6C", KISSICH), ("kissich_kumo_breakout", "&6S", KISSICH), ("fxavbb_bb_breakout", "&6E", FXAVBB), ("fxavbb_bb_breakout", "&6B", FXAVBB), ("fxavbb_bb_breakout", "&6A", FXAVBB), ("fxavbb_bb_breakout", "&6C", FXAVBB), ("fxavbb_bb_breakout", "&6S", FXAVBB), ("pfwlk_ma50_break", "&ZS", PFWLK), ("pfwlk_ma50_break", "&ZW", PFWLK), ("pfwlk_ma50_break", "&ZC", PFWLK), ("pfwlk_ma50_break", "&ZM", PFWLK), ("pfwlk_ma50_break", "&6E", PFWLK), ("pfwlk_ma50_break", "&6B", PFWLK), ("pfwlk_ma50_break", "&6J", PFWLK), ("pfwlk_ma50_break", "&GC", PFWLK), ("pfwlk_ma50_break", "&CL", PFWLK), ("pfwlk_ma50_break", "&SP", PFWLK), ("pfwlk_ma50_break", "&ZB", PFWLK), ("pfwlk_ma50_break", "&KC", PFWLK)];
const CARDS_Q560B: &[(&str, &str, &str)] = &[("brymc_es_breakout", "&ES", BRYMC)];
/// Lane K5 (14 Dec 2026, R4 #340/#467): Acar's currency AR(1), Satchell ed. Advances in Portfolio Construction and Implementation ch.8 s.8.6 p.207; the book's $/Euro and $/Yen series run on the Norgate back-adjusted Euro FX and Yen continuous contracts.
const SATAC: &str = "Acar, ch.8 of Satchell (ed.), Advances in Portfolio Construction and Implementation (2003) s.8.6 p.207: the AR(1) strategy (buy the currency after a monthly appreciation, sell after a depreciation), $/Euro and $/Yen monthly 1987-2002; run on the Norgate back-adjusted Euro FX (&6E) and Japanese Yen (&6J) continuous contracts (futures prices stand in for the book's spot-plus-carry series, a labelled R4 #340 adaptation).";
const SATACF: &str = "Acar, ch.8 of Satchell (ed.) (2003) s.8.6 p.207: the forward rate bias strategy on $/Yen and $/Euro; Norgate back-adjusted futures stand in for spot plus carry (R4 #340).";
const CARDS_K5A: &[(&str, &str, &str)] = &[("satac_fx_ar1", "&6E", SATAC), ("satac_fx_ar1", "&6J", SATAC), ("satac_fx_frb_jpy", "&6J", SATACF), ("satac_fx_frb_eur", "&6E", SATACF)];
const VSBRWF: &str = "Vijay Singal, Beyond the Random Walk (2004), ch.11 p.281: the forward rate bias trade on currency futures; one card over the five currencies, each contract holds only the months its currency is picked.";
const CARDS_K1VS: &[(&str, &str, &str)] = &[("vsbrw_forward_bias", "&6J", VSBRWF), ("vsbrw_forward_bias", "&6B", VSBRWF), ("vsbrw_forward_bias", "&6S", VSBRWF), ("vsbrw_forward_bias", "&6C", VSBRWF), ("vsbrw_forward_bias", "&6E", VSBRWF)];
const RINADM: &str = "RINA Systems, Portfolio Analysis and Money Management Workshop Companion Guide, Chapter 1 Exhibits 5-6 and Chapter 3 Table 1 (Deutsche Mark moving-average crossover, long 8/20 in 5/23 out, short 5/20 in 12/15 out, $1,500 MAE stop): run on the Norgate currency futures as the held series (R4 #340 adaptation: the Deutsche Mark is not held).";
const CARDS_K6RDM: &[(&str, &str, &str)] = &[("rinadm_long", "&6E", RINADM), ("rinadm_long", "&6J", RINADM), ("rinadm_long", "&6B", RINADM), ("rinadm_long", "&6S", RINADM), ("rinadm_short", "&6E", RINADM), ("rinadm_short", "&6J", RINADM), ("rinadm_short", "&6B", RINADM), ("rinadm_short", "&6S", RINADM)];
const SFXINC: &str = "Ryan Williamson, Secret Forex Income, Chapter 6 'Fire Away Pip Gainer' pp.25-29 (60-period moving average slope with the OSMA(14,24,8) sign; the book names no pair or timeframe): run on the Norgate currency futures as the held currency series (R4 #340 adaptation).";
const CARDS_K6SFX: &[(&str, &str, &str)] = &[("sfxinc_fire_away", "&6A", SFXINC), ("sfxinc_fire_away", "&6B", SFXINC), ("sfxinc_fire_away", "&6C", SFXINC), ("sfxinc_fire_away", "&6E", SFXINC), ("sfxinc_fire_away", "&6J", SFXINC), ("sfxinc_fire_away", "&6S", SFXINC)];
const SMFX: &str = "Smashing Forex System, Smashing System 2 (daily) pp.21-26 (close beyond EMA60 with CCI(14) past +-100, two lots, 200-pip target, break-even then 200-pip trail): EUR/USD and GBP/USD run on the Norgate euro and pound futures as the held currency series (R4 #340 adaptation, 1 pip = 0.0001).";
const CARDS_K6SMF: &[(&str, &str, &str)] = &[("smfx_system2", "&6E", SMFX), ("smfx_system2", "&6B", SMFX)];
/// Lane K1 (catalogue-1214, D056023).
const JCRTR: &str = "John Crane, Unlocking Wealth: Secret to Market Timing, Ch.2 (TR-1 and TR-2 trend reversals: the 60 percent retracement window and Signal bar, or the shallow-correction break of the pivot extreme, with the stop ladder; the book's examples are crude oil and T-bonds): run on the Norgate continuous futures as the held series (R4 #340 adaptation).";
const CARDS_K1JC: &[(&str, &str, &str)] = &[("jcrtr_tr1", "&CL", JCRTR), ("jcrtr_tr1", "&ZB", JCRTR), ("jcrtr_tr1", "&GC", JCRTR), ("jcrtr_tr1", "&SP", JCRTR), ("jcrtr_tr1", "&ES", JCRTR), ("jcrtr_tr2", "&ZB", JCRTR), ("jcrtr_tr2", "&GC", JCRTR), ("jcrtr_tr2", "&SP", JCRTR), ("jcrtr_tr2", "&ES", JCRTR)];
const BFXC: &str = "Blazing Forex Trading System, System Charlie-1 (p.3-4; the book names five pairs on p.5 section 1.5: EUR/USD, GBP/USD, USD/CHF, EUR/JPY, USD/JPY): run on the Norgate Euro FX (&6E) for EUR/USD, British pound (&6B) for GBP/USD and the Swiss franc future (&6S, CHF in USD, the inverse of USD/CHF) as the held currency series, one pip = 0.0001 (R4 #340 adaptation); the yen pairs are left out and &6A and &6C are not run.";
const FSPIP: &str = "Forex Supreme Course (Ethan Wilson), the Easy Pip Gainer (pp.24-28; the book endorses the daily timeframe, p.26-27): run on the Norgate Euro FX (&6E), British pound (&6B) and Swiss franc (&6S) continuous contracts, one pip = 0.0001 and 50 pips kept literally (R4 #340 adaptation); the yen, Australian and Canadian dollar contracts are not run.";
const FXPF: &str = "Forex Impact, Forex Point & Figure Trading Formula, Triple Top and Triple Bottom (PDF pp.8-9, 19-24; the book trades spot forex pairs with a 5 pip box): run on the Norgate Euro FX (&6E), British pound (&6B) and Swiss franc (&6S) continuous futures (back-adjusted daily bars), one pip = 0.0001; the book 5 pip box is for intraday charts, the daily run uses a 50 pip box (R4 #340, #380 adaptation; lane K3, 19 Dec 2026).";
const WDELTA: &str = "Wilder, The Delta Phenomenon, Part VII Super Long Term Delta (PDF pp.160-163): the printed buy and sell months for T-Bonds 1990-1999 (the book trades zero coupon bonds), run on the Norgate T-bond continuous future (&ZB, back-adjusted daily bars) as the held series, book-printed dates with no rule beyond the list (R4 #340, #492a adaptation; lane K3, 19 Dec 2026).";
const EHCAT: &str = "Ehlers, Cycle Analytics for Traders, Ch.17 the anticipated two-pole Stochastic turning point rule (the book shows S&P futures over 10 years): run on the Norgate S&P continuous futures (&SP and &ES, back-adjusted daily bars; R4 #340 adaptation; lane K3, 19 Dec 2026).";
const FCSB: &str = "Foster, Commodology: Secret of Soybeans, Exhibits 18 and 26 (PDF pp.40-44): buy soybeans at the full moon and sell at the dark moon (the book trades single soybean contracts), run on the Norgate soybean continuous future (&ZS, back-adjusted daily bars; R4 #340 adaptation; lane K3, 19 Dec 2026).";
const GNHPC: &str = "Gann, How to Make Profits Trading in Commodities, the 7-Day Swing Chart (printed pp.316-317): the book trades single soybean contract months, run on the Norgate soybean continuous future (&ZS, back-adjusted daily bars; R4 #340 adaptation; lane K3, 19 Dec 2026).";
const GNMCC: &str = "Gann, The Master Commodities Course, Rule 1 (pp.40-43): the book trades single contract months of soybeans, corn and wheat in cents per bushel, run on the Norgate continuous futures (&ZS, &ZC, &ZW, back-adjusted by additive offsets so the 1 cent stop and the 1/4 cent move are unchanged; R4 #340 adaptation; lane K3, 19 Dec 2026).";
const CARDS_K3FX: &[(&str, &str, &str)] = &[("fspip_easy_gainer", "&6B", FSPIP), ("fspip_easy_gainer", "&6E", FSPIP), ("fspip_easy_gainer", "&6S", FSPIP), ("bfxc_charlie1_2r", "&6B", BFXC), ("bfxc_charlie1_2r", "&6E", BFXC), ("bfxc_charlie1_2r", "&6S", BFXC), ("bfxc_charlie1_ema7", "&6B", BFXC), ("bfxc_charlie1_ema7", "&6E", BFXC), ("bfxc_charlie1_ema7", "&6S", BFXC), ("fxpf_triple", "&6B", FXPF), ("fxpf_triple", "&6E", FXPF), ("fxpf_triple", "&6S", FXPF), ("wdelta_sltd_tbond", "&ZB", WDELTA), ("ehcat_stoch_anticipation", "&SP", EHCAT), ("ehcat_stoch_anticipation", "&ES", EHCAT), ("fcsb_full_new_moon", "&ZS", FCSB), ("gnhpc_swing7", "&ZS", GNHPC), ("gnmcc_trendline_stop", "&ZS", GNMCC), ("gnmcc_trendline_stop", "&ZC", GNMCC), ("gnmcc_trendline_stop", "&ZW", GNMCC)];
const ENGCRAB: &str = "Eng, The Day Trader's Manual, Ch.10 pp.173-174 (Toby Crabel's two-day pattern in live cattle: day-1 open above the previous close and day-2 open above the day-1 close, sell the day-2 open and cover at its close; the book reports 1390 trades, 46% winners, $173 average win, $135 average loss, $10,389 gross): run on the Norgate continuous live cattle series as the held series (R4 #340 adaptation).";
const MPIPE: &str = "Martin J. Pring, Investment Psychology Explained (1993) Table 6-2 pp.52-53: the pound sterling 10-week average with 13- and 6-week rate of change stop-and-reverse rule; run on the Norgate continuous British Pound (lane K1, 22 Dec 2026)";
const YAOTAN: &str = "Yao and Tan, Neural Networks for Technical Forecasting of Foreign Exchange Rates (in Neural Networks in Business, pdf pp.214-216), Benchmark II: the authors trade USD/CHF weekly; run on the Norgate Swiss franc future (&6S, dollars per franc, so buying dollars is selling the future) as the held series (R4 #471/#340 adaptation; R4 #669; lane K2, 24 Dec 2026).";
const CARDS_K2FX: &[(&str, &str, &str)] = &[("yaotan_chf_trend", "&6S", YAOTAN)];
const CARDS_K1PR: &[(&str, &str, &str)] = &[("mpipe_pound_system", "&6B", MPIPE)];
const NC2: &str = "Meyers, Short Term Systems & Indicators v2.0 ch. XIII (Noise Channel2 Breakout, printed code p. XIII-8), printed for US Treasury Bond futures 1989-1998: the printed points and 1/32 tick are used as they stand on the Norgate continuous contract, back-adjusted (point offsets do not change under back-adjustment).";
const CVR4N: &str = "Connors VIX Reversal IV (PTJ Market Timing pdf pp.17-19), tested in the book on S&P 500 futures day session 1993-mid 1998: the signal is the VIX close, so by default the entry is the next day-session open and the exit the open after it (the book's market-on-close entry is the option 'fills at the signal close - not tradable'), on the Norgate S&P 500 continuous contract (back-adjusted; % on the unadjusted entry price). On this market the volatility index is always the book's own (VXO, CBOE OEX); a day without a VXO bar gives no signal.";
const RJBT: &str = "Ryan Jones, The Secret to Making $1 Million, Advanced Course workbook, Big Trend code p.66 and results pp.67-71 (T-bonds, 10-year notes, crude oil, wheat)";
const ASTMAN_JY: &str = "Meyers, Advanced Short-Term Systems & Indicators ch. IV p. IV-7 to IV-10: the Fading Memory Polynomial I system, stated on Japanese yen futures 1988-1998; run on the Norgate yen continuous contract (back-adjusted, price unit converted); unverified (lane K1, R4 #804)";
const CARDS_K1ENG: &[(&str, &str, &str)] = &[("engcrab_gap2", "&LE", ENGCRAB), ("dmst2_noisechannel2", "&ZB", NC2), ("ptjmt_cvr4", "&SP", CVR4N), ("ptjmt_cvr4_friday", "&SP", CVR4N), ("dmast_fadmem1", "&6J", ASTMAN_JY), ("rjmil_bigtrend", "&ZB", RJBT), ("rjmil_bigtrend", "&ZN", RJBT), ("rjmil_bigtrend", "&CL", RJBT), ("rjmil_bigtrend", "&ZW", RJBT)];
const CBOTSC: &str = "Carter, CBOT Trading Lessons Workbook, Section 9 Price Scalper (Figures 9.1-9.4: mini-Dow, 30-year bond, gold): three higher closes buy, three lower closes exit and reverse, run on the Norgate gold (&GC), silver (&SI) and T-bond (&ZB) continuous contracts (back-adjusted daily bars; R4 #293 (1), #414); the book's trades are single contract months of 2004, a declared adaptation; no costs, no amounts.";
const SASMA: &str = "Jamie Saettele, Sentiment in the Forex Market, Chapter 6 pp.109-112 (daily EURUSD single moving-average stop-and-reverse: buy 1 pip above the high when the close is above the 13-day SMA, sell 1 pip below the low when below; Table 6.1): run on the Norgate Euro FX (&6E, the book's pair), British pound (&6B), Swiss franc (&6S) and Japanese yen (&6J) continuous contracts (back-adjusted daily bars; R4 #471); a pip is 0.0001 of the future's quote.";
const CARDS_K6SA: &[(&str, &str, &str)] = &[("sasma_sma_sar", "&6E", SASMA), ("sasma_sma_sar", "&6B", SASMA), ("sasma_sma_sar", "&6S", SASMA), ("sasma_sma_sar", "&6J", SASMA)];
const LCGCM: &str = "Cornelius Luca, Technical Analysis Applications in the Global Currency Markets (2nd ed.), Chapter 7 p.228 (the envelope model at the 5-day average +-2 percent and the high-low band; the book's market is spot currencies): run on the Norgate Euro FX, British pound, Swiss franc, Japanese yen, Australian dollar and Canadian dollar continuous contracts (back-adjusted daily bars; R4 #471); the envelope's 2 percent is taken on the raw (unadjusted) price level of the contract held, not on the difference-adjusted bars (R4 #423).";
const KAHNHL: &str = "Kahn, Technical Analysis Plain and Simple (3rd ed., two catalogue copies D080858 and D044341), ch.8 pp.60-61, Figure 8.4 (CBT soybeans): the 50-day simple averages of the highs and of the lows, a close above the high average a breakout higher and a close below the low average a new decline (the Luca high-low band with the printed 50 days as the default): run on the Norgate soybean continuous contract (&ZS, the book's market, back-adjusted daily bars; R4 #293, #414); the book prints a chart and no statistics.";
const LGBAT: &str = "Jeanne Long, Basic Astrotech (Mercury in Sagittarius, pp.25-33; HELD, R4 #484): the book trades COMEX gold (12 trades 1986-88, 5-point target, $1.50 stop, $100 per point as printed); run on the Norgate gold continuous contract (&GC, back-adjusted daily bars, points as printed; R4 #293, #414), heliocentric Mercury computed from the JPL elements.";
const BROSC: &str = "Bressert, The Power of Oscillator/Cycle Combinations, Ch.13 pp.189-200 (3-10 oscillator Two Step Sell and Small Bump Sell on daily gold 1988-89): run on the Norgate gold continuous contract (&GC, the book's market, back-adjusted daily bars; R4 #293, #414); the book prints a table of entries and falls to the cycle low, no profit exit.";
const CARDS_K6BR: &[(&str, &str, &str)] = &[("brosc_tss_sbs", "&GC", BROSC)];
const CARDS_K6LG: &[(&str, &str, &str)] = &[("lgbat_merc_sag", "&GC", LGBAT)];
const LLFX: &str = "Lazy Larry Forex (D042543), pp.10-14: the book works on any timeframe including daily (p.14) on spot forex pairs; run on the Norgate Euro FX (&6E), British pound (&6B), Swiss franc (&6S), Australian dollar (&6A) and Canadian dollar (&6C) continuous futures (back-adjusted daily bars; pip = 0.0001; R4 #381/#476 adaptation; lane K6, 20 Dec 2026).";
const CARDS_K6LL: &[(&str, &str, &str)] = &[("llfx_ao_macd", "&6E", LLFX), ("llfx_ao_macd", "&6B", LLFX), ("llfx_ao_macd", "&6S", LLFX), ("llfx_ao_macd", "&6A", LLFX), ("llfx_ao_macd", "&6C", LLFX)];
const CARDS_K6KH: &[(&str, &str, &str)] = &[("kahn_hlband", "&ZS", KAHNHL), ("tfg_cootner_soy", "&ZS", crate::books::tfg::SOY_NOTE)];
const CARDS_K6LC: &[(&str, &str, &str)] = &[("lcgcm_envelope", "&6E", LCGCM), ("lcgcm_envelope", "&6B", LCGCM), ("lcgcm_envelope", "&6S", LCGCM), ("lcgcm_envelope", "&6J", LCGCM), ("lcgcm_envelope", "&6A", LCGCM), ("lcgcm_envelope", "&6C", LCGCM), ("lcgcm_hlband", "&6E", LCGCM), ("lcgcm_hlband", "&6B", LCGCM), ("lcgcm_hlband", "&6S", LCGCM), ("lcgcm_hlband", "&6J", LCGCM), ("lcgcm_hlband", "&6A", LCGCM), ("lcgcm_hlband", "&6C", LCGCM)];
const CARDS_K6CB: &[(&str, &str, &str)] = &[("cbotsc_price_scalper", "&GC", CBOTSC), ("cbotsc_price_scalper", "&SI", CBOTSC), ("cbotsc_price_scalper", "&ZB", CBOTSC)];
const HCA11: &str = "Hirsch & Person, Commodity Trader's Almanac 2011, dated seasonal trades: the card runs on the Norgate continuous contract of the market chosen as the instrument (a labelled adaptation of the contract month the line names; lane K3, 17 Dec 2026)";
const CARDS_K3HC: &[(&str, &str, &str)] = &[
    ("hca11_calendar_trades", "&6B", HCA11),
    ("hca11_calendar_trades", "&6E", HCA11),
    ("hca11_calendar_trades", "&6J", HCA11),
    ("hca11_calendar_trades", "&6S", HCA11),
    ("hca11_calendar_trades", "&CC", HCA11),
    ("hca11_calendar_trades", "&CL", HCA11),
    ("hca11_calendar_trades", "&GC", HCA11),
    ("hca11_calendar_trades", "&HE", HCA11),
    ("hca11_calendar_trades", "&HG", HCA11),
    ("hca11_calendar_trades", "&KC", HCA11),
    ("hca11_calendar_trades", "&LE", HCA11),
    ("hca11_calendar_trades", "&NG", HCA11),
    ("hca11_calendar_trades", "&SB", HCA11),
    ("hca11_calendar_trades", "&SI", HCA11),
    ("hca11_calendar_trades", "&SP", HCA11),
    ("hca11_calendar_trades", "&ZB", HCA11),
    ("hca11_calendar_trades", "&ZC", HCA11),
    ("hca11_calendar_trades", "&ZS", HCA11),
    ("hca11_calendar_trades", "&ZW", HCA11),
];
const LWSTC18: &str = "Larry Williams, Sure Thing Commodity Trading (2006) p.62-63, the 18-day average two-bar system: stop and reverse on the Norgate continuous contract of each market of the printed results table (back-adjusted daily bars; R4 #293 (1), #414); the book's ten test years, costs and roll are not printed, a declared adaptation; no costs, no amounts.";
const LWSTCSOY: &str = "Larry Williams, Sure Thing Commodity Trading (2006) p.42, the soybean 30 October seasonal, run on the Norgate soybean continuous contract (&ZS, back-adjusted daily bars; R4 #293 (1), #414); the author's counts run from 1959; no costs, no amounts.";
const LWSTCLB: &str = "Larry Williams, Sure Thing Commodity Trading (2006) p.42, the lumber end of October seasonal, run on the Norgate random length lumber continuous contract (&LBS, back-adjusted daily bars from 1979-03-21): the figure is printed from 1975, so 1975-78 cannot be tested; R4 #293 (1), #414; % of the unadjusted entry close; no costs, no amounts.";
const DONCH: &str = "Trend Following Manifesto, Donchian 5 & 20 system sheet (pp.2-4, stated for commodity futures): run on the Norgate continuous contracts of corn, soybeans, wheat, coffee, sugar, copper and gold (back-adjusted daily bars; R4 #293 (1), #414), the price-unit table applied to the held prices, a declared adaptation; 7 labelled readings, HELD; no costs, no amounts.";
const CARDS_K6DN: &[(&str, &str, &str)] = &[("donch_5_20", "&ZC", DONCH), ("donch_5_20", "&ZS", DONCH), ("donch_5_20", "&ZW", DONCH), ("donch_5_20", "&KC", DONCH), ("donch_5_20", "&SB", DONCH), ("donch_5_20", "&HG", DONCH), ("donch_5_20", "&GC", DONCH)];
const BALMM: &str = "Nauzer J. Balsara, Money Management Strategies for Futures Traders (1992) Chapter 9 pp.152 and 157-163 (Tables 9.2-9.4): the dual moving-average crossover study on gold, T-bonds, Japanese yen and soybeans, 1979-87; run on the Norgate continuous contract of each (back-adjusted daily bars; R4 #293 (1), #414), the book's contracts and roll not being printed, a declared adaptation.";
const CARDS_K6BM: &[(&str, &str, &str)] = &[("balmm_dual_ma", "&GC", BALMM), ("balmm_dual_ma", "&ZB", BALMM), ("balmm_dual_ma", "&6J", BALMM), ("balmm_dual_ma", "&ZS", BALMM)];
const JMTWCB: &str = "Marwood, Trading with Candlesticks p.21-22, p.38-41: candlestick patterns, tested on 21 futures and forex markets 2000-2016 (Norgate back-adjusted); run on the named Norgate continuous contract (R4 #430, dual with stocks); &6E, &6B and &6A are currency futures in place of the spot pair (R4 #603).";
const CARDS_K6LW: &[(&str, &str, &str)] = &[("lwstc_lumber_oct", "&LBS", LWSTCLB), ("lwstc_ma18_two_bar", "&HG", LWSTC18), ("lwstc_ma18_two_bar", "&6S", LWSTC18), ("lwstc_ma18_two_bar", "&6B", LWSTC18), ("lwstc_ma18_two_bar", "&ZC", LWSTC18), ("lwstc_ma18_two_bar", "&GC", LWSTC18), ("lwstc_ma18_two_bar", "&6J", LWSTC18), ("lwstc_ma18_two_bar", "&KC", LWSTC18), ("lwstc_ma18_two_bar", "&HO", LWSTC18), ("lwstc_ma18_two_bar", "&ZS", LWSTC18), ("lwstc_ma18_two_bar", "&6E", LWSTC18), ("lwstc_ma18_two_bar", "&SB", LWSTC18), ("lwstc_ma18_two_bar", "&ZW", LWSTC18), ("lwstc_ma18_two_bar", "&ZB", LWSTC18), ("lwstc_soy_oct30", "&ZS", LWSTCSOY)];
const LWMILM: &str = "Larry Williams, How I Made One Million Dollars (1973) pp.66-67: the momentum index crossing its own 10-day average, stated for commodities; run on the Norgate back-adjusted continuous contracts of thirteen commodities (pp.66-67 name only pork bellies, not held; the list is our choice and includes cotton, orange juice and soybean meal, discussed elsewhere in the book), a declared adaptation (R4 #293 (1), #340, #414); no printed result, no costs; UNVERIFIED.";
const CARDS_K1LW: &[(&str, &str, &str)] = &[("lwmil_momentum", "&ZC", LWMILM), ("lwmil_momentum", "&ZS", LWMILM), ("lwmil_momentum", "&ZW", LWMILM), ("lwmil_momentum", "&ZL", LWMILM), ("lwmil_momentum", "&SB", LWMILM), ("lwmil_momentum", "&SI", LWMILM), ("lwmil_momentum", "&KC", LWMILM), ("lwmil_momentum", "&CC", LWMILM), ("lwmil_momentum", "&HG", LWMILM), ("lwmil_momentum", "&LE", LWMILM), ("lwmil_momentum", "&CT", LWMILM), ("lwmil_momentum", "&OJ", LWMILM), ("lwmil_momentum", "&ZM", LWMILM)];
/// Lane K5 cards, concatenated once: a long `.chain()` chain overflows the compiler type recursion limit.
fn k5_cards() -> &'static Vec<(&'static str, &'static str, &'static str)> {
    static K5: std::sync::OnceLock<Vec<(&'static str, &'static str, &'static str)>> = std::sync::OnceLock::new();
    K5.get_or_init(|| [CARDS_K5AL, CARDS_K5BM, CARDS_K5KD, CARDS_K5EY, CARDS_K5BN, CARDS_K5SW, CARDS_K5DB, CARDS_K5JR, CARDS_K5BT, CARDS_K5TL, CARDS_K5TD, CARDS_K5FX, CARDS_K5UP, CARDS_K5FM, CARDS_K5FK, CARDS_K5TS, CARDS_K5WB, CARDS_K5DU, CARDS_K5BP].iter().flat_map(|l| l.iter().copied()).collect())
}
/// Cards merged in int-1216a after the K5 list (K1 engcrab, K4 gacdt futures cards, K6 cbotsc), concatenated once like k5_cards (long .chain() overflows the type checker).
/// R4 #793 (25 Dec 2026): Chande's CB-PB with its 1500 USD stop, on the seven markets of Tables 4.8-4.11.
const CBPB: &str = "Chande, Beyond Technical Analysis pp.103-111: CB-PB long pullback with a 1500 USD stop on the seven futures of Tables 4.8-4.11 (1975 to 10 Jul 1995, 100 USD per trade); run on the Norgate back-adjusted continuous contract (#340); UNVERIFIED";
const CARDS_K1CB: &[(&str, &str, &str)] = &[
    ("ch_cbpb_dollar", "&GE", CBPB),
    ("ch_cbpb_dollar", "&6J", CBPB),
    ("ch_cbpb_dollar", "&KC", CBPB),
    ("ch_cbpb_dollar", "&SP", CBPB),
    ("ch_cbpb_dollar", "&6S", CBPB),
    ("ch_cbpb_dollar", "&ZN", CBPB),
    ("ch_cbpb_dollar", "&ZB", CBPB),
    ("ch_cbpb_target", "&GE", CBPB),
    ("ch_cbpb_target", "&6J", CBPB),
    ("ch_cbpb_target", "&KC", CBPB),
    ("ch_cbpb_target", "&SP", CBPB),
    ("ch_cbpb_target", "&6S", CBPB),
    ("ch_cbpb_target", "&ZN", CBPB),
    ("ch_cbpb_target", "&ZB", CBPB),
    ("ch_cbpb_trail", "&GE", CBPB),
    ("ch_cbpb_trail", "&6J", CBPB),
    ("ch_cbpb_trail", "&KC", CBPB),
    ("ch_cbpb_trail", "&SP", CBPB),
    ("ch_cbpb_trail", "&6S", CBPB),
    ("ch_cbpb_trail", "&ZN", CBPB),
    ("ch_cbpb_trail", "&ZB", CBPB),
];
fn late_cards() -> &'static Vec<(&'static str, &'static str, &'static str)> {
    static LATE: std::sync::OnceLock<Vec<(&'static str, &'static str, &'static str)>> = std::sync::OnceLock::new();
    LATE.get_or_init(|| [CARDS_K1CB, CARDS_K1LW, CARDS_K1ENG, CARDS_K1PR, CARDS_K2FX, CARDS_K4GM, CARDS_K4PT, CARDS_K4BD, CARDS_K4DT, CARDS_K4TS, CARDS_K4TP, CARDS_K4MA, CARDS_K4WT, CARDS_K4GC, CARDS_K6MR, CARDS_K4JG, CARDS_K4JC, CARDS_K2LW, CARDS_K6CB, CARDS_K6SA, CARDS_K6LL, CARDS_K6LC, CARDS_K6KH, CARDS_K6LG, CARDS_K6BR, CARDS_K6A, CARDS_K6LW, CARDS_K6DN, CARDS_K6BM, CARDS_K3HC].iter().flat_map(|l| l.iter().copied()).chain(crate::books::sfo::futures_cards().map(|(id, sym)| (id, sym, SFOTN))).chain(crate::books::jmtwc::futures_cards().map(|(id, sym)| (id, sym, JMTWCB))).collect())
}
const SFOTN: &str = "Jerry Toepke (MRCI), SFO Magazine V2#6 p.64 and V3#3 PDF p.128: printed seasonal windows run on the Norgate back-adjusted continuous contract of the market (#340); UNVERIFIED"; // lane K4
const ILMER: &str = "Antti Ilmanen, Expected Returns (Wiley 2011), section 14.2 and Table 14.1 (pdf p.119): the monthly 12-month moving-average trend rule on nine commodity futures; run on this Norgate continuous contract (vendor roll, back-adjusted, in place of the book's nearby contract).";
/// Lane K2 (23 Dec 2026, D080923).
const PBWAPP: &str = "Pruitt & Hill, Building Winning Trading Systems with TradeStation (2003), source code with no named market: run on the Norgate back-adjusted continuous contracts of the book's own multi-market test (Table 6.1), dollar amounts at each contract's $ per point. Deutsche Mark not held (no data). Treasury Note = &ZN (10-year), Wheat = &ZW (CBOT soft red winter).";
const CARDS_K4PW: &[(&str, &str, &str)] = &[
    ("pbwts_my_rsi", "&6B", PBWAPP),
    ("pbwts_my_rsi", "&CL", PBWAPP),
    ("pbwts_my_rsi", "&ZC", PBWAPP),
    ("pbwts_my_rsi", "&HG", PBWAPP),
    ("pbwts_my_rsi", "&CT", PBWAPP),
    ("pbwts_my_rsi", "&6E", PBWAPP),
    ("pbwts_my_rsi", "&GE", PBWAPP),
    ("pbwts_my_rsi", "&HO", PBWAPP),
    ("pbwts_my_rsi", "&6J", PBWAPP),
    ("pbwts_my_rsi", "&LE", PBWAPP),
    ("pbwts_my_rsi", "&NG", PBWAPP),
    ("pbwts_my_rsi", "&ZS", PBWAPP),
    ("pbwts_my_rsi", "&6S", PBWAPP),
    ("pbwts_my_rsi", "&ZN", PBWAPP),
    ("pbwts_my_rsi", "&ZB", PBWAPP),
    ("pbwts_my_rsi", "&ZW", PBWAPP),
    ("pbwts_mom_rsi", "&6B", PBWAPP),
    ("pbwts_mom_rsi", "&CL", PBWAPP),
    ("pbwts_mom_rsi", "&ZC", PBWAPP),
    ("pbwts_mom_rsi", "&HG", PBWAPP),
    ("pbwts_mom_rsi", "&CT", PBWAPP),
    ("pbwts_mom_rsi", "&6E", PBWAPP),
    ("pbwts_mom_rsi", "&GE", PBWAPP),
    ("pbwts_mom_rsi", "&HO", PBWAPP),
    ("pbwts_mom_rsi", "&6J", PBWAPP),
    ("pbwts_mom_rsi", "&LE", PBWAPP),
    ("pbwts_mom_rsi", "&NG", PBWAPP),
    ("pbwts_mom_rsi", "&ZS", PBWAPP),
    ("pbwts_mom_rsi", "&6S", PBWAPP),
    ("pbwts_mom_rsi", "&ZN", PBWAPP),
    ("pbwts_mom_rsi", "&ZB", PBWAPP),
    ("pbwts_mom_rsi", "&ZW", PBWAPP),
    ("pbwts_trail_pct", "&6B", PBWAPP),
    ("pbwts_trail_pct", "&CL", PBWAPP),
    ("pbwts_trail_pct", "&ZC", PBWAPP),
    ("pbwts_trail_pct", "&HG", PBWAPP),
    ("pbwts_trail_pct", "&CT", PBWAPP),
    ("pbwts_trail_pct", "&6E", PBWAPP),
    ("pbwts_trail_pct", "&GE", PBWAPP),
    ("pbwts_trail_pct", "&HO", PBWAPP),
    ("pbwts_trail_pct", "&6J", PBWAPP),
    ("pbwts_trail_pct", "&LE", PBWAPP),
    ("pbwts_trail_pct", "&NG", PBWAPP),
    ("pbwts_trail_pct", "&ZS", PBWAPP),
    ("pbwts_trail_pct", "&6S", PBWAPP),
    ("pbwts_trail_pct", "&ZN", PBWAPP),
    ("pbwts_trail_pct", "&ZB", PBWAPP),
    ("pbwts_trail_pct", "&ZW", PBWAPP)];
const CARDS_ILMER: &[(&str, &str, &str)] = &[("ilmer_mom12", "&HO", ILMER), ("ilmer_mom12", "&GC", ILMER), ("ilmer_mom12", "&SI", ILMER), ("ilmer_mom12", "&HG", ILMER), ("ilmer_mom12", "&ZC", ILMER), ("ilmer_mom12", "&ZS", ILMER)];
const SVTVC_LSM: &str = "Sperandeo, Trader Vic on Commodities (2008) App. A pp.149-155, p.173: the S&P DTI 7-month 1.6-weighted rule run on one of its 24 futures (Table A.1; sugar shows no result: its 1983-85 short would need a price below zero in back-adjusted terms); the book tests the basket, not single markets; Norgate continuous contracts, back-adjusted; default fill at the month-end close (R4 #860). &CL ends 17 April 2020.";
const CARDS_SVTVC: &[(&str, &str, &str)] = &[("svtvc_lsm7", "&HO", SVTVC_LSM), ("svtvc_lsm7", "&CL", SVTVC_LSM), ("svtvc_lsm7", "&NG", SVTVC_LSM), ("svtvc_lsm7", "&RB", SVTVC_LSM), ("svtvc_lsm7", "&HG", SVTVC_LSM), ("svtvc_lsm7", "&GC", SVTVC_LSM), ("svtvc_lsm7", "&SI", SVTVC_LSM), ("svtvc_lsm7", "&HE", SVTVC_LSM), ("svtvc_lsm7", "&LE", SVTVC_LSM), ("svtvc_lsm7", "&ZC", SVTVC_LSM), ("svtvc_lsm7", "&ZS", SVTVC_LSM), ("svtvc_lsm7", "&ZW", SVTVC_LSM), ("svtvc_lsm7", "&CC", SVTVC_LSM), ("svtvc_lsm7", "&KC", SVTVC_LSM), ("svtvc_lsm7", "&CT", SVTVC_LSM), ("svtvc_lsm7", "&6A", SVTVC_LSM), ("svtvc_lsm7", "&6B", SVTVC_LSM), ("svtvc_lsm7", "&6C", SVTVC_LSM), ("svtvc_lsm7", "&6E", SVTVC_LSM), ("svtvc_lsm7", "&6J", SVTVC_LSM), ("svtvc_lsm7", "&6S", SVTVC_LSM), ("svtvc_lsm7", "&ZB", SVTVC_LSM), ("svtvc_lsm7", "&ZN", SVTVC_LSM)];
const DAVEY_SOY: &str = "Kevin J. Davey, 'Improving both ends of a system', Active Trader April 2010 p.26-31: the 30-day average crossover with a $1,000 loss exit on daily soybean continuous futures, 15 Dec 2004 to 15 Dec 2009; run on the Norgate soybean back-adjusted continuous contract at its US$50 a cent (R4 #293).";
const CARDS_ATM10S: &[(&str, &str, &str)] = &[("atm10_sma30_soy", "&ZS", DAVEY_SOY)];
const CARDS_JAEG: &[(&str, &str, &str)] = &[("jaeg_ed_ma20", "&GE", "Jaeger, All About Hedge Funds (2003), ch.16 pdf pp.253-257: the 1-day versus 20-day moving-average system on 90-day Eurodollar futures; run on this Norgate continuous contract (vendor roll, back-adjusted, in place of the book's Bloomberg series).")];
const CARDS_JBEFT: &[(&str, &str, &str)] = &[("jbeft_gold_kd", "&GC", "Jake Bernstein, Strategies for the Electronic Futures Trader (2000), Figure 4-1 p.62 (October gold key date): run on the Norgate continuous gold contract (R4 #293, #340, #423).")];
fn cards() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> { CARDS.iter().chain(CARDS_K4MO).chain(CARDS_FADX).chain(CARDS_JAEG).chain(CARDS_JBEFT).chain(CARDS_ATM10S).chain(CARDS_F3).chain(CARDS_JBCOT).chain(CARDS_SVTVC).chain(CARDS_P1).chain(CARDS_F1B).chain(CARDS_PB).chain(CARDS_PA1).chain(CARDS_PA2).chain(CARDS_K3H).chain(CARDS_K3G).chain(CARDS_K3BG).chain(CARDS_PF).chain(CARDS_PG).chain(CARDS_F1D).chain(CARDS_PH).chain(CARDS_D2).chain(CARDS_R1).chain(CARDS_D3).chain(CARDS_S1).chain(CARDS_M3).chain(CARDS_C6).chain(CARDS_CV3).chain(CARDS_V5).chain(CARDS_H2C).chain(CARDS_F2).chain(CARDS_C1).chain(CARDS_K1T6).chain(CARDS_K1KM).chain(CARDS_K1G).chain(CARDS_Q428).chain(CARDS_Q429).chain(CARDS_Q430).chain(CARDS_Q431).chain(CARDS_Q431B).chain(CARDS_Q433).chain(CARDS_Q426D).chain(CARDS_Q443).chain(CARDS_Q455).chain(CARDS_Q463).chain(CARDS_K1KZ).chain(CARDS_P21).chain(CARDS_Q560).chain(CARDS_Q565).chain(CARDS_HNDCS).chain(CARDS_Q560B).chain(CARDS_K1CAT).chain(CARDS_K2CAT).chain(CARDS_JBSTB).chain(CARDS_FGCOM).chain(CARDS_K5A).chain(CARDS_K1VS).chain(CARDS_K6RDM).chain(CARDS_K6SFX).chain(CARDS_K6SMF).chain(CARDS_K1JC).chain(CARDS_K3FX).chain(CARDS_KAAEP).chain(CARDS_K4HS).chain(k5_cards().iter()).chain(late_cards().iter()).chain(CARDS_K4IT).chain(CARDS_ILMER).chain(CARDS_K4PW).chain(CARDS_K4RG) }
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
pub const LEG2: &[(&str, &str)] = &[("&ZF", "&ZN"), ("&ES", "&NQ"), ("&CL", "&NG"), ("&RB", "&NG"), ("&NG", "&HO"), ("&SP", "&ZB"), ("&KE", "&ZC"), ("&ZW", "&ZC"), ("&SI", "&GC"), ("&6C", "&CL"), ("&6A", "&GC"), ("&6J", "&DX"), ("&CL", "&DX"), ("&ZB", "&GE"), ("&ZB", "&HG")];
pub fn leg2_series(data: &BTreeMap<String, Vec<Row>>, extra: &mut BTreeMap<(String, String), BTreeMap<String, f64>>) {
    for (a, b) in LEG2 {
        let (Some(ma), Some(mb)) = (MARKETS.iter().find(|m| m.sym == *a), MARKETS.iter().find(|m| m.sym == *b)) else { continue };
        let (ta, tb) = (ticker(ma), ticker(mb));
        let Some(rows) = data.get(&tb) else { continue };
        extra.insert((ta.clone(), format!("{b}.Close")), rows.iter().map(|r| (r.date.clone(), r.close)).collect());
        extra.insert((ta.clone(), format!("{b}.High")), rows.iter().map(|r| (r.date.clone(), r.high)).collect());
        extra.insert((ta.clone(), format!("{b}.Low")), rows.iter().map(|r| (r.date.clone(), r.low)).collect());
        extra.insert((ta.clone(), format!("{b}.Open")), rows.iter().map(|r| (r.date.clone(), r.open)).collect());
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
const WTI_NEG_WHY: &str = "from 2020-04-20 the raw WTI front month trades below zero (low -40.32, close -37.63); a trade marked at a non-positive price is refused by the trade validation, so only the part of the series to 2020-04-17 is published";
const V5_PIT_WHY: &str = "from August 1995 Norgate's &SP open is not the pit open (R4 #330) and this card enters at the next open, so only the 1982-04-21..1995-07-31 part of the book's 4/82-7/95 test is published";
/// Q430 (K3, R4 #340/#367 (2)/#368, 27 Nov 2026): cards whose source trades a futures market the vault holds (Norgate continuous contracts) that were not admitted to the futures tickers (stale 'futures not held' blockers; list authors/verify-1127/Q428-extra.tsv). Same method as CARDS_Q428: they keep every admission they already had and ALSO run on their one futures contract; entries and stops that read the open are limited to the pit-open window (WINDOW_Q430).
const CARDS_Q430: &[(&str, &str, &str)] = &[
    ("lwcmc_turtle_20_10", "&SP", "Larry Williams, Long-Term Secrets / Commodity Cycles Workshop p.7.4-7.5: the 20-day breakout / 10-day exit (all signals, no stop, no filter) on S&P 500 futures 'since the inception of trading in 1982' (226 trades, 33% winners, net -$142,670; end of window not printed); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); stop fills read the open, so only the pit-open part to 1995-07-31 is published."),
    ("ss_study_channel_2period_sar", "&SP", "Street Smarts Appendix A.20 (Moore Research Center): the two-bar channel stop-and-reverse study on S&P futures 86H-95U (705 trades, 39%, $79 a contract); run on the Norgate S&P 500 continuous contract (&SP); stop fills read the open, so only the pit-open part to 1995-07-31 is published."),
    ("stwds_obv30_75", "&SP", "Sullivan, Timmermann and White, Data-Snooping, Technical Trading Rule Performance, and the Bootstrap (1997/1999) Table VI p.13: the on-balance-volume moving-average rule on S&P 500 futures 1984-1996 (43 trades, 22 long / 21 short, 22 of 43 winners, 3.00% per trade, 9.4% a year); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21; its own volume), close-only, so no pit-open limit."),
    ("btp_triple_day_pullback_adx25", "&SP", "Connors, Best Trading Patterns I & II (PTJ 1998/1999), Test 1: the triple-day pullback with the ADX 25 filter, one row per market of 15 futures 'this decade' (~1990-98); the S&P row (42 trades, 57%) is the market run here on the Norgate S&P 500 continuous contract (&SP); close entries and a 2-day exit, so no pit-open limit; the window is not printed exactly."),
    ("btp_triple_day_pullback_adx30", "&SP", "Connors, Best Trading Patterns I & II (PTJ 1998/1999): the triple-day pullback with the ADX 30 filter, one row per market; the S&P row (32 trades, 56%) is the market run here on the Norgate S&P 500 continuous contract (&SP); close entries and a 2-day exit, so no pit-open limit; the window is not printed exactly."),
];
const WINDOW_Q430: &[(&str, &str, &str, &str, &str)] = &[("lg3k_tb_rev", "&ZB", "1979-01-02", "2020-09-11", "Norgate's T-bond bars of 1978 are flat on many days (a zero range puts both stops at the open), so the run starts 1979-01-02"), ("ch_bta2_bottom_fish_case2", "&SP", "1982-04-21", "1995-07-31", "from August 1995 Norgate's &SP open is not the pit open (R4 #330) and this pattern compares the close with the open, so only the 1982-04-21..1995-07-31 part is published"), ("ch_bta2_adx_burst", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("hfm_chadtp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ptjmt_trin_thrusts", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ats_padi", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ats_trin_thrust", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwcmc_turtle_20_10", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("ss_study_channel_2period_sar", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jkbwts_wagner31", "&GC", "1988-04-08", "1997-12-26", WAGNER_WHY)];
/// R4 #431 (30 Nov 2026): an order-dependent card publishes only the window where the #240 check passes.
const WAGNER_WHY: &str = "on the whole Norgate history 7.4% of its trades enter and reach the $3,000 profit target in the same weekly bar (limit 5%, R4 #240); inside the book window 1988-04-08..1997-12-26 it is 0%, so only that window is published (R4 #431)";
/// R4 #423 (Q433): cards whose percent-of-price levels are taken on the entry contract's raw price on a Norgate futures context (fut1::norgate_scope sets the offsets for them only).
pub const PERCENT_RAW: &[&str] = &["lebfut_bigdipper", "ptjmt_trin_thrusts", "ats_trin_thrust", "ats_padi", "ts247_long", "ts247_short", "ts247_oct_apr", "mhp_ftse_3_20040712", "mhp_ftse_10_20040730", "mhp_ftse_5_20040922", "mhp_ftse_5_20041019", "mhp_ftse_12_20040917", "mhp_ftse_3_20041007", "mhp_ftse_12_20040930", "mhp_ftse_12_20040728"];
/// Cards whose percent or ratio rule is taken on the raw price of the contract held (R4 #423, #641), without changing their admission.
pub const PERCENT_RAW_FUT_ONLY: &[&str] = &["lcgcm_envelope", "etfs_1234", "nktrd_ftse_december"];
pub fn percent_raw(id: &str) -> bool { PERCENT_RAW.contains(&id) || PERCENT_RAW_FUT_ONLY.contains(&id) }
/// R4 #893 (7) (K4): price-only futures cards that also run on indices, ETFs and stocks as a labelled adaptation: (id, label naming the book's market).
pub const DUAL_K4893: &[(&str, &str)] = &[
    ("dtrdb_third_band", "DECLARED ADAPTATION (R4 #893 (7)): Downey's daily case studies are soybean, natural gas and silver futures (the preface names all asset classes); the same rule on daily index, ETF and stock bars."),
    ("dunci_ma100", "DECLARED ADAPTATION (R4 #893 (7)): Dunsby et al. run the 100-day rule on commodity futures; the same rule on daily index, ETF and stock bars."),
    ("ehcat_stoch_anticipation", "DECLARED ADAPTATION (R4 #893 (7)): Ehlers tests the rule on S&P 500 futures; the same rule on daily index, ETF and stock bars."),
    ("hcsc_green_cross", "DECLARED ADAPTATION (R4 #893 (7)): the Harmonic Stock Clock book trades index futures; the same daily rule on index, ETF and stock bars."),
    ("hxidx_3ma_delay", "DECLARED ADAPTATION (R4 #893 (7)): Hexton's examples are the FTSE 100 and individual UK shares; the same daily rule on index, ETF and stock bars."),
    ("ibbb_donchian", "DECLARED ADAPTATION (R4 #893 (7)): Narang quotes Donchian's rule for 'a given market'; the same daily closing rule on index, ETF and stock bars."),
    ("ilmer_mom12", "DECLARED ADAPTATION (R4 #893 (7)): Ilmanen's 12-month rule is applied to commodity futures (the book says trend following worked in many asset classes); the same monthly rule on index, ETF and stock bars."),
    ("jcast_swing", "DECLARED ADAPTATION (R4 #893 (7)): Crane trades the Reaction swing on futures and says it works on stocks too; the same daily rule on index, ETF and stock bars."),
    ("jmtwc_hanging_man", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_hammer", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_inverted_hammer", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_shooting_star", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_morning_star", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_evening_star", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_gravestone_doji", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_dragonfly_doji", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bullish_kicker", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bearish_kicker", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bullish_engulfing", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bearish_engulfing", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bullish_harami", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bearish_harami", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bullish_spinning_top", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bearish_spinning_top", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bullish_abandoned_baby", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_bearish_abandoned_baby", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_three_white_soldiers", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_three_black_crows", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_three_black_crows_bought", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_three_line_strike", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_piercing_line", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_dark_cloud_cover", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_tweezer_top", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_tweezer_bottom", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("jmtwc_loose_kicker", "DECLARED ADAPTATION (R4 #893 (7)): Marwood tests the candlestick patterns on S&P 100 stocks and 21 futures/forex markets; the same daily pattern rule also on index and ETF bars; runs on NSE symbols are a declared India adaptation (R4 #340)."),
    ("kahn_hlband", "DECLARED ADAPTATION (R4 #893 (7)): Kahn's moving average envelope (soybeans, pp.60-61); the same rule on index, ETF and stock bars."),
    ("lwcot_gbp_pu_vu", "DECLARED ADAPTATION (R4 #893 (7)): Larry Williams' British pound price and volume test (pp.88-91), volume = the traded symbol's own. The book tests only this market; the same rule on index, ETF and stock bars."),
    ("lwcot_gbp_pu_vd", "DECLARED ADAPTATION (R4 #893 (7)): Larry Williams' British pound price and volume test (pp.88-91), volume = the traded symbol's own. The book tests only this market; the same rule on index, ETF and stock bars."),
    ("lwcot_gbp_pd_vd", "DECLARED ADAPTATION (R4 #893 (7)): Larry Williams' British pound price and volume test (pp.88-91), volume = the traded symbol's own. The book tests only this market; the same rule on index, ETF and stock bars."),
    ("lwcot_gbp_pd_vu", "DECLARED ADAPTATION (R4 #893 (7)): Larry Williams' British pound price and volume test (pp.88-91), volume = the traded symbol's own. The book tests only this market; the same rule on index, ETF and stock bars."),
    ("lwmil_momentum", "DECLARED ADAPTATION (R4 #893 (7)): Larry Williams' momentum crossing (pp.66-67, commodities); the same rule on index, ETF and stock bars."),
    ("mfts_stochrsi", "DECLARED ADAPTATION (R4 #893 (7)): Buzby's Stochastic RSI system (forex); the same rule on index, ETF and stock bars."),
    ("ssbcc_channel", "DECLARED ADAPTATION (R4 #893 (7)): Ford's channel system (spread-betting forex, indices, commodities); the same rule on index, ETF and stock bars."),
    ("tywew_ema15_30", "DECLARED ADAPTATION (R4 #893 (7)): Kraft's 15/30 crossover (p.114, QQQ ETF); the same rule on index, ETF and stock bars."),
    ("w59tw_bci", "DECLARED ADAPTATION (R4 #893 (7)): Bean's Balanced Centerline Indicator (p.118, S&P, T-bonds, soybeans, IBM); the same rule on index, ETF and stock bars."),
    ("winston_ma15m", "DECLARED ADAPTATION (R4 #893 (7)): Winston's 15-month average rule (S&P Index). The book tests only this market; the same rule on index, ETF and stock bars."),
    ("nbte_ma18", "DECLARED ADAPTATION (R4 #893 (7)): Noble's 18-day average (p.21, futures); the same rule on index, ETF and stock bars."),
];
pub fn k4893_basis(id: &str) -> Option<&'static str> { DUAL_K4893.iter().find(|c| c.0 == id).map(|c| c.1) }
pub fn is_dual(id: &str) -> bool { k4893_basis(id).is_some() || DUAL_K4SV.contains(&id) || id.starts_with("ss_study_fresh_adx") || DUAL.contains(&id) || DUAL_Q430.contains(&id) || PERCENT_RAW.contains(&id) || DUAL_Q455.contains(&id) || DUAL_Q463.contains(&id) || DUAL_P21.contains(&id) || DUAL_K1KZ.contains(&id) || DUAL_K4NK.contains(&id) || DUAL_K4MA.contains(&id) || DUAL_K4MO.contains(&id) || crate::books::jmtwc::is_card(id) }
pub const DUAL_Q430: &[&str] = &["lebfut_bigdipper", "ctcn_goldfarb", "hfm_chadtp", "lwcmc_turtle_20_10", "ss_study_channel_2period_sar", "stwds_obv30_75", "btp_triple_day_pullback_adx25", "btp_triple_day_pullback_adx30"];
/// Q455 (K3, R4 #430 (c), 30 Nov 2026): cards whose book prints results on S&P 500 / US T-bond futures, admitted to that Norgate contract
/// (Q428 method: every existing admission is kept, DUAL). List authors/verify-1127/Q455-K3.tsv.
const CARDS_Q455: &[(&str, &str, &str)] = &[
    ("agtsic_expiry", "&SP", "Ruggiero Ch.4 p.41: the options-expiry disturbance trade on S&P 500 futures 4/1982-4/1997 (66 trades, net $122,530); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21), closes only, so no pit-open limit; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ch_65sma3cc", "&SP", "Chande, Beyond Technical Analysis Table 4.2 p.81: 65sma-3cc on S&P 500 futures 9/82-7/95 (101 trades, 24%); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); next-open fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("cwin_window_two_rule_exit_test", "&ZB", "Connors window two-rule exit test p.32: US T-Bond futures 01/05/1990-09/09/2002 (47 trades, 81%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("fot08_3bar", "&ES", "Futures & Options Trader Aug 2008 p.11: the improved three-bar pullback with short-term exits on E-mini S&P futures (Table 1: 56 trades, 46.43%); run on the Norgate E-mini S&P 500 continuous contract (&ES, from 1997-09-09); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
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
    ("ctm_ichimoku_tk", "&6B", "Currency Trader Mar 2006 (Ichimoku): Tenkan-sen / Kijun-sen crossover (9 / 26 bar channel midpoints), stop and reverse at the next open; the column set is tested on BP, EC, JY and SF futures; run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ichimoku_tk", "&6E", "Currency Trader Mar 2006 (Ichimoku): Tenkan-sen / Kijun-sen crossover (9 / 26 bar channel midpoints), stop and reverse at the next open; the column set is tested on BP, EC, JY and SF futures; run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ichimoku_tk", "&6J", "Currency Trader Mar 2006 (Ichimoku): Tenkan-sen / Kijun-sen crossover (9 / 26 bar channel midpoints), stop and reverse at the next open; the column set is tested on BP, EC, JY and SF futures; run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_ichimoku_tk", "&6S", "Currency Trader Mar 2006 (Ichimoku): Tenkan-sen / Kijun-sen crossover (9 / 26 bar channel midpoints), stop and reverse at the next open; the column set is tested on BP, EC, JY and SF futures; run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mom20", "&6B", "Currency Trader Aug 2009 pp.22-24 (20-day momentum, Harris, Stoja and Yilmaz): flat, the close above/below the close 20 days earlier goes long/short at that close and exits at the close 20 days later; the study is on spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mom20", "&6E", "Currency Trader Aug 2009 pp.22-24 (20-day momentum, Harris, Stoja and Yilmaz): flat, the close above/below the close 20 days earlier goes long/short at that close and exits at the close 20 days later; the study is on spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mom20", "&6J", "Currency Trader Aug 2009 pp.22-24 (20-day momentum, Harris, Stoja and Yilmaz): flat, the close above/below the close 20 days earlier goes long/short at that close and exits at the close 20 days later; the study is on spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_mom20", "&6S", "Currency Trader Aug 2009 pp.22-24 (20-day momentum, Harris, Stoja and Yilmaz): flat, the close above/below the close 20 days earlier goes long/short at that close and exits at the close 20 days later; the study is on spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_inside", "&6B", "Currency Trader Jan 2009 pp.20-24 (Inside-day setups): an inside day closing in the bottom 35% of its range (top 35% for shorts) in the direction of the 40-day trend is traded at that close and exited at the close two days later; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_inside", "&6E", "Currency Trader Jan 2009 pp.20-24 (Inside-day setups): an inside day closing in the bottom 35% of its range (top 35% for shorts) in the direction of the 40-day trend is traded at that close and exited at the close two days later; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_inside", "&6J", "Currency Trader Jan 2009 pp.20-24 (Inside-day setups): an inside day closing in the bottom 35% of its range (top 35% for shorts) in the direction of the 40-day trend is traded at that close and exited at the close two days later; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_inside", "&6S", "Currency Trader Jan 2009 pp.20-24 (Inside-day setups): an inside day closing in the bottom 35% of its range (top 35% for shorts) in the direction of the 40-day trend is traded at that close and exited at the close two days later; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_sma12", "&6B", "Currency Trader Nov 2010 pp.18-20 (Multiple average trend-following, MetaTrader): long when twelve SMAs (3 to 60) are in strict order, short in the reverse order, entered at the next open, closed at the next open when the alignment is lost or on a stop 2 x ATR(20) from the entry; the article tests spot currency pairs (a labelled adaptation to the futures contract; position sizing not applied); run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_sma12", "&6E", "Currency Trader Nov 2010 pp.18-20 (Multiple average trend-following, MetaTrader): long when twelve SMAs (3 to 60) are in strict order, short in the reverse order, entered at the next open, closed at the next open when the alignment is lost or on a stop 2 x ATR(20) from the entry; the article tests spot currency pairs (a labelled adaptation to the futures contract; position sizing not applied); run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_sma12", "&6J", "Currency Trader Nov 2010 pp.18-20 (Multiple average trend-following, MetaTrader): long when twelve SMAs (3 to 60) are in strict order, short in the reverse order, entered at the next open, closed at the next open when the alignment is lost or on a stop 2 x ATR(20) from the entry; the article tests spot currency pairs (a labelled adaptation to the futures contract; position sizing not applied); run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_sma12", "&6S", "Currency Trader Nov 2010 pp.18-20 (Multiple average trend-following, MetaTrader): long when twelve SMAs (3 to 60) are in strict order, short in the reverse order, entered at the next open, closed at the next open when the alignment is lost or on a stop 2 x ATR(20) from the entry; the article tests spot currency pairs (a labelled adaptation to the futures contract; position sizing not applied); run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_bo_timing", "&6B", "Currency Trader Jul 2009 pp.20-22 (Breakout timing, base system): a buy stop at the highest high and a sell-short stop at the lowest low of the past 10 days, exit at the close five days after entry; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate British pound continuous contract (&6B), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_bo_timing", "&6E", "Currency Trader Jul 2009 pp.20-22 (Breakout timing, base system): a buy stop at the highest high and a sell-short stop at the lowest low of the past 10 days, exit at the close five days after entry; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_bo_timing", "&6J", "Currency Trader Jul 2009 pp.20-22 (Breakout timing, base system): a buy stop at the highest high and a sell-short stop at the lowest low of the past 10 days, exit at the close five days after entry; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Japanese yen continuous contract (&6J), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_bo_timing", "&6S", "Currency Trader Jul 2009 pp.20-22 (Breakout timing, base system): a buy stop at the highest high and a sell-short stop at the lowest low of the past 10 days, exit at the close five days after entry; the article tests spot currency pairs (a labelled adaptation to the futures contract); run on the Norgate Swiss franc continuous contract (&6S), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("ctm_outside", "&6E", "Currency Trader Oct 2006 pp.28-30 (Outside-bar opportunity, euro futures): an outside day that closes above its open and above the prior close with a high above the three prior highs buys at the next open, exit at the close of the 10th day or at a close below the outside day's low (the printed profit limit is in euro price points and is held); run on the Norgate Euro FX continuous contract (&6E), one unit, the vault costs; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad9_redrover", "&SP", "Omega Research, Super Strategies / STAD Vol 9 (1999) ch.5 pp.61-70: Red Rover, Red Rover, stop entries at the reflected weighted-average price (2 x (H+L+2C)/4 -/+ the bar extreme, 1 point beyond), ATR profit target (the card's default 2 x ATR(10), both directions); the book tests the S&P futures daily 1984-1999, long only, ATR 7 and a 3-ATR target (888 trades, 45%, $182,797 after $50 costs); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21), one contract, one point = the contract's minimum move (labelled adaptation); next-open stop fills, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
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
    ("stad9_dyf", "&6B", "Omega Research, Super Strategies / STAD Vol 9 (1999) ch.1 pp.11-27 (Joe DiNapoli): Double Your Fun, close crossing the 5-day average displaced 5 bars, stop entry one point above the setup bar's high (buy) / below its low (sell), exit at the displaced average -/+ 1 point or a 5-bar trailing stop; the book tests the British pound (97 trades, 43%, optimised) and Sears; run on the Norgate British pound continuous contract (&6B), one contract, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("hkmmts_bb_fade", "&ES", "Heitkoetter, The Complete Guide to Trading Mechanical Systems, A Sample Trading System pp.9-15: Bollinger Band fade (34-day average, 2.5 standard deviations, limit entry at the band, a bar that touches both bands is skipped), exit at the same day's close; the book tests the e-mini S&P (about 91 trades, PF 2.20, $13,525 for the same-day exit; $17,450, PF 3.12 for the second-day exit) over the last two years to 2005; run on the Norgate E-mini S&P 500 continuous contract (&ES), one contract; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("hkmmts_bb_fade_2day", "&ES", "Heitkoetter, The Complete Guide to Trading Mechanical Systems, A Sample Trading System pp.9-15: Bollinger Band fade (34-day average, 2.5 standard deviations, limit entry at the band, a bar that touches both bands is skipped), exit at the close of the second day; the book tests the e-mini S&P (about 91 trades, PF 2.20, $13,525 for the same-day exit; $17,450, PF 3.12 for the second-day exit) over the last two years to 2005; run on the Norgate E-mini S&P 500 continuous contract (&ES), one contract; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad8_ryanshope", "&CL", "Omega Research, Super Strategies / STAD Vol 8 (1999) ch.7 pp.77-88 (Ryan Jones): Ryan's Hope, 20-day average rising while the close is below its 5-day-ago value and above the 25-day-ago close buys (mirror sells) at the next open, with ATR protective / trailing / volatility / big-profit exits; the book tests crude oil 1/84-3/99 (173 trades, 49%, $75,198, optimised 20/3 with other exits); run on the Norgate crude oil continuous contract (&CL), one contract, published to 2020-04-17 because the raw front-month settled below zero on 2020-04-20 and the engine refuses a trade marked at a non-positive price; the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad8_stampede", "&6B", "Omega Research, Super Strategies / STAD Vol 8 (1999) ch.8 pp.89-99: Stampede, pyramiding 20-day channel breakout stops (up to 10 entries) with ATR protective / trailing / volatility / big-profit exits; the book tests markets optimised per market 1/84-3/99 (British pound 1,056 trades 42.7%, crude oil 772 trades 52.7%); run on the Norgate British pound continuous contract (&6B), one unit per entry, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430)."),
    ("stad8_stampede", "&CL", "Omega Research, Super Strategies / STAD Vol 8 (1999) ch.8 pp.89-99: Stampede, pyramiding 20-day channel breakout stops (up to 10 entries) with ATR protective / trailing / volatility / big-profit exits; the book tests markets optimised per market 1/84-3/99 (British pound 1,056 trades 42.7%, crude oil 772 trades 52.7%); run on the Norgate crude oil continuous contract (&CL), one unit per entry, one point = the contract's minimum move (labelled adaptation); the existing index/ETF/stock admissions are unchanged (R4 #430).")];
pub const DUAL_Q455: &[&str] = &["agtsic_expiry", "ch_65sma3cc", "cwin_window_two_rule_exit_test", "fot08_3bar", "fot08_nerves", "pbwts_dow_oc", "rgc_ga1723", "scdkdmi_adx", "jkbk_buy_monday_ts83", "jk36k_jk1_buy_monday", "jkbwts_buymon1400", "bab80_novapr", "putg_gap", "lwpro_after_down", "lwpro_after_up", "lwpro_open_down", "lwpro_open_up", "fobisse_max", "lwicw_sp_tdom", "lwicw_sp_tdw_tue", "lwicw_sp_tdw_wed", "lwicw_sp_tdw_thu", "lwicw_sp_tdw_fri", "lwfc10_tdlm", "scwhite_weekly", "scvks_ex_sep", "scvks_nov_apr", "rgc_mom_first", "lsfb_clincher", "pbwts_ghost_trader", "lwlts_mon_3day", "atmcsa_donchian_counter", "atmcsa_tct_trend", "ctm_hh2", "ctm_mid_cross", "ctm_hlr40", "ctm_trend_str", "ctm_ts_cross", "stad10_refdev", "rinadz_rsi9_fixed", "hsta25_thanks_santa", "jt_bb_futures", "fot08_pretrend", "jt_luxor_daily", "stad9_obvrev", "stad9_dyf", "stad8_stampede", "stad8_ryanshope", "hkmmts_bb_fade", "hkmmts_bb_fade_2day", "ctm_ichimoku_tk", "ctm_mom20", "ctm_inside", "ctm_sma12", "ctm_bo_timing", "ctm_outside", "stad9_redrover"];
const WINDOW_Q455: &[(&str, &str, &str, &str, &str)] = &[("rgt_cbo_dollar", "&6J", "1986-01-02", "1998-09-14", "published on the book's own test period, 1/2/86 to 9/14/98 (p.206)"), ("lwpro_bond_opens", "&SP", "1982-04-21", "1995-07-31", "the book's test runs 1982-2002; from August 1995 Norgate's &SP open is not the pit open (R4 #330) and this card enters at the open, so only 1982-04-21..1995-07-31 is published"), ("ch_65sma3cc", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("scdkdmi_adx", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jkbk_buy_monday_ts83", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jk36k_jk1_buy_monday", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("jkbwts_buymon1400", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("bab80_novapr", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("putg_gap", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_after_down", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_after_up", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_open_down", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwpro_open_up", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("fobisse_max", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdom", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_tue", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_wed", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_thu", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwicw_sp_tdw_fri", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwfc10_tdlm", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("scwhite_weekly", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_mon_3day", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("rinadz_rsi9_fixed", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("stad8_ryanshope", "&CL", "1983-03-30", "2020-04-17", WTI_NEG_WHY), ("stad9_redrover", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY)];
/// Q428 (K1, R4 #340/#367 (2)/#368, 27 Nov 2026): cards whose source trades a futures market the vault holds (Norgate continuous contracts) but that were not admitted to the futures tickers (stale 'futures not held' blockers). They keep every admission they had (DUAL) and ALSO run on the source's contract(s); a labelled adaptation where the source's instrument is spot.
const CARDS_Q428: &[(&str, &str, &str)] = &[
    ("radge_ma220", "&CL", "Radge (Example 50): the 2/20 breakout with the 220-day average run on crude oil futures, Oct 1998-Mar 2000 (51 trades, 49.02%, $6,000); run on the Norgate crude oil continuous contract (&CL), the market the example trades."),
    ("jt_bb_forex", "&6B", "Table 5.1: the Bollinger-band system on daily GBP/USD 2002-2008 (69 trades, $78,000 in training); GBP/USD spot is not held, so the card runs on the Norgate British pound futures contract (&6B) as a declared #340 adaptation (futures daily bars for the spot pair)."),
    ("mkits_yen_fut_vol", "&6J", "Katsanos, Intermarket Trading Strategies App. A.8 pp.350-352 yen futures volatility system on the Norgate yen futures (&6J): signals on unadjusted prices (R4 #641), fills and profit on the contract held, with &DX for the Dollar Index and FRED DGS10 one day late for TNX (declared adaptations). No costs."),
    ("mkits_yen_fut_reg", "&6J", "Katsanos, Intermarket Trading Strategies App. A.8 pp.353-355 USD/JPY regression system on the Norgate yen futures (&6J), read as 1/price for dollar/yen: unadjusted signals, fills and profit on the contract held, &DX for the Dollar Index and FRED DGS10 one day late for TNX (declared adaptations). No costs."),
    ("mkits_dax_disparity", "&FDAX", "Katsanos, Intermarket Trading Strategies App. A.4 pp.327-329 DAX disparity system on the Norgate DAX futures: signals on unadjusted DAX and CAC 40 prices (R4 #641), fills and profit on the contract held. No costs."),
    ("mkits_dax_ma", "&FDAX", "Table 13.2 p.210 (Katsanos, Intermarket Trading Strategies): the DAX-futures system 1/19/04-11/2/07 (51 trades, 51.0%, EUR 1,156 a trade); run on the Norgate DAX continuous contract (&FDAX, 1999-01-04..2020-09-11), the market the book tests: signals, fills and profit on the roll-adjusted series (R4 #650; p.basis=0 = signals on prices as traded)."),
    ("mkits_euro_ma", "&6E", "Table 17.6 p.284: the EUR/USD system 1/22/03-1/21/08 (62 trades, 45%); EUR/USD spot is not held, so the card runs on the Norgate Euro FX continuous contract (&6E, from 1999-01-04) as a declared #340 adaptation."),
    ("mkits_dax_ma_im", "&FDAX", "Katsanos, Intermarket Trading Strategies App. A.4 pp.329-331 DAX intermarket MA crossover (Table 13.2 p.210) on the Norgate DAX futures with Euro Stoxx 50 futures (&FESX, from 1999-03-26): signals on unadjusted prices (R4 #641), fills and profit on the contract held. No costs."),
    ("mkits_euro_ma_im", "&6E", "Katsanos, Intermarket Trading Strategies App. A.8 p.355 Euro MA-intermarket system (Table 17.6 p.284); EUR/USD spot is not held, so the card runs on the Norgate Euro FX continuous contract (&6E) as a declared #340 adaptation, with the Norgate CRB index and FRED DGS10 from two sessions before for TNX (R4 #372)."),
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
const PB_COT: &str = "Pruitt & Hill, Building Winning Trading Systems with TradeStation (Wiley 2002) p.174-175, CotTrader: buy (sell short) at the next open when the commercials' long is above (below) their short, three bars after a COT report date, always in the market; run on the Norgate S&P 500 continuous contract (&SP) with the CFTC full-size S&P 500 commercial long and short (contract 138741), each report used only on bars on or after its ReleaseDate (R4 #372), so the order is later than the book's (by a further week for reports of October 1992 to December 2000). Table 8.3 (68 trades, 1986-2001 CD data) has no printed window; published 1992-10-06..1995-07-31 only (first report with a release date; R4 #330 open policy). DECLARED READINGS, UNVERIFIED.";
const PB_IM: &str = "Pruitt & Hill, Building Winning Trading Systems with TradeStation (Wiley 2002) p.192-193, Bond-vs-S&P intermarket system: buy at yesterday's high (stop) when the 8-day average of the T-bond close crosses below its 24-day average, sell short at yesterday's low when it crosses above; exit at the 10-day low / high (stop); run on the Norgate S&P 500 continuous contract (&SP) with the Norgate T-bond contract (&ZB) as Data2 (R4 #340), the averages over the bond's own bars. Table 8.11: 5/3/1996-4/19/2002, 29 trades, $250 a point, no costs printed. UNVERIFIED.";
const CARDS_F2: &[(&str, &str, &str)] = &[("lebsp_piranha", "&SP", LEB_PIR), ("pbwts_cot", "&SP", PB_COT), ("pbwts_intermarket", "&SP", PB_IM)];
/// Lane C1 (R4 #367 (2)): Crabel's T-bond two-day pattern ORB tables, on the Norgate continuous T-bond (the book's market).
const CARDS_C1: &[(&str, &str, &str)] = &[("tcdt_tb_orb2", "&ZB", "Toby Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout (Traders Press 1990) pp.191-204, Tables E, G-L (T-bonds 1978-87, open +/-8 tics, exit on the close, no stops): run on the Norgate T-bond continuous contract only, from 1979-01-02 (R4 #340/#367 (2); declared adaptation, UNVERIFIED)")];
const TB2_WHY: &str = "Norgate's T-bond bars of 1978 are flat or zero-volume on a fifth of the days (an ORB cannot trigger on them), so the run starts 1979-01-02; the book's window is 1978-87";
/// Lane K4 (24 Dec 2026): Ruggiero, Cybernetic Trading Strategies, intermarket and GA rules on the printed futures.
const CARDS_K4RG: &[(&str, &str, &str)] = &[("lebcafm_envelope", "&ZC", LEB_ENV), ("lebcafm_envelope", "&ZS", LEB_ENV), ("lebcafm_envelope", "&ZW", LEB_ENV), ("lebcafm_envelope", "&SB", LEB_ENV), ("lebcafm_envelope", "&HG", LEB_ENV), ("lebcafm_envelope", "&CC", LEB_ENV), ("lebcafm_envelope", "&LE", LEB_ENV), ("lebcafm_envelope", "&HE", LEB_ENV), ("rgc_dark_cloud", "&GC", RGC_DC), ("rgc_cot", "&ZB", RGC_COT), ("rgc_cot", "&KC", RGC_COT), ("rgc_mon_tb26", "&SP", RGC_MON), ("rgc_cl_dx_ma40", "&CL", RGC_CL), ("rgc_cl_dx_corr", "&CL", RGC_CL), ("rgc_cl_dx_div", "&CL", RGC_CL), ("rgc_tb_ed_div", "&ZB", RGC_TB), ("rgc_tb_hg_div", "&ZB", RGC_TB), ("rgc_ga1197", "&ZB", RGC_TB), ("rgc_ga1909", "&ZB", RGC_TB), ("rgc_ga2329", "&ZB", RGC_TB), ("rgc_tb_xau_div", "&ZB", RGC_IX), ("rgc_tb_uty_div", "&ZB", RGC_IX), ("rgc_cl_xoi_div", "&CL", RGC_IX), ("rgc_gc_xau_dm", "&GC", RGC_IX), ("rgc_6j_tb_mom", "&6J", RGC_IX)];
const RGC_COT: &str = "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.89-91: the COT commercials / small traders model, printed for T-bonds (30/50/1) and coffee (55/35/3); Norgate continuous contracts, back-adjusted, with CFTC legacy COT by release date.";
const RGC_IX: &str = "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.33-38: one Norgate continuous contract signalled by an index or a second contract, joined by date.";
const RGC_MON: &str = "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.120-122: Monday trades in S&P 500 futures filtered by T-bond futures; both Norgate continuous contracts, back-adjusted, joined by date.";
const RGC_CL: &str = "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.30-37, p.120: crude oil futures signalled by the Dollar Index; both Norgate continuous contracts, back-adjusted, joined by date.";
const LEB_ENV: &str = "LeBeau & Lucas, Computer Analysis of the Futures Market (1992) p.55-56: envelope breakout with the Irwin & Uhrig values for this market; Norgate continuous contract, back-adjusted. The values were fitted on 1960-1978; our data start between November 1977 and December 1979 by market, so the run lies almost wholly after the fit. For hogs the book says live hogs; &HE is Norgate Lean Hogs.";
const RGC_DC: &str = "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.202-204: dark cloud cover short on COMEX gold; Norgate continuous contract, back-adjusted.";
const RGC_TB: &str = "Ruggiero, Cybernetic Trading Strategies (Wiley 1997) p.33, p.304-305: T-bond futures signalled by their own bars and by Eurodollar or copper futures; Norgate continuous contracts, back-adjusted, joined by date.";
const JB_COT: &str = "Bernstein, 6-2-4 Winning Strategies and Systems (2006) p.91, p.95-96: the COT commercials dual moving average, for markets other than the financials; Norgate continuous commodity contracts, back-adjusted, with CFTC legacy COT by release date.";
const CARDS_JBCOT: &[(&str, &str, &str)] = &[("jb624_cot", "&GC", JB_COT), ("jb624_cot", "&SI", JB_COT), ("jb624_cot", "&PL", JB_COT), ("jb624_cot", "&HG", JB_COT), ("jb624_cot", "&CL", JB_COT), ("jb624_cot", "&HO", JB_COT), ("jb624_cot", "&NG", JB_COT), ("jb624_cot", "&RB", JB_COT), ("jb624_cot", "&KC", JB_COT), ("jb624_cot", "&CT", JB_COT), ("jb624_cot", "&CC", JB_COT), ("jb624_cot", "&SB", JB_COT), ("jb624_cot", "&OJ", JB_COT), ("jb624_cot", "&LBS", JB_COT), ("jb624_cot", "&ZC", JB_COT), ("jb624_cot", "&ZW", JB_COT), ("jb624_cot", "&ZO", JB_COT), ("jb624_cot", "&ZS", JB_COT), ("jb624_cot", "&ZL", JB_COT), ("jb624_cot", "&ZM", JB_COT), ("jb624_cot", "&LE", JB_COT), ("jb624_cot", "&GF", JB_COT), ("jb624_cot", "&HE", JB_COT), ("jb624_cot", "&KE", JB_COT)];
const CARDS_V5: &[(&str, &str, &str)] = &[("fot08_tnote", "&ZN", V5_TN), ("ch_bta2_65sma_ravi", "&SP", V5_RAVI), ("stad6_fps", "&6B", V5_FPS), ("mjspt_3dma", "&YAP", V5_SPI), ("ch_bta2_bottom_fish_case2", "&SP", CHANDE_FISH2), ("lg3k_tb_rev", "&ZB", GETTESS_TB), ("ftm2_rg_corn_seas", "&ZC", RG_CORN), ("ftm2_rg_tnote_seas", "&ZN", RG_TN)];
const RG_CORN: &str = "Ruggiero, Futures Magazine Feb 2002 p.52: the two corn seasonal trades with their printed dates, run on the Norgate corn continuous contract (back-adjusted).";
const RG_TN: &str = "Ruggiero, Futures Magazine Feb 2002 p.54: the two 10-year T-note seasonal trades with their printed dates, run on the Norgate 10-year T-note continuous contract (back-adjusted).";
const GETTESS_TB: &str = "Gettess, The $3000 Secret, p.16-17: the volatility reversal at 120% of one day's range on T-Bond futures, run on the Norgate US T-Bond continuous contract (back-adjusted), from 1979-01-02 because the 1978 bars are often flat (a flat day gives a zero stop distance).";
const CHANDE_FISH2: &str = "Chande, Beyond Technical Analysis (Wiley 1997) ch.4 p.134 and p.137, case 2: the bottom-fishing pattern (range over 4 points, close over open by 3) with a $2,000 stop and a 5-day-low trailing stop after $1,000 profit, on S&P 500 futures; run on the Norgate S&P 500 continuous contract, the book's $500 a point giving 4 and 2 points. The book's 2/88-7/95 block (actual contracts with rollover): 44 trades, 45% won, $59,025; ours (entries in that window) 41 trades, 37% won, $45,675 after $100 a trade.";
const STAD5I2: &str = "Omega Research, STAD Vol 5 (1998) ch.2 p.26-32, Intermarket II: the printed TradeStation code (prSteps counts the consecutive cuts of the US prime rate, Data3; buy on the close when prSteps >= 1 and rises; exit on the close when BarsSinceEntry > 100; $4,500 money-management stop) on the Norgate S&P 500 continuous contract (from 1982-04-21; the book's test starts 1/78) with the daily FRED prime rate (DPRIME) as Data3, $4,500 at $500 per point. published 1982-04-21..1995-07-31 (R4 #328/#330: the $4,500 stop fills at the open on gaps, and from August 1995 Norgate's &SP open is not the pit open). DECLARED READINGS (R4 #346), UNVERIFIED: the prime-rate span before 2008-12-16 is monthly-checked only (lane DA).";
/// Lane M3 (17 Nov 2026, R4 #346): futures cards that read a staged rate series.
const FTMREL: &str = "Murray Ruggiero, What makes a system a winner, Futures Magazine June 2002 p.52-53: the unemployment-report volume system on the Norgate continuous bond futures, back-adjusted daily bars (R4 #629, #293 (1)), lane K1.";
const FTMCOT: &str = "Murray Ruggiero, What makes a system a winner, Futures Magazine April 2002 p.59: the COT commercials model on weekly S&P 500 bars (buy at the open when COTVal = the 50-week normalised net commercial position is above 0.80 and the close is below its close 3 weeks back; exit at the open when COTVal < 0.40), run on the Norgate S&P 500 continuous contract (R4 #346) with the CFTC full-size S&P 500 commercial long and short (contract 138741, each row used only on bars on or after its ReleaseDate); published 1992-10-06..1995-07-31 (R4 #330: from August 1995 Norgate's &SP open is not the pit open). DECLARED READINGS, UNVERIFIED.";
const NFR2: &str = "Nelson Freeburg, TAG XVIII formulas p.2 (1996 workbook PDF p.4) and the 2000 handout Fig. 24 p.11, R-Squared Silver/Gold system: long silver when silver is above its 12-day average, the real T-bill rate (3-month bill yield minus the 12-month change of the CPI-U, each CPI month used only from its ReleaseDate) is below 1.0% and the Swiss franc is above its 4-day average, short the reverse, $2,000 initial and $2,500 trailing stop; run on the Norgate silver continuous contract with the Norgate Swiss franc contract as Data2 (R4 #346). DECLARED READINGS, UNVERIFIED.";
const MOORE: &str = "Steve Moore (Moore Research Center), 'Speaking of Seasonals', S&C V.12:10 (1994) p.420-429, Figures 2, 4, 6 (December crude oil, S&P 500 and T-bond seasonal trades 1983-1993, printed entry and exit dates, protective stops $1,250 / $2,600 / $2,600): run on the Norgate continuous contract of the printed market only (the book's trades are in the December contract), lane C6 (R4 #293 (1), #339).";
const JBSEA: &str = "Jake Bernstein, Seasonality: Systems, Strategies, and Signals (Wiley 1998) ch.7 p.99-106, the critical month indicator (CMI): copper with the December high/low and gold with the January high/low, weekly closes (the book prints a year-by-year commentary, no trade list): run on the Norgate continuous contract of the named market, back-adjusted daily bars (R4 #293 (1)), lane CV3.";
const HCA13: &str = "Hirsch & Person, Commodity Trader's Almanac 2013, dated seasonal trades: each card runs on the Norgate continuous contract of its own market (a labelled adaptation of the contract month the text names; lane K5, 15 Dec 2026)";
const BMSOS: &str = "David Bromley, Seeds of Success (MODUS 2006) Studies 1-4: the DMAC double moving average crossover (60/120 days) with a 2.00 ATR protective stop on corn; the Norgate continuous contract, a labelled adaptation (lane K5, 16 Dec 2026)";
const CARDS_K5BM: &[(&str, &str, &str)] = &[("bmsos_dmac", "&ZC", BMSOS)];
const KDIFS: &str = "Jason Kingdon, Intelligent Systems and Financial Forecasting (Springer 1997) ch.8 p.151: GA-Rule 2 on the long gilt series (t1 = 142, t2 = 210 days, 50-step horizon), on the Norgate continuous long gilt, a labelled adaptation (lane K5, 16 Dec 2026)";
const DUNCI: &str = "Dunsby, Eckstein, Gaspar & Mulholland, Commodity Investing (Wiley 2008) ch.20 p.235-237: the 100-day moving average trend rule (long above, short below, always in) on the book's commodities; run on the Norgate continuous contract of each printed market that is held (17 of its 23; canola, Kuala palm oil, unleaded gasoline and the three LME metals are not held), a labelled adaptation of the book's 1984-2007 continuous series (lane K5, 20 Dec 2026)";
const CARDS_K5DU: &[(&str, &str, &str)] = &[("dunci_ma100", "&CL", DUNCI), ("dunci_ma100", "&HO", DUNCI), ("dunci_ma100", "&NG", DUNCI), ("dunci_ma100", "&ZW", DUNCI), ("dunci_ma100", "&ZC", DUNCI), ("dunci_ma100", "&ZS", DUNCI), ("dunci_ma100", "&ZM", DUNCI), ("dunci_ma100", "&ZL", DUNCI), ("dunci_ma100", "&CT", DUNCI), ("dunci_ma100", "&CC", DUNCI), ("dunci_ma100", "&KC", DUNCI), ("dunci_ma100", "&SB", DUNCI), ("dunci_ma100", "&HE", DUNCI), ("dunci_ma100", "&LE", DUNCI), ("dunci_ma100", "&HG", DUNCI), ("dunci_ma100", "&GC", DUNCI), ("dunci_ma100", "&SI", DUNCI)];
const BNPRF: &str = "Benner, Prophecies of Future Ups and Downs in Prices (3rd ed. 1884), hogs pp.64-68, corn pp.79-80, verified pp.140-143: the dated low-priced and high-priced years of hogs and corn (buy at the start of the year after a low year, sell at the end of the high year two years later, long only); run on the Norgate continuous contracts of lean hogs and corn (back-adjusted daily bars, from 1978), with the cycle extended beyond the printed 1891 by the printed 5/6-year alternation (the years traded are the rule's out-of-sample extension, computed not printed), a labelled adaptation (lane K5, 20 Dec 2026)";
const CARDS_K5BP: &[(&str, &str, &str)] = &[("bnprf_hog_corn_cycle", "&HE", BNPRF), ("bnprf_hog_corn_cycle", "&ZC", BNPRF)];
const CARDS_K5KD: &[(&str, &str, &str)] = &[("kdifs_gar2", "&LLG", KDIFS)];
const EYKPA: &str = "Bill Eykyn, Price Action Trading (Harriman House 2003) ch.7 p.87 and glossary p.160, the Oops trade (buy yesterday's low when the day opens below it and trades back up to it, flat at the close); the book's T-bond and FTSE 100, on the Norgate continuous contracts, a labelled adaptation (lane K5, 16 Dec 2026)";
const CARDS_K5EY: &[(&str, &str, &str)] = &[("eykpa_oops", "&ZB", EYKPA), ("eykpa_oops", "&LFT", EYKPA)];
const BNTNT: &str = "Mr Naked Trader (Robbie Burns), The Naked Trader (2008) p.174: buy the FTSE 100 in mid December (the book example, 15 December) and sell in early January (12 January); on the Norgate continuous FTSE 100 future, a labelled adaptation of the spread bet (lane K5, 16 Dec 2026)";
const CARDS_K5BN: &[(&str, &str, &str)] = &[("bntnt_ftse_dec_jan", "&LFT", BNTNT)];
const SWMAE: &str = "John Sweeney, Maximum Adverse Excursion (Wiley 1996) Appendix J pp.153-154: the crude oil trend trade (close against the close 12 and 60 days earlier) with the .31 MAE stop, on the Norgate continuous crude oil, a labelled adaptation (lane K5, 16 Dec 2026)";
const CARDS_K5SW: &[(&str, &str, &str)] = &[("swmae_crude_trend", "&CL", SWMAE)];
const DBWAT: &str = "Kevin J. Davey, Building Winning Algorithmic Trading Systems (2014) Appendix A Strategy 1: two lower closes buy / two higher closes sell short, stop and reverse, min(ssl1 x ATR(14), $2,000) stop; on the Norgate continuous Euro FX, a labelled choice of market (lane K5, 16 Dec 2026)";
const DBWAT_WF: &str = "Kevin J. Davey, Building Winning Algorithmic Trading Systems (2014) pp.117-119: walk-forward close-breakout fade with a dollar stop on E-mini S&P daily bars, the printed yearly X/Y/Z schedule from 2005 (lane K4, 24 Dec 2026)";
const CARDS_K5DB: &[(&str, &str, &str)] = &[("dbwat_baseline", "&6E", DBWAT), ("dbwat_wfbo", "&ES", DBWAT_WF)];
const JRSAS: &str = "Joe Ross, Trading Spreads and Seasonals (1999) ch.21 pp.188-192: the Moore Research date rules the book prints with 15-year records (buy September Swiss Franc 31 Jul to 22 Aug; short September Cocoa 24 Jul to 17 Aug; short November Soybeans 17 Jul to 8 Aug), bare dates on the Norgate continuous contracts (lane K5, 16 Dec 2026)";
const CARDS_K5JR: &[(&str, &str, &str)] = &[("jrsas_chf_sep", "&6S", JRSAS), ("jrsas_cocoa_sep", "&CC", JRSAS), ("jrsas_bean_nov", "&ZS", JRSAS)];
const BMTGR: &str = "David Bromley, The Ten Golden Rules of the Winning Traders (2006) pp.9-17, 90-91: the 20 day high / 10 day low rule and the 30/60 DMAC, both walked through on dated British Pound futures prices; on the Norgate continuous British Pound (lane K5, 16 Dec 2026)";
const CARDS_K5BT: &[(&str, &str, &str)] = &[("bmtgr_break20_10", "&6B", BMTGR), ("bmtgr_dmac30_60", "&6B", BMTGR)];
const TLPRO: &str = "Trade Like a Pro (Wiley) pdf 113-115, 153, 155, 182-183: the 50-day moving average crossing as the entry and exit of the underlying leg, on the Norgate continuous E-mini S&P 500, gold and euro FX of the examples (crude oil is not run, see the card note) (lane K5, 16 Dec 2026)";
const CARDS_K5TL: &[(&str, &str, &str)] = &[("tlpro_ma50", "&ES", TLPRO), ("tlpro_ma50", "&GC", TLPRO), ("tlpro_ma50", "&6E", TLPRO)];
const TDEXO: &str = "DeMark on Day Trading Options (McGraw-Hill) pp.291-294, 345: TD Exit One on the Norgate continuous E-mini S&P 500, the held series standing in for the full-size S&P future of Figure 9.3 (lane K5, 16 Dec 2026)";
const CARDS_K5TD: &[(&str, &str, &str)] = &[("tdexo_exit_one", "&ES", TDEXO)];
const FXMIR: &str = "The Forex Miracle (Kaplan) System 2, pdf pp.46-49 and examples pp.50-60: daily Heiken Ashi bars with a 14-day EMA, run on the Norgate continuous euro FX, British pound and Australian dollar futures standing in for EUR/USD, GBP/USD and AUD/USD of the examples (pip = 0.0001 of the futures price). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K5FX: &[(&str, &str, &str)] = &[("fxmir_ha_ema14", "&6E", FXMIR), ("fxmir_ha_ema14", "&6B", FXMIR), ("fxmir_ha_ema14", "&6A", FXMIR)];
const UPTAG: &str = "The Ultimate Price Action Trading Guide (Matov) Ch.4 pin bar, pdf pp.31-32: daily bars, run on the Norgate continuous Canadian dollar, euro FX, British pound and Australian dollar futures (the book chart is USDCAD daily). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K5UP: &[(&str, &str, &str)] = &[("uptag_pinbar", "&6C", UPTAG), ("uptag_pinbar", "&6E", UPTAG), ("uptag_pinbar", "&6B", UPTAG), ("uptag_pinbar", "&6A", UPTAG)];
const FMTDSR: &str = "Forex Marvel Trader (Faulkner) Dynamic SR set-up, pdf pp.21 and 27-29: daily bars (the book example on p.28 is an EURUSD daily chart), run on the Norgate continuous Canadian dollar, euro FX, British pound and Australian dollar futures (pip = 0.0001 of the futures price). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K5FM: &[(&str, &str, &str)] = &[("fmtdsr_dynsr", "&6C", FMTDSR), ("fmtdsr_dynsr", "&6E", FMTDSR), ("fmtdsr_dynsr", "&6B", FMTDSR), ("fmtdsr_dynsr", "&6A", FMTDSR)];
const FTKSS: &str = "The Keys to Successful Speculation (Ferrera) three-consecutive-closes counter-trend set-up, pdf pp.30-32: daily bars on the Norgate continuous E-mini S&P 500, gold, crude oil and E-mini Nasdaq-100 futures (the book is about commodity and index futures in general and names no market for the set-up). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K5FK: &[(&str, &str, &str)] = &[("ftkss_three_close", "&ES", FTKSS), ("ftkss_three_close", "&GC", FTKSS), ("ftkss_three_close", "&CL", FTKSS), ("ftkss_three_close", "&NQ", FTKSS)];
const TRSEC: &str = "Traders' Secrets (Ruggiero and Toghraie) Sheldon Knight chapter, volatility adjusted channel breakout, pdf pp.132-135: the Norgate continuous coffee future, the book's market (1980 to 1998 printed, the series runs to 2020-09-11); one point is 0.01 of the quote (fitted to reproduce the book's printed 513 trades, see the gate row). Norgate continuous futures; roll method not stated by the vendor.";
const CARDS_K5TS: &[(&str, &str, &str)] = &[("trsec_volchan", "&KC", TRSEC)];
const W59BCI: &str = "Earik Bean, Trading with Wave59: Technicals, Bonus Chapter Balanced Centerline Indicator, printed pp.117-119: BCI = square root of (high x low); the open above the prior day BCI sells, below buys, at the market, no stops, always in the market. Printed record: S&P 500 1982-2000 USD 364,007 (63.42% correct), US T-bonds 1984-2000 USD 138,375 (64.76%), soybeans 1968-2000 USD 250,237 (66.18%), IBM one share 1970-1998 USD 32.96 (59.93%). Run on the Norgate back-adjusted continuous &SP, &ZB and &ZS.";
const CARDS_K5WB: &[(&str, &str, &str)] = &[("w59tw_bci", "&SP", W59BCI), ("w59tw_bci", "&ZB", W59BCI), ("w59tw_bci", "&ZS", W59BCI)];
const CARDS_K5AL: &[(&str, &str, &str)] = &[
    ("hca13_dated_trades", "&6B", HCA13),
    ("hca13_dated_trades", "&6E", HCA13),
    ("hca13_dated_trades", "&6J", HCA13),
    ("hca13_dated_trades", "&6S", HCA13),
    ("hca13_dated_trades", "&CC", HCA13),
    ("hca13_dated_trades", "&CL", HCA13),
    ("hca13_dated_trades", "&GC", HCA13),
    ("hca13_dated_trades", "&HE", HCA13),
    ("hca13_dated_trades", "&HG", HCA13),
    ("hca13_dated_trades", "&KC", HCA13),
    ("hca13_dated_trades", "&LE", HCA13),
    ("hca13_dated_trades", "&NG", HCA13),
    ("hca13_dated_trades", "&SB", HCA13),
    ("hca13_dated_trades", "&SI", HCA13),
    ("hca13_dated_trades", "&SP", HCA13),
    ("hca13_dated_trades", "&ZB", HCA13),
    ("hca13_dated_trades", "&ZC", HCA13),
    ("hca13_dated_trades", "&ZS", HCA13),
    ("hca13_dated_trades", "&ZW", HCA13),
];
const CARDS_CV3: &[(&str, &str, &str)] = &[("jbsea_cmi_copper", "&HG", JBSEA), ("jbsea_cmi_gold", "&GC", JBSEA)];
const ABELL_SP: &str = "Howard Abell, Spread Trading (Dearborn 1997) Ch.5 (Moore Research Center seasonal spreads, DjVu pp.69, 71, 94): the printed calendar spread on the two Norgate continuous contracts joined by exact date, one contract of each leg, a labelled adaptation of the printed contract months (R4 #293 (1), #474), lane K6.";
const CARDS_K6A: &[(&str, &str, &str)] = &[("abellsp_zw_zc_0805", "&ZW", ABELL_SP), ("abellsp_si_gc_0111", "&SI", ABELL_SP)];
const ATM00_MOORE: &str = "Steve Moore, Jerry Toepke and Nick Colley (Moore Research Center), 'Playing the seasonals', Active Trader, November 2000 p.37-41: the S&P 500 futures windows of Table 1, run on the Norgate continuous contract (the article measured the March contract).";
/// R4 #882 (3): the Fresh ADX studies on the futures of Exhibits A.16/A.17 (22 of 25 held: no NYSE composite, D-mark or pork bellies).
const FADX: &str = "Connors & Raschke, Street Smarts p.227 and Exhibits A.16/A.17 (Moore Research Center, 1986-1995): the Fresh ADX buy and sell studies on the printed futures; Norgate continuous contracts, back-adjusted.";
const CARDS_FADX: &[(&str, &str, &str)] = &[("ss_study_fresh_adx_buy", "&SP", FADX), ("ss_study_fresh_adx_buy", "&ZB", FADX), ("ss_study_fresh_adx_buy", "&GE", FADX), ("ss_study_fresh_adx_buy", "&6S", FADX), ("ss_study_fresh_adx_buy", "&6B", FADX), ("ss_study_fresh_adx_buy", "&6J", FADX), ("ss_study_fresh_adx_buy", "&GC", FADX), ("ss_study_fresh_adx_buy", "&SI", FADX), ("ss_study_fresh_adx_buy", "&HG", FADX), ("ss_study_fresh_adx_buy", "&CL", FADX), ("ss_study_fresh_adx_buy", "&HO", FADX), ("ss_study_fresh_adx_buy", "&NG", FADX), ("ss_study_fresh_adx_buy", "&KC", FADX), ("ss_study_fresh_adx_buy", "&CC", FADX), ("ss_study_fresh_adx_buy", "&SB", FADX), ("ss_study_fresh_adx_buy", "&OJ", FADX), ("ss_study_fresh_adx_buy", "&ZW", FADX), ("ss_study_fresh_adx_buy", "&ZC", FADX), ("ss_study_fresh_adx_buy", "&ZS", FADX), ("ss_study_fresh_adx_buy", "&CT", FADX), ("ss_study_fresh_adx_buy", "&LE", FADX), ("ss_study_fresh_adx_buy", "&HE", FADX), ("ss_study_fresh_adx_sell", "&SP", FADX), ("ss_study_fresh_adx_sell", "&ZB", FADX), ("ss_study_fresh_adx_sell", "&GE", FADX), ("ss_study_fresh_adx_sell", "&6S", FADX), ("ss_study_fresh_adx_sell", "&6B", FADX), ("ss_study_fresh_adx_sell", "&6J", FADX), ("ss_study_fresh_adx_sell", "&GC", FADX), ("ss_study_fresh_adx_sell", "&SI", FADX), ("ss_study_fresh_adx_sell", "&HG", FADX), ("ss_study_fresh_adx_sell", "&CL", FADX), ("ss_study_fresh_adx_sell", "&HO", FADX), ("ss_study_fresh_adx_sell", "&NG", FADX), ("ss_study_fresh_adx_sell", "&KC", FADX), ("ss_study_fresh_adx_sell", "&CC", FADX), ("ss_study_fresh_adx_sell", "&SB", FADX), ("ss_study_fresh_adx_sell", "&OJ", FADX), ("ss_study_fresh_adx_sell", "&ZW", FADX), ("ss_study_fresh_adx_sell", "&ZC", FADX), ("ss_study_fresh_adx_sell", "&ZS", FADX), ("ss_study_fresh_adx_sell", "&CT", FADX), ("ss_study_fresh_adx_sell", "&LE", FADX), ("ss_study_fresh_adx_sell", "&HE", FADX)];
const CARDS_K4MO: &[(&str, &str, &str)] = &[("atm00_moore_season", "&SP", ATM00_MOORE)];
pub const DUAL_K4MO: &[&str] = &["atm00_moore_season"];
const CARDS_C6: &[(&str, &str, &str)] = &[("scmoore_crude", "&CL", MOORE), ("scmoore_sp", "&SP", MOORE), ("scmoore_zb", "&ZB", MOORE)];
const FTMRD: &str = "Murray Ruggiero, Exploiting report day tendencies in Treasuries, Futures Magazine February 2001 p.56-58: unemployment-report day rules on the Norgate continuous bond futures, back-adjusted daily bars (#293 (1)), lane K1.";
const BBU: &str = "Mark Boucher, The Hedge Fund Edge (1999) Ch.8 p.299-307, Spreadsheet 8.1 Bond-Bill-Utility model: the book holds a bond total-return index; this card holds the Norgate continuous US T-Bond futures, a declared adaptation.";
const CARDS_M3: &[(&str, &str, &str)] = &[("stad5_im2", "&SP", STAD5I2), ("ftm_rg_cot", "&SP", FTMCOT), ("ftm_rg_reportday", "&ZB", FTMREL), ("ftm_rg_reportday", "&ZN", FTMREL), ("nfgu_r2_metals", "&SI", NFR2), ("mbhfe_bond_bill_utility", "&ZB", BBU), ("ftm_rg_rstoch", "&ZN", FTMRD), ("ftm_rg_rstoch", "&ZB", FTMRD), ("ftm_rg_monster", "&ZB", FTMRD), ("ftm_rg_monster", "&ZN", FTMRD)];
const CARDS_D3: &[(&str, &str, &str)] = &[("stad9_djnikkei", "&NKD", STAD9N), ("stad12_shifty", "&CL", STAD12S), ("jkbwts_gettess30", "&SP", JKGT)];
/// Lane R1-1116 (R4 #297/#339): Chan's two printed seasonal futures trades, each on its own Norgate continuous contract.
const CARDS_R1: &[(&str, &str, &str)] = &[
    ("ecqt_rb_seasonal", "&RB", "Ernest Chan, Quantitative Trading (Wiley 2009) ch.7 p.149 (RB, buy at the close of April 13, sell at the close of April 25, per-year table 1995-2008): run on the Norgate RBOB gasoline continuous contract (from 2005-10-03), signals and point P&L on the back-adjusted series, 42,000 gallons per contract (R4 #293 (1)-(3)), lane R1-1116."),
    ("ecqt_ng_seasonal", "&NG", "Ernest Chan, Quantitative Trading (Wiley 2009) ch.7 p.150 (June NG, buy at the close of February 25, exit April 15, per-year table 1995-2008): run on the Norgate natural gas continuous (front-month) contract, signals and point P&L on the back-adjusted series, 10,000 MMBtu per contract (R4 #293 (1)-(3)), lane R1-1116."),
];
const WDT: &str = "William Dunnigan, Gains in Grains, Supplement #2 (the Thrust Method): fixed cents per bushel, so US grain contracts only; wheat is the book's market, corn, oats and soybeans are named on p.58 (rye is not held). Signals and fills on the back-adjusted series, raw price only for the limit-loss band (R4 #764), lane K7.";
const WDC: &str = "William Dunnigan, New Blueprints, The Thrust Method in Cotton p.174-175: thresholds in cotton points (0.01c per lb), so cotton futures only. Signals and fills on the back-adjusted series (all thresholds are differences), lane K7.";
const CARDS_PH: &[(&str, &str, &str)] = &[("jcurt_jk21_sp_dt", "&SP", JC), ("wdgig_thrust", "&ZW", WDT), ("wdgig_thrust", "&ZC", WDT), ("wdgig_thrust", "&ZO", WDT), ("wdgig_thrust", "&ZS", WDT), ("wdgig_cotton", "&CT", WDC), ("ch_ntt_vidya_cmo", "&6S", "Tushar Chande & Stanley Kroll, The New Technical Trader (Wiley 1994) ch.8 p.179-189 (Tables 8.2-8.3: Swiss franc, CSI #39 perpetual contract, 5/83-5/88 and 6/88-4/93, US$1,500 initial stop): run on the Norgate Swiss franc continuous contract with the US$1,500 stop and one tick (0.0001) literal, back-adjusted daily bars (R4 #293 (1), (3)), lane PH."),("jcurt_jk23_jy", "&6J", JC), ("jcurt_jk25_dm", "&6E", JC), ("jcurt_jk26_bp", "&6B", JC), ("jcurt_jk20_usb", "&ZB", JC), ("jcurt_jk29_bp_lw19", "&6B", JC),("wdgig_pct3", "&ZW", "William Dunnigan, Gains in Grains (1954; New Blueprints for Gains in Stocks and Grains Part IV p.107-111): the 1940 Percentage Wheat Method (3% swings, 1 1/4c penetration, stop-and-reverse as the book's March 1954 wheat record) on the Norgate wheat continuous contract, cents per bushel literal (R4 #293 (1), (4)), lane PH."),("rfcfcp_dtdb", "&FESX", "Robert Fischer, Jens Fischer, Candlesticks, Fibonacci, and Chart Pattern Trading Tools (Wiley 2003) ch.4 p.45-51 (DJ EuroStoxx 50 futures, daily, 300-point swing, Table 4.1 Aug 2001 - Aug 2002): run on the Norgate EURO STOXX 50 continuous contract with the 300 points literal, back-adjusted daily bars (R4 #293 (1), (4)), lane PH."),("ltwr_waverider", "&ZC", WR), ("ltwr_waverider", "&CC", WR), ("ltwr_waverider", "&LE", WR), ("ltwr_waverider", "&HE", WR),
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
const GOLDFARB: &str = "Stephen Goldfarb, Computer Simulation, Commodity Traders Club News issue 39: pivot-point day trade tested on continuous T-Bond data 07/1982 - 01/1994, run on the Norgate continuous contract (back-adjusted daily bars); the other contracts are a declared adaptation (R4 #340).";
/// Lane K3 (25 Dec 2026, lead pick from CTCN issue 39); &ZB first = default.
const CARDS_K3G: &[(&str, &str, &str)] = &[("ctcn_goldfarb", "&ZB", GOLDFARB), ("ctcn_goldfarb", "&ZN", GOLDFARB), ("ctcn_goldfarb", "&SP", GOLDFARB), ("ctcn_goldfarb", "&GC", GOLDFARB)];
const BEANGAP: &str = "jonesse, Traderclub Forum, Jul 9 2000 (TRADERCLUBFORUM.PDF pp.665-666): soybean opening gap of 1.5 cents, tested on the November 2000 contract; run on the Norgate continuous soybean contract (back-adjusted daily bars), a labelled adaptation of the contract month; the amount is in cents a bushel, so no other market";
const CARDS_K3BG: &[(&str, &str, &str)] = &[("lebtcb_bean_gap", "&ZS", BEANGAP)];
const HSST: &str = "Hirsch & Person, Seasonal Sector Trades: 2014 Q2 Strategies, dated seasonal trades: each card runs on the Norgate continuous contract of its own market (a labelled adaptation of the contract month the text names; lane K4, 15 Dec 2026)";
const MSGMA: &str = "Mario Singh, 17 Proven Currency Trading Strategies (Wiley 2013) ch.10 Strategy 17 Good Morning Asia, PDF pp.250-255 (printed 228-233) (USD/JPY D1; previous candle bull or bear, next-open entry, stop at that candle's low or high but at least 30 pips away, target half the stop distance): run on the Norgate Japanese yen continuous contract (US$ per 100 yen) evaluated as USD/JPY = 100 / quote on the unadjusted bars, 1 pip = 0.01 yen, a long USD/JPY being a short yen future (R4 #340 adaptation; no spot FX series is held; lead ruling 16 Dec 2026). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const PATTB: &str = "Price Action Trading: Day-Trading the T-Bonds off PAT (2003) ch.7 p.73-74 and glossary p.146, the Oops trade (open below yesterday's low, buy yesterday's low, long only; closed at the day's close): the book day-trades the FTSE 100 and the T-bond future on intraday bars, none held, so each card runs on the daily bars of the Norgate continuous contract (R4 #340 adaptation). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K4PT: &[(&str, &str, &str)] = &[("pattb_oops", "&ZB", PATTB), ("pattb_oops", "&LFT", PATTB)];
const BDSES: &str = "Black Dog Trading System: A Simple Introduction (Dave Atkinson, 2008-09), Standard Entry Signal pp.19-31 and exits pp.43-45 (the author trades 15-minute spot forex and states the method works on all timeframes, daily charts best for people who work, p.7): run on the daily Norgate Euro FX (&6E), British pound (&6B), Australian dollar (&6A), Canadian dollar (&6C) and Swiss franc (&6S, the inverse of USD/CHF) continuous contracts, one pip = 0.0001 of the quote (R4 #340 / #471 adaptation); the yen future is left out. Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K4BD: &[(&str, &str, &str)] = &[("bdses_ses", "&6E", BDSES), ("bdses_ses", "&6B", BDSES), ("bdses_ses", "&6A", BDSES), ("bdses_ses", "&6C", BDSES), ("bdses_ses", "&6S", BDSES)];
const DTRDB: &str = "Shaun Downey, Trading Time (2007), Range Deviation Bands pdf p.14 and p.40-42 (daily 3rd-band closes; the book's case studies are Nov soybeans, natural gas and silver): run on the daily Norgate soybeans (&ZS), natural gas (&NG) and silver (&SI) continuous contracts (R4 #340 adaptation). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K4DT: &[(&str, &str, &str)] = &[("dtrdb_third_band", "&ZS", DTRDB), ("dtrdb_third_band", "&NG", DTRDB), ("dtrdb_third_band", "&SI", DTRDB)];
const TPL301: &str = "Thompson (ed.), Trading Plans 301 (1999), Three Higher / Lower Closes pp.104-105 (Table 10: 30 US futures, June 1988-January 1996): run on the Norgate back-adjusted continuous contracts of the book's markets that Norgate carries (R4 #340 adaptation)";
const CARDS_K4WT: &[(&str, &str, &str)] = &[("wtfx_ema_5_20_60", "&6E", crate::books::wtfx::FUTURES_BASIS), ("wtfx_ema_5_20_60", "&6B", crate::books::wtfx::FUTURES_BASIS), ("wtfx_ema_5_20_60", "&6J", crate::books::wtfx::FUTURES_BASIS), ("wtfx_ema_5_20_60", "&6S", crate::books::wtfx::FUTURES_BASIS)];
const CARDS_K4JG: &[(&str, &str, &str)] = &[("jgfx_follow_oil", "&6C", crate::books::jgfx::BASIS_OIL), ("jgfx_follow_gold", "&6A", crate::books::jgfx::BASIS_GOLD)];
const GCGAS4: &str = "George Cole, Graphs and Their Application to Speculation (1936) ch.VII p.153 (Plan No. 4): run on the Norgate wheat continuous contract (&ZW, prices in cents), the book's own market; held, no figures published (R4 #339/#484).";
const CARDS_K4GC: &[(&str, &str, &str)] = &[("gcgas_plan4", "&ZW", GCGAS4)];
const MRIM: &str = "Murray A. Ruggiero Jr., Inside Advantage Special Intermarket Classic Issue (May 1998) p.1-3: weekly T-bond and crude oil futures signals from S&P 500 stock groups; run on the Norgate back-adjusted continuous T-bond (&ZB) and crude oil (&CL) contracts, the markets the source trades (R4 #854).";
const CARDS_K6MR: &[(&str, &str, &str)] = &[("mrina_im_groups", "&ZB", MRIM), ("mrina_im_groups", "&CL", MRIM)];
const CARDS_K4MA: &[(&str, &str, &str)] = &[("jpma_two_range", "&ZS", crate::books::jpma::FUTURES_BASIS), ("jpma_two_range", "&ZC", crate::books::jpma::FUTURES_BASIS)];
const CARDS_K4TP: &[(&str, &str, &str)] = &[("tpl301_three_closes", "&6B", TPL301), ("tpl301_three_closes", "&6C", TPL301), ("tpl301_three_closes", "&6J", TPL301), ("tpl301_three_closes", "&6S", TPL301), ("tpl301_three_closes", "&CC", TPL301), ("tpl301_three_closes", "&CL", TPL301), ("tpl301_three_closes", "&CT", TPL301), ("tpl301_three_closes", "&DX", TPL301), ("tpl301_three_closes", "&GC", TPL301), ("tpl301_three_closes", "&HE", TPL301), ("tpl301_three_closes", "&HG", TPL301), ("tpl301_three_closes", "&HO", TPL301), ("tpl301_three_closes", "&KC", TPL301), ("tpl301_three_closes", "&LE", TPL301), ("tpl301_three_closes", "&NG", TPL301), ("tpl301_three_closes", "&PL", TPL301), ("tpl301_three_closes", "&SB", TPL301), ("tpl301_three_closes", "&SI", TPL301), ("tpl301_three_closes", "&SP", TPL301), ("tpl301_three_closes", "&ZB", TPL301), ("tpl301_three_closes", "&ZN", TPL301), ("tpl301_three_closes", "&ZS", TPL301), ("tpl301_three_closes", "&ZM", TPL301), ("tpl301_three_closes", "&ZW", TPL301), ("tpl301_three_closes", "&ZL", TPL301), ("tpl301_three_closes", "&GE", TPL301)];
const JCTRA: &str = "Mark Jurik (ed.), Computerized Trading (1999) ch.14 (Strasser), Intermarket Moving Average pdf p.250 and Intermarket Three pdf pp.256-264: the S&P 500 traded from the T-bond, on the Norgate back-adjusted continuous S&P 500 (&SP) with the T-bond (&ZB) as the second series (R4 #340 adaptation)";
const LWPROB: &str = "Larry Williams, Protege workbook p.57-58: buy the S&P open when it opens lower and T-bonds open higher, on the Norgate back-adjusted continuous S&P 500 (&SP) with the T-bond (&ZB) as the second series; published 1982-04-21..1995-07-31";
const LWMAGBP: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999) p.24-27: the moving-average crossover study, on the Norgate back-adjusted continuous British Pound contract (&6B)";
const LWMAZS: &str = "Larry Williams, Long-Term Secrets to Short-Term Trading (Wiley 1999) p.24-27: the moving-average crossover study, on the Norgate back-adjusted continuous soybean contract (&ZS)";
const CARDS_K2LW: &[(&str, &str, &str)] = &[("lwlts_ma_pound", "&6B", LWMAGBP), ("lwlts_ma_pound2040", "&6B", LWMAGBP), ("lwlts_ma_soy525", "&ZS", LWMAZS), ("lwlts_ma_soy2530", "&ZS", LWMAZS), ("lwpro_bond_opens", "&SP", LWPROB), ("rgt_cbo_dollar", "&6J", RGTDX)];
const RGTDX: &str = "Murray Ruggiero, Traders' Secrets p.205-206: the 14/18 channel breakout on the Norgate back-adjusted continuous Japanese yen contract (&6J) with entries confirmed by the Dollar Index (&DX) against its 20-day average; the book's period is 1986-01-02..1998-09-14";
const CARDS_K4JC: &[(&str, &str, &str)] = &[("jctra_intermarket_ma", "&SP", JCTRA), ("jctra_intermarket_three", "&SP", JCTRA)];
const CARDS_K4GM: &[(&str, &str, &str)] = &[("msgma_good_morning_asia", "&6J", MSGMA)];
const CARDS_K4IT: &[(&str, &str, &str)] = &[("fessi_interval_trading", "&ZW", crate::books::fessi::BASIS), ("fessi_interval_trading", "&CL", crate::books::fessi::BASIS), ("fessi_interval_trading", "&GC", crate::books::fessi::BASIS), ("fessi_interval_trading", "&OJ", crate::books::fessi::BASIS), ("fessi_interval_trading", "&HE", crate::books::fessi::BASIS), ("nktrd_ftse_december", "&LFT", crate::books::nktrd::POLICY_BASIS)];
const CARDS_K4HS: &[(&str, &str, &str)] = &[("hsst_zb_0425_0820", "&ZB", HSST), ("hsst_sp_0425_0605", "&SP", HSST), ("hsst_si_0514_0625", "&SI", HSST), ("hsst_kc_0522_0808", "&KC", HSST), ("hsst_6b_0529_0610", "&6B", HSST), ("hsst_zb_0603_0617", "&ZB", HSST), ("hsst_cc_0603_h24", "&CC", HSST), ("hsst_zs_0606_h36", "&ZS", HSST), ("hsst_zw_0609_1105", "&ZW", HSST), ("hsst_sb_0616_h32", "&SB", HSST), ("hsst_le_0619_0206", "&LE", HSST), ("hsst_zc_0625_0731", "&ZC", HSST), ("hsst_6b_0627_t16", "&6B", HSST), ("hsst_hg_0512_0530", "&HG", HSST)];
const CARDS_PA2: &[(&str, &str, &str)] = &[("scsbqs_tuesday", "&ZB", SBQS), ("scsbqs_month_end", "&ZB", SBQS), ("scsbqs_april15", "&ZB", SBQS), ("scjmct_crude2", "&CL", JMCT), ("scjmsb_soy", "&ZS", JMSB), ("scasrb_breakout", "&ZB", ASRB)];
const ASRB: &str = "Alex Saitta, 'Range Breakout Trading in Treasury Bonds', Technical Analysis of Stocks & Commodities V.13:4 (1995) p.149-152 (Figure 4: one T-bond contract 1984-1994, closes, no costs; Morris's MetaStock transcription msws_gm9_range_breakout is held as NotTestable): run on the Norgate T-bond continuous contract only (R4 #293 (1))";
pub fn card_basis(def: &crate::connors::StrategyDef) -> Option<&'static str> { card(def.id).map(|c| c.2) }
/// Readiness: a futures card runs only on the continuous contract its source names (None = this is that contract, or not a futures card).
pub fn home(id: &str, t: &str) -> Option<String> {
    card(id)?;
    if is_dual(id) && of_ticker(t).is_none() { return None; } // R4 #367 (2): existing non-futures admissions are unchanged
    if id == "w59tw_bci" && t == crate::books::w59bci::IBM { return None; } // the book's fourth printed market (p.118)
    if id == "scsaitta_volma" && matches!(t, "NIFTY 50" | "NIFTYBANK") { return None; } // lane IN2 (R4 #340): the declared India index adaptation (futures volume as the volume proxy)
    let ms: Vec<&Market> = card_markets(id).into_iter().filter_map(|s| MARKETS.iter().find(|m| m.sym == s)).collect();
    let on = of_ticker(t).is_some_and(|m| ms.iter().any(|h| h.sym == m.sym));
    let names = |f: fn(&Market) -> String| ms.iter().map(|m| f(m)).collect::<Vec<_>>().join(", ");
    if let Some(h) = held(id, t) { return Some(format!("Not published on {t}: {h}; this card runs only on {} ({LABEL})", names(ticker))); }
    (!on).then(|| format!("Not published on {t}: the source trades {} futures; this card runs only on {} ({LABEL})", names(|m| m.name.to_string()), names(ticker)))
}

#[cfg(test)]
mod price_scale_tests {
    #[test]
    fn only_bond_and_note_results_beginning_before_march_2000() {
        let f = super::price_scale_note;
        assert!(f("US T-Bond (Norgate &ZB)", "2000-02-29").unwrap().contains("one sixth"));
        assert!(f("10-Year T-Note (Norgate &ZN)", "1983-01-03").unwrap().contains("one tenth"));
        assert!(f("US T-Bond (Norgate &ZB)", "2000-03-01").is_none() && f("10-Year T-Note (Norgate &ZN)", "2005-01-03").is_none());
        assert!(f("Corn (Norgate &ZC)", "1980-01-02").is_none() && f("SPY", "1993-02-01").is_none());
    }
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
    /// Release blocker 18 Dec 2026 (tpl301 listed &PL with no Market): every symbol of every CARDS_* table must have a MARKETS entry.
    #[test] fn every_card_symbol_has_a_market() { let miss: Vec<String> = super::cards().filter(|c| !super::MARKETS.iter().any(|m| m.sym == c.1)).map(|c| format!("{} -> {}", c.0, c.1)).collect(); assert!(miss.is_empty(), "no Market for: {miss:?}"); }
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
    fn goldfarb_sp_stops_at_the_open_change() {
        assert_eq!(window("ctcn_goldfarb", "E-mini S&P 500 (Norgate &SP)"), Some(("1982-04-21", "1995-07-31")));
        assert_eq!(window("ctcn_goldfarb", "US T-Bond (Norgate &ZB)"), None);
    }
    #[test]
    fn jk21_stops_at_the_sp_open_change() {
        assert!(crate::books::mhstp::window("jcurt_jk21_sp_dt").is_some_and(|w| w.0 == "1982-04-21" && w.1 == "1995-07-31"));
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

/// Q463 (K1, R4 #433, 30 Nov 2026): the Q460 cards the engine refused on the printed futures contract, admitted there (Q428 method: every existing admission is kept, DUAL). List authors/verify-1127/Q463-K1.tsv.
// P21 (user decision 1 Dec 2026): the Crabel upthrust units on &ZB (per-unit entry-contract pricing in books::units)
const CARDS_P21: &[(&str, &str, &str)] = &[
    ("tcdt_ut1", "&ZB", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout, upthrust system 1 (short on the close of Day 1, exit three days later; T-bond futures 1978-87, printed 8 trades, 87%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10) with each unit priced on the contract held at its entry (P21, user decision 1 Dec 2026): units on the entry-contract prices, marked at the back-adjusted close plus the entry-day offset; UNVERIFIED"),
    ("tcdt_ut2", "&ZB", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout, upthrust system 2 (short on the close of Day 1, exit three days later; T-bond futures 1978-87, printed 11 trades, 55%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10) with each unit priced on the contract held at its entry (P21, user decision 1 Dec 2026): units on the entry-contract prices, marked at the back-adjusted close plus the entry-day offset; UNVERIFIED"),
    ("tcdt_ut3", "&ZB", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout, upthrust system 3 (short on the close of Day 1, exit three days later; T-bond futures 1978-87, printed 17 trades, 59%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10) with each unit priced on the contract held at its entry (P21, user decision 1 Dec 2026): units on the entry-contract prices, marked at the back-adjusted close plus the entry-day offset; UNVERIFIED"),
    ("tcdt_ut4", "&ZB", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout, upthrust system 4 (short on the close of Day 1, exit three days later; T-bond futures 1978-87, printed 20 trades, 70%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10) with each unit priced on the contract held at its entry (P21, user decision 1 Dec 2026): units on the entry-contract prices, marked at the back-adjusted close plus the entry-day offset; UNVERIFIED"),
    ("tcdt_ut5", "&ZB", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout, upthrust system 5 (short on the close of Day 1, exit three days later; T-bond futures 1978-87, printed 14 trades, 36%); run on the Norgate US T-Bond continuous contract (&ZB, from 1978-03-10) with each unit priced on the contract held at its entry (P21, user decision 1 Dec 2026): units on the entry-contract prices, marked at the back-adjusted close plus the entry-day offset; UNVERIFIED"),
];
// Q9A2352 (K1, 2 Dec 2026): the Katz exit-study countertrend system on its printed contract
const CARDS_K1KZ: &[(&str, &str, &str)] = &[
    ("kzex_countertrend", "&SP", "Katz & McCormick, Testing Exit Strategies (Stocks & Commodities V16:3 pp.135-141): S&P 500 continuous contract 3 Jan 1983 - 30 Jul 1997, one contract, no slippage or commission, stops off: net $159,050, drawdown $62,425; run on the Norgate S&P 500 continuous contract ($500 per point to 1997-11-02)."),
];
pub const DUAL_K1KZ: &[&str] = &["kzex_countertrend"];
/// Lane K4 (REV-1217j/k): the Naked Trader festive trade runs on the FTSE 100 future (&LFT) and stays admitted on the index / ETF contexts (declared adaptation).
pub const DUAL_K4NK: &[&str] = &["nktrd_ftse_december"];
pub const DUAL_K4MA: &[&str] = &["jpma_two_range"];
/// R4 #849: keeps its index, ETF and stock admissions.
pub const DUAL_K4SV: &[&str] = &["svtvc_lsm7"];
pub const DUAL_P21: &[&str] = &["tcdt_ut1", "tcdt_ut2", "tcdt_ut3", "tcdt_ut4", "tcdt_ut5"];

const CARDS_Q463: &[(&str, &str, &str)] = &[
    ("pspec_gap_buy", "&SP", "Niederhoffer and Kenner, Practical Speculation (2003) p.287 (pdf 318): buy the lower open after a 2 percent fall, sell the next open; the book says 'the stock market', S&P futures are our choice; Norgate S&P 500 continuous contract, percent measured on the contract's own price."),
    ("ats_cvr1", "&SP", "Larry Connors, Connors on Advanced Trading Strategies (course), Ch.2 Connors VIX Reversal I: S&P 500 index futures (CME) 01/01/93-10/01/97: 72 trades (L50/S22), 65% winners, $1,130.56 per contract; trade-by-trade list in the appendix (pp.238-240); run on the Norgate S&P 500 continuous contract (&SP) with the book's own volatility index, the CBOE OEX volatility index VXO_OHLC, as the signal source on this context (R4 #441); closes only, so no pit-open limit; the card's existing contexts keep the server CBOE VIX"),
    ("lwlts_3up_tue_sell", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.98-99, S&P 1986-1998: 25 trades, 76% (19 winners), $21,487 total; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_mon_gap_6close", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.54, S&P futures 07/02/82-08/24/98: 285 trades, 52% win, avg $251.23; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_mon_gap_close", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.53, S&P futures 07/02/82-08/24/98: 389 trades, 53% win, avg $100.45; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_mon_gap_next_close", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.54, S&P futures 07/02/82-08/24/98: 397 trades, 55% win, avg $172.07; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_mon_gap_t500", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.52, S&P futures 07/02/82-08/24/98: 389 trades, 59% win, avg -$20.95; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_month_day1", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.148, S&P 09/18/87-08/31/98: 129 trades, 85% win, avg $569.28; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_oops_sell_ma9", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.119, S&P 09/15/87-08/28/98: 39 trades (text: 35), 89% win, avg $486.22; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_outside_down", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.96, S&P 07/02/82-08/27/98: 109 trades, 85% win, avg $477.64; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_outside_down_xthu", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.97, S&P 07/02/82-08/27/98: 90 trades, 86% win, avg $555.97; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_study_all", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.95, S&P 07/1982-02/1998: 2,064 trades, 52% win, avg $134; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_study_down1", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.95, S&P 07/1982-02/1998: 1,334 trades, 52% win, avg $212; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_study_down3", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.95, S&P 07/1982-02/1998: 248 trades, 58% win, avg $353; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_study_trend", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.96, S&P 07/1982-02/1998: 354 trades, 57% win, avg $421; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_study_trend_mon", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: p.96, S&P 07/1982-02/1998: 59% win, avg $672 (count not printed); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm19_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 145 trades, 57% win, avg $442; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm20_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 110 trades, 54% win, avg $505; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm21_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 75 trades, 64% win, avg $945; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm22_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 61 trades, 65% win, avg $694; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm6_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 166 trades, 58% win, avg $293; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm7_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 168 trades, 60% win, avg $322; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwlts_tdm8_sp", "&SP", "Larry Williams, Long-Term Secrets to Short-Term Trading: Table 6.6 p.89, S&P 1982-1998: 175 trades, 68% win, avg $293; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point (p.pt_usd, as printed in the report headers); entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwcot_every_day_bail", "&SP", "Larry Williams: p.120, S&P 1982-2004: 1,420 trades, $95,563 total; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point as printed; entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwnl_keyrev_buy", "&SP", "Larry Williams: 59 tr, 77%, avg $226 ($13,325); S&P 1982-1993 (Oct 1993 p.2-3); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point as printed; entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("lwnl_nov_td17_db7", "&SP", "Larry Williams: 13 tr, 76%, avg $2,492.31 ($32,400); S&P 09/15/82-10/29/96 (Nov 1996 p.3); run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the book's dollar amounts are converted at its own $250 per point as printed; entries and exits at the open, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("tcdt_idp3", "&SP", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout (1990): Crabel DTSTPP p.115, S&P fut 1982-87: 10 tr, win 80%, winners 5x losers; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the entry is the open and the exit the close of the same day, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("tcdt_idp4", "&SP", "Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout (1990): Crabel DTSTPP p.115, S&P fut 1982-87: 11 tr, win 91%, avg winner $860 / loser $820; run on the Norgate S&P 500 continuous contract (&SP, from 1982-04-21); the entry is the open and the exit the close of the same day, so only 1982-04-21..1995-07-31 is published (R4 #330); the existing index/ETF admissions are unchanged (R4 #433)."),
    ("tcdt_cc_pattern", "&ZB", "Crabel (printed T-bond futures study, 1978-87): Toby Crabel, Day Trading with Short Term Price Patterns and Opening Range Breakout (1990) Figure 1, p.372-374: trades 517 (row 1); win 52%; avg gross profit $12,791 (row 1); hold exit next day's close; period T-bond futures 1978-87; run on the Norgate T-bond continuous contract (&ZB, from 1978-03-10), the market the book tested; close-based signals and exits, so the whole book window 1978-1987 is published; the existing index/ETF admissions are unchanged (R4 #433)."),
];
pub const DUAL_Q463: &[&str] = &["pspec_gap_buy", "ats_cvr1", "lwlts_3up_tue_sell", "lwlts_mon_gap_6close", "lwlts_mon_gap_close", "lwlts_mon_gap_next_close", "lwlts_mon_gap_t500", "lwlts_month_day1", "lwlts_oops_sell_ma9", "lwlts_outside_down", "lwlts_outside_down_xthu", "lwlts_study_all", "lwlts_study_down1", "lwlts_study_down3", "lwlts_study_trend", "lwlts_study_trend_mon", "lwlts_tdm19_sp", "lwlts_tdm20_sp", "lwlts_tdm21_sp", "lwlts_tdm22_sp", "lwlts_tdm6_sp", "lwlts_tdm7_sp", "lwlts_tdm8_sp", "lwcot_every_day_bail", "lwnl_keyrev_buy", "lwnl_nov_td17_db7", "tcdt_idp3", "tcdt_idp4", "tcdt_cc_pattern"];
const CVR4_WIN: &str = "from August 1995 Norgate's &SP open is not the pit open (R4 #330; SPY moved by a median of about 0.2 to 0.4 percent overnight in 1996-2000, &SP by about 0.02 to 0.05) and this card fills at the open, so only the part of the book's 1993-mid 1998 test up to 1995-07-31 is published";
const WINDOW_Q463: &[(&str, &str, &str, &str, &str)] = &[("ptjmt_cvr4", "&SP", "1982-04-21", "1995-07-31", CVR4_WIN), ("ptjmt_cvr4_friday", "&SP", "1982-04-21", "1995-07-31", CVR4_WIN), ("pspec_gap_buy", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_3up_tue_sell", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_mon_gap_6close", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_mon_gap_close", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_mon_gap_next_close", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_mon_gap_t500", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_month_day1", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_oops_sell_ma9", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_outside_down", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_outside_down_xthu", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_study_all", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_study_down1", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_study_down3", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_study_trend", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_study_trend_mon", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm19_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm20_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm21_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm22_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm6_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm7_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwlts_tdm8_sp", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwcot_every_day_bail", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwnl_keyrev_buy", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwnl_nov_td17_db7", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("lwnl_proj_contra", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("tcdt_idp3", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY), ("tcdt_idp4", "&SP", "1982-04-21", "1995-07-31", V5_PIT_WHY)];

const TFOWT: &str = "Thomas Kinsey Schneider, Trading Futures: Only One Way to Win (2004), STARS spread pp.52-73 and p.70 (enter, wait until the win threshold is hit, re-enter the other way): 5 ZF : 3 ZN on the Norgate back-adjusted continuous 5-year (&ZF, traded) and 10-year (&ZN, second leg) T-note contracts (R4 #340). Norgate continuous futures, ends 2020-09-11; roll method not stated by the vendor.";
const CARDS_K4TS: &[(&str, &str, &str)] = &[("tfowt_stars", "&ZF", TFOWT)];

#[cfg(test)]
mod nthex_load_tests {
    #[test]
    fn nthex_context_starts_when_the_nav_is_daily() {
        let p = std::env::temp_dir().join(format!("nthex-{}.csv", std::process::id()));
        std::fs::write(&p, "Date,Value\n1984-12-31,1.0\n1985-01-02,2.0\n1985-01-03,0\n").unwrap();
        let mut data = std::collections::BTreeMap::new();
        super::load_nthex(&p, &mut data);
        std::fs::remove_file(&p).unwrap();
        let r = &data[super::NTHEX_TICKER];
        assert_eq!((r.len(), r[0].date.as_str(), r[0].close), (1, "1985-01-02", 2.0));
    }
}

#[cfg(test)]
mod evening_open_tests {
    #[test]
    fn note_only_for_listed_cards_on_es_and_nq() {
        assert!(super::evening_open_note("jmtwc_hammer", "E-mini S&P 500 (Norgate &ES)").is_some());
        assert!(super::evening_open_note("jmtwc_hammer", "SPY").is_none());
        assert!(super::evening_open_note("hcsc_green_cross", "E-mini S&P 500 (Norgate &ES)").is_none());
        let cat = crate::connors::catalogue();
        for id in super::EVENING_OPEN_IDS { assert!(cat.iter().any(|d| d.id == *id), "{id}"); }
    }
}
