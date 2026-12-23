//! Census 2 group "d" (2026-10-27): indicators from trading_indicator_census.html that the lab did not have.
//! Formulas: see each definition string. Listed-only entries carry "not available yet — needs …" (data the lab does not hold)
//! or "not available yet — formula not published (…)". Nothing here is computed: every item needs data the lab does not hold
//! or has no primary formula. Skipped (not indicators): Elliott Wave (a wave-counting method), Hogscraper (a c. 1780–1860
//! candle holder, census false positive; sv-census-work/research_candles.md §6), Pesavento Patterns (ratio labels drawn on
//! zigzag legs, a drawing on a look-ahead zigzag). Judas Candle and Rounding Bottom keep the earlier UNCONFIRMED decision
//! (research_candles.md §5, research_chart_patterns.md §21): listed, not built.
#![allow(dead_code)]
use super::bars::Bars;
use super::catalogue::{IndicatorDef, Needs, Output, ParamSpec, Params, Placement};

#[allow(clippy::too_many_arguments)]
const fn def(id: &'static str, name: &'static str, category: &'static str, params: &'static [ParamSpec], outputs: &'static [&'static str], placement: Placement,
             needs: Needs, definition: &'static str, first: &'static [usize], sparse: bool, f: fn(&Bars, &Params) -> Output) -> IndicatorDef {
    IndicatorDef { id, name, category, params, outputs, placement, needs, definition, first, sparse, compute: Some(f), note: "" }
}
/// Listed in the picker, not computed: the data it needs is not admitted (the app shows the note as "data not available").
const fn listed(id: &'static str, name: &'static str, category: &'static str, needs: Needs, definition: &'static str, note: &'static str) -> IndicatorDef {
    IndicatorDef { id, name, category, params: &[], outputs: &["value"], placement: Placement::Pane, needs, definition,
                   first: &[usize::MAX], sparse: false, compute: None, note }
}

const BRD: &str = "Breadth";
const OFC: &str = "Order flow";
const IOF: &str = "Intraday & order flow";
const DER: &str = "Derivatives market data";
const PF: &str = "Price functions";
const CHP: &str = "Chart patterns";
const CDL: &str = "Candlestick patterns";
const NO: Needs = Needs::NONE;
const BR: Needs = Needs { breadth: true, ..Needs::NONE };
const DV: Needs = Needs { derivatives: true, ..Needs::NONE };
const ID: Needs = Needs { intraday: true, ..Needs::NONE };
const OF: Needs = Needs { order_flow: true, ..Needs::NONE };
const OF_TIME: Needs = Needs { intraday: true, order_flow: true, ..Needs::NONE };
const BOOK: Needs = Needs { order_book: true, ..Needs::NONE };
const SEC: Needs = Needs { second_symbol: true, ..Needs::NONE };
const FUN: Needs = Needs { fundamentals: true, ..Needs::NONE };

const NHNL: &str = "not available yet — needs daily new 52-week high and new 52-week low counts (the lab's breadth holds only advances, declines and unchanged)";
const MEMBERS: &str = "not available yet — needs price data for every member stock of the index (the lab's breadth holds only advance/decline counts)";
const COT: &str = "not available yet — needs CFTC Commitments of Traders positions";
const TRADES: &str = "not available yet — needs the number of trades per bar";
const TAPE: &str = "not available yet — needs time-ordered intraday (tick) trade data";
const BOOK_NOTE: &str = "not available yet — needs order-book (bid/ask quote and depth-of-market) data";
const XO: &str = "not available yet — formula not published (Prashant Shah / Definedge, Trading the Markets the Point & Figure Way; the book is not on the research share and the public TradingView versions disagree)";

pub const DEFS: &[IndicatorDef] = &[
    // Breadth & sentiment
    listed("pring_inflation_deflation", "Pring's Inflation and Deflation Indexes", BRD, SEC, "Martin Pring's Inflation and Deflation Indexes: composites of inflation-sensitive (commodity) and deflation-sensitive (bond, utility) series", "not available yet — needs the commodity and bond component price series"),
    listed("odd_lot", "Odd-Lot Theory (Odd Lotter)", BRD, BR, "Odd-lot theory (Garfield Drew): odd-lot sales against odd-lot purchases as a contrary sentiment gauge", "not available yet — needs exchange odd-lot purchase and sale statistics"),
    listed("dp_rydex_ratio", "DecisionPoint Rydex Ratio", BRD, FUN, "DecisionPoint Rydex Ratio (StockCharts): Rydex bear and money-market fund assets against bull fund assets as a sentiment gauge", "not available yet — needs Rydex mutual fund asset totals"),
    // Derivatives sentiment
    listed("cot", "Commitment of Traders", DER, DV, "CFTC Commitments of Traders report: weekly futures positions of commercials, large speculators and small traders", COT),
    listed("cot_index", "COT Index", DER, DV, "COT Index (Larry Williams): 100·(net position − its lowest over a lookback)/(highest − lowest over the lookback) from CFTC Commitments of Traders positions", COT),
    listed("cboe_skew", "CBOE SKEW Index", DER, DV, "Cboe SKEW Index: 100 − 10·S, S the risk-neutral skewness of 30-day S&P 500 returns from out-of-the-money option prices", "not available yet — needs Cboe SKEW index (S&P 500 option) data"),
    // Intraday
    // Order flow
    listed("number_of_trades", "Number of Trades", OFC, OF, "Number of trades executed in the bar (exchange trade count)", TRADES),
    listed("average_trade_size", "Average Trade Size", OFC, OF, "Average trade size: bar volume / number of trades in the bar", TRADES),
    listed("speed_of_tape", "Speed of Tape", IOF, OF_TIME, "ATAS Speed of Tape: trades (or volume, delta, buys, sells) per second from the time-and-sales tape", TAPE),
    listed("tape_patterns", "Tape Patterns", IOF, OF_TIME, "ATAS Tape Patterns: chains of trades on the tape that match set criteria", TAPE),
    listed("sweeps", "Sweeps Indicator", IOF, OF_TIME, "Order-flow sweep: one aggressive order filled through several price levels in a burst of trades (not the swing-level liquidity_sweep)", TAPE),
    listed("momentum_tick_difference", "Momentum of Tick Difference", IOF, OF_TIME, "Momentum of the difference between uptick and downtick trades", "not available yet — needs uptick and downtick trade counts (tick data)"),
    listed("order_flow_rhythm", "Order Flow Rhythm", IOF, OF_TIME, "Order flow rhythm study (no primary text found)", "not available yet — needs time-ordered intraday (tick) trade data; no primary formula was found either"),
    listed("dom_power", "DOM Power", OFC, BOOK, "ATAS DOM Power: activity in the depth of market", BOOK_NOTE),
    listed("dom_strength", "DOM Strength", OFC, BOOK, "Depth-of-market strength: resting bid against resting ask size", BOOK_NOTE),
    listed("spread_volumes", "Spread Volumes", OFC, OF_TIME, "ATAS Spread Volumes (its own open source): buying and selling volume of every block of trades between two changes of the best bid or ask", "not available yet — needs every trade with the best bid and ask before it"),
    listed("strength_level", "Strength Level Indicator", OFC, NO, "Strength Level Indicator (no primary text found)", "not available yet — formula not published (no primary text found)"),
    // Timeless: Point & Figure (XO) indicators
    listed("xo_ama", "XO AMA", PF, NO, "Prashant Shah's XO adaptive moving average on Point & Figure columns", XO),
    // Patterns
    listed("cdl_falter_reverse", "Falter and Reverse", CDL, NO, "TradeStation Falter & Reverse Dn/Up (RadarScreen indicator, designed for intraday intervals): after a NumDays (3) price extension (MinConsolIndex 2.25), yesterday starts strong but retreats by the close and today pulls out of yesterday's range (FinalRangeFactor 0.75); the rules sit in undocumented functions RS_PriceExtension, RS_ReversalPatterns and RS_TrueExtremes", "not available yet — formula not published (TradeStation documents only the inputs and a qualitative setup; its RS_PriceExtension and RS_ReversalPatterns functions are not documented)"),
];
pub const SOURCES: &[(&str, &str, &str)] = &[
    ("pring_inflation_deflation", "Martin Pring: Inflation and Deflation Indexes", ""),
    ("odd_lot", "Garfield Drew: Odd-Lot Theory", ""),
    ("dp_rydex_ratio", "StockCharts DecisionPoint: Rydex Ratio", ""),
    ("cot", "CFTC: Commitments of Traders", ""),
    ("cot_index", "Larry Williams: COT Index", ""),
    ("cboe_skew", "Cboe: SKEW Index", ""),
    ("number_of_trades", "Number of Trades", ""),
    ("average_trade_size", "Average Trade Size", ""),
    ("speed_of_tape", "ATAS: Speed of Tape", ""),
    ("tape_patterns", "ATAS: Tape Patterns", ""),
    ("sweeps", "Sweeps Indicator", ""),
    ("momentum_tick_difference", "Momentum of Tick Difference", ""),
    ("order_flow_rhythm", "Order Flow Rhythm", ""),
    ("dom_power", "ATAS: DOM Power", ""),
    ("dom_strength", "DOM Strength", ""),
    ("spread_volumes", "ATAS: Spread Volumes", ""),
    ("strength_level", "Strength Level Indicator", ""),
    ("xo_ama", "Prashant Shah: XO AMA", ""),
    ("cdl_falter_reverse", "TradeStation: Falter & Reverse Dn / Up indicator", ""),
];

#[cfg(test)]
mod tests {
    use super::{DEFS, SOURCES};
    use crate::lab::catalogue::{get, run, Params};
    use crate::lab::testdata::walk;

    #[test] fn every_entry_is_listed_with_a_note_and_a_source() {
        assert_eq!(DEFS.len(), 19); // 2026-12-23: the XO studies and Judas Candle moved to x_comm_d.rs; rounding bottom and XO volatility moved to x_comm_c.rs (computed); 2026-12-23: X-O zone and chart semi cup moved to x_found.rs (computed); 2026-12-23: four intraday entries moved to x_intra.rs (computed); 2026-12-16: Pring's net new highs, diffusion and bottom fisher, the Hindenburg Omen and the Bullish Percent Index moved to breadth.rs (computed); 2026-11-27: absorption moved to x_orderflow (computed); 2026-12-16: six new-high/low and moving-average breadth indicators moved to breadth.rs (computed)
        for d in DEFS {
            assert!(d.compute.is_none(), "{}", d.id);
            assert!(d.note.starts_with("not available yet — needs ") || d.note.starts_with("not available yet — formula not published ("), "{}: {}", d.id, d.note);
            // a data note must come with a data flag; an unpublished formula with none
            assert_eq!(d.needs.any_data(), d.note.starts_with("not available yet — needs "), "{}", d.id);
            assert_eq!(SOURCES.iter().filter(|s| s.0 == d.id).count(), 1, "{}", d.id);
            assert_eq!(get(d.id).map(|g| g.id), Some(d.id));
        }
        assert_eq!(SOURCES.len(), DEFS.len());
    }
    #[test] fn running_a_listed_entry_returns_its_note() {
        let d = get("xo_ama").unwrap();
        assert_eq!(run(&d, &walk(30, 1, true), &Params::new()).unwrap_err().to_string(), d.note);
    }
}
