//! Explicit instrument routing. Admission is separate from source-performance certification.
use crate::{connors::StrategyDef, readiness::Issue,baskets::{NativeEvidence,Market}};

#[derive(Clone, Copy, Debug)]
pub struct Policy {
    pub requirement: &'static str,
    pub allowed_types: &'static [&'static str],
    pub preferred_basket: Option<&'static str>,
    pub execution_scope: &'static str,
    pub source_basis: &'static str,
    pub market_adaptation: bool,
    pub source_price_unit: Option<&'static str>,
    pub native_currency_constraint: Option<&'static str>,
}

fn requirement(kind: &'static str, allowed: &'static [&'static str], basis: &'static str) -> Policy {
    Policy {requirement:kind, allowed_types:allowed,
        preferred_basket:if kind=="individual_stock" {Some("nifty50")} else {None},
        execution_scope:if kind=="portfolio" {"portfolio"} else if kind=="source_review_required" {"source_review"} else {"single_symbol"},
        source_basis:basis, market_adaptation:false,source_price_unit:None,native_currency_constraint:None}
}
fn stock(basis: &'static str)->Policy {requirement("individual_stock", &["individual_stock"], basis)}
fn index(basis: &'static str)->Policy {requirement("index", &["index"], basis)}
fn etf(basis: &'static str)->Policy {requirement("etf", &["etf"], basis)}
fn future(basis: &'static str)->Policy {requirement("futures", &[], basis)}
fn portfolio(basis: &'static str)->Policy {requirement("portfolio", &[], basis)}
fn review()->Policy {requirement("source_review_required", &[], "Instrument population and executable rule requirements have not been independently reviewed for this specific source rule. Book titles, keywords, code availability and prior verification badges are not evidence of instrument compatibility.")}
fn member(id:&str,ids:&[&str])->bool {ids.contains(&id)}
/// Instrument admission declared by a book module as `pub const ADMISSION` (the common case: actual indices, ETFs and
/// stocks, US and India, as a declared application). build.rs collects every one into crate::books::ADMISSIONS; the
/// three chains (reviewed_cash_rule, base_policy, metadata_json) read that table. A strategy may match at most one entry
/// and no special block (test no_strategy_matches_two_admission_blocks). Special cases stay as code below.
pub struct Admission {
    /// Which strategies this review admits (book and reviewed ids).
    pub reviewed: fn(&StrategyDef)->bool,
    /// Shown as declared_application.
    pub label: &'static str,
    /// The policy source_basis: where the rules were read and how they were checked.
    pub basis: &'static str,
}
fn admission(def:&StrategyDef)->Option<&'static Admission> {crate::books::ADMISSIONS.iter().copied().find(|a|(a.reviewed)(def))}
/// User decision 2026-10-21: non-ranking Connors single-stock rules also run on
/// an actual index/ETF as a visibly declared application. Ranking/selection rules stay stock-only.
macro_rules! connors_any {($basis:literal)=>{{
    let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!($basis," ",CONNORS_INDEX_LABEL!()));
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;p
}}}
macro_rules! CCL08_INDEX_LABEL {()=>{"Book shows these day trades on US stocks; index/ETF runs are a declared application, not the author's test. The Liquidity Filter is computed on the instrument's own close x volume against the benchmark (SPX or NIFTY 50): on a cash index it is always met (no screening); on an ETF it is the fund's actual dollar volume and can screen days (IWM, MDY, SMH fall below 3-10 at times); indices without volume (NIFTY IT) are refused for LF rules. On NSE stocks the thresholds (3, 10) are the book's US numbers applied against NIFTY 50 rupee turnover (close x volume), so LF > 3 is about INR 1.7 crore/day (around USD 0.2M) versus roughly USD 20-60M on US stocks; the India filter screens far less than the US one [Not from the book]. HV100, RSI(2), 200-day and percent-move filters apply as printed."}}
macro_rules! BTP_INDEX_LABEL {()=>{"Book tested or illustrated on futures and US stocks; index/ETF runs are a declared application, not the author's test."}}
macro_rules! CWIN_INDEX_LABEL {()=>{"The book and course show Windows on US stocks, HOLDRs, indices, ETFs and futures; index/ETF runs are a declared application, not the author's test. The 100,000-share volume suggestion (Q&A p56) applies to stocks only."}}
macro_rules! WS5_INDEX_LABEL {()=>{"Seminar method for US stocks from a nightly scan; index/ETF runs are a declared application, not the author's test. Stock-only filters (price, volume, sub-sector, range, ATR) do not apply to an index."}}
macro_rules! STOCK_TICK_LABEL {()=>{"Actual stocks are admitted (the book shows this setup on US stocks). Adaptation: the book used 1/8-dollar ticks; stock runs offset entries/stops by the stock's real tick, 0.05 INR on NSE and 0.01 USD on US stocks. Vault stock prices are split/dividend-adjusted (not independently verified), so one tick is a larger fraction of early adjusted prices. One stock at a time; no stock population or book result is reproduced."}}
macro_rules! WS5_STOCK_LABEL {()=>{"Actual stocks are admitted without the filters that cannot be applied: #5 sub-sector vs its 200-day SMA is omitted for every stock (no SUBSECTOR series); on Indian stocks the USD #2 price >= $15, #6 90-day range > 6 points and #7 ATR(90) >= 1 point are omitted (no reviewed INR version) and only #3 share volume (100,000 shares/day; weekly 500,000 shares/week) is kept as printed; on US stocks #2, #3, #6 and #7 are kept in USD as printed, applied to split/dividend-adjusted prices. Results are therefore not the author's scan."}}
macro_rules! USD_PRICE_US_LABEL {()=>{"US stocks only: the book's USD price filter is applied as printed to the US stock's own USD prices (vault prices are split/dividend-adjusted, not independently verified, so early adjusted prices sit below the historical quotes). Indian stocks stay held: the USD 1-15 price band is the strategy itself."}}
macro_rules! AFACTOR_STOCK_LABEL {()=>{"US stocks: the book's USD price filter (previous close > 10) is applied as printed to the US stock's own USD prices (split/dividend-adjusted, not independently verified). Indian stocks: USD price filter omitted on INR stocks (no reviewed INR version); the share-volume filter (20-day average > 100,000 shares) is kept as printed. Not the author's US universe."}}
macro_rules! ALPHA_TREND_LABEL {()=>{"Book tested on nine US sector ETFs (XLB..XLY, not in the vault); other ETFs and index runs are a declared application, not the author's test."}}
macro_rules! CONNORS_INDEX_LABEL {()=>{"Book tested on US stocks; index/ETF runs are a declared application, not the author's test. Stock filters in the rule (minimum price, share volume, Liquidity Filter) are still calculated on the index's own price and volume and are always met there (the R3/R4 low-price $1-$15 band is never met), so they do not screen index runs."}}
pub const CONNORS_INDEX_IDS:&[&str]=&["f1a","f3a","f4a","f4c","f4d","rsi2_5d","tps_stocks","x555","h10","r3r4_base","r3r4_base_scale","r3r4_bigcap","r3r4_bigcap_scale","r3r4_bigcap_deck","r3r4_bigcap_deck_scale","r3r4_lowprice","r3r4_lowprice_scale","ats_dvmtm","ats_cvr_equities","ats_15min_adx_breakout_equities","afactor_baseline","afactor_spx_down"];

/// User decision 2026-10-22: these backtested single-instrument rules also run on actual indices, ETFs and
/// stocks (US and India) as a visibly declared application. Admission only: rules, parameters and calculations are unchanged.
pub const OPEN_ETF_RULES:&[(&str,&str)]=&[("hpetf","hpetf_3dhl_long"),("hpetf","hpetf_3dhl_long_aggr"),("hpetf","hpetf_mdd_long"),("hpetf","hpetf_mdd_long_aggr"),("hpetf","hpetf_mdu_short"),("hpetf","hpetf_mdu_short_aggr"),("hpetf","hpetf_pctb_long_aggr"),("hpetf","hpetf_pctb_short_aggr"),("hpetf","hpetf_r3_long"),("hpetf","hpetf_r3_long_aggr"),("hpetf","hpetf_rsi10_6_long"),("hpetf","hpetf_rsi90_94_short"),("hpetf","hpetf_rsi25_long_aggr"),("hpetf","hpetf_rsi75_short"),("hpetf","hpetf_tps_long"),("hpetf","hpetf_tps_short"),("stc9","tps_long"),("stc9","tps_short"),("alpha","alpha_spy_rsi4_mr"),("ststw","ststw_double7"),("ststw","ststw_overnight"),("ststw","ststw_cum_rsi_35"),("ststw","ststw_cum_rsi_50"),("hpetf","hpetf_3dhl_short"),("hpetf","hpetf_3dhl_short_aggr"),("hpetf","hpetf_r3_short"),("hpetf","hpetf_r3_short_aggr"),("hpetf","hpetf_rsi75_short_aggr"),("etfss","ss_long"),("etfss","ss_short"),("etfss","ss_both"),("ststw","ststw_intraday"),("hbqts","hbqts_cmo")];
pub const OPEN_STOCK_RULES:&[(&str,&str)]=&[("ehmd","ehmd_mama"),("elcim","elcim_impulse"),("hbqts","hbqts_bb_breakout"),("hbqts","hbqts_cgo"),("hbqts","hbqts_dom"),("hbqts","hbqts_dpo"),("hbqts","hbqts_entry_id1"),("hbqts","hbqts_fixed_interval"),("hbqts","hbqts_limit_entry"),("hbqts","hbqts_macd_daily"),("hbqts","hbqts_profit_target"),("hbqts","hbqts_stoch_rsi"),("kfsc","kfsc_bollinger"),("kfsc","kfsc_pct_band"),("kfsc","kfsc_hv_day"),("kfsc","kfsc_dsm"),("kfsc","kfsc_macd"),("kfsc","kfsc_two_ma"),("lkqts","lkqts_cb4020"),("lkqts","lkqts_ma1040"),("lkqts","lkqts_macd"),("lkqts","lkqts_macd_literal_alpha"),("lkqts","lkqts_mom80"),("lkqts","lkqts_rsi14"),("lkqts","lkqts_sob"),("lkqts","lkqts_tiar"),("lkqts","lkqts_volbo"),("sbma","sbma_x_10e20e"),("sbma","sbma_x_10e50e"),("sbma","sbma_x_10s200s"),("sbma","sbma_x_15e150e"),("sbma","sbma_x_15e30e"),("sbma","sbma_x_50s200s"),("sbma","sbma_x_5e50s"),("sbma","sbma_x_5s20s"),("sbma","sbma_sma50_long")];
macro_rules! OPEN_ETF_LABEL {()=>{"The book tested real ETFs (SPY, QQQ and others); here the same rules run on the selected index or stock instead of the ETF (US or India, e.g. NIFTY 50), a declared application (user decision 22 Oct 2026; R4 #340). UNVERIFIED on the selected instrument: any verified verdict on this card applies only to the book's ETF, not to an index or stock run. Rules and parameters are unchanged."}}
macro_rules! OPEN_STOCK_LABEL {()=>{"Book tests stocks; index and ETF runs (US and India) are a declared application (user decision 22 Oct 2026), not the author's test. Rules and parameters are unchanged."}}
/// connors-leftovers (22 Oct 2026): STC IX 1-2-3-4-5 is written for 2x/3x leveraged ETFs, which the vault does not hold.
macro_rules! OPEN_LEVERAGED_LABEL {()=>{"Book trades 2x/3x leveraged equity ETFs (STC IX Session 7); the vault holds none, so runs on unleveraged ETFs, indices and stocks (US and India) are a declared application (user decision 22 Oct 2026), not the author's test. Rules and parameters are unchanged; the 21-day share-volume filter is read on the selected instrument's own volume."}}
// ---------------------------------------------------------------- VIX India (user request 24 Oct 2026: "if you don't find US VIX you can use India VIX data and do backtest")
// Admission only: every live VIX rule runs on actual indices, ETFs and stocks, US (CBOE VIX) and India (India VIX in place of
// the CBOE VIX). Rules, parameters and calculations are unchanged; VIX levels printed for the US VIX stay as printed.
// Real data limits stay: rules that read the VIX open need a real India VIX open (1-minute India VIX, readiness::reads_vix_open).
pub const VIX_INDIA_RULES:&[(&str,&str)]=&[("stc9","vix200"),("stc9","vix2"),("stc9","vix4"),("stc9","vix7"),("stc9","vix8"),("stc9","vix53_short"),("stc9","vix101_short"),
    ("spmt","spmt_vix200"),("spmt","spmt_vix2"),("spmt","spmt_vix4"),("spmt","spmt_vix7"),("spmt","spmt_vix8"),("spmt","spmt_short_vix53"),("spmt","spmt_short_vix101"),
    ("ws5","ws5_momentum_windows_any"),("ws5","ws5_single_window"),("ws5","ws5_double_window"),("ws5","ws5_hanging_window"),("ws5","ws5_gap_window_eod"),("ws5","ws5_gap_window_intraday"),("ws5","ws5_outside_window"),("ws5","ws5_vix_iii_reversal"),
    ("ats","ats_cvr1"),("ats","ats_cvr2"),("ats","ats_cvr3"),("ats","ats_cvr_equities"),("otvt","otvt_cvr1_long"),("otvt","otvt_cvr1_short"),("rsi25","r25_rsi25_vix"),("rsi25","r25_rsi25_15_vix"),
    ("ptjmt","ptjmt_cvr1"),("ptjmt","ptjmt_cvr2"),("ptjmt","ptjmt_cvr3"),("ptjmt","ptjmt_cvr5"),("ststw","ststw_vix_stretch"),("ststw","ststw_vix_rsi"),
    ("vixr","vixr_cvr1"),("vixr","vixr_cvr2"),("vixr","vixr_cvr3"),("vixr","vixr_cvr5_1d"),("vixr","vixr_cvr5_3d"),("vixr","vixr_cvr6"),("vixr","vixr_cvr7"),("vixr","vixr_cvr8"),("vixr","vixr_cvr9"),("vixr","vixr_cvr10"),("vixr","vixr_cvr11"),("vixr","vixr_all")];
pub const VIX_INDIA_LABEL:&str="The book used another instrument (futures, a cash index or an ETF); runs on actual indices, ETFs and stocks, US and India, are a declared application (user decision 23 Oct 2026; VIX India 24 Oct 2026), not the author's test. US instruments read the CBOE VIX. Indian instruments (NIFTY 50, NIFTYBANK, Indian stocks): declared application: India VIX in place of the CBOE VIX. VIX levels and VIX-point thresholds printed for the US VIX are kept as printed; India VIX runs on a different scale, so on Indian instruments they mark different market conditions. Rules that read the VIX open use the real India VIX open from 1-minute data (the first minute after NSE's 09:15 opening print), available from 2015; NSE's daily India VIX open repeats the previous close and is never used.";
pub fn vix_india(def:&StrategyDef)->bool {VIX_INDIA_RULES.contains(&(def.book,def.id))}
/// vixr_all opens on India (lane N1, 17 Nov 2026, user order): the independent reference authors/verify-errors-1117/N1/ref/ref_vixr_all.py re-derives the
/// account wipe-out rule (equity, first close at or below 0, units cut there) and the unit geometry at 0 mismatches on NIFTY 50, NIFTYBANK and NIFTYMIDCAP100.
/// CVR 11 is open on India (IN1, R4 #347: 1e-9 tie tolerance on India contexts only). Kept as a hook: no rule is held on India now.
pub fn vix_india_held(def:&StrategyDef,ticker:&str,india:bool)->Option<Issue> { // vixr_all: referenced on the three Nifty indices only, not on Indian stocks
    (india && def.id=="vixr_all" && !ticker.starts_with("NIFTY")).then(||Issue{status:"not_testable",note:format!("The all-signals portfolio is opened on NIFTY 50, NIFTYBANK and NIFTYMIDCAP100 (account wipe-out rule re-derived by an independent reference). {ticker} is a stock: not referenced, so no result is published. It runs on US instruments with the CBOE VIX.")})
}
// ---------------------------------------------------------------- end VIX India
// ---------------------------------------------------------------- connors-final (26 Oct 2026)
/// US ETFs the engine serves from us_data.csv. connors-final adds the Alpha Formula ETFs (Rising Assets, Dynamic
/// Treasuries, ETF Avalanches universes; real Yahoo daily OHLCV staged in strategy-vault-data-staging/etf-alpha-20261026).
pub const US_ETFS:&[&str]=&["SPY","QQQ","IWM","MDY","SMH","DIA","EFA","EEM","VNQ","LQD","GLD","SHY","IEF","TLT","AGG","IEI","TLH",
    "EWA","EWC","EWD","EWG","EWH","EWI","EWJ","EWK","EWL","EWM","EWN","EWO","EWP","EWQ","EWS","EWU","EWW",
    "XLB","XLE","XLF","XLI","XLK","XLP","XLU","XLV","XLY","EZU","EWZ","EWT","EWY","EPP","FXI","EZA"];
/// The Dynamic Treasuries allocation rule is written for the three duration ETFs (IEI takes the remainder).
pub const ALPHA_DT_ETFS:&[&str]=&["IEF","TLH","TLT"];
/// VIX Gap Window: India only (NIFTY 50 with India VIX), on series built from real 1-minute India VIX and NIFTY 50 bars.
pub const CWIN_VIX_GAP_LABEL:&str="The course trades SPY / S&P E-minis on the CBOE VIX. This run is NIFTY 50 with India VIX in place of the CBOE VIX, a declared application (not the author's test). The intraday moment the VIX breaks yesterday's high or low comes from the vault's cleaned 1-minute India VIX and NIFTY 50 bars (from 2015-01-09); the entry is the NIFTY 50 price at the close of that minute and the same-day stop is decided on the later minutes. The exit is the official daily close. US runs stay held: the vault has no intraday CBOE VIX.";
/// STSTW Ch 6 / 8 / 13 stock tests: actual stocks (basket runs replay them across a universe); indices/ETFs declared.
pub const STSTW_STOCK_LABEL:&str="Short Term Trading Strategies That Work tested every US stock 1995-2007 (100-day average volume >= 250,000 shares, price > $5, delisted names included) and printed pooled statistics. Vault runs are single stocks, or a basket run over the Norgate US universes (today's S&P 500 / Russell members, plus past members where the basket says so; survivorship bias), one position at a time per stock: a declared application, not the author's test. Index and ETF runs are a declared application too. Rules with the $5 price filter run on US data only.";
pub const ALPHA_DT_LABEL:&str="The Alpha Formula applies this weekly allocation rule to IEF, TLH and TLT inside a four-ETF Treasury portfolio (IEI takes the rest). This is the single-ETF sleeve on the actual ETF: the unallocated part earns nothing here instead of IEI, and vault prices are split-adjusted, not dividend-adjusted (the book used total returns). It is not the book's portfolio result.";
/// Crash, Burn and Profit (PTJ Apr 1997, in ATS Ch 11 and Best Trading Patterns I): the $20 price filter is kept as
/// printed, so it runs on US data only (user rule 21 Oct 2026); the IBD RS 98-99 scan is the author's candidate source,
/// not one of the five rules: every US stock is scanned by the rules themselves (weekly ADX above 60).
pub const CBP_LABEL:&str="The article (PTJ April 1997) shorts single high-flying US stocks; its five rules (weekly ADX above 60, price above $20, the first lower weekly ADX, a 15% stop, half covered at 20% profit) are run as printed on US stocks, and on US indices and ETFs as a declared application. The author found candidates in an IBD Relative Strength 98-99 list; that list is not one of the rules and is not available, so every stock is scanned by the rules themselves. The trailing stop for the second half is not given in the article: [Not from the book] the highest high of the prior 20 days. The $20 filter is in US dollars, so Indian instruments are not run.";
pub fn cbp_us(def:&StrategyDef)->bool {matches!((def.book,def.id),("ats","ats_cbp")|("btp","btp_cbp_short"))}
pub fn connors_final_reviewed(def:&StrategyDef)->bool {
    cbp_us(def) ||
    (def.book==crate::books::cwin::BOOK && def.id=="cwin_vix_gap_window") || (def.book==crate::books::ststw::BOOK && crate::books::ststw::stock_study(def.id))
        || (def.book==crate::books::alpha::BOOK && def.id=="alpha_dyn_treasuries_sleeve")
}
fn connors_final_label(def:&StrategyDef)->Option<&'static str> {
    if !connors_final_reviewed(def) {return None;}
    Some(match def.book {_ if cbp_us(def)=>CBP_LABEL,"cwin"=>CWIN_VIX_GAP_LABEL,"alpha"=>ALPHA_DT_LABEL,_=>STSTW_STOCK_LABEL})
}
fn connors_final_policy(def:&StrategyDef)->Option<Policy> {
    if !connors_final_reviewed(def) {return None;}
    let mut p=match def.book {
        "cwin"=>requirement("declared_index_timing", &["index"], CWIN_VIX_GAP_LABEL),
        _ if cbp_us(def)=>requirement("index_etf_or_stock", &["index","etf","individual_stock"], CBP_LABEL),
        "alpha"=>requirement("etf", &["etf"], ALPHA_DT_LABEL),
        _=>requirement("index_etf_or_stock", &["index","etf","individual_stock"], STSTW_STOCK_LABEL),
    };
    if def.book==crate::books::ststw::BOOK {p.preferred_basket=Some("us_sp500");}
    p.market_adaptation=true;Some(p)
}
/// us: whether the selected instrument is a US one (None = decide from the ticker).
fn connors_final_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool,us:Option<bool>)->Option<Issue> {
    if def.book==crate::books::ha6mk::BOOK {
        let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
        return (!us).then(||Issue{status:"needs_data",note:format!("The Sixth Market's Wedge Buy and Wedge Sell set their entry and stop an eighth of a point beyond the last day and their target at 3 points (pp.168-172). Dollar amounts mean what the book meant only on US prices, so the rule runs on US stocks, indices and ETFs only (user rule: $-amount rules run on US data only); {ticker} is not a US instrument.")});
    }
    if def.book==crate::books::tagaps::BOOK {
        let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
        return (!us).then(||Issue{status:"needs_data",note:format!("Technical Analysis of Gaps keeps only gaps on days with at least $5,000,000 of dollar volume on the gap day and the two days before, and 100,000 shares a day (pp.45-46). Dollar amounts mean what the book meant only on US prices, so the rule runs on US stocks, indices and ETFs only (user rule: $-amount rules run on US data with the literal amount); {ticker} is not a US instrument, so no result is published and the floors are not converted to rupees.")});
    }
    if def.book==crate::books::stwiz::BOOK {
        let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
        return (!us).then(||Issue{status:"needs_data",note:format!("Tony Oz's swing scans keep stocks above $5 (shorts above $8) with a net change of 5/8, a 7/8 stop and a stop at even after 5/8 (Stock Trading Wizard pp.23, 127, 137-138). Dollar amounts mean what the book meant only on US prices, so the rule runs on US stocks, indices and ETFs only (user rule: $-amount rules run on US data only); {ticker} is not a US instrument.")});
    }
    if !connors_final_reviewed(def) {return None;}
    if cbp_us(def) {
        let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
        return (!us).then(||Issue{status:"needs_data",note:format!("Crash, Burn and Profit keeps only stocks priced above $20. A dollar price filter means what the article meant only on US prices, so it runs on US stocks, indices and ETFs only (user rule: $-amount rules run on US data with the literal amount). {ticker} is not a US instrument; no result is published.")});
    }
    if def.book==crate::books::ststw::BOOK {
        let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
        return (crate::books::ststw::usd_filter(def.id) && !us).then(||Issue{status:"needs_data",note:format!("This test keeps only stocks priced above $5 (p.43). A dollar price filter means what the book meant only on US prices, so it runs on US stocks, indices and ETFs only (user rule: $-amount rules run on US data with the literal amount). {ticker} is not a US instrument; no result is published.")});
    }
    if def.book==crate::books::alpha::BOOK {
        return (native_stock || !ALPHA_DT_ETFS.contains(&ticker)).then(||Issue{status:"needs_data",note:format!("The Dynamic Treasuries rule (Alpha Formula Ch 7) allocates to the Treasury ETFs IEF, TLH and TLT. {ticker} is not one of them; an equity index, equity ETF or stock would change the asset class, so no result is published.")});
    }
    if ticker=="NIFTY 50" && !native_stock {return None;}
    Some(Issue{status:"needs_data",note:format!("The VIX Gap Window needs the moment during the day when the VIX breaks yesterday's high or low, together with the traded market's price at that minute. The vault has that only for NIFTY 50 with India VIX (1-minute bars of both). {ticker} has no matching intraday volatility-index data (there is no intraday CBOE VIX), so no result is published.")})
}
// ---------------------------------------------------------------- NYSE breadth (user request 26 Oct 2026, connors-final)
// The NYSE-breadth versions of the Connors TRIN / advance-decline rules read the vault's real NYSE breadth (extra_data/us,
// to 2020-02-10) with the book's NYSE thresholds. Admission only: they run on every US index, ETF and stock as a
// declared application; the NSE-breadth twins now run (R4 #340) and the NYSE versions refuse Indian instruments.
pub const NYSE_BREADTH_RULES:&[(&str,&str)]=&[("ats","ats_trin_thrust"),("ats","ats_padi"),("hfm","hfm_chadtp"),
    ("ptjmt","ptjmt_trin_reversals"),("ptjmt","ptjmt_trin_reversals_20"),("ptjmt","ptjmt_trin_thrusts"),("ptjmt","ptjmt_padi"),
    ("spmt","spmt_trin_1"),("spmt","spmt_trin_2"),("spmt","spmt_trin_3"),("spmt","spmt_trin_4"),("spmt","spmt_trin_5"),("spmt","spmt_nyse_adv"),
    ("ss","ss_ad_market_buster"),("ss","ss_arms_index_5ma"),("cmtl1","cmtl1_ad_3day"),("cmtl1","cmtl1_gartley_60"),("jcmtt","jcmtt_trin")];
pub const NYSE_BREADTH_LABEL:&str="The book traded S&P 500 futures on NYSE breadth (NYSE TRIN / NYSE advances and declines). The signal is read from the real NYSE breadth series with the book's NYSE thresholds; runs on US indices, ETFs and stocks other than the book's market are a declared application (user request 26 Oct 2026), not the author's test. NYSE breadth in the vault ends on 2020-02-10 and is missing on a few days (for example 1999-11-26, 2002-06-20, 2019-08-20); a run uses the longest stretch with no missing day. Indian instruments are not run on this NYSE series (it measures another market and has a different calendar); the NSE-breadth twin card runs them on the real NSE breadth (R4 #340).";
pub const SPMT_BREADTH_LABEL:&str="The course signals on SPY with the NYSE TRIN / NYSE advancers. On US instruments the signal is read from the real NYSE breadth series (to 2020-02-10, missing on a few days; a run uses the longest stretch with no missing day), a declared application beyond the author's market. On Indian instruments (NIFTY 50, NIFTYBANK, NIFTYMIDCAP100) the vault has no NYSE breadth on the Indian calendar, so R4 #340 reads the real NSE breadth it holds (extra_data/india TRIN / ADV) with the course's NYSE thresholds unchanged. NSE breadth behaves differently (TRIN median 0.70 vs NYSE 0.93; it fires 2-3x more often): a declared adaptation, not the author's test, UNVERIFIED.";
pub fn nyse_breadth(def:&StrategyDef)->bool {NYSE_BREADTH_RULES.contains(&(def.book,def.id))}
/// R1 audit (19 Nov 2026): the NSE-breadth twins of the NYSE-breadth cards above. The NYSE original runs on every US index, ETF and
/// stock; the twin had been limited to the three Nifty indices. Admission only: the twin now also runs on every Indian index and
/// actual Indian stock (the held NSE breadth is market-wide, attached to every Indian context like the NYSE series on US ones).
/// Rules, parameters, thresholds and calculations are unchanged; US instruments stay refused (no NYSE series on an NSE rule).
pub const NSE_BREADTH_TWINS:&[(&str,&str)]=&[("ats","ats_trin_thrust_nse"),("ats","ats_padi_nse"),("hfm","hfm_chadtp_nse"),
    ("ptjmt","ptjmt_trin_reversals_nse"),("ptjmt","ptjmt_trin_reversals_20_nse"),("ptjmt","ptjmt_trin_thrusts_nse"),("ptjmt","ptjmt_padi_nse"),
    ("ss","ss_ad_market_buster_nse"),("ss","ss_arms_index_5ma_nse")];
pub const NSE_TWIN_LABEL:&str="Also admitted on every Indian index and on actual Indian stocks (user rule 22 Oct 2026; R1 audit 19 Nov 2026): the stock is traded on the market-wide NSE breadth signal, as the NYSE version is on US stocks. Rules, parameters and thresholds are unchanged; US instruments are not run. The ATS/PTJ/Street Smarts/HFM label above still applies: a declared adaptation, UNVERIFIED on the selected instrument.";
pub fn nse_breadth_twin(def:&StrategyDef)->bool {NSE_BREADTH_TWINS.contains(&(def.book,def.id))}
// ---------------------------------------------------------------- end NYSE breadth
pub fn open_instrument_label(def:&StrategyDef)->Option<&'static str> {
    let key=(def.book,def.id);
    if def.book=="spmt" && nyse_breadth(def) {return Some(SPMT_BREADTH_LABEL);} // R4 #340: on India the card reads the held NSE breadth
    if nyse_breadth(def) {return Some(NYSE_BREADTH_LABEL);} // NYSE breadth block
    if nse_breadth_twin(def) {return Some(NSE_TWIN_LABEL);} // R1 audit: NSE twins on Indian stocks
    if vix_india(def) {return Some(VIX_INDIA_LABEL);} // VIX India block
    if key==("stc9","s12345") {return Some(OPEN_LEVERAGED_LABEL!());}
    if OPEN_ALL_RULES.contains(&key) {return Some(OPEN_ALL_LABEL);} // open-all block
    if OPEN_ETF_RULES.contains(&key) {Some(OPEN_ETF_LABEL!())} else if OPEN_STOCK_RULES.contains(&key) {Some(OPEN_STOCK_LABEL!())} else {None}
}
// ---------------------------------------------------------------- open-all (user request 23 Oct 2026: "remove the 'Available on X' thing so I can backtest all")
// Admission only: backtested variants that were refused on some instrument types only because the review named fewer
// instruments now run on actual indices, ETFs and stocks, US and India. Rules, parameters and calculations are unchanged.
// Real data limits stay: rules that read the VIX open or a fixed US-VIX level stay off Indian instruments.
// Not listed (held for a user decision): STC IX dmi_1-5, pctb_2, price, r3 and S&P Market Timing pctb_2 / price: the
// independent ledgers differ by one trade on an exact tie (floating-point rounding in the engine), authors/open-all/REPORT.md.
// Also not listed: QTS DEMA 16/8 (hbqts_dema16_8) - its canonical unit-exposure report (frontend) is built for SPX / NIFTY 50 only.
pub const OPEN_ALL_RULES:&[(&str,&str)]=&[("alpha","alpha_etf_avalanches_single"),("alpha","alpha_trend_6m"),("ats","ats_hv_thrust"),("bllstr","bllstr_fma_1_50_0"),("bllstr","bllstr_vma_1_50_0"),("btp","btp_triple_day_pullback_adx25"),("btp","btp_triple_day_pullback_adx30"),("btp","btp_turtle_thrust"),("ccl08","ccl08_tps_long"),("ccl08","ccl08_tps_research"),("ccl08","ccl08_tps_short"),("kftsm","kftsm_hirsch"),("kftsm","kftsm_month_end"),("lwrsr","lwrsr_apr_oct"),("lwrsr","lwrsr_oct_apr"),("mmft","mmft_nasdaq79"),("otvt","otvt_cvr1_long"),("otvt","otvt_cvr1_short"),("ptjmt","ptjmt_cvr1"),("ptjmt","ptjmt_cvr2"),("ptjmt","ptjmt_cvr3"),("ptjmt","ptjmt_cvr5"),("radge","radge_oc_long"),("rsi25","r25_rsi25_15"),("rsi25","r25_rsi25_15_vix"),("rsi25","r25_rsi25_basic_no_filter"),("rsi25","r25_rsi25_official_sma200"),("rsi25","r25_rsi25_vix"),("spmt","spmt_dmi_1"),("spmt","spmt_dmi_2"),("spmt","spmt_dmi_3"),("spmt","spmt_dmi_4"),("spmt","spmt_dmi_5"),("spmt","spmt_eom_cc"),("spmt","spmt_eom_und"),("spmt","spmt_eom_co"),("spmt","spmt_eom_rsi"),("spmt","spmt_pctb_1"),("spmt","spmt_rsi_div2"),("spmt","spmt_rsi_div8"),("spmt","spmt_rsi2_4"),("spmt","spmt_rsi4_25"),("spmt","spmt_rsi_1"),("spmt","spmt_rsi_2"),("spmt","spmt_rsi_3"),("spmt","spmt_short_strong"),("spmt","spmt_short_4up"),("spmt","spmt_short_vix101"),("spmt","spmt_short_vix53"),("spmt","spmt_vix2"),("spmt","spmt_vix200"),("spmt","spmt_vix4"),("spmt","spmt_vix7"),("spmt","spmt_vix8"),("ss","ss_adx_gapper"),("ss","ss_study_fresh_adx_buy"),("ss","ss_study_fresh_adx_sell"),("ss","ss_study_channel_2period_sar"),("ss","ss_study_fresh_roc_buy"),("ss","ss_study_fresh_roc_sell"),("ss","ss_study_gap_failure_buy"),("ss","ss_study_gap_failure_sell"),("ss","ss_study_oops_adx_gapper_buy"),("ss","ss_study_oops_adx_gapper_sell"),("ss","ss_study_oops_buy"),("ss","ss_study_oops_sell"),("ss","ss_study_close_lower_10"),("ss","ss_study_close_lower_20"),("ss","ss_study_close_upper_80"),("ss","ss_study_close_upper_90"),("ss","ss_study_wr7_high_close"),("ss","ss_study_wr7_low_close"),("ss","ss_study_rocrsi_buy"),("ss","ss_study_rocrsi_sell"),("ss","ss_whiplash"),("stc9","eom_cc"),("stc9","eom_co"),("stc9","eom_rsi"),("stc9","short_4up"),("stc9","short_strong"),("stc9","vix101_short"),("stc9","vix53_short"),("stc9","pctb_1"),("stc9","rsi_1"),("stc9","rsi_2"),("stc9","rsi2_4"),("stc9","rsi_3"),("stc9","rsi4_25"),("stc9","rsi_div2"),("stc9","rsi_div8"),("stc9","trin2_11"),("stc9","trin3_10"),("stc9","trin3_11"),("stc9","trin4"),("stc9","trin4_12"),("stc9","vix2"),("stc9","vix200"),("stc9","vix4"),("stc9","vix7"),("stc9","vix8"),("ststw","ststw_rsi2_under5"),("ststw","ststw_10d_high_buy"),("ststw","ststw_10d_high_short"),("ststw","ststw_10d_low_buy"),("ststw","ststw_sp_short"),("ststw","ststw_vix_rsi"),("ststw","ststw_vix_stretch"),("vixr","vixr_cvr10"),("vixr","vixr_cvr1"),("vixr","vixr_cvr2"),("vixr","vixr_cvr3"),("vixr","vixr_cvr5_1d"),("vixr","vixr_cvr5_3d"),("vixr","vixr_cvr6"),("vixr","vixr_cvr7"),("vixr","vixr_cvr9"),("ws5","ws5_non_vix_market_timing"),("ws5","ws5_vix_iii_reversal")];
pub const OPEN_ALL_LABEL:&str="The book used another instrument (futures, a cash index or an ETF); runs on actual indices, ETFs and stocks, US and India, are a declared application (user decision 23 Oct 2026), not the author's test. Rules and parameters are unchanged. Rules that read the VIX use the CBOE VIX on US instruments and India VIX on Indian ones.";
pub fn open_all(def:&StrategyDef)->bool {OPEN_ALL_RULES.contains(&(def.book,def.id)) || nyse_breadth(def) || nse_breadth_twin(def)}
/// Book-specific symbol lists still decide what the VIX allows: the selected instrument is checked as its market's
/// reviewed index (US -> SPX, India -> NIFTY 50). us: None = decide from the ticker (NIFTY... = India).
fn open_all_symbol_issue(def:&StrategyDef,ticker:&str,us:Option<bool>)->Option<Issue> {
    use crate::books::{vixr,spmt,ptjmt,ss,ws5,ststw,ats,hfm,otvt};
    if vix_india(def) {return None;} // VIX India block: India VIX on Indian instruments, CBOE VIX on US ones
    if nse_breadth_twin(def) { // R1 audit: the NSE twin reads the Indian market series; US instruments stay refused. An unknown ticker (an Indian stock reaches here as None) is not treated as US.
        let us_known=us.unwrap_or_else(||crate::preloaded_market(ticker)==Some(Market::UnitedStates));
        if us_known {return Some(Issue{status:"needs_data",note:format!("This version reads NSE breadth (NSE TRIN / NSE advances-declines), an Indian market series; it runs on Indian indices and stocks and is not run on US instruments ({ticker}). The NYSE-breadth version runs on US indices, ETFs and stocks.")});}
    }
    let us=if nse_breadth_twin(def) {false} else {us.unwrap_or(!ticker.starts_with("NIFTY"))}; // an NSE twin that passed the US refusal above is an Indian run
    if nyse_breadth(def) && !(def.book=="spmt" && !us) { // NYSE breadth block; R4 #340: spmt reads the held NSE breadth on India
        let twin=NSE_BREADTH_TWINS.iter().any(|&(b,i)|b==def.book&&i==format!("{}_nse",def.id)); // the published NSE twin (R1 audit, R4 #340)
        return (!us).then(||Issue{status:"needs_data",note:if twin {format!("This version reads NYSE breadth (NYSE TRIN / NYSE advances-declines), a US market series; it runs on US indices, ETFs and stocks and is not run on Indian instruments ({ticker}). The NSE-breadth twin card {id}_nse runs the same rule on the real NSE breadth held in the vault and is published (R4 #340, labelled declared adaptation, UNVERIFIED; the book's NYSE thresholds are not recalibrated for India, see its firing note).",id=def.id)} else {format!("This version reads NYSE breadth (NYSE TRIN / NYSE advances-declines), a US market series; it runs on US indices, ETFs and stocks and is not run on Indian instruments ({ticker}). The NSE-breadth version is held: it uses the book's NYSE TRIN/advance-decline thresholds; NSE breadth behaves differently (e.g. TRIN median 0.70 vs NYSE 0.93; fires 2-3x more often), so the thresholds are not calibrated for India. Not published until recalibrated and reviewed.")}});
    }
    let t=if us {"SPX"} else {"NIFTY 50"};
    let ok=match def.book {
        "vixr"=>vixr::admitted_symbol(def.id,t), "spmt"=>spmt::admitted_symbol(def.id,t), "ptjmt"=>ptjmt::admitted_symbol(def.id,t),
        "ss"=>ss::admitted_symbol(def.id,t) || !ss::reviewed_daily(def.id), "ws5"=>ws5::admitted_symbol(def.id,t), "ststw"=>ststw::admitted_symbol(def.id,t) || !ststw::reviewed_daily(def.id),
        "ats"=>ats::admitted_symbol(def.id,t), "hfm"=>hfm::admitted_symbol(def.id,t), "otvt"=>otvt::admitted_symbol(def.id,t),
        _=>true,
    };
    (!ok).then(||Issue{status:"needs_data",note:format!("This rule reads the VIX open or uses VIX levels set for the US (CBOE) VIX. In the vault, India VIX opens repeat the previous close and its levels are not the CBOE VIX, so the rule is not run on Indian instruments ({ticker}). It runs on US indices, ETFs and stocks. No result is published here.")})
}
// ---------------------------------------------------------------- end open-all

pub fn reviewed_kestner_stock(def:&StrategyDef)->bool {
    def.book==crate::books::lkqts::BOOK && crate::books::lkqts::stock_research_profile(def.id)
}

// ---------------------------------------------------------------- Bernstein g1 (jb624, jbcaf, jbssf) 2026-10-22
// Admission only for the listed ids (authors/bernstein/g1-admission/SOURCE-CONTRACT.md); kept in one block to merge.
macro_rules! JB624_LABEL {()=>{"6-2-4 Winning Strategies shows these methods on futures (the MAC, 3HL and Stochastic POP also on stocks); index, ETF and stock runs (US and India) are a declared application, not the author's test."}}
macro_rules! JBCAF_LABEL {()=>{"Cyclic Analysis in Futures Trading shows these timing rules on futures charts; index, ETF and stock runs (US and India) are a declared application, not the author's test."}}
macro_rules! JBSSF_LABEL {()=>{"How to Trade the New Single Stock Futures trades single stock futures (S&P futures for the seasonal); actual stocks, indices and ETFs (US and India) are a declared application, not the author's test."}}
macro_rules! JB624_FRIMON_LABEL {()=>{"The Friday-Monday system was tested on S&P 500 futures with S&P-point offsets and stops (p.130); it runs on the SPX cash index only (real opens from 2014) as a declared application. The points are not rescaled to other instruments."}}
pub fn bernstein_g1_reviewed(def:&StrategyDef)->bool {
    use crate::books::{jb624,jbcaf,jbssf};
    (def.book==jb624::BOOK && jb624::reviewed(def.id)) || (def.book==jbcaf::BOOK && jbcaf::reviewed(def.id)) || (def.book==jbssf::BOOK && jbssf::reviewed(def.id))
}
fn bernstein_g1_label(def:&StrategyDef)->Option<&'static str> {
    if !bernstein_g1_reviewed(def) {return None;}
    Some(match def.book {_ if def.id=="jb624_fri_mon"=>JB624_FRIMON_LABEL!(), _ if def.id=="jbssf_mac_3c"=>"Profit in the Futures Markets shows this rule on futures charts (coffee, silver, Swiss franc); index, ETF and stock runs (US and India) are a declared application, not the author's test.", "jb624"=>JB624_LABEL!(), "jbcaf"=>JBCAF_LABEL!(), _=>JBSSF_LABEL!()})
}
fn bernstein_g1_policy(def:&StrategyDef)->Option<Policy> {
    if !bernstein_g1_reviewed(def) {return None;}
    let mut p=if def.id=="jb624_fri_mon" {
        requirement("declared_index_timing", &["index"], concat!("Bernstein, 6-2-4 Winning Strategies and Systems (2006), Trading System I pp.126-131, reviewed in authors/bernstein/g1-admission/SOURCE-CONTRACT.md with independent chronological SPX ledgers. ",JB624_FRIMON_LABEL!()," The entry-day stop uses a declared open-near-far-close bar path. No futures dollars or the book's 198-trade result are claimed."))
    } else {
        requirement("index_etf_or_stock", &["index","etf","individual_stock"], match def.book {
            "jb624"=>concat!("Bernstein, 6-2-4 Winning Strategies and Systems (2006), MAC, 5-bar MAC, MAC with AD/MA, MAC swing, Three High Low MAC, Stochastic POP and 2-Day Breakaway Gap (pp.32-50, 76, 79-81), reviewed in authors/bernstein/g1-admission/SOURCE-CONTRACT.md with independent chronological ledgers. ",JB624_LABEL!()," Order types the book leaves open (close fills, yesterday's MA levels as limits, the 2-day gap's half at the target and 75%-of-best-profit trail) are declared readings. Rules that read the open start where SPX/NDX/DJI opens are real; NIFTY opens before 2011 are close to the prior close and are disclosed. Cash-index shorts are hypothetical exposure. No futures dollars or book performance are claimed."),
            "jbcaf"=>concat!("Bernstein, Cyclic Analysis in Futures Trading (1988), stochastic 25/75 guidelines (Fig 7.1 p.177, p.182-183) and the 10-high/8-low MA channel (Fig 9.8 p.213), reviewed in authors/bernstein/g1-admission/SOURCE-CONTRACT.md with independent chronological ledgers. ",JBCAF_LABEL!()," Close fills and stop-and-reverse are declared readings; the cycle time windows the author prefers are judgement and are not used. Cash-index shorts are hypothetical exposure. No results are printed in the book."),
            _=>concat!("Bernstein, How to Trade the New Single Stock Futures (2002), trend line reaction (p.85), three-MA 4/9/18 (p.90-92), gap trade (p.132), MOM/MA 28 (p.136, Fig 11.16) and the S&P Jan 12-18 seasonal (Fig 12.1 p.142-143), reviewed in authors/bernstein/g1-admission/SOURCE-CONTRACT.md with independent chronological ledgers. ",JBSSF_LABEL!()," The gap-down line's 'sell short' is read as a buy (p.128); no stop level is given for the gap trade or the MOM/MA timing method, so none is applied. The gap test reads the open (SPX/NDX/DJI from their real-open dates). The earlier same-day withhold does not apply to the gap trade: the open must be beyond yesterday's extreme before price can trade back to it, and the exit is the close, so daily bars fix the order. The Jan 12-18 seasonal matches the book's 19 entry and exit dates on SPX (win rate differs: cash index vs futures). Cash-index shorts are hypothetical exposure. No futures dollars or book performance are claimed."),
        })
    };
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
fn bernstein_g1_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    if def.book!=crate::books::jb624::BOOK || def.id!="jb624_fri_mon" || (!native_stock && ticker=="SPX") {return None;}
    Some(Issue{status:"needs_data",note:format!("The Friday-Monday system's offsets and stops are S&P 500 futures points (5.40 / 0.10 entry offsets, 20 / 10.2 point stops, p.130). This review admits the SPX cash index only; {ticker} would need rescaled amounts the book does not give. No result is published.")})
}
// ---------------------------------------------------------------- end Bernstein g1
/// Exact source-rule IDs reviewed against selected real-price ledgers.
/// Each batch retains its instrument and readiness limits; original studies are not reproduced.
// ---- intraday phase 1 block (claude/intraday-p1, 2026-10-24): rules admitted on real 1-minute bars
/// Day-trade rules whose same-day order is resolved minute by minute (src/intraday.rs). Admitted on the instruments
/// that have cleaned 1-minute bars: SPY (2000-2025), SPX (2008-2026), NIFTY 50 (2008-2026), NIFTYBANK (2010-2026).
/// No stock or other ETF has minute data, so those stay held. Evidence: data-survey/PHASE1-REPORT.md.
pub const INTRADAY_P1:&[&str]=&["ss_momentum_pinball","ss_taylor_days","ss_turtle_soup_intraday","ss_anti_intraday","ss_holy_grail_intraday","alxtt_bollinger_15m","alxtt_pivot_fade","alxtt_day_gap","alxtt_ma_60","ss_80_20","ats_15min_adx_breakout","ptjdt_adx15_breakout"];
pub const INTRADAY_P1_TICKERS:&[&str]=&["SPY","SPX","NIFTY 50","NIFTYBANK"];
pub fn intraday_p1_id(id:&str)->bool {INTRADAY_P1.contains(&id) || intraday_w1_id(id) || crate::intraday_w2b::id(id) || crate::intraday_w3::id(id) || crate::intraday_ep::id(id)} // + intraday wave 2b, wave 3, EP (K39)
pub fn intraday_p1(def:&StrategyDef)->bool {intraday_p1_id(def.id) && !crate::intraday_w3::held(def.id) && (matches!(def.book,"kltmv"|"ss"|"alxtt"|"ats"|"ptjdt"|"btp"|"hfm"|"tdnmtt"|"baboops"|"tcdt"|"lwdg2"|"lwlts"|"jb30d") || crate::intraday_w2b::book(def.book) || crate::intraday_w3::book(def.book) || crate::intraday_ep::book(def.book) || crate::intraday_ep::m1(def.id))} // + intraday wave 2b, wave 3, EP (K39)
// ---- intraday wave 1 (claude/intraday-w1, 2026-10-24): same block, more day-trade rules on the minute path
/// No fixed amount: run on all four minute tickers (declared application).
pub const INTRADAY_W1:&[&str]=&["ats_10pct_oops","ats_wide_range_gap","btp2_10pct_oops","btp2_10pct_oops_long","btp2_10pct_oops_short",
    "btp2_wide_range_exhaustion_gap_short","tdnmtt_trap_long","tdnmtt_trap_short","lwdg2_0105","jb30d_gap_pct","jb30d_gap_thirds"];
/// Book levels in fixed S&P points (.50/2.00 points, 15 ticks of 0.05, $3,000 = 12 points, Crabel's 80-600 "points"):
/// SPX only, the market those points belong to. No conversion to SPY or NSE prices is invented.
pub const INTRADAY_W1_SPX:&[&str]=&["hfm_vix","baboops_oops","lwlts_mon_vb","jb30d_gap_tick"];
pub fn intraday_w1_id(id:&str)->bool {INTRADAY_W1.contains(&id) || intraday_w1_spx_id(id)}
pub fn intraday_w1_spx_id(id:&str)->bool {INTRADAY_W1_SPX.contains(&id) || crate::books::tcdt::same_day_orb(id) || crate::intraday_w2b::spx_id(id) || crate::intraday_w3::k38_spx(id) || crate::intraday_ep::spx_id(id)} // + intraday wave 2b, lane K38, lane K42
pub fn intraday_tickers(id:&str)->&'static [&'static str] {if id=="hgrail_bracket" || id=="kftsm_zones" {&["SPY"]} else if crate::intraday_ep::k5_us(id) {&["SPY","NIFTY 50","NIFTYBANK"]} else if crate::intraday_w3::p175_only(id) {&["NIFTYBANK"]} else if crate::intraday_ep::m1(id) || crate::intraday_w2b::india_only(id) {&["NIFTY 50","NIFTYBANK"]} else if crate::intraday_w3::india_held(id,"NIFTYBANK") && !crate::intraday_w3::india_held(id,"NIFTY 50") {&["SPY","SPX","NIFTY 50"]} else if crate::intraday_w3::india_held(id,"NIFTY 50") && !crate::intraday_w3::india_held(id,"NIFTYBANK") {&["SPY","SPX","NIFTYBANK"]} else if crate::intraday_w3::india_held(id,"NIFTY 50") {&["SPY","SPX"]} else if crate::intraday_w3::spx_held(id) {&[]} else if crate::intraday_w3::spy_id(id) || crate::intraday_ep::spy_only(id) {&["SPY"]} else if intraday_w1_spx_id(id) {&["SPX"]} else if crate::intraday_ep::us_id(id) || crate::intraday_w3::k38_us(id) {&["SPY","SPX"]} else {INTRADAY_P1_TICKERS}} // #177: SPY-only / SPX withheld; EP US-clock rules; lane K38: US minute series only
const INTRADAY_W1_SPX_BASIS:&str="Intraday wave 1 (2026-10-24): the book's same-day rule is run on real SPX 1-minute bars (cash index, 2008-01..2026-08; rules that read the open start 2014-01, where the daily SPX open is real), cleaned by library/intraday/m1_normalise.py: padded, no-open and stale-open minutes are removed and never fill; excluded days make no trade. The book's levels are fixed S&P 500 points, so the rule runs only on SPX, at those printed points; on today's index levels they are much smaller relative to price than in the book's years. The book traded S&P 500 futures, so SPX runs are a declared application; cash-index shorts are hypothetical exposure. Stops and entries fill at the level, or at the minute's open when the minute opens through it; conventions for a minute that reaches two levels are stated in the notes. Independent Python ledgers matched the engine with zero mismatches. No book performance is reproduced. Minutes are read through the daily bar (R4 #361 (2), #362): a minute bar outside the day's daily low..high is dropped, and a day with more than a tenth of its bars outside is rejected: the rule skips it (no trade).";
// ---- end intraday wave 1
const INTRADAY_P1_BASIS:&str="Intraday phase 1 (2026-10-24): the book's same-day rule is run on real 1-minute bars (SPY 2000-01..2025-10, SPX cash index 2008-01..2026-08, NIFTY 50 2008-01..2026-10, NIFTYBANK 2010-03..2026-04), cleaned by library/intraday/m1_normalise.py: padded, no-open and stale-open minutes are removed and never fill; outage, late-start and truncated days are excluded and make no trade. Stops fill at the level, or at the minute's open when the minute opens through it. The book traded S&P and other futures (and stocks for some setups), so SPY, SPX, NIFTY 50 and NIFTYBANK runs are a declared application, not the author's test; cash-index shorts are hypothetical exposure. Conventions for a minute that reaches two levels are stated in the notes. Licence: the SPY 1-minute and NIFTY 2008-2014 sources state no licence (internal research). Independent Python ledgers matched the engine with zero mismatches. No book performance is reproduced. Minutes are read through the daily bar (R4 #361 (2), #362): a minute bar outside the day's daily low..high is dropped, and a day with more than a tenth of its bars outside is rejected: the rule skips it (no trade).";
/// Decision #179 (lane M3, 3 Nov 2026; authors/titles-1030/M3.tsv): daily rules that read the open/high/low and fail the exact
/// tradable-vs-cash check in BOTH windows with the cash index better (stale component prints). The cash-index daily result is
/// withdrawn and the ETF result (SPY/QQQ/DIA) stays; for the SPX list the NIFTY 50/NIFTYBANK daily results are held too.
/// Lane K32 (4 Nov 2026) re-ran the same check for the cards K31/K32 changed or admitted and the K28-K30 cards that read the
/// open/high/low (authors/titles-1030/K32w/M3-k32.tsv, K32.tsv); new flags are added here the same way.
/// Lane K43 (4 Nov 2026): the same exact check for the 15 multi-unit ids (K43w/M3-k43.tsv) flags stad9_luxor and stad13_luxor on SPX.
/// Lane K47 (5 Nov 2026, K47w/M3-k47.tsv): jkbk_starting_point (SPX, DJI) and tscom_imaster (SPX) flagged.
/// Lane K63 (7 Nov 2026, R4 #255 (1)): ltcoat_coat_tails, scluisi_nr, stad2_adxdiff and stad6_adxmac are re-admitted: M3 judged their
/// old daily-convention results, and the current (EP6 minute-resolved) versions pass the same #179 check (K63w/cash255.tsv);
/// by the same ruling jrfsp_weekly_breakout, lgtt30_tt30 and putg_pattern_vbo (EP6 wave 5, K63w/cash-a.tsv).
/// Lane K70 (8 Nov 2026, K70w/m3_k70.tsv): as51_donchian_pb and as51_fractal_sma flagged (SPX better than SPY in both windows).
pub const M3_SPX:&[&str]=&["acbff_eight_stop33", "acbff_eight_stop66", "acbff_rx4day", "acbff_six_q66", "acbff_six_q66_v2", "acbff_six_stop66", "as51_donchian_pb", "as51_fractal_sma",
    "atm01_deep_pockets", "atm03_twobar", "atm04_four_pct", "bfmm_esl", "bfmm_mm2_es", "bfmm_mm2_nq", "bfmm_nql", "bllstr_fma_1_50_1",
    "dbnotp_abc_index", "dgmf_gap3", "djcs_pct_reversal", "fgosc_crossover", "hbqts_cgo", "hbqts_parabolic_stop", "jbssf_mom_ma",
    "jkbk_safe", "jkbk_starting_point", "jr_zulu", "kets_stoch_sig_stop", "kftsm_parabolic", "krftj_pro", "lg3k_tr_day",
    "lkcpt_rsimild", "lwdtfo_vb_open", "lwmdc_open_up_oc", "msadd_n_can_ha", "msadd_n_can_pl",
    "msws_hanging_man_hammer_mfi", "nkms2_small_triangle_breakout", "qsfund_trendline", "rarsys_trend_weaver",
    "rgc_runaway_gap", "rgc_runaway_gap_f5", "rinadz_rsi9", "rpdt_range_bo", "scdshark_32", "scjleq_vol", "sdtcp_donchian", "sdtcp_nr7id",
    "slct_ct_formula", "sprfs_nr4ib", "stad12_ntw", "stad13_luxor", "stad1_maco",
    "stad2_ccibb", "stad3_bdsr", "stad5_dsdb", "stad7_masr", "stad9_dyf", "stad9_luxor", "stad9_nohurry", "stad9_redrover",
    "stkch_k39", "tbabc_powertool", "tcdt_idp1", "tcdt_idp2", "tdperl_clop_long", "tdperl_clop_short", "tttt1_tradetimer",
    "tscom_imaster", "upg18_safer2005", "vrsdd_double_doji", "wtdtt_mist4", "wtdtt_mist5", "wwnc_dmi", "scuhnn_nnp"];
pub const M3_NDX:&[&str]=&["acbff_rx15", "adrsi5_rsi5", "ajmisc_vol_rev", "jt_example_20d_breakout", "kets_seas_conf_limit", "kets_seas_inv_stop",
    "kets_stoch_div_stop", "lwnl_engulf_bull_1", "msws_all_mfi", "msws_harami_mfi", "msws_harami_rsi", "nkms_3_day_range_switch",
    "stad9_obvrev", "wtdtt_mist1", "wtdtt_mist2", "wtdtt_mist3", "ftm_rg_oops" /* K54, #233 tick default: K54w/M3-oops.tsv */,
    "scrfobv_3ema" /* lane PA1: authors/pa1/w/stats.out (NDX better in both windows) */];
pub const M3_DJI:&[&str]=&["acbff_rx15", "agtsic_p10", "atm01_bad_compromise", "atm01_td_carrie", "atmrc_swing_stop", "atmrc_swing_trail", "bfmm_mm2_es",
    "bfmm_nql", "djcs_pct_reversal", "elcim_ts_fi", "epfpp_fxed_trend", "fot07_kama_range", "ftm_kf_sd", "jbid_inside_day",
    "jcurt_jk31_pattern", "jkbk_starting_point", "kets_seas_mom_limit", "lebtcb_adavol", "lg3k_tr_day", "lkcpt_wdmi", "lkqts_tiar", "lwmdc_open_up_oc",
    "mqma_moving_average", "msws_dark_cloud_piercing_line_mfi", "msws_engulfing_mfi", "nkms_bull_power_bear_power_2",
    "rgc_runaway_gap", "scjleq_vol", "scraj_red", "sprfs_hvr_nr4ib", "sprfs_nr4ib", "ss_anti_3_10", "stad11_gapper", "stad9_redrover",
    "strmm_expert", "strtw_gd_bj", "tcdt_oc_nr_re", "tselhs_rb_avg", "wbmdd_erg_tsi_s2", "wtdtt_mist1", "wtdtt_mist3", "wtdtt_mist4",
    "wtdtt_moc_contraction", "wtdtt_moc_manip", "scuhnn_nnp"];
/// The tradable-vs-cash refusals (#177 minutes, #179 daily). check() and readiness::check() decide this first, before any
/// data-coverage check, so a withdrawn (rule, ticker) pair always shows this reason. Ticker routing only; no calculation.
pub fn tradable_check_issue(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    if let Some(home)=crate::books::gsfl::home(def.id).filter(|h| !h.contains(&ticker)) { // lane K1 (R4 #1211)
        return Some(Issue{status:"needs_data",note:format!("This card runs on {} only, the ETF standing in for what the book trades; no result is published for {ticker}.",home.join(", "))});
    }
    if def.id=="fgsmc_util_yield" && ticker!="XLU" { // lane K1 (R4 #1192)
        return Some(Issue{status:"needs_data",note:format!("This rule buys a utilities holding against bond yields and runs on XLU only; no result is published for {ticker}.")});
    }
    if def.id=="fgsmc_dca" && !matches!(ticker,"SPY"|"QQQ") {
        return Some(Issue{status:"needs_data",note:format!("This monthly savings plan stands in for a growth fund on QQQ and SPY only; no result is published for {ticker}.")});
    }
    if def.id=="cgtdd_put_call" && ticker!="SPY" && ticker!=crate::futures::SPX_TICKER {
        return Some(Issue{status:"needs_data",note:format!("Goslin's put/call rule times the US stock market, so it runs on the S&P 500 index and SPY only; no result is published for {ticker}.")});
    }
    if matches!(def.id,"mewwot_rsi9_double"|"mewwot_vol_break") && ticker!="SPY" { // lane K1 (R4 #1209)
        return Some(Issue{status:"needs_data",note:format!("Saidenberg traded S&P futures. SPY 1-minute bars stand in for them, and only SPY has been run, so no result is published for {ticker}.")});
    }
    if crate::fut1::applies(def.id,ticker) {return None;} // R4 #416: the India minute withdrawal is lifted for these pairs; they run on the FUT1 minutes (fut1::reopen)
    if let Some(note)=crate::intraday_ep6::held_note(def.id,ticker) {return Some(Issue{status:"not_testable",note:note.into()});} // EP6 (K59, #243)
    if let Some(n)=crate::intraday_w3::p175_withheld(def.id,ticker) {return Some(Issue{status:"not_testable",note:n.into()});} // lane I1: R4 #175 per ticker
    if native_stock {return None;}
    if def.id=="kftsm_zones" && ticker!="SPY" && INTRADAY_P1_TICKERS.contains(&ticker) { // lane K6, R4 #1212 (#177a, #232)
        return Some(Issue{status:"not_testable",note:format!("The {ticker} cash-index minute result is withdrawn (R4 #1212, decisions #177a, #232): with yesterday's zones the average trade is positive on the tradable SPY (+0.0005%) and negative on the SPX cash index (-0.0051%), 2014-01-02..2025-10-21. The rule is published on SPY and on the NIFTY 50 futures 1-minute series only.")});
    }
    if intraday_p1(def) && crate::intraday_w3::india_held(def.id,ticker) { // decision #231 (lane M4): India-only withdrawal
        return Some(Issue{status:"not_testable",note:crate::intraday_w3::INDIA_HELD_NOTE.into()});
    }
    if intraday_p1(def) && ticker!="SPY" && INTRADAY_P1_TICKERS.contains(&ticker) { // decision #177 (lane M1): tradable-vs-cash minute check
        if crate::intraday_w3::spx_held(def.id) && ticker=="SPX" {
            return Some(Issue{status:"not_testable",note:"The SPX minute result is withheld (decision #177b, 3 Nov 2026): on tradable SPY with the points scaled, the result fails. The book's fixed S&P points have no SPY version, so no result is published.".into()});
        }
        if crate::intraday_w3::spy_better(def.id) { // decision #232 (1): flagged with the tradable SPY the BETTER series
            return Some(Issue{status:"not_testable",note:format!("The {ticker} minute result is withdrawn (decisions #177a, #232): cash-index minutes are stale and distort this rule (here the index understates it); only the tradable SPY result is published.")});
        }
        if crate::intraday_w3::spy_id(def.id) {
            return Some(Issue{status:"not_testable",note:if ticker=="SPX" {"The SPX minute result is withdrawn (decision #177a, 3 Nov 2026): cash-index minutes are stale; on the tradable SPY this rule loses. The minute result is published on SPY only.".into()} else {format!("The {ticker} minute result is withdrawn (decision #177a, 3 Nov 2026): no tradable India minute series, and the US tradable check failed. The minute result is published on SPY only.")}});
        }
    }
    let etf=match ticker {"SPX"=>"SPY","NDX"=>"QQQ","DJI"=>"DIA",_=>""};
    if !m3_withdrawn(def.id,ticker) || m3_released(def.id,ticker) {return None;} // Q420: released on the clean window
    if !etf.is_empty() {
        return Some(Issue{status:"not_testable",note:format!("The {ticker} daily result is withdrawn (decision #179, 3 Nov 2026): {}; on the tradable {etf} over the same dates this rule fails the check (M3). The daily result is published on {etf}.",m3_reason(def.id,ticker))});
    }
    Some(Issue{status:"not_testable",note:format!("The {ticker} daily result is withheld (decision #179, 3 Nov 2026): the US tradable check failed; the vault has no tradable India series. The daily result is published on SPY.")})
}
/// Decision #179 note: why the cash index differs from its ETF. Generic: stale opens/highs/lows; a few rules read closes only
/// and get their own reason (lead review R4 #322 M4).
pub fn m3_reason(id:&str,ticker:&str)->String {
    match id {
        "scuhnn_nnp"=>format!("{ticker} and its ETF differ slightly in their weekly closes, and this rule's nearest-neighbour search on weekly closes amplifies small differences"),
        _=>format!("{ticker} daily open/high/low come from stale component prints"),
    }
}
/// Q420 (R4 #420, 26 Nov 2026, lane K3; authors/conv-1123/k3w/q420_results3.tsv, reviews REV-1126-K3-179 / -179b): the #179 two-window check re-run on each index's CLEAN
/// window up to the end of the data (2026-11-24), the window split at its midpoint, against the tradable ETF (SPX 2014-01-02..2020-06-30 / 2020-07-01..2026-11-24 vs SPY;
/// NDX 2001-01-02..2013-12-31 / 2014-01-02..2026-11-24 vs QQQ; DJI 2016-01-04..2021-06-30 / 2021-07-01..2026-11-24 vs DIA). 'Index better' is symmetric: a positive
/// index against a negative ETF, 3x / 10x better, OR both averages negative with the index LESS negative (a losing rule the index flatters, e.g. rinadz_rsi9). A pair is
/// released only if both windows have >= 30 trades on both sides (#179 thin-sample rule) and the index is not better in BOTH windows; it is published from the clean date
/// only (m3_clean_from, 'index data clean from YYYY'). Not released although the numbers pass: scuhnn_nnp (its #179 reason, weekly closes amplified by the nearest-neighbour
/// search, is not cured by a clean-open window) and lkqts_tiar DJI (refused for another reason: it needs the server-qualified stock identity). The released set is sensitive to
/// the window cut (DJI went 1 -> 16 pairs when the 2016-2020 windows were extended to 2026; with the symmetric test 11). India (NIFTY 50 / NIFTYBANK) stays withdrawn: no tradable India series is served (#231).
pub const M3_REL_SPX:&[&str]=&["acbff_eight_stop33", "acbff_eight_stop66", "acbff_rx4day", "acbff_six_q66", "acbff_six_q66_v2", "acbff_six_stop66", "atm03_twobar", "bfmm_esl", "bfmm_mm2_es", "bfmm_mm2_nq", "bfmm_nql", "bllstr_fma_1_50_1", "dbnotp_abc_index", "fgosc_crossover", "hbqts_cgo", "hbqts_parabolic_stop", "jbssf_mom_ma", "jkbk_safe", "jkbk_starting_point", "jr_zulu", "kets_stoch_sig_stop", "kftsm_parabolic", "lg3k_tr_day", "lkcpt_rsimild", "lwdtfo_vb_open", "lwmdc_open_up_oc", "sdtcp_donchian", "sdtcp_nr7id", "slct_ct_formula", "sprfs_nr4ib", "stad3_bdsr", "stad7_masr", "stkch_k39", "tdperl_clop_long", "tdperl_clop_short", "tscom_imaster", "upg18_safer2005", "wwnc_dmi"];
pub const M3_REL_NDX:&[&str]=&["adrsi5_rsi5", "ftm_rg_oops", "jt_example_20d_breakout", "kets_stoch_div_stop", "lwnl_engulf_bull_1", "nkms_3_day_range_switch"];
pub const M3_REL_DJI:&[&str]=&["bfmm_mm2_es", "elcim_ts_fi", "epfpp_fxed_trend", "ftm_kf_sd", "jcurt_jk31_pattern", "lebtcb_adavol", "mqma_moving_average", "nkms_bull_power_bear_power_2", "stad9_redrover", "strtw_gd_bj", "wtdtt_moc_contraction"];
pub fn m3_released(id:&str,ticker:&str)->bool {
    match ticker {"SPX"=>M3_REL_SPX,"NDX"=>M3_REL_NDX,"DJI"=>M3_REL_DJI,_=>&[]}.contains(&id) // India: no tradable India series in the served contexts, so a US pass does not release it (#231, REV-1126-K3-179)
}
/// First date of the clean window of a released pair (None: not released).
pub fn m3_clean_from(id:&str,ticker:&str)->Option<&'static str> {
    m3_released(id,ticker).then(||match ticker {"SPX"=>"2014-01-01","NDX"=>"2001-01-01",_=>"2016-01-01"})
}
/// Decision #179: is this (rule, ticker) daily result withdrawn? Cash index flagged by M3, or NIFTY 50/NIFTYBANK for an SPX flag.
pub fn m3_withdrawn(id:&str,ticker:&str)->bool {
    match ticker {"SPX"=>M3_SPX,"NDX"=>M3_NDX,"DJI"=>M3_DJI,"NIFTY 50"|"NIFTYBANK"|"NIFTY BANK"=>M3_SPX,_=>&[]}.contains(&id)
}
fn intraday_p1_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    if !intraday_p1(def) || (!native_stock && (intraday_tickers(def.id).contains(&ticker) || crate::fut1::applies(def.id,ticker))) {return None;} // R4 #416: FUT1 re-opening
    if def.id=="hgrail_bracket" { // R4 #986
        let why=match ticker {
            "SPX" => "On SPX 6.1 percent of the trades change when the two extremes inside one minute are taken in the other order (SPY 2.7, limit 5), and the first-minute open of the cash index is stale.",
            "NIFTY 50" => "On NIFTY 50 5.6 percent of the trades change when the two extremes inside one minute are taken in the other order (SPY 2.7, limit 5).",
            "NIFTYBANK" => "On NIFTYBANK 8.1 percent of the trades change when the two extremes inside one minute are taken in the other order (SPY 2.7, limit 5).",
            _ => "The rule needs prices inside the day, and it has been published on SPY 1-minute bars only.",
        };
        return Some(Issue{status:"needs_data",note:format!("Not published on {ticker}: this card runs only on SPY. {why}")});
    }
    if matches!(def.id,"kdta_gap_3bar"|"kdta_crabel_stretch"|"kltmv_reversal_day") { // lane K6, R4 #1047 (#472/#476), #1199, #1198
        return Some(Issue{status:"needs_data",note:format!("This day trade runs on the tradable SPY 1-minute bars and the NIFTY futures 1-minute series only; {ticker} cash-index minutes are never used (R4 #472, #476), so no {ticker} result is published.")});
    }
    if crate::intraday_ep::k5_us(def.id) { // lane K5 (REV-1217a, R4 #476): SPY and the NIFTY futures run, the SPX cash-index minutes are a comparison only
        return Some(Issue{status:"needs_data",note:format!("The tradable run of this rule is SPY (US minutes) and the NIFTY 50 / NIFTYBANK futures 1-minute series; the {ticker} cash-index minutes are a comparison only (R4 #476, #177a), so no {ticker} result is published.")});
    }
    if def.id=="tdnmtt_spring_lv_pr" { // lane K4, R4 #1410 (#240)
        return Some(Issue{status:"needs_data",note:format!("Not published on {ticker}: TD Spring rests a buy stop and a sell stop together, and daily bars do not show which traded first (both trade on 16 to 50 percent of signal days). It runs on SPY 1-minute bars and on the NIFTY 50 and NIFTYBANK futures minutes only.")});
    }
    if crate::intraday_ep::m1(def.id) { // lane M1
        if def.book=="dmpub" || def.book=="tmem" || def.book=="pvbs" {return Some(Issue{status:"needs_data",note:format!("This rule runs on the NIFTY 50 and NIFTYBANK futures 1-minute series (lane DI; bars or daily bars built from it) as a declared adaptation of a US e-mini S&P rule (lane K2); {ticker} has no futures minute series, so no result is published.")});}
        if (matches!(def.id,"aanto_trend_one"|"tdscal_scalper"|"sprfs_fut_nr4ib"|"sprfs_fut_hvr_nr4ib"|"sprfs_fut_hvr_nr4"|"atm04_fut_vomund"|"atm03_fut_or_rev"|"acbff_fut_5c_perp"|"acbff_fut_5c1_perp"|"acbff_fut_2hl_3"|"atm10_fut_one_pct"|"acbff_fut_2hl_2"|"acbff_fut_rx_filter") || crate::books::k4x::k4(def.id) || def.book=="clfs") {return Some(Issue{status:"needs_data",note:format!("This intraday-bar rule runs on the NIFTY 50 and NIFTYBANK futures 1-minute series (lane DI) as a declared adaptation of a US e-mini S&P rule (lane I2); {ticker} has no futures minute series, so no result is published.")});}
        return Some(Issue{status:"needs_data",note:format!("This rule needs traded volume on 1-minute bars. The vault holds that only for the NIFTY and BANKNIFTY futures (lane DI, nearest-expiry continuous, 2018-12 to 2026-11 and 2023-09 to 2026-08); it runs on NIFTY 50 and NIFTYBANK as a declared adaptation of a US/stock rule, and {ticker} has no minute volume, so no result is published.")});
    }
    if intraday_w1_spx_id(def.id) && (native_stock || INTRADAY_P1_TICKERS.contains(&ticker)) { // intraday wave 1
        return Some(Issue{status:"needs_data",note:format!("This day-trade rule uses the book's fixed S&P 500 point levels, which only mean what the book meant on the S&P 500 itself, and it needs real 1-minute bars. It runs on SPX only; {ticker} would need an invented conversion, so no result is published.")});
    }
    if crate::intraday_ep::K75_SPY.contains(&def.id) { // lane K75 (R4 #279 (5))
        return Some(Issue{status:"needs_data",note:format!("This day-trade rule's $1.75 stop loss and floor are literal US-dollar amounts per share (the article's $350 on 200 SPY shares), and it needs real 1-minute bars. It runs on SPY only, an ETF that has never split; {ticker} would need an invented conversion, so no result is published.")});
    }
    if crate::intraday_ep::K1_SPY.contains(&def.id) {
        return Some(Issue{status:"needs_data",note:format!("This day-trade system was written for S&P futures on a US clock; it runs on SPY 5-minute bars only (its point stop scaled to a percent); {ticker} would need invented times, so no result is published.")});
    }
    if crate::intraday_ep::K5_SPY.contains(&def.id) { // lane K5
        return Some(Issue{status:"needs_data",note:format!("This day trade runs on SPY 1-minute bars only; other markets have not been compared, so no result is published for {ticker}.")});
    }
    if matches!(def.id,"atm10_ttm_momentum"|"atm10_ttm_reversion") { // lane K1 (R4 #1208)
        return Some(Issue{status:"needs_data",note:format!("Carter's chart is the 60-minute E-mini S&P. SPY 60-minute bars stand in for it, and only SPY has been run, so no result is published for {ticker}.")});
    }
    if def.id==crate::books::skmi::PE && !matches!(ticker,"SPY"|"SPX") { return Some(Issue{status:"needs_data",note:format!("This rule reads the price-earnings ratio of the S&P 500, so it runs on the S&P 500 only; no result is published for {ticker}.")}); } // lane K6, R4 #1235
    if def.id==crate::books::skmi::ROTATE && !crate::books::rotation::SECTORS.contains(&ticker) { return Some(Issue{status:"needs_data",note:format!("This rule compares a US sector fund (XLB to XLY) with the S&P 500; {ticker} is not one, so no result is published.")}); }
    if def.book=="jpcgt" && crate::intraday_ep::K6_SPY.contains(&def.id) { // lane K6, R4 #1232
        return Some(Issue{status:"needs_data",note:format!("Person's day trade is written for S&P futures; it runs on the tradable SPY 1-minute bars only (R4 #476), so no result is published for {ticker}.")});
    }
    if def.book=="jpcppt" && crate::intraday_ep::K6_SPY.contains(&def.id) { // lane K2, R4 #1197
        return Some(Issue{status:"needs_data",note:format!("Person's day trade runs on the tradable SPY 1-minute bars and the NIFTY 50 futures 1-minute series only, so no result is published for {ticker}.")});
    }
    if def.book==crate::books::fmstk::BOOK && crate::books::fmstk::MINUTE.contains(&def.id) { // lane K2, R4 #1194
        return Some(Issue{status:"needs_data",note:format!("Farley's day trade runs on the tradable SPY 1-minute bars and the NIFTY 50 futures 1-minute series only, so no result is published for {ticker}.")});
    }
    if crate::intraday_ep::K6_SPY.contains(&def.id) { // lane K6
        return Some(Issue{status:"needs_data",note:format!("This Carter day trade uses offsets, stops or a minimum gap in US cents; it runs on SPY 1-minute bars only, so no result is published for {ticker}.")});
    }
    if crate::intraday_ep::K4_SPY.contains(&def.id) { // lane K4
        return Some(Issue{status:"needs_data",note:format!("This S&P future day trade runs on the tradable SPY 1-minute bars only; the SPX cash-index minutes are stale at the open and flatter it (comparison only), and {ticker} would need another session clock, so no result is published.")});
    }
    if def.id=="ecqt_es_bb_5m" { // lane K3 (REV-1225-k3-ecqt F1)
        return Some(Issue{status:"needs_data",note:format!("Chan's rule was written for the E-mini S&P (ES). SPY 5-minute bars stand in for it, and only SPY has been run; {ticker} would need its own run and another choice of stand-in, so no result is published.")});
    }
    if def.id=="rwtlc_orb_gap" { // lane K3
        return Some(Issue{status:"needs_data",note:format!("Weissman shows this opening-range day trade on a US share. It has been run on SPY 1-minute bars only; {ticker} would need its own run, tick size and session clock, so no result is published.")});
    }
    if crate::intraday_ep::BRGAP_SPY.contains(&def.id) { // lane K1 (R4 #1075)
        return Some(Issue{status:"needs_data",note:format!("This day-trade rule was written for S&P futures. It has been run on SPY minutes only; {ticker} would need its own run, tick size and session clock, so no result is published.")});
    }
    if crate::books::brooksm::IDS.contains(&def.id) { // lane K6, R4 #1021
        return Some(Issue{status:"needs_data",note:format!("Brooks prints these day-trade distances for US futures and shares; they are read here as SPY cents and run on SPY 1-minute bars only. {ticker} would need another scale and session clock, so no result is published.")});
    }
    if crate::intraday_ep::K6_PUTG.contains(&def.id) { // lane K6, R4 #1026
        return Some(Issue{status:"needs_data",note:format!("Hill shows this day trade on US futures; it needs 1-minute bars and has been run on SPY only (its 5-tick stop as 5 cents). {ticker} would need its own run and session clock, so no result is published.")});
    }
    if crate::intraday_ep::spy_only(def.id) { // lane K53 (decision #229 (1))
        return Some(Issue{status:"needs_data",note:format!("This day-trade rule's 1-point risk and 1/8 entry offset are literal US-dollar amounts for a share price, and it needs real 1-minute bars. It runs on SPY only, an ETF that has never split (decision #229); {ticker} would need an invented conversion, so no result is published.")});
    }
    if crate::intraday_ep::us_id(def.id) && !native_stock && INTRADAY_P1_TICKERS.contains(&ticker) { // EP (K39)
        return Some(Issue{status:"needs_data",note:format!("This rule's time filter is a US Eastern clock time and the book gives no NSE equivalent, so it runs on the US minute series only (SPY, SPX); {ticker} would need an invented time mapping, so no result is published.")});
    }
    if crate::intraday_w3::k38_us(def.id) && !native_stock && INTRADAY_P1_TICKERS.contains(&ticker) { // lane K38
        return Some(Issue{status:"needs_data",note:format!("This 1-minute rule places its orders by the clock of the US e-mini S&P session (8:45-14:55 CT, out at 15:00 CT). It runs on the US minute series SPY and SPX only; {ticker} trades on another session clock, so no result is published.")});
    }
    Some(Issue{status:"needs_data",note:format!("This day-trade rule needs real 1-minute bars to know which price came first during the day. The vault holds cleaned 1-minute bars only for SPY, SPX, NIFTY 50 and NIFTYBANK; {ticker} has none, so no result is published.")})
}
// ---- end intraday phase 1 block
// ---- options phase 2 block (claude/options-p2, 2026-10-24): rules admitted on real EOD option prices
/// Option rules run on the real monthly-option chain of the underlying (src/options.rs): NSE index options from the
/// F&O bhavcopy (NIFTY 2001-2026, BANKNIFTY 2005-2026) and SPY/QQQ/IWM options (2008/2011-2025). Each id runs only where
/// its rule can be priced. Evidence: data-survey/PHASE2-REPORT.md.
pub fn options_p2(def:&StrategyDef)->bool {crate::options::is_option_rule(def.id) && matches!(def.book,"kltmv"|"fgsmc"|"oiss"|"otvt"|"ccl08"|"mahrs"|"gmsmc"|"rhoads"|"mtpos"|"wolfhf"|"optecp"|"leglien"|"elcim"|"elsss"|"javivol"|"sdwcs"|"tywew"|"rvsw"|"rubpi"|"opedge"|"spmt"|"fotol"|"hfm"|"as51ts"|"elm98"|"fgtofd"|"bobb"|"fontanills_tocw"|"mcmil"|"ats"|"skmi"|"lovfx")}
pub fn options_tickers(id:&str)->&'static [&'static str] {
    match id {
        "otvt_cvr1_sell_puts"|"rhoads_putwrite"|"gmsmc_put_call"|"sdwcs_put_spread"|"sdwcs_call_spread"|"fontanills_jobs_straddle"=>&["SPY"], // rhoads_putwrite: SPY puts stand in for the SPX options (declared, R4 #340)
        "leglien_itm_covered_call"=>&["SPY"], // lane K2: SPY and its calls stand in for the S&P 500 (declared, R4 #340)
        "ats_large_range_day_combo"|"skmi_bull_call_spread"|"lovfx_strangle_swap"=>&["SPY","QQQ","IWM"], // lane K2 (R4 #1235): US ETF chains stand in (declared, R4 #340)
        "wolfhf_covered_call"|"wolfhf_put_then_call"=>&["SPY","QQQ","IWM"], // lane K2 (R4 #1292): the book's other funds have no option data
        "mcmil_skew"=>&["SPY","QQQ","IWM"], // lane K5: ETF options stand in for index options
        "mcmil_strangle"=>&["SPY","IWM"], // lane K5 (R4 #1230)
        "javivol_skew_trade"=>&["SPY"], // lane K2: SPY and its options stand in for the S&P 500 (declared, R4 #340)
        "mtpos_collar"|"mtpos_covered_straddle"|"mtpos_covered_spread"=>&["SPY","QQQ","IWM"], // lane K2 (R4 #1293): ETFs stand in for the book's single stocks
        "optecp_protective_put"=>&["IWM"], // lane K2: the Russell 2000 fund and its puts stand in for the index (declared, R4 #340)
        "elcim_naked_write" | "elcim_reversal_put"=>&["SPY","QQQ","IWM"], // lane K6 (R4 #1180)
        "elsss_put_write"=>&["SPY","QQQ","IWM"], // lane K6 (R4 #1188)
        "rvsw_long_tail_put"=>&["SPY","QQQ","IWM"], // lane K6 (R4 #1055): no single-stock options held
        "tywew_naked_put"|"tywew_credit_spread"|"ccl08_weekly_rsi_options"|"mahrs_covered_calls"|"ccl08_quick_scalp"|"fotol_covered_call"|"fotol_monthend_call"
            |"hfm_und"|"hfm_und_long"|"hfm_und_short"|"otvt_diz_short_strangle"|"fgtofd_butterfly"|"bobb_m1_straddle"=>&["SPY","QQQ","IWM","NIFTY 50","NIFTYBANK"], // hfm_und: lane K34, close fills only; otvt_diz: lane K54
        "fgsmc_short_option"|"fgsmc_covered_put"|"fgsmc_iv_hv"=>&["SPY","QQQ","IWM"], // lane K4 (R4 #1192)
        "kltmv_vol_premium"|"kltmv_report_straddle"|"kltmv_ratio_write"|"kltmv_ratio_spread"|"kltmv_backspread"=>&["SPY","QQQ","IWM"], // lane K4 (R4 #1198)
        "opedge_atm_straddle"|"ccl08_adx_quiet"=>&["SPY","QQQ","IWM"], // lane K4: the book's futures options are not held; the US ETF chains stand in (declared); ccl08 condor wings are in dollars
        "otvt_sector_options_overpriced"=>&["NIFTYBANK"], // lane I1 (R4 #303 (3)): the sector index with real option prices
        "fotol_bb_breakout"=>&["SPY","QQQ","IWM","NIFTY 50","NIFTYBANK"], // needs the underlying's volume (NSE index files have none): lane IN2 (R4 #340) reads the NIFTY / BANKNIFTY futures volume as a labelled adaptation; lane K29
        "fotol_adjusted_cc"=>&["QQQ"], // $0.20 / $0.40 time-premium amounts on the book's own QQQ options; lane K29
        "as51_opt_multi_sell"|"as51_opt_oi_buy"|"as51_opt_theta"|"as51_opt_btst"|"as51_opt_3pm"|"as51_opt_straddle"|"as51_opt_comb_sl"=>&["NIFTY 50"], // lane F2 (R4 #293): NIFTY weekly options, the contract the book names
        "as51_opt_mom_sell"=>&["NIFTY 50","NIFTYBANK"], // R4 #1228: Bank Nifty is the book's variation (run on NIFTYBANK, its own options)
        "as51_opt_st_sell"|"as51_opt_vwap"|"as51_opt_mom_buy"|"as51_opt_expiry"=>&["NIFTYBANK"], // lane F4 (R4 #300 (6)): BANKNIFTY weekly options, the book's contract
        _=>&["NIFTY 50","NIFTYBANK"], // OISS, spmt_eom_puts, fotol_pullback_calls: need the option's own open/high (India only)
    }
}
const OPTIONS_P2_BASIS:&str="Options phase 2 (2026-10-24): the rule trades real option contracts. Prices come from the NSE F&O end-of-day bhavcopy (NIFTY and BANKNIFTY monthly index options) and the SPY/QQQ/IWM 16:00 ET option snapshot (2008-2025; QQQ from 2011), built by library/options/build_{india,us}.py; monthly expiries only. A fill needs a contract that traded that day (India Contracts > 0 at its close or open; US volume > 0 at the 16:00 mid (bid+ask)/2, labelled, no bid/ask edge). Open positions are valued every day at the held contract's own price (India settlement price / US two-sided mid on untraded days, labelled). The books traded OEX, S&P, QQQ, SPY or stock options in 1997-2009, so these runs are a declared application on our market and period. Independent Python ledgers matched the engine with zero mismatches. No book performance is reproduced.";
const AS51_OPT_BASIS:&str="Lane F2 (13 Nov 2026, R4 #293): Singhal's NIFTY option rules trade the NIFTY weekly options the book names, on real 1-minute prices of the exact contracts (the user's StockMock store, #Data/stores/NIFTY_full, nearest expiry, from 2019-02-11 when NIFTY weekly options began; src/optw1.rs). A price at a clock time is that minute's open; fills need a traded minute; no option price is modelled or filled in. The NIFTY rules run on NIFTY 50 only; no other instrument has weekly option prices in the vault. Lane F4 (13 Nov 2026, R4 #300 (6)): the BANKNIFTY rules (6.4-6.7) trade BANKNIFTY weekly options on real 1-minute prices of the exact contracts (the user's AmiBroker database DATABASE/zerodha_N50_BN_FN__MIDCP_Options_From_01-02-2017_To_08-09-2025, nearest weekly expiry 2017-02-01 to 2024-11-13; data/options/weekly1m/NIFTYBANK.w1.csv) and run on NIFTYBANK only.";
fn options_p2_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    if def.id=="fgsmc_max_pain" && (native_stock || !["SPY","QQQ","IWM"].contains(&ticker)) {return Some(Issue{status:"needs_data",note:format!("This rule reads option open interest, held only for SPY, QQQ and IWM; no result is published on {ticker}.")});}
    if def.id=="fgsmc_premium_ratio" && (native_stock || !["SPY","QQQ","IWM"].contains(&ticker)) {return Some(Issue{status:"needs_data",note:format!("This rule reads option prices, held for it only on SPY, QQQ and IWM; no result is published on {ticker}.")});}
    // fgtofd_putvol trades the underlying but reads option volume (R4 #1056)
    if def.id=="fgtofd_putvol" && (native_stock || !["SPY","QQQ","IWM","NIFTY 50","NIFTYBANK"].contains(&ticker)) {return Some(Issue{status:"needs_data",note:format!("This rule reads daily put and call option volume, held only for SPY, QQQ, IWM, NIFTY 50 and NIFTYBANK; no result is published on {ticker}.")});}
    if !options_p2(def) || (!native_stock && options_tickers(def.id).contains(&ticker)) {return None;}
    let us=matches!(ticker,"SPY"|"QQQ"|"IWM");
    // lane I1 (R4 #303 (3)): the sector-options rule runs on the vault's sector index with real option prices only
    if def.id=="otvt_sector_options_overpriced" {return Some(Issue{status:"needs_data",note:format!("Not published on {ticker}: this rule sells overpriced options on a stock-sector index; it runs on NIFTY BANK, the sector index whose real option prices (NSE F&O bhavcopy) the vault holds, as an Indian application of the US-market rule.")});}
    let note=if def.book=="as51ts" {
        if crate::books::as51ts::BNF_IDS.contains(&def.id) {
            format!("This rule trades BANKNIFTY weekly options during the day, as the book does. The vault holds real 1-minute prices of BANKNIFTY weekly options for NIFTYBANK (lane F4); {ticker} has none, and another underlying's options or the underlying's own price cannot stand in for them, so no result is published.")
        } else {
            format!("This rule trades NIFTY weekly options during the day, as the book does. The vault holds real 1-minute prices of NIFTY weekly options only for NIFTY 50 (lane F2); {ticker} has none, and another underlying's options or the underlying's own price cannot stand in for them, so no result is published.")
        }
    } else if us && options_tickers(def.id)==["NIFTY 50","NIFTYBANK"] {
        format!("This option rule needs the option's own intraday high or opening price (a 2x stop on the option's high, or a next-morning exit). The US option data hold only the 16:00 snapshot (bid, ask, last), so {ticker} cannot be priced as the book trades it; the rule runs on NIFTY 50 and NIFTY BANK index options. No result is published.")
    } else if matches!(ticker,"SPY"|"QQQ"|"IWM"|"NIFTY 50"|"NIFTYBANK") {
        // R1 audit (labels only): the vault DOES hold option prices for this ticker; the card is admitted elsewhere for its own reason
        let why=match def.id {
            "fotol_adjusted_cc"=>"its $0.20 / $0.40 time-premium amounts are US-dollar amounts set on the book's own QQQ options",
            "otvt_cvr1_sell_puts"=>"it is the option leg of CVR I, written for SPY options with the CBOE VIX (the VIX open is read; the India VIX file has no opening prices)",
            _=>"its own review admitted it only there",
        };
        format!("This rule trades real option contracts. The vault holds option prices for {ticker}, but this rule is admitted only on {}: {why}. No result is published on {ticker}.", options_tickers(def.id).join(", "))
    } else {
        format!("This rule trades real option contracts. The vault holds traded option prices only for NIFTY and BANKNIFTY index options (NSE) and SPY, QQQ and IWM options (US); this rule is admitted on {}. {ticker} has no option prices, and the underlying's own price cannot stand in for an option's, so no result is published.", options_tickers(def.id).join(", "))
    };
    Some(Issue{status:"needs_data",note})
}
// ---- end options phase 2 block
pub fn reviewed_cash_rule(def:&StrategyDef)->bool {
    if intraday_p1(def) {return true;} // intraday phase 1
    if options_p2(def) {return true;} // options phase 2
    if def.id=="tdnmtt_leader" {return true;} // R4 #1227 row 4680: stocks only, so outside the DeMark index_etf_or_stock table
    if cbp_us(def) {return true;} // connors-final block: CBP on US data with the literal $20
    ((def.book=="hbqts" && member(def.id,&["hbqts_ma5_25","hbqts_ma1_36","hbqts_limit_entry","hbqts_fixed_interval","hbqts_profit_target","hbqts_entry_id1","hbqts_bb_breakout","hbqts_cgo","hbqts_stoch_rsi","hbqts_dpo","hbqts_dom","hbqts_macd_daily","hbqts_cmo"])) ||
    (def.book=="kftsm" && member(def.id,&["kftsm_hurst_phase","kftsm_gustafson","kftsm_dmi2_colby","kftsm_pivot_reverse","kftsm_reversal_day_buy","kftsm_monday_fade","kftsm_runs_trend","kftsm_drf_ad","kftsm_counter_2ma","kftsm_rvi","kftsm_cambridge_hook","kftsm_two_ma_price","kftsm_two_trend","kftsm_cot_jiler","kftsm_early_patterns","kftsm_orb_day","kftsm_pf" /* lane K75, R4 #277 (1) */,"kftsm_ma","kftsm_exp","kftsm_lrs","kftsm_lr_forecast","kftsm_weekday","kftsm_lr_r2" /* Ch 6, R4 #1001 */,"kftsm_ndb","kftsm_bb_ma","kftsm_momentum_fade","kftsm_ma_pct_band","kftsm_ma_tr_band","kftsm_triple_smooth","kftsm_vol_breakout","kftsm_keltner","kftsm_hh_ma","kftsm_hh_cross","kftsm_hh_channel","kftsm_mod_3ma","kftsm_4_9_18","kftsm_month_end","kftsm_hirsch"]))) || reviewed_adaptive_rule(def)
        || (def.book=="spmt" && crate::books::spmt::reviewed_daily(def.id))
        || (def.book=="vixr" && crate::books::vixr::reviewed_daily(def.id))
        || (def.book=="ptjmt" && crate::books::ptjmt::reviewed_daily(def.id))
        || (def.book==crate::books::ss::BOOK && crate::books::ss::reviewed_daily(def.id))
        || (def.book=="btp" && crate::books::btp::reviewed_daily(def.id))
        || (def.book==crate::books::cwin::BOOK && crate::books::cwin::reviewed_daily(def.id))
        || (def.book==crate::books::ws5::BOOK && crate::books::ws5::reviewed_daily(def.id))
        || (def.book==crate::books::jctra::BOOK && def.id=="jctra_joint_high") // R4 #1210: DJI and DIA
        || (def.book==crate::books::ats::BOOK && crate::books::ats::reviewed_daily(def.id))
        || (def.book==crate::books::ccl08::BOOK && crate::books::ccl08::reviewed_daily(def.id))
        || (def.book==crate::books::alpha::BOOK && def.id=="alpha_trend_6m")
        || newrules_misc(def)
        || hfm_otvt_reviewed(def)
        || (def.book=="chbta2" && member(def.id,&["ch_bta2_ma_stack","ch_bta2_65sma_ravi"]))
        || (def.book=="sbma" && member(def.id,&["sbma_sma50_long","sbma_x_5s20s"]))
        || (def.book=="radge" && def.id=="radge_oc_long")
        || (def.book=="bllstr" && crate::books::bllstr::reviewed_daily_index(def.id))
        || (def.book=="sbma" && crate::books::sbma::next_reviewed_stock_rule(def.id))
        || (def.book=="sbma" && crate::books::sbma::four_reviewed_stock_rule(def.id))
        || (def.book=="kfsc" && crate::books::kfsc::reviewed_stock_rule(def.id))
        || (def.book=="kfsc" && crate::books::kfsc::reviewed_momentum_rule(def.id))
        || (def.book=="kfsc" && crate::books::kfsc::reviewed_hv_rule(def.id))
        || (def.book=="ehrs" && crate::books::ehrs::reviewed_sinetrend(def.id))
        || (def.book=="elcim" && def.id==crate::books::elcim_account::ID)
        || (def.book=="elcim" && def.id==crate::books::elcim_plan::PLAN)
        || (def.book=="hbiab" && crate::books::hbiab_reviewed::reviewed(def.id))
        || reviewed_kestner_stock(def)
        || bernstein_g1_reviewed(def)
        || schwager_reviewed(def) // Schwager block
        || elder_reviewed(def) // Elder block
        || pring_reviewed(def) // Pring block
        || admission(def).is_some() // per-book ADMISSION table (books/<module>.rs, collected by build.rs)
        || schaap_reviewed(def) // Schaap block
        || dgagne_reviewed(def) // Dave Gagné block
        || downs_reviewed(def) // Walter T. Downs block
        || k2_reviewed(def) // overnight K2 block (Lowry, Wooding)
        || a2_reviewed(def) // day lane A2 block (Ribakov, Dorfman, Deaton)
        || lanec_reviewed(def) // Lane C singles block
        || lanec2_reviewed(def) // Lane C2 singles block
        || tk1_reviewed(def) // titles K1 block
        || landry_reviewed(def) // Landry block
        || hirsch_reviewed(def) // Hirsch block
        || gregoriou_reviewed(def) // Gregoriou block
        || bernstein_g2_reviewed(def)
        || jb_g3_reviewed(def)
        || lwilliams_reviewed(def) // Larry Williams block
}
// ---- Bernstein g2: 30 Days to Market Mastery (jb30d), The Ultimate Day Trader (jbudt), The Compleat Day Trader II (jbcdt2).
// Reviewed 22 Oct 2026 (authors/bernstein/agents/<work>, independent ledgers in authors/bernstein/g2-admission).
pub fn bernstein_g2_reviewed(def:&StrategyDef)->bool {
    use crate::books::{jb30d,jbudt,jbcdt2};
    (def.book==jb30d::BOOK && jb30d::reviewed_daily(def.id)) || (def.book==jbudt::BOOK && jbudt::reviewed_daily(def.id)) || (def.book==jbcdt2::BOOK && jbcdt2::reviewed_daily(def.id))
}
fn bernstein_g2_spx_points(id:&str)->bool {crate::books::jb30d::SPX_POINTS.contains(&id) || crate::books::jbcdt2::SPX_POINTS.contains(&id)}
macro_rules! BERNSTEIN_G2_ANY_LABEL {()=>{"Jake Bernstein tested these rules on S&P 500 futures (and showed some on stocks). Runs on actual indices, ETFs and stocks, US and India, are a declared application, not the author's test. The rules use no dollar or point amounts (stop-entry ticks are the instrument's real tick: 0.05 on NSE, 0.01 in the US). Cash-index shorts are hypothetical. Daily-bar conventions: stops fill at the open when the market gaps through them, otherwise at the stop price; where the order of prices inside a day matters the bar is read open, nearer extreme, other extreme, close. NIFTY opens before late 2010 lie close to the previous close (official data, kept). No futures dollars or book results are reproduced."}}
macro_rules! BERNSTEIN_G2_SPX_LABEL {()=>{"Jake Bernstein's stop (and entry offsets) are dollar amounts on one S&P 500 futures contract, which the vault converts to S&P points (30 Days: $250 a point, p.16/p.44; Compleat Day Trader II: $500 a point). Those points mean the same thing only on the S&P 500 itself, so this rule runs on actual SPX only, as a declared application of the futures rule to the cash index; other indices, ETFs and stocks are held. SPX opens are real only from 2014, so earlier start dates are refused. No futures dollars or book results are reproduced."}}
/// Jenkins rules stated in S&P points / US stock cents or on the US quarterly expiry (lane K1, R4 #1056).
fn jenkbr_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if def.id=="lzlvr_resume_plain" && !stock_us.unwrap_or(!ticker.starts_with("NIFTY")) { // R4 #1302
        return Some(Issue{status:"needs_data",note:format!("Leizman's Resume Trend buys 1/8 of a US dollar past yesterday's close: US stocks and ETFs only. {ticker} is outside that scope; no result is published.")});
    }
    (crate::books::jenkbr::US_ONLY.contains(&def.id) && !stock_us.unwrap_or(!ticker.starts_with("NIFTY")))
        .then(|| Issue{status:"needs_data",note:"Jenkins states this rule for US markets (S&P point and US cent steps, US quarterly expiry): no result is published on Indian symbols.".into()})
}
/// `stock_us`: None = not an individual stock; Some(true) = a US stock; Some(false) = Indian or unknown market.
fn bernstein_g2_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !bernstein_g2_reviewed(def) {return None;}
    if bernstein_g2_spx_points(def.id) && ticker!="SPX" {
        return Some(Issue{status:"needs_data",note:format!("{} {ticker} is outside that scope; no result is published.",BERNSTEIN_G2_SPX_LABEL!())});
    }
    let us=stock_us.unwrap_or(!ticker.starts_with("NIFTY"));
    if crate::books::jbcdt2::US_ONLY.contains(&def.id) && !us {
        return Some(Issue{status:"needs_data",note:format!("The pre-holiday day trade (Compleat Day Trader II pp.68-69) buys the day before a US market holiday (Merrill's list: Good Friday, Memorial Day, July 4, Labor Day, Thanksgiving, Christmas, New Year's). Indian markets keep a different holiday calendar, so the rule runs on US indices, ETFs and stocks only. {ticker} is outside that scope; no result is published.")});
    }
    None
}
// ---- end Bernstein g2
// ---- Bernstein (bernstein-g3): Stock Market Strategies That Work, Strategies for the Electronic Futures Trader,
// Hot Stock Market Strategies. Admission only; reviewed in authors/bernstein/bernstein-g3-REPORT.md. ----
pub fn jb_g3_reviewed(def:&StrategyDef)->bool {
    (def.book==crate::books::jbsmsw::BOOK && crate::books::jbsmsw::reviewed_daily(def.id))
        || (def.book==crate::books::jbhsms::BOOK && crate::books::jbhsms::reviewed_daily(def.id))
        || (def.book==crate::books::jbeft::BOOK && crate::books::jbeft::reviewed_daily(def.id))
        || (def.book==crate::books::jbtywr::BOOK && crate::books::jbtywr::reviewed_daily(def.id))
        || (def.book==crate::books::jbtifm::BOOK && crate::books::jbtifm::reviewed_daily(def.id))
        || (def.book==crate::books::jbhpp::BOOK && crate::books::jbhpp::reviewed_daily(def.id))
}
fn t2w_money_flow(def:&StrategyDef)->bool {def.book=="t2w" && matches!(def.id,"t2w_ste"|"t2w_ste_aggr"|"t2w_rvt")}
fn jb_g3_gap(def:&StrategyDef)->bool {def.book==crate::books::jbhsms::BOOK && (crate::books::jbhsms::gap_rule(def.id) || def.id=="jbhsms_fri_mon")} // US dollars per share
macro_rules! JBSMSW_LABEL {()=>{"The book applies these methods to individual stocks; index and ETF runs (US and India) are a declared application, not the authors' test."}}
macro_rules! JBHSMS_KD_LABEL {()=>{"Calendar trade printed for one market (S&P futures, the Dow or one US stock); the same dates on any other index, ETF or stock (US and India) are a declared application, not the author's test."}}
const JBSMSW_BASIS:&str="Stock Market Strategies That Work (Jake & Elliott Bernstein, 2002): MOM/MA 28 (ch.10, pp.129-133) and the MAC pullback (ch.8, pp.95-112), reviewed against the book with independent chronological ledgers (authors/bernstein, bernstein-g3). Actual stocks are the book's instrument; actual index/ETF runs are a declared application. Close fills for MOM/MA; the MAC buy (sell) limit at yesterday's channel line fills at the open when price gaps through it; the 10% closing stop is the labelled alternative (off by default). The authors' discretionary overrides in the narrated trades are not modelled. No book performance is reproduced (none is printed).";
const JBHSMS_KD_BASIS:&str="Hot Stock Market Strategies (Bernstein, 2005), ch.7 key-date seasonal trades (pp.104-134): buy the close of the first trading day on or after the entry date, sell the close of the first trading day on or after the exit date, close-only stop at the printed % below the entry close. Reviewed with independent chronological ledgers (authors/bernstein, bernstein-g3). The book's records are March/June/September S&P futures, the Dow Jones Industrial Average and eight US stocks; the S&P trades run on the cash S&P 500 (SPX) or SPY, the Dow trades on DJI, the stock trades on the named stock (old Alcoa = HWM in the vault's data). Every other index, ETF or stock (US and India, same calendar dates) is a declared application. Two S&P dates (Feb 26, Mar 1) win two of 22 trades fewer on SPX than on the book's futures (small trades flip sign on the futures basis); they are admitted with that difference disclosed.";
const JBHSMS_GAP_BASIS:&str="Hot Stock Market Strategies (Bernstein, 2005), ch.6 gap trade (pp.78-95) with the printed IBM (Tables 6.1, 6.2) and EBAY (Table 6.3) inputs, reviewed with independent chronological ledgers (authors/bernstein, bernstein-g3). The gap sizes and penetrations are US cents per share, so this runs on actual US stocks only; on rupee-priced stocks, indices or ETFs the cents have no meaning and no result is published. Vault US stock prices are split/dividend-adjusted (not independently verified), so the cent amounts are a slightly different fraction of early prices than in the book's 2000-2004 test. Daily-bar convention for the entry-day stop (bar path) is declared [Not from the book].";
const JBTYWR_BASIS:&str="Bernstein seminar material: the Dow Jones key-date seasonals of Trade Your Way to Riches Now! (MBH, 1996) Figs 4-3 and 4-4 (enter and exit on the close of the printed dates, 5% closing stop) and of High Probability Patterns and Rule Based Trading (2010) slide p.101 (Oct 26 to Jan 10, 9% stop), and the crude-oil outside-day pattern of Figs 1-7/1-8 (buy the close of day 3 after an outside day when it closes above the outside day's high; sell on the close of day 60 or on a 6% closing stop). Reviewed with independent chronological ledgers (authors/bernstein, bernstein-g3). The Dow trades are the DJIA's own record (compared on DJI); every other index, ETF or stock (US and India) is a declared application. The outside-day pattern was tested on crude oil futures with overlapping positions; here one position at a time on any index, ETF or stock is a declared application, not the author's test.";
const JBTIFM_BASIS:&str="Trading the International Futures Markets (Bernstein, 2000), Appendix III TradeStation code: the 2000ST range breakout (p.298-299; stop and reverse at the close plus/minus 0.62 x the 3-bar average true range in the direction of 28-bar momentum versus its value 10 bars earlier; tested on daily FTSE-100 futures, Fig 10.2) and the 9/18 moving-average crossover (p.307; stop and reverse on the close; shown on a monthly CAC-40 chart, run here on daily bars). Reviewed with independent chronological ledgers (authors/bernstein, bernstein-g3). Index, ETF and stock runs (US and India) are a declared application, not the author's test; cash-index shorts are hypothetical exposure. The 2000ST stop orders fill at the open when the market gaps through them, so SPX/NDX/DJI windows start where those opens are real.";
const JBEFT_BASIS:&str="Strategies for the Electronic Futures Trader (Bernstein, 2000), ch.8 S&P day-of-week system (pp.126-132): buy (sell) stop a few ticks beyond the setup day's high (low), exit on the stop or the first profitable opening. The offsets and stops are S&P 500 index points of the futures contract, so the rule runs only on the S&P 500 cash index (SPX) as a declared application of the futures rule, and only from 2014-01-01, where the vault's SPX opens are real (earlier opens repeat the previous close). SPY (one tenth of the index), other indices and stocks would need rescaled amounts that the book does not give; no result is published there. The book's 1997-99 and 1982-97 records cannot be re-run on real opens and are not reproduced.";
fn jb_g3_symbol_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    // R4 #240: target and stop fall on one day in more than 5 % of trades here (authors/conv-1123/codes-sdtcp/ref1.py)
    if (def.id=="sdtcp_wr7od" && matches!(ticker,"QQQ"|"NDX"|"NIFTY 50")) || (def.id=="sdtcp_matching" && matches!(ticker,"NIFTYMIDCAP100"|"NIFTY MIDCAP 100")) || (def.id=="sdtcp_fractal" && matches!(ticker,"SPY"|"IWM"|"SPX")) || (def.id=="sdtcp_spike_ledge" && ticker=="DIA") || (def.id=="sdtcp_fib_bands" && matches!(ticker,"SPY"|"QQQ"|"DIA"|"SPX"|"NDX"|"DJI"|"NIFTY 50")) {return Some(Issue{status:"not_testable",note:"Not published here: the target and the stop are both inside one day in more than 5 % of trades, and daily prices do not show which came first.".into()});}
    if def.id=="gunnreg_roc_band" && ticker!="SPX" {
        return Some(Issue{status:"needs_data",note:format!("R4 #1271: the 10% rate-of-change cut-off is the book's S&P 500 example, so the card runs on SPX only, not on {ticker}.")});
    }
    if def.book==crate::books::jbeft::BOOK && crate::books::jbeft::reviewed_daily(def.id) && ticker!="SPX" {
        return Some(Issue{status:"needs_data",note:format!("The S&P day-of-week system's entry offsets and stop are S&P 500 index points (futures contract), so it runs only on the S&P 500 index (SPX, from 2014 where opens are real). On {ticker} those point amounts would not mean what the book meant; no result is published.")});
    }
    None
}

/// Connors rules coded from the full-source readers (connors/newrules-misc, 2026-10-21): HPETF seminar RSI 14 TPS,
/// STSTW VIX RSI, ETF Sweet Spot 2nd-signal variation, Alvarez Factor S&P-down-days filter.
pub fn newrules_misc(def:&StrategyDef)->bool {
    (def.book==crate::books::hpetf::BOOK && crate::books::hpetf::reviewed_daily(def.id))
        || (def.book==crate::books::ststw::BOOK && crate::books::ststw::reviewed_daily(def.id))
        || (def.book=="etfss" && crate::connors::ETFSS_REVIEWED.contains(&def.id))
        || (def.book==crate::books::afactor::BOOK && crate::books::afactor::REVIEWED_DAILY.contains(&def.id))
}
macro_rules! NEWRULE_ANY_LABEL {()=>{"Index, ETF and stock runs: the source trades US ETFs; actual indices and actual stocks are a declared application (user rule 21 Oct 2026), not the author's test. Close-only rule: no price, volume or tick filter to adapt."}}
pub fn ststw_symbol_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    use crate::books::ststw;
    if open_all(def) {return open_all_symbol_issue(def,ticker,None);} // open-all block (Indian stocks are refused by check_native)
    if def.book!=ststw::BOOK || !ststw::reviewed_daily(def.id) || ststw::admitted_symbol(def.id,ticker) {return None;}
    Some(Issue{status:"needs_data",note:format!("The VIX RSI Strategy (Short Term Trading Strategies That Work p.96-98) times the S&P 500 on SPY or the SPX and reads today's VIX open. This review admits SPX and SPY with the CBOE VIX only: India VIX opens repeat the previous close, so the rule cannot be read on NIFTY. {ticker} is outside that reviewed scope; no result is published.")})
}
/// Figure A.7 is an index example, distinct from the reviewed stock/ETF batch.
pub fn reviewed_dema_index(def:&StrategyDef)->bool {
    def.book=="hbqts" && crate::books::hbqts::reviewed::is_dema_index(def.id)
}
fn dema_index_symbol_issue(def:&StrategyDef,ticker:&str,selected:&str)->Option<Issue> {
    if reviewed_dema_index(def) && !(selected=="index" && matches!(ticker,"SPX"|"NIFTY 50")) {
        return Some(Issue{status:"needs_data",note:"QTS Figure A.7 printed324 illustrates the S&P500 cash index. This review admits actual SPX and the separately declared actual NIFTY 50 cash-index adaptation only. Other indices, stocks, ETFs, derivatives and baskets do not inherit source or numerical review.".into()});
    }
    None
}
fn vixr_symbol_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    if def.book!="vixr" || !crate::books::vixr::reviewed_daily(def.id) || crate::books::vixr::admitted_symbol(def.id,ticker) {return None;}
    Some(Issue{status:"needs_data",note:format!("Trading Connors VIX Reversals traded S&P futures on the CBOE VIX. This review admits actual SPX and SPY with the CBOE VIX, and NIFTY 50 with India VIX only for CVR 2, 3 and 6 (rules that do not read the VIX open or fixed VIX-point thresholds). {ticker} is outside that reviewed scope; no result is published.")})
}
fn spmt_symbol_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    use crate::books::spmt;
    if def.book!=spmt::BOOK || !spmt::reviewed_daily(def.id) || spmt::admitted_symbol(def.id,ticker) {return None;}
    Some(Issue{status:"needs_data",note:format!("The S&P Market Timing Course signals on SPY with the CBOE VIX and NYSE TRIN/advancers. This review admits SPX and SPY (CBOE VIX, NYSE breadth) and NIFTY 50 (India VIX for the close-only VIX rules; the NSE TRIN / advancing-issues runs are held, thresholds not calibrated for India) as a declared application; VIX (2) and VIX (7) read the VIX open: on NIFTY 50 they run on real India VIX opens built from 1-minute data. {ticker} is outside that reviewed scope; no result is published.")})
}
fn ptjmt_symbol_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    if def.book!="ptjmt" || !crate::books::ptjmt::reviewed_daily(def.id) || crate::books::ptjmt::admitted_symbol(def.id,ticker) {return None;}
    Some(Issue{status:"needs_data",note:format!("PTJ Market Timing traded S&P 500 futures on the OEX VIX and NYSE breadth. This review admits actual SPX and SPY for the VIX and NYSE-breadth rules, NIFTY 50 with India VIX for CVR II and III only; the NSE-breadth twin cards run on the held NSE breadth (R4 #340, labelled UNVERIFIED). {ticker} is outside that reviewed scope; no result is published.")})
}
fn ss_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    use crate::books::ss;
    if def.book!=ss::BOOK || !ss::reviewed_daily(def.id) || native_stock || ss::admitted_symbol(def.id,ticker) {return None;}
    Some(Issue{status:"needs_data",note:format!("Street Smarts traded futures (and stocks for some setups). This review admits SPX, NDX, DJI, SPY, NIFTY 50 and NIFTYBANK for the futures setups; the A/D Market Buster only on SPX/SPY with NYSE breadth (the NSE-breadth twin card runs on NIFTY indices, R4 #340, labelled UNVERIFIED). {ticker} is outside that reviewed scope; no result is published.")})
}
fn ws5_symbol_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    use crate::books::ws5;
    if def.book!=ws5::BOOK || !ws5::TIMING.contains(&def.id) || ws5::admitted_symbol(def.id,ticker) {return None;}
    Some(Issue{status:"needs_data",note:format!("The 2003 seminar times the S&P 500 (SPX signal, SPY/S&P traded); its Non-VIX thresholds for NDX, XBD and SOX differ from the default. This review admits actual SPX and SPY (CBOE VIX) and NIFTY 50 (India VIX) as a declared application. {ticker} is outside that reviewed scope; no result is published.")})
}
/// `stock_us`: None = not an individual stock; Some(true) = a US stock (CBOE VIX); Some(false) = other or unknown market.
fn ats_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    use crate::books::ats;
    if def.book!=ats::BOOK || !ats::reviewed_daily(def.id) {return None;}
    let ok=match stock_us {Some(us)=>def.id!="ats_cvr_equities" || us, None=>ats::admitted_symbol(def.id,ticker)};
    if ok {return None;}
    Some(Issue{status:"needs_data",note:format!("Connors on Advanced Trading Strategies traded S&P 500 futures and US stocks. This review admits SPX and SPY for the CVR I, NYSE TRIN and NYSE breadth rules, also NIFTY 50 with India VIX for CVR II and III (the NSE TRIN / NSE breadth twin cards run on the held NSE breadth, R4 #340, labelled UNVERIFIED), SPX/NDX/DJI/SPY/NIFTY 50/NIFTYBANK for the HV Thrust, and CVR I on stocks only for US stocks and US indices/ETFs with the CBOE VIX (CVR I reads the VIX open; India VIX opens repeat the previous close). {ticker} is outside that reviewed scope; no result is published.")})
}
/// Hedge Fund Manager CHADTP and the PTJ Options & Volatility CVR I sides / HV Thrust (connors/hfm-admission).
fn hfm_otvt_reviewed(def:&StrategyDef)->bool {
    (def.book==crate::books::hfm::BOOK && crate::books::hfm::reviewed_daily(def.id)) || (def.book==crate::books::otvt::BOOK && crate::books::otvt::reviewed_daily(def.id))
}
fn hfm_otvt_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !hfm_otvt_reviewed(def) || crate::books::hfm::admitted_symbol(def.id,ticker) || crate::books::otvt::admitted_symbol(def.id,ticker) {return None;}
    if def.id=="hfm_ndxspx" && stock_us==Some(true) {return None;} // D1 CUD-06: US stocks with the NDX-vs-SPX signal (declared application)
    Some(Issue{status:"needs_data",note:format!("Investment Secrets of a Hedge Fund Manager and the PTJ Options & Volatility Trading volume traded S&P 500 futures. This review admits CHADTP on NYSE breadth for SPX and SPY (the NSE-breadth CHADTP twin runs on the NIFTY indices, R4 #340, labelled UNVERIFIED), NDX-SPX (NASDAQ 100 vs S&P 500 signal) for SPX, SPY, DJI, QQQ, IWM, MDY and US stocks only, CVR I buys / sells for SPX and SPY with the CBOE VIX (CVR I reads the VIX open; India VIX opens repeat the previous close), and the HV Thrust for SPX/NDX/DJI/SPY/NIFTY 50/NIFTYBANK. {ticker} is outside that reviewed scope; no result is published.")})
}
/// R4 #340 (16 Nov 2026): the NSE breadth / TRIN mappings of the NYSE-calibrated Connors rules are no longer held. They run
/// on the real held NSE breadth (extra_data/india) with the book's NYSE thresholds as a labelled declared adaptation, UNVERIFIED.
/// (The 21 Oct 2026 hold said NSE breadth is not calibrated: TRIN median 0.70 vs NYSE 0.93.) Kept as a hook for ch_ntt_to_buy_nse.
pub fn nse_breadth_held(def:&StrategyDef,_ticker:&str)->Option<Issue> {
    let held=false; // ch_ntt_to_buy_nse released by lane N1 (R4 #340, 17 Nov 2026)
    held.then(||Issue{status:"needs_data",note:"Held: this rule uses the book's NYSE TRIN/advance-decline thresholds; NSE breadth behaves differently (e.g. TRIN median 0.70 vs NYSE 0.93; fires 2-3x more often), so the thresholds are not calibrated for India. Not published until recalibrated and reviewed.".into()})
}
pub const NSE_BREADTH_LABEL:&str="The book traded S&P 500 futures on NYSE breadth (TRIN / advances and declines) with NYSE-calibrated thresholds. Here the signal is read from the real NSE breadth the vault holds (extra_data/india) with the book's thresholds unchanged. NSE breadth behaves differently (TRIN median 0.70 vs NYSE 0.93; it fires 2-3x more often), so this is a declared adaptation, not the author's test, and it is UNVERIFIED.";
pub fn nse_breadth(def:&StrategyDef)->bool {matches!(def.id,"ats_trin_thrust_nse"|"ats_padi_nse"|"ptjmt_trin_reversals_nse"|"ptjmt_trin_reversals_20_nse"|"ptjmt_trin_thrusts_nse"|"ptjmt_padi_nse"|"ss_ad_market_buster_nse"|"ss_arms_index_5ma_nse"|"hfm_chadtp_nse"|"spmt_trin_1"|"spmt_trin_2"|"spmt_trin_3"|"spmt_trin_4"|"spmt_trin_5"|"spmt_nyse_adv")}
/// IN1 / R4 #347: count-threshold NSE twins carry their own MEASURED firing rates (1999-11-09..2020-02-10 overlap, NSE vs NYSE), not the generic "fires 2-3x more often".
pub fn nse_count_label(def:&StrategyDef)->Option<&'static str> {Some(match def.id {
    "ch_ntt_to_buy_nse"=>"The book tested the thrust-oscillator buy (21-day SMA of TO below -0.3, then above its 13-day EMA) on NYSE breadth and the DJIA (Table 6.2). Here TO is built from the real NSE advances, declines and volumes (extra_data/india) with the -0.3 level unchanged (R4 #347). Measured over 1999-11-09 to 2020-02-10: the 21-day SMA is below -0.3 on 2.9% of NSE days against 0.6% of NYSE days, and the buy fires 40 times on NSE (1.97 a year) against 11 times on NYSE (0.54 a year). A declared adaptation, not the author's test, UNVERIFIED.",
    "apmacd_ad_stay_nse"=>"The book tested the 19-39 MACD of the NYSE advance-decline line against +450 issues. Here the line is built from the real NSE advances and declines (extra_data/india) with +450 unchanged (R4 #347: a count of issues, applied unchanged). Measured, the signal differs: MACD above +450 on 9.6% of NSE days (5.8% over the 1999-11 to 2020-02 overlap) against 68.5% of NYSE days over the same overlap. A declared adaptation, not the author's test, UNVERIFIED.",
    "apsmts_ad_obos_nse"=>"The book used the 10-day total of NYSE advances minus declines with +-2,000 lines. Here the total is built from the real NSE advances and declines (extra_data/india) with the lines unchanged (R4 #347). Measured over 1999-11-09 to 2020-02-10: above +2,000 on 6.0% of NSE days against 42.2% of NYSE days; below -2,000 on 20.8% against 19.6%. A declared adaptation, not the author's test, UNVERIFIED.",
    "scarms_265_nse"=>"The article bought the S&P 500 on NYSE TRIN of 2.65 or higher. Here the signal is the real NSE TRIN (extra_data/india) with 2.65 unchanged (R4 #347). Measured over 1999-11-09 to 2020-02-10: TRIN at or above 2.65 on 166 NSE days (3.3%) against 140 NYSE days (2.7%). A declared adaptation, not the author's test, UNVERIFIED.",
    "scwtrin_wtrin10_nse"=>"The article timed the S&P 500 with WTRIN10 built from NYSE advances, declines and volume. Here it is built from the real NSE series (extra_data/india) with the 20 / 80 levels unchanged (R4 #347). Measured over 1999-11-09 to 2020-02-10: WTRIN10 below 20 on 19.7% of NSE days against 18.7% of NYSE days, above 80 on 15.9% against 16.5%. A declared adaptation, not the author's test, UNVERIFIED.",
    _=>return None})}
/// R4 #306: the thrust-oscillator buy reads NYSE breadth, so it runs only on the US indices/ETFs in its gate list
/// (SPX, SPY, DJI, DIA, NDX, QQQ): never on an Indian instrument or a single stock.
fn chntt_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    if !(def.book==crate::books::chntt::BOOK && def.id=="ch_ntt_to_buy") {return None;}
    let allowed=crate::gate::get(def.id).and_then(|g|g.allowed).unwrap_or(&[]);
    (native_stock || !allowed.contains(&ticker)).then(||Issue{status:"not_testable",note:format!("Not published on {ticker}. Chande & Kroll's thrust-oscillator buy reads NYSE breadth and runs only on the US indices and ETFs {} (R4 #306); not on Indian instruments or single stocks.",allowed.join(", "))})
}
fn reviewed_adaptive_rule(def:&StrategyDef)->bool {
    def.book=="kftsm" && member(def.id,&["kftsm_kama","kftsm_adapt_exp","kftsm_vidya","kftsm_adapt_r2","kftsm_adapt_rsi","kftsm_swg","kftsm_swing","kftsm_raschke_first_cross","kftsm_outside_day","kftsm_fc_bb_abx","kftsm_season_windows","kftsm_nofri","kftsm_directional_parabolic","kftsm_regression_channel"])
}

#[cfg(test)]
mod short_course_policy_tests {
    use super::*;
    #[test]
    fn season_windows_run_on_its_three_instruments_only() {
        let d=crate::books::kftsm::catalogue().into_iter().find(|d|d.id=="kftsm_season_windows").unwrap();
        assert!(check(&d,"Heating oil (Norgate &HO)",false).is_none());
        for t in ["SPX","AAPL","Corn (Norgate &ZC)"] {assert!(check(&d,t,false).is_some(),"{t}");}
    }
    #[test]
    fn literal_momentum_applications_admit_only_exact_stock_ids() {
        for &id in crate::books::kfsc::MOMENTUM_STOCK_IDS {
            let d=crate::books::kfsc::catalogue().into_iter().find(|d|d.id==id).unwrap();assert!(reviewed_cash_rule(&d));
            assert_eq!(policy(&d).allowed_types,&["index","etf","individual_stock"]);assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            assert!(metadata_json(&d).contains("source_convention"));
            for symbol in ["NIFTY 50","SPX","SPY","QQQ"] {assert!(check(&d,symbol,false).is_none());}
            let mut other=d;other.book="kftsm";assert!(!reviewed_cash_rule(&other));
        }
        let d=crate::books::kfsc::catalogue().into_iter().find(|d|d.id=="kfsc_stoch").unwrap();assert!(reviewed_cash_rule(&d)&&!crate::books::kfsc::reviewed_momentum_rule(d.id)); // R2E: admitted by kfsc::ADMISSION_STOCH (R4 #297)
    }
    #[test]
    fn exact_short_course_rules_require_actual_stocks_and_do_not_widen_other_sources() {
        for &id in crate::books::kfsc::REVIEWED_STOCK_IDS {
            let d=crate::books::kfsc::catalogue().into_iter().find(|d|d.id==id).unwrap();
            assert!(reviewed_cash_rule(&d));let p=policy(&d);assert_eq!(p.allowed_types,&["index","etf","individual_stock"]);
            assert!(p.source_basis.contains("source convention"));assert!(p.source_basis.contains("idealized"));
            assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            for symbol in ["NIFTY 50","SPX","SPY","QQQ"] {assert!(check(&d,symbol,false).is_none());}
            let mut wrong=d;wrong.book="kftsm";assert!(!reviewed_cash_rule(&wrong));
        }
        for id in [] as [&str;0] { // kfsc_stoch admitted by lane R2E (kfsc::ADMISSION_STOCH, R4 #297)
            let d=crate::books::kfsc::catalogue().into_iter().find(|d|d.id==id).unwrap();
            assert!(!reviewed_cash_rule(&d));assert_eq!(policy(&d).requirement,"source_review_required");
        }
    }
}

/// Reviewed keys include both the book and the exact rule identifier. Adding a
/// method to a familiar book cannot inherit admission without a source review.
pub fn policy(def:&StrategyDef)->Policy {
    let mut p=base_policy(def);
    if crate::futures::is_dual(def.id) {p.source_basis=crate::futures::dual_basis(def.id,p.source_basis);} // R4 #367 (2): the futures-contract adaptation label shows on the card
    if crate::fut1::REOPEN.contains(&def.id) {p.source_basis=crate::fut1::basis(def.id,p.source_basis);} // R4 #416: the FUT1 adaptation label (roll, window, reference) shows on the card
    // Never reopens a rule that base_policy holds for source review.
    if open_instrument_label(def).is_some() && p.requirement!="source_review_required" {
        p.requirement="index_etf_or_stock";p.allowed_types=&["index","etf","individual_stock"];
        p.preferred_basket=Some("nifty50");p.market_adaptation=true;
    }
    // R4 #376/#1073: re-opened on the Nifty indices but never source-admitted. Not a reviewed_cash_rule, so the gate withhold still applies everywhere else.
    if matches!(def.id,"masmt_vakkur_may_oct"|"mjlbb_mae3_50") && p.requirement=="source_review_required" {p.requirement="index";p.allowed_types=&["index"];}
    if t2w_money_flow(def) {p=stock("Swing Traders Edge / RVT manuals: a US stock-universe method with a dollar money-flow floor (R4 #759).");}
    if def.id=="elcim_plan_a" {p=stock("Come Into My Trading Room pp.259-260: a stock trading plan (Dow-type stocks), run on real US stocks (R4 #1180).");p.preferred_basket=Some("us_dow30");}
    if def.id=="jcmtt_high_fade" {p=stock("Mastering the Trade pp.40-42: a setup the author uses on individual stocks; its 25-cent stop is a US dollar amount (R4 #1044).");p.preferred_basket=Some("us_sp500");}
    p.native_currency_constraint=match (def.book,def.id) {
        ("jcmtt","jcmtt_high_fade")=>Some("Mastering the Trade p.41 places the stop 25 cents above the all-time high on a US stock. Cents are not converted to rupees (R4 #1044)."),
        ("t2w","t2w_ste"|"t2w_ste_aggr"|"t2w_rvt")=>Some("The manual requires 20-day money flow above a fixed US dollar amount (STE $4,000,000; RVT $5,000,000) on US stocks. A dollar amount is not converted to rupees (R4 #759.1)."),
        ("afactor","afactor_baseline"|"afactor_spx_down")=>Some("Alvarez Factor workbook p.13 filters the previous stock close above USD 10. The runner compares a literal price parameter with the INR close, which is not the same economic filter."),
        ("jc5dm","jc5dm_long")=>Some("Five Day Momentum p.10 requires the US stock price above USD 50 and pp.11-12 use a 1/16 USD stock tick. The runner's literal values do not establish an INR threshold or the actual NSE stock tick."),
        ("jc5dm","jc5dm_short")=>Some("Five Day Momentum p.10 requires the US stock price above USD 40 and pp.11-12 use a 1/16 USD stock tick. The runner's literal values do not establish an INR threshold or the actual NSE stock tick."),
        ("r3r4","r3r4_lowprice"|"r3r4_lowprice_scale")=>Some(R3R4_LOWPRICE_HELD),
        ("ats","ats_cbp")=>Some("Advanced Trading Strategies Chapter 11 filters US momentum stocks above USD 20. The executable min_price parameter is compared directly with INR stock prices; a local currency specification is missing."),
        ("ats","ats_15min_adx_breakout_equities")=>Some("Advanced Trading Strategies p.164 requires a US equity price above USD 40 and stock execution ticks. Comparing a literal min_price with INR prices or substituting a generic tick does not preserve this source rule."),
        ("p_tools_tactics","pvtt_key_buy")=>Some("Tools & Tactics Ch.14-15 use US stocks at $20-$40 with a 1/8 USD buy offset, 1/16 USD stop offsets and a $1 break-even rule. The runner's literal USD amounts do not establish an INR offset or the NSE tick."),
        ("fgsmc","fgsmc_mom60"|"fgsmc_day30"|"fgsmc_stoch_pullback")=>Some("The Stock Market Course screens US stocks; this card runs on real US stocks only (R4 #1192)."),
        ("elcim","elcim_plan_a")=>Some("Trading Plan A (Come Into My Trading Room p.259) is for US stocks and is run on real US stocks only (R4 #1180)."),
        ("jbhsms","jbhsms_fri_mon")=>Some("Friday-Monday (Bernstein, Hot Stock Market Strategies ch.8): the entry penetration and the dollar stop are US amounts per share; no INR version is given."),
        _ if jb_g3_gap(def)=>Some("Hot Stock Market Strategies Tables 6.1-6.3 give the gap sizes and penetrations in US cents per share (IBM, EBAY). Cents cannot become rupees; no INR version is given."),
        _=>None,
    };
    if p.native_currency_constraint.is_some(){p.source_price_unit=Some("USD");}
    p.source_basis=crate::fut1::day_note(def.id,p.source_basis); // R4 #674
    p.source_basis=crate::connors::raw_signals_note(def.id,p.source_basis); // R4 #650
    p
}
/// User decision 2026-10-21: stock rules whose only stock hold was the book's USD price filter run on US stocks
/// (the filter is applied in USD as printed); Indian stocks stay held.
pub fn usd_price_rule_on_us_stock(def:&StrategyDef,market:Market)->bool {
    market==Market::UnitedStates && (matches!((def.book,def.id),("afactor","afactor_baseline"|"afactor_spx_down")|("r3r4","r3r4_lowprice"|"r3r4_lowprice_scale")) || jb_g3_gap(def) || cbp_us(def) || t2w_money_flow(def) || def.id=="jcmtt_high_fade" || def.id=="elcim_plan_a" || matches!(def.id,"fgsmc_mom60"|"fgsmc_day30"|"fgsmc_stoch_pullback"))
}
/// The R3/R4 Low Priced rules ARE the USD 1-15 band: they run on US stocks only (refusal text for every other instrument).
pub const R3R4_LOWPRICE_HELD:&str="R3/R4 Low Priced Rules are defined by the stock closing above USD 1 and below USD 15: the dollar price band is the strategy itself, so it runs only on actual US stocks. It stays held on Indian stocks (an INR 1-15 band would be a different strategy, not the book's) and on indices/ETFs. No results are published.";
/// User decision 2026-10-21: afactor_baseline runs on Indian stocks with the USD price (> 10) filter omitted (labelled);
/// the share-volume filter (> 100,000 shares) is kept as printed.
pub fn inr_price_filter_omitted(def:&StrategyDef,market:Market)->bool {
    market==Market::India && def.book=="afactor" && crate::books::afactor::stock_rule(def.id)
}
// ---------------------------------------------------------------- Larry Williams (lwilliams author agent) 2026-10-23
// Admission only for the ids in each module's REVIEWED list (authors/lwilliams/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn lwilliams_reviewed(def:&StrategyDef)->bool { crate::books::lw_admit::reviewed(def.book,def.id) }
macro_rules! LW_SPX_LABEL {()=>{"Larry Williams' stop, target or gap size is a dollar (or point) amount on one S&P 500 futures contract (the book's own reports value it at $250 or $500 an index point, as printed). The vault keeps the same number of S&P index points, which mean the same thing only on the S&P 500 itself, so this rule runs on actual SPX only, as a declared application of the futures rule to the cash index; other indices, ETFs and stocks are held. SPX opens are real only from 2014, so earlier start dates are refused. Daily bars: stops fill at their price, or at the open when the market gaps through them; inside a day the bar is read open, nearer extreme, other extreme, close. No futures dollars or book results are reproduced."}}
macro_rules! LW_NDX_LABEL {()=>{"Larry Williams' stop is a dollar amount on one Nasdaq-100 futures contract ($100 an index point in 1996). Those points mean the same thing only on the Nasdaq-100 itself, so this rule runs on actual NDX only, as a declared application of the futures rule to the cash index; other instruments are held. NDX opens are real only from 2001, so earlier start dates are refused. Daily bars: stops fill at their price, or at the open on a gap; inside a day the bar is read open, nearer extreme, other extreme, close. No futures dollars or newsletter results are reproduced."}}
macro_rules! LW_US_LABEL {()=>{"Larry Williams timed this trade around a US market holiday on S&P 500 futures. It uses no dollar or point amounts, but Indian markets keep a different holiday calendar, so it runs on US indices, ETFs and stocks only, as a declared application; Indian instruments are held. US index opens are real only from 2014 (SPX), 2001 (NDX) and 2016 (DJI), so earlier starts are refused there. No futures dollars or newsletter results are reproduced."}}
macro_rules! LW_ANY_LABEL {()=>{"Larry Williams tested this rule on futures (mostly S&P 500 futures). Runs on actual indices, ETFs and stocks, US and India, are a declared application, not the author's test. The rule uses no dollar or point amounts. Daily bars: stops fill at their price, or at the open when the market gaps through them; inside a day the bar is read open, nearer extreme, other extreme, close. US index opens are real only from 2014 (SPX), 2001 (NDX) and 2016 (DJI), so rules that read the open refuse earlier starts there; NIFTY opens before late 2010 lie close to the previous close (official data, kept). Cash-index and stock shorts are hypothetical. No futures dollars or book results are reproduced."}}
fn lwilliams_label_of(id:&str)->&'static str {
    match crate::books::lw_admit::only_ticker(id) {Some("NDX")=>LW_NDX_LABEL!(),Some(_)=>LW_SPX_LABEL!(),None if crate::books::lw_admit::us_only(id)=>LW_US_LABEL!(),None=>LW_ANY_LABEL!()}
}
fn lwilliams_policy(def:&StrategyDef)->Option<Policy> {
    if !lwilliams_reviewed(def) {return None;}
    let label=lwilliams_label_of(def.id);
    let mut p=if crate::books::lw_admit::only_ticker(def.id).is_some() {index(label)} else {requirement("index_etf_or_stock",&["index","etf","individual_stock"],label)};
    p.market_adaptation=true; Some(p)
}
/// `stock_us`: None = not an individual stock; Some(true) = a US stock; Some(false) = an Indian or unknown stock.
fn lwilliams_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !lwilliams_reviewed(def) {return None;}
    if let Some(t)=crate::books::lw_admit::only_ticker(def.id).filter(|t|*t!=ticker) {
        let _=t; return Some(Issue{status:"needs_data",note:format!("{} {ticker} is outside that scope; no result is published.",lwilliams_label_of(def.id))});
    }
    let us=stock_us.unwrap_or(!(ticker.starts_with("NIFTY")));
    if crate::books::lw_admit::us_only(def.id) && !us {
        return Some(Issue{status:"needs_data",note:format!("{} {ticker} is outside that scope; no result is published.",LW_US_LABEL!())});
    }
    None
}
fn lwilliams_label(def:&StrategyDef)->Option<&'static str> {
    lwilliams_reviewed(def).then(||lwilliams_label_of(def.id))
}
// ---------------------------------------------------------------- end Larry Williams
// ---------------------------------------------------------------- Schwager (jscgf, jsgsta, jsats, sofmt, nmwbk) 2026-10-23
// Admission only for the listed ids (authors/schwager/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn schwager_reviewed(def:&StrategyDef)->bool {
    use crate::books::{jscgf,jsgsta,jsats,sofmt,nmwbk};
    match def.book {"jscgf"=>jscgf::reviewed(def.id),"jsgsta"=>jsgsta::reviewed(def.id),"jsats"=>jsats::reviewed(def.id),"sofmt"=>sofmt::reviewed(def.id),"nmwbk"=>nmwbk::reviewed(def.id),_=>false}
}
fn schwager_label(def:&StrategyDef)->Option<&'static str> {
    if !schwager_reviewed(def) {return None;}
    Some(match def.book {
        "jscgf"=>"A Complete Guide to the Futures Markets shows these systems on futures charts (copper, crude oil, soybeans, silver, coffee, gold and others); index, ETF and stock runs (US and India) are a declared application, not the author's test.",
        "jsgsta"=>"Getting Started in Technical Analysis shows these systems on futures and stock charts; index, ETF and stock runs (US and India) are a declared application where the book used futures.",
        "jsats"=>"The automated-trading-systems course tests its EasyLanguage systems on futures and US stocks; index, ETF and Indian stock runs are a declared application, not the course's test.",
        "sofmt"=>"The BARRA/MLM index applies this rule to 25 US futures markets with T-bill interest; single index, ETF and stock runs (US and India) are a declared application without interest.",
        _=>"Gil Blake applied the one-penny rule to a municipal bond fund's NAV; index, ETF and stock runs (US and India) are a declared application, not his trading.",
    })
}
fn schwager_policy(def:&StrategyDef)->Option<Policy> {
    if !schwager_reviewed(def) {return None;}
    let basis=match def.book {
        "jscgf"=>concat!("Schwager, A Complete Guide to the Futures Markets (2nd ed. 2017): Ch.17 original systems (p.261-277) with the Ch.9 run-day and wide-ranging-day definitions, the Ch.16 moving-average, crossover, breakout (with penetration, time-delay and thrust-day confirmation), MA-direction filter and countertrend fade systems (p.237-256), the Ch.6 moving-average turn (p.79-80), the Ch.19 six-day MA example (p.290) and the 1st edition's weekly 4-week breakout (1984, p.410), reviewed in authors/schwager/admission/SOURCE-CONTRACT.md with independent chronological ledgers. ","Close fills as the book's testing chapter assumes; next-open fills are a labelled option. Futures ticks become a labelled percentage of price. Cash-index shorts are hypothetical exposure. No futures dollars or book results are claimed."),
        "jsgsta"=>"Schwager, Getting Started in Technical Analysis (1999): Ch.14 moving-average, crossover, breakout with confirmations, MA-direction filter and countertrend fade (p.229-249), Ch.3 moving-average turn (p.47-49), Ch.6 MACD crossover (p.114) and the Ch.15 six-day MA example (p.254), reviewed in authors/schwager/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Close fills; next-open fills are a labelled option. Cash-index shorts are hypothetical exposure. No book results are claimed.",
        "jsats"=>"Jack Schwager's Guide to Winning with Automated Trading Systems (course manual and lesson manuals 2-22): the EasyLanguage breakout, crossover, momentum, gap, consecutive-close, wide-ranging-day, ATR-band, confirmation and time-exit systems, run as printed with next-open market orders, reviewed in authors/schwager/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Rules read the open: SPX/NDX/DJI start where their opens are real; NIFTY opens before 2011 are close to the prior close and are disclosed. Mirrored sell cases of printed buy cases are labelled. Cash-index shorts are hypothetical exposure. No futures dollars or course results are claimed.",
        "sofmt"=>"Schwager on Futures: Managed Trading (1996), BARRA/MLM index rule (p.82-84): monthly reading on the next-to-last trading day against the 12-month average, always in, reviewed in authors/schwager/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Average type and ties are declared readings. Cash-index shorts are hypothetical exposure; no index returns or T-bill interest are claimed.",
        _=>"Schwager, The New Market Wizards (1992), Gil Blake's one-penny fund-switching rule (p.91-93): long after an up close, cash after a down close, reviewed in authors/schwager/admission/SOURCE-CONTRACT.md with independent chronological ledgers. No fund NAVs or reported returns are claimed.",
    };
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],basis);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// ---------------------------------------------------------------- Elder (eltfl, elcim) 2026-10-23
// Admission only for the ids in each module's REVIEWED list (authors/elder/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn elder_reviewed(def:&StrategyDef)->bool {
    use crate::books::{eltfl,elcim,elsss_cards};
    match def.book {"eltfl"=>eltfl::REVIEWED.contains(&def.id),"elcim"=>elcim::REVIEWED.contains(&def.id),"elsss"=>elsss_cards::REVIEWED.contains(&def.id),_=>false}
}
const ELDER_LABEL:&str="Alexander Elder shows these rules on futures and stock charts (gold, the Nikkei, US stocks); index, ETF and stock runs (US and India) are a declared application, not the author's test. Weekly bars are calendar weeks built from the daily bars. One tick is the instrument's real tick (0.01 in the US, 0.05 on NSE). Force Index needs volume: windows without volume show a data message. Cash-index shorts are hypothetical. Elder prints no test results.";
fn elder_policy(def:&StrategyDef)->Option<Policy> {
    if !elder_reviewed(def) {return None;}
    let basis=match def.book {
        "elsss"=>"Elder, Sell and Sell Short (2008) p.67-68: buy below weekly value once the average flattens, target the value zone (his example is a US stock; R4 #1188).",
        "eltfl" if def.id=="eltfl_adx_wake"=>"Elder, Directional System ADX wake-up (Spanish edition, Vivir del trading, PDF p.172-173). No independent reference ledger and no printed result; unverified.",
        "eltfl" if def.id=="eltfl_ema_dip"=>"Elder, Trading for a Living (1993) p.125-126: trade from the side of the 13-day EMA slope, buy the dip to (sell the rally to) the average, stop beyond the latest minor low or high, break-even after a close beyond the average. No independent printed result; unverified.",
        "eltfl" if def.id=="eltfl_trendline_channel"||def.id=="eltfl_channel_quarter"=>"Elder, Trading for a Living (1993) p.92-93: buy at the rising trendline (or in the lower quarter of the channel), target at the parallel channel line, out on a close beyond the trendline; mirrored in downtrends. The minor points are a declared rule; the book draws lines by eye. No independent printed result; unverified.",
        "eltfl" if def.id=="eltfl_sperandeo_123"=>"Elder, Trading for a Living (1993) p.88-90: the Sperandeo 1-2-3 reversal (trendline break, failed retest, break of the previous minor swing). Swing and move lengths are declared rules; no exit is printed. No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_roc7"|"eltfl_ts_stoch"|"eltfl_channels")=>"Elder, Trading for a Living (1993): 7-day Rate of Change dip (p.146-148) or Slow Stochastic second screen (p.237-243) in the weekly MACD-Histogram trend, or buying below the average of a rising channel (p.249-251). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_sroc_div"|"eltfl_wmr_div"|"eltfl_fi_div")=>"Elder, Trading for a Living (1993): divergences of prices with S-ROC (p.150-151), 7-day Williams %R (p.153-155) or Force Index (p.232-233). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_channel_fade"|"eltfl_wmr_swing"|"eltfl_vol_dry"|"eltfl_vol_peak")=>"Elder, Trading for a Living (1993): fading a stalled channel breakout (p.250), Williams %R failure swing (p.155) or volume rules (p.171-172). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_common_gap"|"eltfl_exhaustion_gap"|"eltfl_half_back")=>"Elder, Trading for a Living (1993): common and exhaustion gap rules (p.97-100) or the 50 percent retracement (p.192). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_nhnl_div"|"eltfl_nhnl_flat"|"eltfl_ad_div"|"eltfl_nhnl_cross"|"eltfl_trin_div")=>"Elder, Trading for a Living (1993): New High-New Low divergences, flat-day turns and centerline crossings (p.199-200), Advance/Decline line divergences (p.207) or TRIN divergences (p.206), read from NYSE breadth (US only, to 2020). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_line_retest"|"eltfl_rectangle"|"eltfl_rsi_line"|"eltfl_two_channels")=>"Elder, Trading for a Living (1993): pullback to a broken trendline (p.92), trading inside a rectangle (p.109), RSI trendline breaks (p.166) or weekly and daily channels together (p.255). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_obv_range"|"eltfl_flat_channel")=>"Elder, Trading for a Living (1993): On-Balance Volume breakout in a trading range (p.174) or Appel's flat-channel rule (p.250). No independent printed result; unverified.",
        "eltfl" if matches!(def.id,"eltfl_head_shoulders"|"eltfl_hs_failed"|"eltfl_climax_retest"|"eltfl_channel_return")=>"Elder, Trading for a Living (1993): head-and-shoulders (p.102-105), climax-bottom retest (p.171) or Appel's channel rule (p.250). No independent printed result; unverified.",
        "eltfl" if def.id=="eltfl_tail"=>"Elder, Trading for a Living (1993) p.88-89: trade against a tail sticking out of a congestion area, protective stop halfway through the tail. Tail and area are declared rules; the book judges them by eye. No independent printed result; unverified.",
        "eltfl" if def.id=="eltfl_congestion_break"||def.id=="eltfl_false_break"=>"Elder, Trading for a Living (1993) p.77-80: congestion areas, buying the breakout with a stop in the middle of the area, and fading a breakout that stops making new extremes. The area is defined by a declared rule; the book draws it by eye. No independent printed result; unverified.",
        "eltfl"=>"Elder, Trading for a Living (1993): Force Index 2-day EMA with the 13-day EMA trend, trailing buy/sell stop and two-bar protective stop (p.227-232), and Triple Screen with weekly MACD-Histogram and daily Elder-ray (p.235-242), reviewed in authors/elder/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Stop entries fill at the open when the market gaps through them; indicator exits at the next open. Break-even and 50%-of-profit stop moves have no exact trigger in the book and are not modelled.",
        _=>"Elder, Come Into My Trading Room (2002): Triple Screen update with the 26-week EMA, 2-day Force Index, buy (sell) order at the previous day's high (low) and the SafeZone stop (p.128-138, 173-178), reviewed in authors/elder/admission/SOURCE-CONTRACT.md with independent chronological ledgers. The 2%/6% account rules and the break-even move are not modelled (one-unit ledger).",
    };
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],basis);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
fn elder_label(def:&StrategyDef)->Option<&'static str> {elder_reviewed(def).then_some(ELDER_LABEL)}
// ---------------------------------------------------------------- end Elder
// ---------------------------------------------------------------- end Schwager
// ---------------------------------------------------------------- Pring (mpts, mpmm, mpcse, mpsel) 2026-10-23
// Admission only for the listed ids (authors/pring/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn pring_reviewed(def:&StrategyDef)->bool {
    use crate::books::{mpts,mpmm,mpcse,mpsel,mpasi,mptae};
    match def.book {"mpasi"=>mpasi::reviewed(def.id),"mptae"=>mptae::reviewed(def.id),"mpts"=>mpts::reviewed(def.id),"mpmm"=>mpmm::reviewed(def.id),"mpcse"=>mpcse::reviewed(def.id),"mpsel"=>mpsel::reviewed(def.id),_=>false}
}
fn pring_label(def:&StrategyDef)->Option<&'static str> {
    if !pring_reviewed(def) {return None;}
    Some(match def.book {
        "mpts"=>"Trading Systems Explained tests these systems on the S&P Composite, Nikkei, NASDAQ, Russell 2000, the British pound and single stocks and funds; index, ETF and stock runs (US and India) are a declared application, not the book's test.",
        "mpmm"=>"Market Momentum quotes these rules on the S&P Composite, NYSE and other indices (mostly Colby & Meyers' tests); index, ETF and stock runs (US and India) are a declared application. The Summation Index rules use the market's own advance/decline data (NYSE for US symbols, NSE for Indian symbols).",
        "mptae"=>"Technical Analysis Explained shows these rules on the DJIA (and a trade-weighted currency index); index, ETF and stock runs (US and India) are a declared application.",
        "mpasi"=>"The All-Season Investor applies this rule to the S&P Composite; other index, ETF and stock runs (US and India) are a declared application.",
        "mpcse"=>"Candlesticks Explained shows the three-line break on US stocks; index, ETF and stock runs (US and India) are a declared application.",
        _=>"The How to Select Stocks CD gives these MetaStock systems without a market; index, ETF and stock runs (US and India) are a declared application.",
    })
}
fn pring_policy(def:&StrategyDef)->Option<Policy> {
    if !pring_reviewed(def) {return None;}
    let basis=match def.book {
        "mpts"=>"Pring, Trading Systems Explained (2003): relative-strength systems vs the market index (Ch.20 p.188-194; benchmark aligned by the engine, EP4 lane K51, decision #223), MA crossovers (Ch.11-12, 15), MA + CMO partial profits (Ch.13 neutral version), MA + price oscillator (Ch.14), Triple Indicator and its ROC parts (Ch.15), reviewed in authors/pring/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Signal-close fills are a declared convention (MetaStock default; the book does not state fills). Cash-index shorts are hypothetical exposure. No commissions, cash interest or book results are claimed.",
        "mpmm"=>"Pring, Martin Pring on Market Momentum (1993): Colby & Meyers RSI, moving-average, 15/36-week and 39-week %K tests, Gartley's advanced average, the 26/40-week deviation systems, (the monthly and weekly KST crossovers are held, decision 186), the 12-month ROC average turns and the McClellan Summation 35-day crossover, reviewed in authors/pring/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Long or cash by default where the book says only buy and sell. Signal-close fills. No book results are claimed.",
        "mptae"=>"Pring, Technical Analysis Explained (2nd ed. 1985): 40-week MA crossover (p.89-92), 10/30-week averages with the slope condition (p.95-97), Russell 13/50-week signals (p.158), 9-month MA with 12-month ROC confirmation (p.354) and Coppock's buy indicator (p.116-117) with the user's standard exits (the book gives none), reviewed in authors/pring/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Long or cash by default; signal-close fills are a declared convention.",
        "mpasi"=>"Pring, The All-Season Investor (1992): the S&P Composite 12-month moving-average crossover, at or above = bullish (p.101-105, 185-190), long or cash, reviewed in authors/pring/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Month-end close fills are a declared convention. The stage allocation model needs bond, commodity and yield data and is not run.",
        "mpcse"=>"Pring, Candlesticks Explained (2002), Ch.8 three-line break (p.129-142): reversal at the close of the turnaround day, reviewed in authors/pring/admission/SOURCE-CONTRACT.md with independent chronological ledgers. The first line's start is a declared convention. Cash-index shorts are hypothetical exposure.",
        _=>"Pring, How to Select Stocks Using Technical Analysis (pring.com CD): MetaStock System Tester formulas (long-term KST momentum, Wellinvested NASDAQ, MA + CMO(7), advanced MA crossover) run as printed, reviewed in authors/pring/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Signal-close fills are the MetaStock default. Cash-index shorts are hypothetical exposure.",
    };
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],basis);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// ---------------------------------------------------------------- end Pring
// ---------------------------------------------------------------- Gregoriou (ggth, ggeai, gghf) 2026-10-24
// Admission only for books::gregoriou::REVIEWED (authors/gregoriou/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn gregoriou_reviewed(def:&StrategyDef)->bool {matches!(def.book,"ggth"|"ggeai"|"gghf"|"ggfohf") && crate::books::gregoriou::reviewed(def.id)}
fn gregoriou_label(def:&StrategyDef)->Option<&'static str> {
    if !gregoriou_reviewed(def) {return None;}
    if def.book=="ggeai" && def.id!="ggeai_ma5_30" {return None;} // those say it on the card
    Some(match def.book {
        "ggth"=>"The Handbook of Trading tests these rules on the FTSE/ASE 20 (Ch.7) and on the S&P 500, NASDAQ and DJIA (Ch.11); other index, ETF and stock runs (US and India) are a declared application, not the authors' test.",
        "ggeai" if def.id=="ggeai_ma5_30"=>"The Encyclopedia of Alternative Investments gives this crossover as an example of a futures CTA rule; index, ETF and stock runs (US and India) are a declared application.",
        "ggfohf"=>"Funds of Hedge Funds builds this trend-following factor from 38 futures markets; index, ETF and stock runs (US and India) are a declared application.",
        _=>"Hedge Funds (Gregoriou et al., eds., 2005) describes these as rules of simulated futures indexes and benchmarks (Calyon, Spurgin-Schneeweis-Georgiev); index, ETF and stock runs (US and India) are a declared application.",
    })
}
fn gregoriou_policy(def:&StrategyDef)->Option<Policy> {
    if !gregoriou_reviewed(def) {return None;}
    let basis=match def.book {
        "ggth"=>"Gregoriou (ed.), The Handbook of Trading (2010): Kenourgios & Papathanasiou's (1,n) moving-average rule, long above and short below (Ch.7, p.100-105), and Lento's dual-moving-average crossover, traditional and exponentially smoothed, long or cash (Ch.11, p.157-160), reviewed in authors/gregoriou/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Signal-close fills are a declared convention. Commissions, spreads and Lento's savings-account interest are not modelled; no book results are claimed.",
        "ggeai"=>"Gregoriou (ed.), Encyclopedia of Alternative Investments (2009), Systematic CTA (p.468): 'perhaps 5 day' over 'perhaps 30 day' moving-average crossover, long and short, reviewed in authors/gregoriou/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Simple averages and signal-close fills are declared readings. Cash-index shorts are hypothetical exposure.",
        "ggfohf"=>"Gregoriou (ed.), Funds of Hedge Funds (2006), Ch.4 Bacmann, Jeanneret & Scholz p.61: closing price vs its m-day moving average (224, 117, 61, 32), long above and short below, reviewed in authors/gregoriou/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Signal-close fills; each average runs on its own (the within-market combination is not stated). Cash-index shorts are hypothetical exposure.",
        _=>"Gregoriou, Hübner, Papageorgiou and Rouah (eds.), Hedge Funds (2005), Ch.10 p.230: the 80-day range breakout and the 80-day moving-average rule, and Ch.23 p.482: the 15-day momentum rule (long if above the price 15 days ago, otherwise short), always long or short, reviewed in authors/gregoriou/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Closing-price breakouts, simple averages and signal-close fills are declared readings. Cash-index shorts are hypothetical exposure.",
    };
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],basis);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// ---------------------------------------------------------------- end Gregoriou
// Kaeppel US-holiday rules: US instruments only (stock_us None = not a stock).
fn kaeppel_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    // K15 (2 Nov 2026): Kaeppel's S&C V.20:12 seasonal index (book sckcal) counts the same US-holiday days as kpss_hol_d2.
    let sc=(crate::books::sckcal::ADMISSION.reviewed)(def) && crate::books::sckcal::US_ONLY.contains(&def.id);
    if !sc && (!(crate::books::kpss::ADMISSION.reviewed)(def) || !crate::books::kpss::US_ONLY.contains(&def.id)) {return None;}
    let us=stock_us.unwrap_or(!ticker.starts_with("NIFTY"));
    if us {return None;}
    if sc || crate::books::kpss::INDIA_CLOSURE.contains(&def.id) {return None;} // R4 #364: derived NSE closures (kpss_hol_d1/d2/3x3, sckcal_si2)
    Some(Issue{status:"needs_data",note:format!("This rule's days are set by US stock-market holidays (the trading days before and after a US exchange closure, or the Thanksgiving-to-January Santa Claus window). Indian exchanges keep a different holiday calendar, so the rule runs on US indices, ETFs and stocks only. {ticker} is outside that scope; no result is published.")})
}
// Fosback Seasonality Indicator (lane K5, 31 Oct 2026): its pre-holiday days are US exchange holidays and no official NSE
// holiday list is held (lead decision R3 #4: no holidays inferred from data gaps), so US instruments only.
fn fosback_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !(crate::books::nfsml::ADMISSION.reviewed)(def) || !crate::books::nfsml::US_ONLY.contains(&def.id) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    if (crate::books::nfsml::ADMISSION.reviewed)(def) {return None;} // R4 #364: derived NSE closures
    Some(Issue{status:"needs_data",note:format!("This rule's pre-holiday days are set by US stock-market holiday closings. Indian exchanges keep a different holiday calendar and the vault holds no official NSE holiday list, so the rule runs on US indices, ETFs and stocks only. {ticker} is outside that scope; no result is published.")})
}
// INVESTools workshop example (K7, 1 Nov 2026): the printed $1.00 trail / $1.00 target / $0.50 stop are dollar amounts -> US only.
fn itatw_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !(crate::books::it5sf::ADMISSION.reviewed)(def) || !crate::books::itatw::US_ONLY.contains(&def.id) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("This version uses the manual's dollar exits ($1.00 trailing stop, $1.00 target, $0.50 stop, set for General Electric at about $30). Dollar-amount rules run on US indices, ETFs and stocks only; {ticker} is outside that scope, so no result is published.")})
}
// Gately's Monday-before-expiration trade (lane K1, review REV-1216e): the third-Friday US options calendar and the S&P futures
// day trade, so US indices and ETFs only (no stocks, no NSE instruments).
fn gtlypt_symbol_issue(def:&StrategyDef,ticker:&str,stock:bool,us:Option<bool>)->Option<Issue> {
    if !(crate::books::gtlypt::ADMISSION.reviewed)(def) {return None;}
    if stock {return Some(Issue{status:"needs_data",note:format!("Gately's Monday-before-options-expiration trade is an S&P 500 index futures day trade, so it runs on US indices and ETFs only; {ticker} is a single stock and no result is published.")});}
    if us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("Gately's Mondays are counted from the US monthly options expiration (third Friday); Indian options expire on a different calendar, so the rule runs on US indices and ETFs only. {ticker} is not a US instrument; no result is published.")})
}
// BTTK 2.0 shipped records (K30, 3 Nov 2026): OptionExp() = the US monthly equity option expiry (lead decision 181) -> US only.
fn phbttk_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !(crate::books::phbttk::ADMISSION_K30.reviewed)(def) || !crate::books::phbttk::US_ONLY.contains(&def.id) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) || crate::nse_expiry::available() {return None;} // CV6: Indian runs read the derived NSE expiry
    Some(Issue{status:"needs_data",note:format!("This system test exits on the day after the monthly option expiration (MetaStock OptionExp(), read as the US equity option expiry: the third Friday of the month). Indian options expire on a different calendar, which is not substituted, so the rule runs on US indices, ETFs and stocks only. {ticker} is outside that scope; no result is published.")})
}
// ---------------------------------------------------------------- Landry 2026-10-24
// Admission only for the module REVIEWED lists (authors/landry/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn landry_reviewed(def:&StrategyDef)->bool {matches!(def.book,"dlost"|"dl10b") && (crate::books::dlost::reviewed(def.id) || crate::books::dl10b::reviewed(def.id))}
const LANDRY_LABEL:&str="Dave Landry taught these patterns on US stocks (prices in sixteenths and cents) and timed the S&P 500 futures with the 3-10 oscillator and the VIX; runs on indices, ETFs and stocks are a declared application, not the author's test. The patterns' 1/16 and cent offsets are US-dollar amounts, so the patterns run on US instruments only; OSS and CVR III-Modified also run on India (India VIX). Cash-index shorts are hypothetical exposure.";
fn landry_policy(def:&StrategyDef)->Option<Policy> {
    if !landry_reviewed(def) {return None;}
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Dave Landry: Dave Landry on Swing Trading (2000) pullback, knockout, trend pivot and bow tie patterns with the book's 2-for-1 money management (ch.5-7, p.12-13, 37-85, 206), the Oscillator Swing System and CVR III-Modified (ch.10, p.129-141); 10 Best Swing Trading Patterns: Explosion Gap Pivots (p.72-79) and Reversal Gap Strategy (p.104-108). Reviewed in authors/landry/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.");
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// Landry patterns: 1/16-dollar and cent order offsets are US-dollar amounts -> US instruments only (stock_us None = not a stock).
const LANDRY_US_ONLY:&[&str]=&["dlost_simple_pb","dlost_od_pb","dlost_tko","dlost_dtko","dlost_tpp","dlost_bow_tie","dlost_micro_cup","dl10b_egp","dl10b_rgs"];
fn landry_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !landry_reviewed(def) || !LANDRY_US_ONLY.contains(&def.id) {return None;}
    // R4 #1245 (5): no 1-minute path and over 5% order-dependent entry days elsewhere
    if def.id=="dlost_micro_cup" && !["SPY","SPX","NDX","DJI"].contains(&ticker) {
        return Some(Issue{status:"needs_data",note:"This card runs on SPY, SPX, NDX and DJI only: on other instruments the order of entry and stop inside the entry day is unknown in more than 5% of its trades.".into()});
    }
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("This pattern's order and stop offsets are US-dollar amounts (1/16 of a dollar, 10 or 25 cents on US stocks), so it runs on US indices, ETFs and stocks only. {ticker} is outside that scope; no result is published.")})
}
// ---------------------------------------------------------------- end Landry
// ---------------------------------------------------------------- Hirsch 2026-10-24
// Admission only for the module REVIEWED lists (authors/hirsch/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn hirsch_reviewed(def:&StrategyDef)->bool {matches!(def.book,"hsta") && (crate::books::hsta::reviewed(def.id))}
const HIRSCH_LABEL:&str="The Hirsch almanacs measured these calendar windows on the Dow, the S&P 500 and the NASDAQ; runs on indices, ETFs and stocks, US and India, are a declared application, not the author's test. The Thanksgiving window is set by a US exchange holiday and runs on US instruments only.";
fn hirsch_policy(def:&StrategyDef)->Option<Policy> {
    if !hirsch_reviewed(def) {return None;}
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Yale & Jeffrey A. Hirsch, Stock Trader's Almanac (2008 ed.; 2005 ed. MACD parameters; 2010 ed. four-year cycle): Best Six Months and its MACD and four-year-cycle versions, NASDAQ Best Eight Months, Santa Claus rally, St. Patrick's Day, mid-year NASDAQ rally, first trading day, Thanksgiving, Super-8 days, Yom Kippur to Passover, last seven months of election years. Long from the close before each window to the close of its last day. Reviewed in authors/hirsch/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.");
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// Hirsch: US instruments only for these ids (stock_us None = not a stock).
const HIRSCH_US_ONLY:&[&str]=&["hsta_thanksgiving","hirsld_labor_week","hsta_presidents","hsta_easter_short","hsta_easter_long"];
fn hirsch_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !HIRSCH_US_ONLY.contains(&def.id) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    let (holiday,scope)=match def.id {"hirsld_labor_week"=>("Labor Day","US indices and ETFs"),"hsta_presidents"=>("Presidents' Day","US indices, ETFs and stocks"),"hsta_easter_short"|"hsta_easter_long"=>("Good Friday","US indices, ETFs and stocks"),_=>("Thanksgiving","US indices, ETFs and stocks")};
    Some(Issue{status:"needs_data",note:format!("This window is set by the US {holiday} exchange holiday, so it runs on {scope} only. {ticker} is outside that scope; no result is published.")})
}
// lane R2A (R4 #297): stkch_preholiday is set by the US exchange-holiday calendar.
fn stkch_symbol_issue(_def:&StrategyDef,_ticker:&str,_stock_us:Option<bool>)->Option<Issue> {
    None // R4 #364: stkch_preholiday also runs on India: the closures are the weekdays with no NIFTY 50 bar (nse_holidays), labelled in the card notes
}
// ---------------------------------------------------------------- end Hirsch
// ---------------------------------------------------------------- Schaap 2026-10-24
// Admission only for the module REVIEWED lists (authors/schaap/admission/SOURCE-CONTRACT.md); kept in one block to merge.
pub fn schaap_reviewed(def:&StrategyDef)->bool {matches!(def.book,"cbsiws") && (crate::books::cbsiws::reviewed(def.id))}
const SCHAAP_LABEL:&str="Charles Schaap applies the 50-50 Strategy to US stocks and ETFs on weekly charts; runs on US indices, ETFs and stocks are a declared application. The $0.25 stop offset is a US-dollar amount, so Indian instruments are not run.";
fn schaap_policy(def:&StrategyDef)->Option<Policy> {
    if !schaap_reviewed(def) {return None;}
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Charles B. Schaap, Invest with Success (2008): 50-50 Strategy, weekly 50 EMA and RSI 20 double cross (p.96, 196), High Riser entry on the first bar entirely above the rising 50 MA (p.198), stop $0.25 under the 50 MA, breakeven and monthly trailing (p.200, 215-218). Reviewed in authors/schaap/admission/SOURCE-CONTRACT.md with independent chronological ledgers; no costs.");
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// Schaap: US instruments only for these ids (stock_us None = not a stock).
const SCHAAP_US_ONLY:&[&str]=&["cbsiws_5050"];
fn schaap_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !schaap_reviewed(def) || !SCHAAP_US_ONLY.contains(&def.id) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("The 50-50 Strategy's stop sits $0.25 under the 50-week average, a US-dollar stock amount, so it runs on US instruments only. {ticker} is outside that scope; no result is published.")})
}
// ---------------------------------------------------------------- end Schaap
// ---------------------------------------------------------------- Dave Gagné 2026-10-30 (day lane A1)
// Admission only for the module REVIEWED lists (authors/gagne/admission/spring_ref.py (header)); kept in one block to merge.
pub fn dgagne_reviewed(def:&StrategyDef)->bool {(def.book=="dgtmp" && crate::books::dgtmp::reviewed(def.id))}
const DGAGNE_LABEL:&str="Dave Gagné trades the spring setup on US stocks with dollar-amount entry and stop offsets; runs on US indices and ETFs are a declared application, and the dollar amounts keep it to US instruments.";
fn dgagne_policy(def:&StrategyDef)->Option<Policy> {
    if !dgagne_reviewed(def) {return None;}
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Dave Gagné, Trading Master Plan (2005), Spring buy/sell setup p.112-116, entry and management rules p.164-166");
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// Gagné spring setup: $0.01 entry, $0.05 stop and $0.25 chase offsets are US-dollar amounts -> US instruments only (stock_us None = not a stock).
fn dgagne_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !dgagne_reviewed(def) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("The spring setup's entry, stop and chase limits are US-dollar amounts (1 cent, 5 cents, 25 cents on US stocks), so it runs on US indices, ETFs and stocks only. {ticker} is outside that scope; no result is published.")})
}
// ---------------------------------------------------------------- end Dave Gagné
// ---------------------------------------------------------------- Walter T. Downs 2026-10-26 (lane B)
// Admission only for the module REVIEWED lists (authors/downs/admission/downs_ref.py (header)); kept in one block to merge.
pub fn downs_reviewed(def:&StrategyDef)->bool {(def.book=="wtdfg" && crate::books::wtdfg::reviewed(def.id)) || (def.book=="wtdtt" && crate::books::wtdtt::reviewed(def.id))}
const DOWNS_LABEL:&str="Walter Downs wrote The Forex Gambit for currency pairs on daily bars, and tested the Trading for Tigers patterns on futures and US stocks to 1996/98; runs on indices, ETFs and stocks, US and India, are a declared application, not the author's test. The Tigers MIST patterns start their trailing stop after a $100 profit, so they run on US instruments only. Cash-index shorts are hypothetical.";
fn downs_policy(def:&StrategyDef)->Option<Policy> {
    if !downs_reviewed(def) {return None;}
    let src=if def.book=="wtdtt" {"Walter T. Downs, Trading for Tigers: monthly (Ch.5), weekly (Ch.6), market-on-close (Ch.7) and MIST daily (Ch.8) bar patterns, page images 006-145"} else {"Walter T. Downs, The Forex Gambit (e-book), The System: buy/sell patterns and exits (PDF p.7-9)"};
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],src);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// Tigers MIST rules: the $100 trailing-stop trigger is a dollar amount -> US instruments only (stock_us None = not a stock).
fn downs_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !downs_reviewed(def) || !crate::books::wtdtt::US_ONLY.contains(&def.id) {return None;}
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("This MIST rule starts its trailing stop after a profit of one hundred dollars, a US-dollar amount. Dollar-amount rules run on US indices, ETFs and stocks only; {ticker} is outside that scope, so no result is published.")})
}
// ---------------------------------------------------------------- end Walter T. Downs
// ---------------------------------------------------------------- overnight K2 2026-10-29 (Scot Lowry, Dave Wooding)
// Admission only for the module REVIEWED lists (authors/lowry/admission/mma_ref.py, authors/wooding/admission/sr_ref.py,
// authors/jennings/admission/djcs_ref.py).
pub fn k2_reviewed(def:&StrategyDef)->bool {(def.book=="slmma" && crate::books::slmma::reviewed(def.id)) || (def.book=="dwsr" && crate::books::dwsr::reviewed(def.id)) || (def.book=="djcs" && crate::books::djcs::reviewed(def.id)) || (def.book=="essw5" && crate::books::essw5::reviewed(def.id))}
const LOWRY_LABEL:&str="Scot Lowry trades the Delphic Phenomenon on US commodity futures charts (soybeans, cattle, corn, cocoa); runs on indices, ETFs and US/India stocks are a declared application, not the author's test. Cash-index shorts are hypothetical.";
const JENNINGS_LABEL:&str="David Jennings' Code Snippets collects TradeStation, MetaStock and WealthLab code by other traders (Bob Fulks, James Taylor / Bryan Strain, MarketSpace, Glenn Wallace, WealthLab scripts) without naming a market or a test (the Dead Cat Catcher's 30% five-day fall is a stock event); runs on indices, ETFs and US/India stocks are a declared application. Cash-index shorts are hypothetical.";
const SKYBA_LABEL:&str="Erik Skyba tested the Swing 5 RSI strategy on SPY daily bars (2000-2010); runs on other ETFs, indices and US/India stocks are a declared application, not the author's test.";
const WOODING_LABEL:&str="Dave Wooding wrote the Stock Rocket for US stocks; its $10 price and 500,000-share volume limits keep it on US stocks and ETFs only. ETF runs are a declared application, not the author's test.";
fn k2_policy(def:&StrategyDef)->Option<Policy> {
    if !k2_reviewed(def) {return None;}
    if def.book=="dwsr" {
        let mut p=requirement("etf_or_stock",&["etf","individual_stock"],"Dave Wooding, The Stock Rocket Stock Trading System (2001), Ch.2 PDF 9-26, appendix scan PDF 56");
        p.preferred_basket=Some("us_sp500");p.market_adaptation=true;return Some(p);
    }
    let src=if def.book=="essw5" {"Erik Skyba, Swing 5 - Relative Strength Index Strategy (TradeStation Labs, 15 June 2010): Defining Strategy Rules, Strategy Inputs"} else if def.book=="djcs" {"David Jennings, Code Snippets & How To (Word file): TradeStation 'Highest High' how-to (Bob Fulks), TFS Trend Following System (James Taylor / Bryan Strain), MetaStock MarketSpace Stock System and Buy trigger (Glenn Wallace), WealthScript Dead Cat Catcher and CMO/CumDown scripts"} else {"Scot Lowry, The Magic of Moving Averages, Ch.3 PDF 14-17 and chart key PDF 25"};
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],src);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// Stock Rocket: $10 close and 500,000 shares are US amounts -> US instruments only (stock_us None = not a stock).
fn k2_symbol_issue(def:&StrategyDef,ticker:&str,stock_us:Option<bool>)->Option<Issue> {
    if !k2_reviewed(def) || def.book!="dwsr" {return None;}
    if stock_us==Some(true) { // lead decision #208 (#166): withheld on US stocks
        return Some(Issue{status:"not_testable",note:format!("Withheld on US stocks (decisions #166, #208): the Stock Rocket's $10 close and 500,000-share filters would run on split-adjusted prices and volumes (every US stock file the vault holds is split-adjusted), which is not the book's amount before a split and looks ahead. It comes back when unadjusted closes exist. {ticker}: no result is published; US ETFs keep the rule.")});
    }
    if stock_us.unwrap_or(!ticker.starts_with("NIFTY")) {return None;}
    Some(Issue{status:"needs_data",note:format!("The Stock Rocket needs a close above $10 and volume above 500,000 shares, US-dollar and US-share amounts. Dollar-amount rules run on US ETFs and stocks only; {ticker} is outside that scope, so no result is published.")})
}
// ---------------------------------------------------------------- end overnight K2
// ---------------------------------------------------------------- day lane A2 2026-10-30 (Ribakov, Dorfman, Deaton)
// Admission only for the module REVIEWED lists (authors/ribakov/admission/dd_ref.py, authors/dorfman/admission/hf_ref.py,
// authors/deaton/admission/stmm_ref.py).
pub fn a2_reviewed(def:&StrategyDef)->bool {(def.book=="vrsdd" && crate::books::vrsdd::reviewed(def.id)) || (def.book=="rdhft" && crate::books::rdhft::reviewed(def.id)) || (def.book=="mdstm" && crate::books::mdstm::reviewed(def.id))}
const RIBAKOV_LABEL:&str="Vladimir Ribakov trades the double doji on forex pairs (1-hour, 4-hour and daily charts) with pip-sized dojis; here a doji is a small body relative to the day's range and runs on indices, ETFs and US/India stocks are a declared application, not the author's test. Cash-index shorts are hypothetical.";
const DORFMAN_LABEL:&str="Robert Dorfman applies the 3-period EMA method to stocks and forex pairs; runs on indices, ETFs and US/India stocks on daily bars are a declared application, not the author's test. Cash-index shorts are hypothetical.";
const DEATON_LABEL:&str="Mark Deaton shows the signal and trigger swings on ETF and index charts (QQQ, XLE, XLF, SPY, OEX), daily and intraday; daily runs on indices, ETFs and US/India stocks are a declared application, not the author's test. Cash-index shorts are hypothetical.";
fn a2_policy(def:&StrategyDef)->Option<Policy> {
    if !a2_reviewed(def) {return None;}
    let src=match def.book {"vrsdd"=>"Vladimir Ribakov, The Secret of the Double Doji Forex Trading Strategy (2009), p.5-13","rdhft"=>"Robert Dorfman, Hedge Fund Trading Secrets Revealed, Ch.22 p.252-254 (moving averages p.186)",_=>"Mark Deaton, Swing Trading Money Machine (Renegade Trader, 2007), PDF 3, 6-9, 14-15, 18-19, 22"};
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],src);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// ---------------------------------------------------------------- end day lane A2
// ---------------------------------------------------------------- Lane C singles 2026-10-29 (lane C)
// Admission only for the module REVIEWED_LANEC lists (authors/palmquist/admission, authors/pierce/admission); kept in one block to merge.
pub fn lc_palets_reviewed(def:&StrategyDef)->bool {(def.book=="palets" && crate::books::palets::reviewed_lanec(def.id))}
pub fn lc_sprfs_reviewed(def:&StrategyDef)->bool {(def.book=="sprfs" && crate::books::sprfs::reviewed_lanec(def.id))}
pub fn lc_cbpst_reviewed(def:&StrategyDef)->bool {(def.book=="cbpst" && crate::books::cbpst::reviewed_lanec(def.id))}
pub fn lanec_reviewed(def:&StrategyDef)->bool {lc_palets_reviewed(def) || lc_sprfs_reviewed(def) || lc_cbpst_reviewed(def)}
const LC_PALETS_LABEL:&str="Palmquist tested these rules on about 2,500 US stocks (AIQ, 2002-2008); the vault runs one instrument at a time, so his portfolio statistics are not reproduced. The rules keep their US-dollar close filters ($5 / $10 / $25) and share-volume filters (200,000 / 300,000 shares) as printed, so they run on US stocks and on US indices and ETFs that have volume (a declared application); Indian instruments are not run (user rule: dollar-amount rules run on US data only). One position at a time; a signal while a position is open is ignored.";
const LC_SPRFS_LABEL:&str="Pierce's NR4 / inside-bar breakouts were shown on futures (S&P 500, feeder cattle, lumber, British pound); runs on indices, ETFs and single stocks (US and India) are a declared application, one unit per trade. The entry and protective stops sit one real tick beyond the setup bar (NSE 0.05, US 0.01). Rule 4's discretionary stop tightening and profit objective are not applied: every trade exits at the protective stop or market-on-close on the 3rd day (Rule 5).";
const LC_CBPST_V_LABEL:&str="Conway & Behle built the Acme V system for US stocks and sector indices (p.124); runs on indices, ETFs and single stocks (US and India) are a declared application, one unit per trade. Exits are the book's Acme Trade Manager: a stop 0.25 ATR beyond the prior bar, two half-position profit targets (reported as one trade at the size-weighted exit price) and a time exit on the 5th bar's open.";
const LC_CBPST_US_LABEL:&str="Conway & Behle's Acme M and R systems keep the book's default trade filters in US dollars (close above $15, 20-day average range at least $1.00), so they run on US stocks, ETFs and indices only (user rule: dollar-amount rules run on US data); on a US cash index the filters never bind, which is the book's own index setting (filters off, p.79). Indian instruments are not run. Exits are the Acme Trade Manager (stop, two half-position targets reported as one trade at the size-weighted exit price, 5-bar time exit). One unit per trade.";
const LC_CBPST_N_LABEL:&str="Conway & Behle's Acme N system keeps the book's stock filters (close above $20, ADX(14) at least 18, annualised volatility at least 50%), so it runs on actual US stocks only. The book turns the filters off for indices (p.145); the engine's default keeps them on, so index and ETF runs are held until that setting is decided. Exits are the Acme Trade Manager. One unit per trade.";
fn lanec_policy(def:&StrategyDef)->Option<Policy> {
    if lc_cbpst_reviewed(def) {
        let n=def.id=="cbpst_n";
        let mut p=if n {requirement("individual_stock",&["individual_stock"],"Mark Conway & Aaron Behle / Professional Stock Trading (2003)")} else {requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Mark Conway & Aaron Behle / Professional Stock Trading (2003)")};
        p.preferred_basket=Some(if def.id=="cbpst_v" {"nifty50"} else {"us_sp500"});p.market_adaptation=true;return Some(p);
    }
    let src=if lc_palets_reviewed(def) {"Steve Palmquist / Effective Trading Strategies (daisydogger.com, 2008)"} else if lc_sprfs_reviewed(def) {"Stephen A. Pierce / Rapid Fire Swing Trading (2001-2002)"} else {return None;};
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],src);
    p.preferred_basket=Some(if lc_palets_reviewed(def) {"us_sp500"} else {"nifty50"});p.market_adaptation=true;Some(p)
}
fn lanec_label(def:&StrategyDef)->Option<&'static str> {
    if lc_palets_reviewed(def) {Some(LC_PALETS_LABEL)} else if lc_sprfs_reviewed(def) {Some(LC_SPRFS_LABEL)} else if lc_cbpst_reviewed(def) {Some(match def.id {"cbpst_v"=>LC_CBPST_V_LABEL,"cbpst_n"=>LC_CBPST_N_LABEL,_=>LC_CBPST_US_LABEL})} else {None}
}
/// us: whether the selected instrument is a US one (None = decide from the ticker).
fn lanec_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool,us:Option<bool>)->Option<Issue> {
    let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
    if lc_cbpst_reviewed(def) && def.id!="cbpst_v" {
        if def.id=="cbpst_n" && !native_stock {return Some(Issue{status:"not_testable",note:format!("Held on {ticker}: the Acme N system's stock filters (ADX, 50% volatility, $20) are on by default, but the book turns them off for indices (p.145); which setting applies to indices and ETFs is not yet decided, so no result is published. It runs on actual US stocks.")});}
        return (!us).then(||Issue{status:"needs_data",note:format!("This Acme system keeps US-dollar trade filters (minimum price, minimum average range in dollars). Dollar amounts mean what the book meant only on US prices, so it runs on US instruments only (user rule). {ticker} is not a US instrument; no result is published.")});
    }
    if !lc_palets_reviewed(def) {return None;}
    (!us).then(||Issue{status:"needs_data",note:format!("Palmquist's rules keep only shares closing above a US-dollar price ($5, $10 or $25) with an average volume of 200,000-300,000 shares. Dollar amounts mean what the book meant only on US prices, so these rules run on US stocks, indices and ETFs only (user rule: dollar-amount rules run on US data with the literal amount). {ticker} is not a US instrument; no result is published.")})
}
// ---------------------------------------------------------------- end Lane C singles
// ---------------------------------------------------------------- Lane C2 singles 2026-10-29 (lane C)
// Admission only for the module REVIEWED lists (authors/goodwin/admission/goodwin_ref.py (header)); kept in one block to merge.
pub fn lc2_agtsic_reviewed(def:&StrategyDef)->bool {(def.book=="agtsic" && crate::books::agtsic::reviewed(def.id))}
pub fn lc3_reviewed(def:&StrategyDef)->bool {use crate::books::{cfwtab,bsichi,ggcharts,awcpf,astk3,krgann,mdssc,mcdpms,tscb2};match def.book {"tscb2"=>tscb2::reviewed(def.id),"mdssc"=>mdssc::reviewed(def.id),"mcdpms"=>mcdpms::reviewed(def.id),"krgann"=>krgann::reviewed(def.id),"cfwtab"=>cfwtab::reviewed(def.id),"bsichi"=>bsichi::reviewed(def.id),"ggcharts"=>ggcharts::reviewed(def.id),"awcpf"=>awcpf::reviewed(def.id),"astk3"=>astk3::reviewed(def.id),_=>false}}
pub fn lanec2_reviewed(def:&StrategyDef)->bool {lc2_agtsic_reviewed(def) || lc3_reviewed(def)}
fn lc2_label(def:&StrategyDef)->&'static str {match def.book {
    "cfwtab"=>"Charles F. Wright tested these TradeStation strategies on US stocks (Disney, Caterpillar, IBM, Coca-Cola) and S&P 500 futures; runs on indices, ETFs and single stocks, US and India, are a declared application, one unit per trade, no costs. Shorts on a cash index are hypothetical.",
    "bsichi"=>"Balkrishna Sadekar shows these Ichimoku rules on Indian (NSE) stocks; runs on indices, ETFs and other stocks, US and India, are a declared application, one unit per trade, no costs. Shorts on a cash index are hypothetical.",
    "ggcharts"=>"Ashwani Gujral shows these rules on Indian stocks; runs on indices, ETFs and other stocks, US and India, are a declared application, one unit per trade, no costs. Shorts on a cash index are hypothetical.",
    "awcpf"=>"A. W. Cohen's point & figure box sizes are dollar amounts for NYSE stocks; this rule runs on US stocks, ETFs and indices only (a declared application for ETFs and indices), one unit per trade, no costs. Shorts on a cash index are hypothetical.",
    "astk3"=>"Alberto Sabatini shows the swing chart on Italian stocks; runs on indices, ETFs and single stocks, US and India, are a declared application, one unit per trade, no costs.",
    "krgann"=>"Robert Krausz tested the Basic Gann Swing Plan on 30-year T-bond futures and on five US stocks (IBM, Eli Lilly, Philip Morris, Intel, J.P. Morgan, 1992-1996); runs on indices, ETFs and other stocks, US and India, are a declared application, one unit per trade, no costs. Shorts on a cash index are hypothetical.",
    "tscb2"=>"The TradeStation Cookbook II prints these systems as code only, with no instrument or results (its examples are S&P futures charts); runs on indices, ETFs and single stocks, US and India, are a declared application, one unit per trade, no costs. Daily Smash YX has a dollar money stop and runs on US instruments only; Average Volume needs volume. Shorts on a cash index are hypothetical.",
    "mdssc"=>"Michael Sheimo tested the day-after-Thanksgiving to year-end window on five Dow stocks (1989-1991); runs on other US stocks, ETFs and indices are a declared application, one unit per trade, no costs. The window is set by the US Thanksgiving holiday, so it runs on US instruments only.",
    "mcdpms"=>"Michael McDonald tested these moving-average rules on the S&P 500 index (1929-1998 and 1966-1982) with dividends and T-bill interest while out; runs on other indices, ETFs and single stocks, US and India, are a declared application: price only, flat while out, one unit per trade, no costs.",
    _=>LC2_AGTSIC_LABEL}}
const LC2_AGTSIC_LABEL:&str="Andrew Goodwin tested these rules on S&P 500 futures (continuous contract, 1982-1997); runs on indices, ETFs and single stocks, US and India, are a declared application, one unit per trade, no costs. The options-expiration rule runs on US instruments only (US monthly expiration calendar). Shorts on a cash index are hypothetical.";
fn lanec2_policy(def:&StrategyDef)->Option<Policy> {
    if !lanec2_reviewed(def) {return None;}
    let src=match def.book {"cfwtab"=>"Charles F. Wright / Trading as a Business (1998), printed TradeStation code","bsichi"=>"Balkrishna Sadekar / How to Make Money Trading the Ichimoku System, Ch.3 basic strategies","ggcharts"=>"Ashwani Gujral / How to Make Money Trading with Charts, Ch.9-10","awcpf"=>"A. W. Cohen / Three-Point Reversal Method of Point & Figure (1984)","astk3"=>"Alberto Sabatini / Trading Toolkit Collection Vol.3, Gann swing charts","krgann"=>"Robert Krausz / W.D. Gann Treasure Discovered (1998), Basic Gann Swing Plan","tscb2"=>"Mark Melzl (compiler) / The TradeStation Cookbook II (1997), printed TradeStation systems","mdssc"=>"Michael D. Sheimo / Trading The Santa Claus Rally (Stocks & Commodities, Dec 1992)","mcdpms"=>"Michael McDonald / Predict Market Swings With Technical Analysis (2002), Ch.8 moving-average studies",_=>"Andrew Goodwin / Trading Secrets of the Inner Circle (1997), printed TradeStation code"};
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],src);
    p.preferred_basket=Some(if def.id=="agtsic_expiry" || (matches!(def.book,"awcpf"|"cfwtab"|"mdssc") || def.id=="tscb2_smash") {"us_sp500"} else {"nifty50"});p.market_adaptation=true;Some(p)
}
/// us: whether the selected instrument is a US one (None = decide from the ticker).
fn lanec2_symbol_issue(def:&StrategyDef,ticker:&str,native_stock:bool,us:Option<bool>)->Option<Issue> {
    let cohen=lc3_reviewed(def) && def.book=="awcpf";
    let sheimo=lc3_reviewed(def) && (def.book=="mdssc" || def.id=="tscb2_smash");
    if !((lc2_agtsic_reviewed(def) && def.id=="agtsic_expiry") || cohen || sheimo) {return None;}
    let us=us.unwrap_or(!native_stock && !ticker.starts_with("NIFTY"));
    if sheimo && def.id=="tscb2_smash" {return (!us).then(||Issue{status:"needs_data",note:format!("Daily Smash YX uses a $3000 money stop (dollars per contract / BigPointValue), a US dollar amount, so this rule runs on US stocks, ETFs and indices only. {ticker} is not a US instrument; no result is published.")});}
    if sheimo {return (!us).then(||Issue{status:"needs_data",note:format!("Sheimo's window starts the day after the US Thanksgiving holiday (fourth Thursday of November), a US exchange closure; Indian markets keep a different holiday calendar, so this rule runs on US stocks, ETFs and indices only. {ticker} is not a US instrument; no result is published.")});}
    if cohen {return (!us).then(||Issue{status:"needs_data",note:format!("Cohen's point & figure box sizes are dollar amounts (1/2 point under $20, 1 point to $100, 2 points above), so this rule runs on US stocks, ETFs and indices only. {ticker} is not a US instrument; no result is published.")});}
    (!us && !crate::nse_expiry::available()).then(||Issue{status:"needs_data",note:format!("Goodwin's rule counts five trading days back from the US monthly options expiration (third Friday). Indian options expire on a different calendar, so this rule runs on US stocks, indices and ETFs only. {ticker} is not a US instrument; no result is published.")})
}
// ---------------------------------------------------------------- end Lane C2 singles
// ---------------------------------------------------------------- titles K1 2026-10-30 (NIKSAN PS systems, Success System)
// Admission only for the module REVIEWED lists (authors/niksan/admission/nkms_ref.py, authors/tlsuc/admission/succ_ref.py
// (headers)); kept in one block to merge.
pub fn tk1_reviewed(def:&StrategyDef)->bool {(def.book=="nkms" && crate::books::nkms::reviewed(def.id)) || (def.book=="tlsuc" && crate::books::tlsuc::reviewed(def.id))}
const NKMS_LABEL:&str="Equis MetaStock System Tester sample code (NIKSAN pack) with no per-market test the vault can compare; runs on indices, ETFs and single stocks (US and India) are a declared application, one unit per trade, fills as stated on the card.";
const TLSUC_LABEL:&str="The Success System was posted for FTSE 100 futures (one contract); runs on indices, ETFs and US/India stocks are a declared application, not the author's test, and its $3,500 money stop is left out.";
fn tk1_policy(def:&StrategyDef)->Option<Policy> {
    if !tk1_reviewed(def) {return None;}
    let src=if def.book=="nkms" {"NIKSAN MetaStock pack, MS72PRFT.DTA records 16-53 (Equis PS sample systems)"} else {"Success System, anonymous TradeStation-list post (SuccessSystem.doc, items 1-8)"};
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],src);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;Some(p)
}
// ---------------------------------------------------------------- end titles K1
// ---- Joe Ross block (authors/ross admission, 2026-10-23) ----
/// Reviewed Joe Ross daily rules (books::joe_ross_rules::REVIEWED): actual indices, ETFs and stocks, US and India, as a
/// labelled declared application. The source references in books::joe_ross stay held (source review).
fn joe_ross_policy(def:&StrategyDef)->Option<Policy> {
    use crate::books::joe_ross_rules as jr;
    if !def.book.starts_with("jr_") || !jr::reviewed(def.id) {return None;}
    let basis=match def.book {
        jr::ZULU=>"Joe Ross, ZULU Trading Method (course package, pp.11-13): the author trades CBOT soybean futures on daily bars. Actual index, ETF and stock runs (US and India) are a declared application, not the author's test. The 32/16-tick target/stop use 1 tick = 0.04% of the previous close, the book's own soybean ratio (pp.14-16); 0.01% / the real stock tick is a labelled option [declared convention]. Cash-index shorts are hypothetical exposure. No futures dollars or book statistics are reproduced.",
        jr::AMBUSH=>"Joe Ross, AMBUSH Trading Method (course package, pp.9-11): the author trades CBOT wheat and corn futures on daily bars. Actual index, ETF and stock runs (US and India) are a declared application, not the author's test. The 30/40-tick target/stop use 1 tick = 0.1% of the previous close, the book's own wheat/corn ratio (pp.12-17); 0.01% / the real stock tick is a labelled option [declared convention]. Cash-index shorts are hypothetical exposure. No futures dollars or book statistics are reproduced.",
        jr::TBTB=>"Joe Ross, Trading by the Book Part V ledge rules (pp.238-246): the author trades US futures on daily bars. Actual index, ETF and stock runs (US and India) are a declared application, not the author's test. Tick offsets and the 1-2 tick match use 1 tick = 0.015% of the previous close, the book's S&P ratio (p.246); 0.01% / the real stock tick and a wider %-of-price match are labelled options; the swing-leg reading of Rules 6 and 10 is a declared convention. Cash-index shorts are hypothetical exposure.",
        jr::TNT1=>"Joe Ross, Electronic Trading TNT I (simple count, pp.230-232): shown on intraday stock charts and said to apply to daily charts. Daily actual stock runs and actual index/ETF runs (US and India) are a declared application, not the author's test. Ticks: tick_pct % of the previous close (auto: real tick on a stock). Cash-index shorts are hypothetical exposure.",
        crate::books::joe_ross_at4::AT4 if def.id=="jr4_toys"=>"Joe Ross, Aktien-Trading Vol. IV printed pp.78-79: toy-maker stocks only. The card trades Hasbro and Mattel, a list chosen today (survivorship); any other ticker gives no trade.",
        crate::books::joe_ross_at4::AT4=>"Joe Ross, Aktien-Trading Vol. IV (chart examples): the author trades stocks, daily and intraday. Actual index, ETF and stock runs (US and India) are a declared application. Cash-index shorts are hypothetical exposure.",
        jr::TNT3=>"Joe Ross, Electronic Trading TNT III (Bollinger Bands Method #2, pp.218-220): shown on an intraday Microsoft chart. Daily actual stock runs and actual index/ETF runs (US and India) are a declared application, not the author's test. Ticks: tick_pct % of the previous close (auto: real tick on a stock). Cash-index shorts are hypothetical exposure.",
        jr::MANUAL=>"Joe Ross, Electronic Trading TNT IV (Trading Manual) ch.14 Gimmees (pp.110-114), ch.23 Camelback (pp.189-199), ch.13 Rhythm Trading (pp.105-109) and ch.30 Bollinger 1-2-3 (pp.259-267): the author trades futures on any time frame. Daily actual stock runs and actual index/ETF runs (US and India) are a declared application.",
        _=>"Joe Ross, The Law of Charts (1-2-3 and Ross Hook definitions) with the initial stops of Trading by the Book (pp.80, 375): the author trades futures (and stocks in the TNT series). The book gives no complete exit, so the user's standard exits are labelled [Not from the book]. Actual index, ETF and stock runs (US and India) are a declared application, not the author's test. Ticks: tick_pct % of the previous close (auto: real tick on a stock). Cash-index shorts are hypothetical exposure.",
    };
    let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],basis);
    p.preferred_basket=Some("nifty50");p.market_adaptation=true;
    Some(p)
}
// ---- end Joe Ross block ----
/// Lane K28 (3 Nov 2026): rotation rules rank or weight several actual US ETFs on one account (books::rotation).
const ROTATION_BASIS:&str="Rotation across several actual US ETFs (books::rotation, lane K28): the rule's own universe is read from the vault's US price file, SPY supplies the calendar and the benchmark, and each holding is the ETF named in its trade. It runs only on SPY; an index, another ETF or a stock cannot stand in for the universe, and India has no sector or multi-asset series in the vault (decision #11).";
/// Lane K56 (5 Nov 2026, EP5): basket ranking rules rank the stocks of a vault basket and hold them on one account (books::rotation).
const ECQT_PAIR_BASIS:&str="Chan's GLD/GDX pair (books::ecqt on the two-leg spread engine, lane P1): the book's own two ETFs, GLD (the vault's US price file, the run's context and benchmark) and GDX (Norgate US Equities snapshot, joined by exact date). It runs only on GLD; no other instrument or market stands in for the pair.";
const ECQT_BB_BASIS:&str="Chan's ES mean-reversion rule (books::ecqt) on SPY 1-minute bars 2000-01..2025-10 built into 5-minute bars, as a declared stand-in for the E-mini S&P. Positions are held across sessions and overnight and there are no stops; every fill is at a bar's open. An own Python reference matched the engine trade for trade in two windows run separately (2000-2012: 12,025 trades; 2013-2025: 11,275).";
const RWTLC_ORB_BASIS:&str="Weissman's opening-range breakout (books::rwtlc) on SPY 1-minute bars 2000-01..2025-10, one liquid US ETF in place of the book's Intel example. A day trade: entry on a stop, two halves exited separately, anything left at the close. An own Python reference matched the engine trade for trade.";
const RBHETF_BASIS:&str="Hanna ETF Money Flow (books::rbhetf on the two-leg spread account, lane K3; R4 #392): the book trades eight US indices ranked by ReIS with the VXO; the vault holds five NSE indices and India VIX, so the run is on NIFTY 50 (the S&P 500 and the SPY leg) ranking NIFTY 50, NIFTY BANK, NIFTY IT, NIFTY MIDCAP 100 and NIFTY MIDCAP SELECT with India VIX as the VXO: a declared India adaptation (R4 #340). It also runs on S&P 500 Index (Norgate $SPX) as the book's own market with its eight indices and the VXO, from 5 Mar 1997 (R4 #922). It runs on no other ticker.";
const PAIRS_BASIS:&str="Pairs trade of two actual stocks (books::vanvliet on the two-leg spread engine, lane P1; R4 #297): Kumiega & Van Vliet name no pair, so the vault declares same-sector pairs (US KO/PEP, option XOM/CVX; India HDFCBANK/ICICIBANK, option TCS/INFY: 'pair chosen by the vault'). The stocks' own daily files are joined by exact date with the SPY or NIFTY 50 calendar; the index or ETF is the calendar and the benchmark, never a stand-in for the stocks. A pair chosen by the vault instead of the authors' unnamed pair is a declared application.";
const BASKET_BASIS:&str="Stock-basket ranking (books::rotation EP5, lane K56; user rule: rankings run on baskets, decision #20): the rule ranks the US stocks of a vault basket on the SPY calendar (default: every stock in the vault that was ever in the index, us_sp500_past / us_dow30_past, membership dates not known, decision #239; option: today's members; atm04_mtpg: the column's 18 named stocks) and each trade is one of those stocks. SPY is the calendar and the benchmark, never a stand-in for the stocks. India is withheld: the NSE basket is the 2026 member list, and a ranking over 20 years of today's members is dominated by survivorship bias (#239 (2)). A ranking on these baskets instead of the author's universe is a declared application.";
const SCSAITTA_BASIS:&str="Alex Saitta, 'A Price- And Volume-Based System', S&C V14:3 p.103-105: run on the Norgate T-bond continuous contract (R4 #293 (1)); lane IN2 (R4 #340, 17 Nov 2026) also runs it on NIFTY 50 and NIFTYBANK as a declared adaptation, UNVERIFIED: the index close stands for the contract's close and the NIFTY / BANKNIFTY nearest-expiry futures daily volume (data/intraday FUT1) for its volume; days without a verified futures volume stay gaps (no entry on them, never filled).";
fn base_policy(def:&StrategyDef)->Policy {
    if def.book==crate::books::hirsld::BOOK {let mut p=requirement("index_or_etf",&["index","etf"],crate::books::hirsld::BASIS);p.market_adaptation=true;return p;} // lane K4, D013827, R4 #614 d, #618
    if def.book==crate::books::girules::BOOK {let mut p=requirement("index_or_etf",&["index","etf"],"The Global Investor Book of Investing Rules (D053985, R4 #1053): long/cash switches signalled by US macro series; the bond rules are meant for bond ETFs (TLT, IEF). A declared application: the authors give no test.");p.market_adaptation=true;return p;} // lane K4
    if def.book=="apta" && def.id=="apta_nhnl_nse" {let mut p=index("Appel pp.124-125 adapted (R4 #340, lane Q3, UNVERIFIED): NIFTY 50, NIFTYBANK and NIFTYMIDCAP100 with the NSE's own daily new 52-week high / low counts (CM_52_wk_High_low files, 2019-10 onward). No independent trade reference; the book has no NSE result.");p.market_adaptation=true;return p;}
    if def.book=="apta" && def.id=="apta_nhnl" {return index("Appel pp.124-125: SPX only with actual NYSE new-high/new-low counts. Scoped independent reference comparisons matched 43 trade records; the original book study and arbitrary selected runs are not certified.");}
    if def.book==crate::books::bstar_candidate::BOOK && def.id==crate::books::bstar_candidate::ID {
        let mut p=requirement("declared_index_timing", &["index", "etf"], "Star and Navarte source crossover; R4 #357. Isolated candidate on actual NIFTY 50 and SPY only, subject to history checks; other instruments need independent review.");
        p.market_adaptation=true; return p;
    }
    if def.book==crate::books::nkms2::BOOK && def.id==crate::books::nkms2::CHAIKIN_ID {
        let mut p=requirement("declared_index_timing", &["index", "etf"], "Equis MS72PRFT.DTA record 93 and MetaStock 7.2 Chaikin example; R4 #353. Actual NIFTY 50 and SPY only, subject to history checks; other indices, ETFs, stocks and baskets remain unreviewed.");
        p.market_adaptation=true; return p;
    }
    if def.id==crate::books::nctg::NNM {let mut p=requirement("declared_index_timing", &["index"], "Kleinman, The New Commodity Trading Guide (2009) pp.99-110, Natural Number Method (R4 #1323): the book trades US commodity futures; NIFTY 50 futures are a declared application, not the author's test.");p.market_adaptation=true;return p;} // lane K5
    if def.id=="scsaitta_volma" {return requirement("futures",&["futures","index"],SCSAITTA_BASIS);} // lane IN2 (R4 #340): the T-bond contract, plus the declared India index adaptation
    if let Some(basis)=crate::futures::k4893_basis(def.id) {let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], basis);p.market_adaptation=true;return p;} // R4 #893 (7)
    if !crate::futures::is_dual(def.id) {if let Some(basis)=crate::futures::card_basis(def) {return requirement("futures",&["futures"],basis);}} // lane F1 (R4 #293): the named continuous contract
    if intraday_p1(def) && intraday_w1_spx_id(def.id) {let mut p=requirement("declared_index_timing", &["index"], INTRADAY_W1_SPX_BASIS);p.market_adaptation=true;return p;} // intraday wave 1
    if def.id==crate::books::metwo::BALANCE {let mut p=requirement("declared_index_timing", &["index","etf"], "Robert Krausz in Etzkorn (ed.), What Works in Online Trading (2001) pdf p.158-164: shown on 78-minute America Online bars; run on the SPX and SPY 1-minute data (R4 #340, #1209).");p.market_adaptation=true;return p;} // lane K5
    if matches!(def.id,"mewwot_rsi9_double"|"mewwot_vol_break") {let mut p=requirement("declared_index_timing", &["etf"], "Rob Saidenberg interview in Etzkorn (ed.), What Works in Online Trading (2001) pdf p.283-287: S&P futures systems; run on the SPY 1-minute bars (R4 #1209).");p.market_adaptation=true;return p;} // lane K1
    if def.id=="ecqt_es_bb_5m" {let mut p=requirement("declared_index_timing", &["etf"], ECQT_BB_BASIS);p.market_adaptation=true;return p;} // lane K3 (F2)
    if def.id=="rwtlc_orb_gap" {let mut p=requirement("declared_index_timing", &["etf"], RWTLC_ORB_BASIS);p.market_adaptation=true;return p;} // lane K3
    if intraday_p1(def) {let mut p=requirement("declared_index_timing", &["index","etf"], INTRADAY_P1_BASIS);p.market_adaptation=true;return p;} // intraday phase 1
    if options_p2(def) && def.book=="as51ts" {return requirement("options_underlying", &["index"], AS51_OPT_BASIS);} // lane F2: the book's own market (NIFTY weekly options)
    if options_p2(def) {let mut p=requirement("options_underlying", &["index","etf"], OPTIONS_P2_BASIS);p.market_adaptation=true;return p;} // options phase 2
    if let Some(p)=connors_final_policy(def) {return p;} // connors-final block
    if let Some(p)=lwilliams_policy(def) {return p;} // Larry Williams block
    // ---- Schwager block (2026-10-23) ----
    if let Some(p)=schwager_policy(def) {return p;}
    if let Some(p)=elder_policy(def) {return p;} // Elder block
    if let Some(p)=pring_policy(def) {return p;} // Pring block
    if def.id=="kbttm_stoch_avg" {return requirement("individual_stock", &["individual_stock"], "Kedrick F. Brown, Trend Trading (2006), PDF p.128-130: Chevron, traded on its basket with the XOI and S&P 500 indexes.");}
    if matches!(def.id,"kbttm_pilot"|"kbttm_pilot24") {return requirement("individual_stock", &["individual_stock"], "Kedrick F. Brown, Trend Trading (2006), PDF p.116-124: a US stock traded on the NASDAQ Composite's signal.");}
    if def.id=="kbttm_rotation" {return requirement("declared_index_timing", &["index"], "Constance Brown, Technical Analysis for the Trading Professional, PDF p.206-208: signals on the NASDAQ Composite, holdings NASDAQ Composite and S&P 500; run on the Nasdaq Composite (Norgate $COMP) calendar.");} // lane K5
    if crate::books::rotation::is_rotation(def.id) {let mut p=etf(crate::books::rotation::futures_universe(def.id).map_or(ROTATION_BASIS,|u|u.1));p.market_adaptation=def.book=="fbrs";return p;} // lane K28 rotation block
    if crate::books::rotation::is_basket(def.id) {let basis=if def.id=="atm10_weak_rotation" {crate::books::rotation::KNAPP_BASIS} else {BASKET_BASIS};let mut p=requirement("index_or_etf",&["index","etf"],basis);p.market_adaptation=true;return p;} // lane K56 EP5 block
    if def.id=="kftsm_cot_jiler" {let mut p=requirement("etf",&["etf"],"Kaufman pp.351-353: a futures report rule; run on SPY with the S&P 500 futures positions as a declared adaptation.");p.market_adaptation=true;return p;}
    if def.id=="jpcppt_cot" {let mut p=requirement("etf",&["etf"],"Person p.88: a futures report rule; run on SPY with the S&P 500 futures positions as a declared adaptation (R4 #1197).");p.market_adaptation=true;return p;}
    if def.id=="bscot_cot_ma" {let mut p=requirement("etf",&["etf"],"Briese, The Commitments of Traders Bible, Ch.9: the rule was tested on S&P 500 futures; run on SPY at its own open as a declared adaptation (R4 #799).");p.market_adaptation=true;return p;}
    if def.id==crate::books::ecqt::PAIR {return requirement("etf",&["etf"],ECQT_PAIR_BASIS);} // lane P1: Chan's GLD/GDX pair on the GLD context
    if crate::books::mcmop::is_spread(def.id) {let mut p=index(crate::books::mcmop::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K2 (R4 #1021)
    if def.id==crate::books::hljei::ID {let mut p=requirement("etf",&["etf"],"Haugen & Lakonishok, The Incredible January Effect ch.5 (pdf pp.117-121): the Clark-Ziemba spread, long a small-cap leg and short the S&P 500, 15 December to 15 January; Value Line futures are not held, so the SPY context with IWM as the small-cap leg (declared adaptation, R4 #340), UNVERIFIED");p.market_adaptation=true;return p;} // lane K4 (hljei)
    if def.id==crate::books::dobf2::ID {let mut p=requirement(crate::books::dobf2::POLICY_KIND.0,crate::books::dobf2::POLICY_KIND.1,crate::books::dobf2::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (dobf2)
    if def.id==crate::books::bntnt::BREAKOUT {let mut p=stock(crate::books::bntnt::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K2 (R4 #1033)
    if def.id==crate::books::nktrd::ID {let mut p=requirement(crate::books::nktrd::POLICY_KIND.0,crate::books::nktrd::POLICY_KIND.1,crate::books::nktrd::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (nktrd)
    if def.id==crate::books::lkmme::ID {let mut p=requirement(crate::books::lkmme::POLICY_KIND.0,crate::books::lkmme::POLICY_KIND.1,crate::books::lkmme::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (lkmme)
    if def.book==crate::books::weir::BOOK {let mut p=requirement(crate::books::weir::POLICY_KIND.0,crate::books::weir::POLICY_KIND.1,crate::books::weir::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (weir)
    if def.id==crate::books::pring120::ID {let mut p=requirement(crate::books::pring120::POLICY_KIND.0,crate::books::pring120::POLICY_KIND.1,crate::books::pring120::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (pring120)
    if def.id==crate::books::sdytm::DIV {return index("Stein and DeMuth, Yes You Can Time the Market, dividend-yield timer: S&P 500 price over S&P 500 dividends; SPX and Norgate $SPX only (R4 #730/#743)");}
    if def.id==crate::books::sdytm::ID {let mut p=requirement(crate::books::sdytm::POLICY_KIND.0,crate::books::sdytm::POLICY_KIND.1,crate::books::sdytm::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (sdytm)
    if def.book==crate::books::dnbb::BOOK {let mut p=requirement(crate::books::dnbb::POLICY_KIND.0,crate::books::dnbb::POLICY_KIND.1,crate::books::dnbb::basis(def.id));p.market_adaptation=true;return p;} // lane K4 (dnbb)
    if def.id==crate::books::jpma::ID {let mut p=requirement(crate::books::jpma::POLICY_KIND.0,crate::books::jpma::POLICY_KIND.1,crate::books::jpma::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (jpma)
    if def.id==crate::books::skmi::ID {let mut p=requirement(crate::books::skmi::POLICY_KIND.0,crate::books::skmi::POLICY_KIND.1,crate::books::skmi::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (skmi)
    if def.book==crate::books::kswb::BOOK {let mut p=requirement(crate::books::kswb::POLICY_KIND.0,crate::books::kswb::POLICY_KIND.1,crate::books::kswb::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (kswb)
    if def.id==crate::books::nkfx::ID {let mut p=requirement(crate::books::nkfx::POLICY_KIND.0,crate::books::nkfx::POLICY_KIND.1,crate::books::nkfx::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (nkfx)
    if def.id==crate::books::jrfut::ID {let mut p=requirement(crate::books::jrfut::POLICY_KIND.0,crate::books::jrfut::POLICY_KIND.1,crate::books::jrfut::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (jrfut)
    if def.id==crate::books::bdfx::ID {let mut p=requirement(crate::books::bdfx::POLICY_KIND.0,crate::books::bdfx::POLICY_KIND.1,crate::books::bdfx::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (bdfx)
    if def.id==crate::books::ttdms::ID {let mut p=requirement(crate::books::ttdms::POLICY_KIND.0,crate::books::ttdms::POLICY_KIND.1,crate::books::ttdms::POLICY_BASIS);p.market_adaptation=true;return p;} // lane K4 (ttdms)
    if def.id=="bnstc_dow_spx_pair" {let mut p=requirement("index",&["index"],"Benning, Trading Strategies for Capital Markets ch.20 (pp.392-399): the Dow / S&P 500 pair on the two-leg spread account, the S&P 500 index (SPX) with the Dow Jones Industrial close as the second leg; the fitted coefficients are those of the book (US indices only), UNVERIFIED");p.market_adaptation=true;return p;} // lane K4 (bnstc)
    if crate::books::hsta::is_spread(def.id) {let mut p=requirement("index",&["index"],"Stock Trader's Almanac 2007 p.114 sector index windows: the held sector index is bought and sold; the S&P 500 Index context only supplies the calendar (R4 #1019)");p.market_adaptation=true;return p;}
    if crate::books::rbhetf::is_spread(def.id) {let mut p=requirement("index",&["index"],RBHETF_BASIS);p.market_adaptation=true;return p;} // lane K3: Hanna ETF Money Flow on the five NSE indices (declared India adaptation)
    if def.id=="hmdma_pep_ko" {let mut p=requirement("index_or_etf",&["index","etf"],"Heydt's Zipline pairs trade of two actual stocks, Pepsi and Coca-Cola (books::hmpair on the two-leg spread engine; lane K2): the stocks' own daily files are joined by exact date with the SPY calendar; the index is only the calendar and the benchmark, never a stand-in for the stocks.");p.market_adaptation=true;return p;} // lane K2
    if crate::books::palomar::is_spread(def.id) {let mut p=requirement("index_or_etf",&["index","etf"],"Palomar, Portfolio Optimization Sec.15.5 pairs trading (books::palomar on the two-leg spread engine, lane K6): KO and PEP, the vault's declared US pair (the same closes as vvqmm_pairs), joined by exact date with the SPY calendar; the index or ETF is the calendar and the benchmark, never a stand-in for the stocks. four labelled readings (R4 #339/#400); the printed daily hedge-ratio rebalance is coded as a chain of one-day spread positions (REV-1217j).");p.market_adaptation=true;return p;}
    if crate::books::polesa::is_spread(def.id) {let mut p=requirement("index_or_etf",&["index","etf"],"Pole, Statistical Arbitrage Ch.3 Rule 2 (books::polesa on the two-leg spread engine, lane K6): the book's own pair, Continental Airlines minus AMR, from the vault's delisted-name basket files (CAL-201009, AAMRQ-201312), joined by exact date with the SPY calendar; the index or ETF is the calendar and the benchmark, never a stand-in for the stocks. Printed result: 19 trades, 15 winners, 4 losers, 2000-2003 (p.44).");p.market_adaptation=true;return p;}
    if def.id=="vvqmm_pairs" {let mut p=requirement("index_or_etf",&["index","etf"],PAIRS_BASIS);p.market_adaptation=true;return p;} // lane P1 pairs block
    if def.book==crate::books::mqea::BOOK {return index("MetaTrader expert advisors from the research share (Q553): forex scripts that trade any chart on closed bars; run on actual index series only (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340, #381); UNVERIFIED");} // lane K2 Q553
    if def.id==crate::books::pvelez::DROP {return stock("Velez & Capra, Tools & Tactics for the Master Day Trader, 3 to 5 bar drop with the reversal-bar entry (pdf p.219-323): US stocks only (the stop offset and the break-even gain are US dollar amounts). R4 #1206.");} // lane K5
    if def.id==crate::books::pvelez::KEY_BUY {return stock("Velez & Capra, Tools & Tactics for the Master Day Trader, Key Buy setup (Ch.14 pp.293-297) with the Ch.15 stops (pp.306-313): a daily stock rule shown on US stocks priced $20-$40 with 1/8 and 1/16 USD ticks; run on actual stocks only; UNVERIFIED");} // lane K1 catalogue-1214 D039009
    if def.book==crate::books::pattrd::BOOK {let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Pattern Trading Educational Services (2002) Model D: a daily and weekly MACD plus Bollinger centre line model the author applies to commodities, indexes and stocks; run on actual indices, ETFs and stocks as a declared adaptation (R4 #340); UNVERIFIED");p.market_adaptation=true;return p;} // lane K1 catalogue-1214 D073250
    if def.book==crate::books::gunnreg::BOOK && def.id!="gunnreg_turtle" {return index("Gunn Trading Regime Analysis (2009): moving-average, rate-of-change and MATE regime rules shown on indices, currencies and yields; run on actual indices as a declared application; UNVERIFIED");}
    if def.book==crate::books::gunnreg::BOOK {return index("Gunn Trading Regime Analysis, ch.15 (Turtle type system): the rules name no market (the example is a weekly currency chart); run on daily closes of actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 catalogue-1214 D042163
    if def.book==crate::books::ltsws::BOOK {return index("Lee & Tryde lunar buy-sell (Timing Solutions for Swing Traders, ch.9): tested by the cited report on equity indices (FTSE, DAX, Hang Seng, S&P 500); the book says the signal 'corresponds better to major indexes, commodities'; run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 catalogue-1214 D013512
    if def.id=="mcsb_breakout20" {return stock("McCall & Whistler, The Swing Trader's Bible, breakout scan (ch.15 pp.144-147): a scan of single stocks with a volume floor")}
    if def.id=="bbyo_bigger_fool" {return stock("Busby, Winning the DayTrading Game p.3: stock options on oil stocks; shares are a declared application")}
    if def.book==crate::books::mcsb::BOOK {return index("McCall & Whistler, The Swing Trader's Bible, RSIX (ch.6) and 21-EMA envelope reversal (ch.5): the book's examples are single stocks and the NASDAQ Composite on daily bars; run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 catalogue-1214 D000708
    if def.book==crate::books::dwsmg::BOOK {return stock("Daragan, How to Win the Stock Market Game (pp.40-47): oversold / overbought individual stocks by the 16-day deviation and trend parameters on daily closes; run on actual stocks only; UNVERIFIED");} // lane K1 catalogue-1214 D012409
    if def.book==crate::books::jcdbox::BOOK {return stock("Cox, Nicolas Darvas Trading Secrets, Classic Darvas box (pp.32-48): a rule for single stocks (Darvas traded NYSE/AMEX stocks) on daily bars; run on actual stocks only; UNVERIFIED");} // lane K1 catalogue-1214 D044558
    if def.book==crate::books::andgap::BOOK {return index("Andrews, Understanding Gaps, baseline opening-gap fade: the book tests the E-mini S&P 500 session open; run on the actual index daily open / close (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340), the 1-point minimum gap scaled to 0.1% of the prior close; UNVERIFIED");} // lane K1 catalogue-1214 D043482
    if def.book==crate::books::vtiss::BOOK {return index("Van Tharp Institute swing course notes (Channeling, Overreaction): the notes trade ten index ETFs (SPY, QQQ, DIA, MDY, IWM, EFA, ILF, EEM, EPP, IEV); run on actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 catalogue-1214 D000860
    if def.id=="lkqts_rate_timing" {return requirement("index_or_etf",&["index","etf"],"Kestner, Quantitative Trading Strategies (pp.292-296): monthly timing of the S&P 500 with Treasury yields; run on US index or ETF only.");} // lane K1
    if def.id=="apta_monetary" {return requirement("index_or_etf",&["index","etf"],"Appel, Intermediate Monetary Filter (pp.36-39): the rule moves in and out of the Nasdaq Composite on the trend of 3- and 5-year Treasury yields; other indices and ETFs are a declared application.");} // lane K1
    if def.id==crate::books::ddiv::EPS {return index("Davis, The Dick Davis Dividend (PDF p.253): S&P 500 earnings against a year earlier decide holding the S&P 500; S&P 500 only");}
    if def.book==crate::books::gibson::BOOK {return index("Gibson, Asset Allocation (PDF pp.100-101), Shen's rule: the S&P 500 earnings yield less the Treasury bill yield decides holding the S&P 500; S&P 500 only");}
    if def.book==crate::books::hassett::BOOK {return index("Hassett, Bubbleology (PDF p.135): the S&P 500 P/E against its own past average decides holding the S&P 500; S&P 500 only");}
    if def.book==crate::books::winston::BOOK {let mut p=requirement("index_or_etf",&["index","etf"],"Winston, Microsoft Excel Data Analysis and Business Modeling ch.12 (Figure 12-3): the S&P index against its 15-month average; SPX and Norgate $SPX, SPY as the index ETF (declared application)");p.market_adaptation=true;return p;} // lane K1
    if def.book==crate::books::brussee::BOOK {return index("Brussee, Getting Started in Investment Analysis (PDF pp.138-139): the S&P 500 price/dividend ratio decides holding the S&P 500; S&P 500 only");}
    if def.id=="tchic_4pct" {return requirement("index_or_etf",&["index","etf"],"Weintraub, Trading Chicago Style (printed p.221), 4% dip system, written for S&P 500 futures (and Dow futures): run on indices and ETFs as a declared application, unverified.");} // lane K2 D054738
    if def.id.starts_with("clmkb_cycle") {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Clasing, weighted percent-change cycle oscillators (printed pp.106-107): the book's market is the Dow Jones Industrials and it says they are applicable to individual stock prices; other indices, ETFs and single stocks are a declared application, unverified.");} // lane K2 D056695
    if def.book==crate::books::clasing::BOOK {return requirement("index_or_etf",&["index","etf"],"Clasing, Market Barometer (printed pp.93-104): the rule buys the Dow Jones Industrial Average from the breadth of 100 large NYSE stocks; runs on other indices and ETFs are a declared application, unverified.");} // lane K1 D056695
    if def.book==crate::books::jlmf::BOOK {let mut p=requirement("index_or_etf",&["index","etf"],"Langham, Cyclical Market Forecasting (Uranus-Saturn aspect zones): the book forecasts the Dow Jones; run on index and ETF closes, India indices as a declared adaptation (R4 #340); UNVERIFIED");p.market_adaptation=true;return p;} // lane K3 catalogue-1214 D056208
    if def.id=="jcmtt_trin" {return requirement("index_or_etf",&["index","etf"],"Carter, Mastering the Trade: TRIN close extremes on NYSE breadth; the book trades S&P futures; runs on US indices, ETFs and stocks are a declared application; UNVERIFIED");} // admitted by the NYSE breadth route, not the jcarter ADMISSION
    if def.id=="cmtl1_three_gaps" || def.id=="cmtl1_squeeze_alert" {let mut p=requirement("stock_etf_or_index",&["individual_stock","etf","index"],"CMT Level I (gaps p.253, candle squeeze alert p.206): shown on stocks; run on stocks, funds and index closes, India as a declared adaptation; UNVERIFIED");p.market_adaptation=true;return p;} // lane K1 row sweep
    if def.id==crate::books::cmtl1::CMF || def.id==crate::books::cmtl1::SWING {let mut p=requirement("stock_or_etf",&["individual_stock","etf"],"CMT Level I (Chaikin money flow p.242; swing reversal p.310): needs real traded volume, so stocks and funds, no cash index; UNVERIFIED");p.market_adaptation=true;return p;} // lane K1 row sweep
    if def.book==crate::books::cmtl1::BOOK {let mut p=requirement("index_or_etf",&["index","etf"],"CMT Level I, Kaufman point-and-figure 3-box reversal (daily highs and lows): run on index and ETF closes, India indices as a declared adaptation (R4 #340); the book tests futures 2000-2010 (not reproduced); UNVERIFIED");p.market_adaptation=true;return p;} // lane K3 catalogue-1214 D041907
    if crate::books::cmtl2::RULES_1027.contains(&def.id) && def.id!="cmtl2_ad_ratio_fade" {let mut p=requirement("index_or_etf",&["index","etf"],"CMT Level II trading rules (R4 #1027): the book shows them on futures and index charts; run on indexes and funds, a declared adaptation; UNVERIFIED");p.market_adaptation=true;return p;} // lane K4
    if def.id=="cmtl2_ad_ratio_fade" {let mut p=requirement("index_or_etf",&["index","etf"],"CMT Level II, Connors advance/decline ratio (p.519): NYSE breadth traded on the S&P 500; UNVERIFIED");p.market_adaptation=true;return p;} // lane K4
    if crate::books::cmtl2::CARDS.contains(&def.id) {let mut p=requirement("index_or_etf",&["index","etf"],crate::books::cmtl2::BASIS);p.market_adaptation=true;return p;} // lane K1 R4 #1022
    if def.id==crate::books::elsss::NH_ID {let mut p=requirement("index_or_etf",&["index","etf"],"Elder, Sell and Sell Short (2008) p.21: US new highs minus new lows against the S&P 500 (R4 #1188).");p.market_adaptation=true;return p;}
    if def.book==crate::books::cmtl2::BOOK {let mut p=requirement("index_or_etf",&["index","etf"],"CMT Level II rules on a major index (Woodshedder ROC method; R4 #1005: Ned Davis stochastic, breadth thrust, Force Index spike): run on index and ETF closes, India indices as a declared adaptation (R4 #340); UNVERIFIED");p.market_adaptation=true;return p;} // lane K1 catalogue-1214 D041908
    if def.id=="tywew_ema15_30" {return etf("Kraft, Trade Your Way to Wealth, Chapter 8 p.114: the 15-day / 30-day exponential average crossover is described on the QQQQ ETF (and ETFs generally); run on the actual QQQ ETF only; UNVERIFIED");} // lane K2 D058172
    if def.book==crate::books::itcwb::BOOK {return etf("Index Trading Course Workbook p.119: the DIA Monthly Expiration System trades the DIA ETF (the Dow Jones Industrials ETF) and reads the Dow index close; run on the actual DIA ETF only; UNVERIFIED");} // lane K2 D056918
    if def.book==crate::books::whqcci::BOOK {return index("Whistler, Macro to Micro Volatility Trading, Quad CCI strategy (Appendix A): the book shows hourly charts of EUR/USD and IBM; run on daily bars of actual indices (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K2 D000715
    if def.id==crate::books::mcmil::PCR {return index("McMillan, Profit with Options, Ch.3 (pdf pp.115-119): the equity-only put-call ratio as a contrary signal for the broad market, traded by the author with index options; run on a US index long or short, a declared adaptation (R4 #340); UNVERIFIED");} // lane K5, R4 #1202
    if def.book==crate::books::mcnyo::BOOK {return index("McMillan NYSE Oscillator (option strategies course slides): a broad-market breadth signal the author prefers to trade with OEX options; run on a US index long or short with the NYSE advance / decline series, a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q565
    if def.book==crate::books::currn::BOOK {return index("Curran 3-Line Break method (TradingMarkets course): the module day-trades the E-mini S&P 500 on one-minute charts; run on the NSE index 1-minute series only (point values scaled by the day's first price / 1,000), a declared adaptation (R4 #340, #380); UNVERIFIED");} // lane K1 Q565
    if def.book==crate::books::clday::BOOK {return index("Clayburg five-minute stochastic short system (Stocks & Commodities V20:3): a day system on five-minute bars with no market named in the rules; run on the NSE indices from 1-minute data as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q560 A2950
    if def.book==crate::books::trmz::BOOK {return index("Trongone Middle Zone (Stocks & Commodities V24:12): the article trades the QQQQ (Nasdaq-100 ETF) in 5-minute bars; run on the NSE index 1-minute series only (cent thresholds scaled by the open / 36.94, clock times mapped by the offset from the open), a declared adaptation (lead decision Q550, R4 #380, R4 #340); UNVERIFIED");} // lane K1 Q550
    if def.book==crate::books::bigdog::BOOK {return index("%Big Dog (traderassist.com): the code trades an S&P 500 series against the T-bond; run on SPX with the Norgate T-bond back-adjusted close only (a US index and bond pair), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q548 J1:2203
    if def.book==crate::books::atlas35::BOOK {return index("Atlas-35 (trading-systems.info): the code trades an S&P 500 series against the Dow Jones Utility Average; run on SPX with the Norgate $DJU series only (a US index pair), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q548 J1:1899
    if def.book==crate::books::kasun::BOOK {return index("Katz sunspot system (Stocks & Commodities V15:9): the article trades the S&P 500 future and Chicago wheat on the daily sunspot number; run on actual indices only (SPX / NDX / DJI and index ETFs where the SUNSPOTS series is held) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q548 A2242
    if def.id=="sflot_jump" {return index("Secrets of Floor Traders (1998), Levin's 10-minute engulfment jumps on S&P 500 futures with 1997-quote points; run on index minute series with price-relative points, a declared adaptation (R4 #380/#1019); UNVERIFIED (no trade list printed)");}
    if def.id=="hpifd_pivot_zone" || def.id=="hpifd_spike_day" {return index("High-Powered Investing All-in-One For Dummies, Book VIII daily-bar tactics, stated for any traded security; run on index series, a declared adaptation (R4 #340/#1021); UNVERIFIED (no results printed)");}
    if def.id=="sflot_otf" {return index("Secrets of Floor Traders (1998), One-Time Framing: the book trades the S&P 500 futures on 30-minute bars with 1997-quote points; the 40/50/70/60-point amounts are carried price-relative (points/100 x previous close / 965, #380) and the day is closed at the session close (R4 #466); run on index minute series only (SPX, NSE NIFTY 50 / NIFTYBANK), a declared adaptation (R4 #340/#364); UNVERIFIED (the book prints no statistics)");} // lane K3 14 Dec 2026 D055213
    if def.id=="dtwao_open_retrace" {return index("DayTradeToWin, At The Open Trade: the book trades the E-mini S&P 500 (first 30 minutes of the New York session); the 6-point stop and 2-point target are carried price-relative (points x previous close / 1,350, #380); run on index minute series only (SPX, NSE NIFTY 50 / NIFTYBANK), a declared adaptation (R4 #340/#364); UNVERIFIED (the book prints no results)");} // lane K3 14 Dec 2026 D073069
    if def.id=="dkfer_three_close" {return index("Ferrera, Keys to Successful Speculation: the three-close counter-trend rule is stated for any market (the book mixes stocks, futures and options); run on index minute series only (SPX, NSE NIFTY 50 / NIFTYBANK), a declared adaptation (R4 #340/#364); UNVERIFIED (the book prints no results)");} // lane K3 14 Dec 2026 D042370
    if def.id=="fivy_sma10" {return index("Faber, The Ivy Portfolio, timing model (p.143): the book applies the 10-month SMA rule to the S&P 500 and other asset-class total-return series; run on index series only (SPX, the NSE NIFTY 50 / NIFTYBANK price indices), a declared adaptation (R4 #340/#364); UNVERIFIED (the S&P 500 total-return results are not reproducible on the vault data)");} // lane K3 14 Dec 2026 D017653
    if def.id=="fidmm_ema04" {return index("Martin & McCann, Investor's Guide to Fidelity Funds, Ch.7 market timing (p.92-95): the book times the monthly S&P 500 total-return series against 90-day T-bills; run on the SPX price index with the DTB3 bill leg, or on NIFTY 50 / NIFTYBANK with p.cash = 0 (cash earns nothing, no Indian bill series), a declared adaptation (R4 #340/#364); UNVERIFIED (the printed 1967-1988 Table 7-1 results are not reproducible on the vault data)");} // lane K2 22 Dec 2026 D054505
    if def.id=="mamis_adma" {return index("Mamis, The Nature of Risk, Chart 13 (p.170): NYSE breadth (10/30-day average of net advances) timing the Dow Jones Industrial Average; run on US index series only (the vault holds NYSE advances and declines, no Indian twin is coded), a declared adaptation (R4 #340/#364); UNVERIFIED (the book prints two Chart 13 signals and no statistics)");} // lane K2 22 Dec 2026 D016269
    if def.id=="ggeai_cppi" {return etf("Encyclopedia of Alternative Investments (2009), Dynamic Asset Allocation (p.158): CPPI between a risky asset and a risk-free asset; here SPY and a T-bill proxy (declared application)"); }
    if def.id=="rubpi_floor0" {return etf("Rubinstein on Derivatives, ch.7 (pdf pp.357-377): portfolio insurance on the S&P 500 and T-bills, run by the book for 1981, 1982 and 1985; here US ETFs with a T-bill proxy; UNVERIFIED"); } // lane K1 D054999
    if def.id=="jenkrb_reversal_bar" {return index("Jenkins, The Geometry of Stock Market Profits, Trading Tip 2 (pp.123-124): the book applies the reversal bar to stocks, futures and indexes on any bar size; run on daily index bars only (SPX, NSE NIFTY 50 / NIFTYBANK), a declared adaptation (R4 #340/#364); UNVERIFIED (the book prints no results)");} // lane K2 22 Dec 2026 D042491
    if def.id=="bqta_zscore" {return stock("Bandy, Quantitative Technical Analysis, z-score model (Figures 7.8-7.9): the book runs it on the XLF ETF and on S&P 500 and S&P 600 stocks; run on actual stocks only (NSE Nifty 50 basket), percentages only, no fixed dollar amount is read; UNVERIFIED (XLF and the S&P 500 results are not reproducible on the vault data)");} // lane K3 14 Dec 2026 D010832
    if def.id=="bqta_rsi" {return stock("Bandy, Quantitative Technical Analysis, RSI model (Figures 7.6-7.7): the book runs it on the XLF ETF and on S&P 500 and S&P 600 stocks; run on actual stocks only (NSE Nifty 50 basket), percentages only, no fixed dollar amount is read; UNVERIFIED (XLF and the S&P 500 results are not reproducible on the vault data)");} // lane K3 14 Dec 2026 D010832 (RSI card, 18 Dec 2026)
    if def.id=="bqta_pir" {return stock("Bandy, Quantitative Technical Analysis, PIR model (Figures 7.10-7.11): the book runs it on the XLF ETF and on S&P 500 and S&P 600 stocks; run on actual stocks only (NSE Nifty 50 basket), percentages only, no fixed dollar amount is read; UNVERIFIED (XLF and the S&P 500 results are not reproducible on the vault data)");} // lane K3 14 Dec 2026 D010832 (PIR/DPO cards, 18 Dec 2026)
    if def.id=="bqta_dpo" {return stock("Bandy, Quantitative Technical Analysis, DPO model (Figures 7.12-7.13): the book runs it on the XLF ETF and on S&P 500 and S&P 600 stocks; run on actual stocks only (NSE Nifty 50 basket), percentages only, no fixed dollar amount is read; UNVERIFIED (XLF and the S&P 500 results are not reproducible on the vault data)");} // lane K3 14 Dec 2026 D010832 (PIR/DPO cards, 18 Dec 2026)
    if ["bqta_rsi2","bqta_ma200_rsi4","bqta_onepct","bqta_logic_exit","bqta_target","bqta_maxloss","bqta_chandelier","bqta_parabolic"].contains(&def.id) {return etf("Bandy, Quantitative Technical Analysis (Ch.2 and Ch.6 programs): the book tests on index ETFs (SPY, QQQ, IWM, EEM and country funds, p.75) and gives its indicator examples on such funds; percentages only; UNVERIFIED");} // lane K5 31 Dec 2026 D010832
    if def.id=="bqta_diffusion" {return etf("Bandy, Quantitative Technical Analysis, diffusion index (p.224-228): trades the financial sector ETF XLF on an index of nine of its stocks; run on XLF only; UNVERIFIED");} // lane K5 31 Dec 2026 D010832
    if def.id=="afts_mac_long" || def.id=="afts_mac_ls" {return index("Carver, Advanced Futures Trading Strategies, strategies five and six (p.125-127, 137): the book runs the 64/256 EWMA crossover filter on back-adjusted futures across 100+ instruments with risk-scaled positions; run on index price series only (SPX, NSE NIFTY 50 / NIFTYBANK) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (the printed S&P 500 micro future statistics are not reproducible on the vault data)");} // lane K3 15 Dec 2026 D041291
    if def.id=="ks151_two_ma" || def.id=="ks151_three_ma" {return index("Kakushadze and Serur, 151 Trading Strategies, sections 3.12-3.13: the book describes single-stock moving-average strategies as formulas; run on index price series only (SPX, NSE NIFTY 50 / NIFTYBANK) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (no printed results)");} // lane K3 15 Dec 2026 D012191
    if crate::books::lwpound::is(def.id) {return future("Larry Williams, Trade Stocks and Commodities with the Insiders, Ch.7 British pound price and volume test (printed pp.88-91): the book tests British pound futures; run on the Norgate British Pound continuous contract (&6B, back-adjusted) with the file volume column as a declared adaptation (R4 #340, #471); dollars at the 62,500 pound contract; UNVERIFIED until compared with the printed 102 trades and $42,673");} // lane K2 19 Dec 2026 D012804
    if crate::books::sfo::futures_market(def.id).is_some() {return future("Toepke / MRCI printed seasonal windows (SFO Magazine V2#6 p.64, V3#3 p.128) on 10-year T-note and natural gas futures; run on the Norgate back-adjusted continuous contract (#340); UNVERIFIED");} // lane K4
    if def.id=="drtr_tr_sar" {return future("Charles Drummond, How to Make Money in Futures ... and Lots of It (1979), T.R. stop-and-reverse (pdf pp.250-254): stated for commodity futures; run on the Norgate back-adjusted continuous contracts of the markets in the 1975 table that the engine holds (R4 #340, #471), one contract, no pyramid; UNVERIFIED (the printed 1975 table is outside the data and its OCR is garbled)");} // lane K2 19 Dec 2026 D057839
    if def.id=="gnstd_prior_year" {return index("W.D. Gann, New Stock Trend Detector (1936), prior-year top and bottom 3-point breakout (pp.23, 47-49): the book trades individual stocks of the 1930s and the Dow-Jones averages; run on index price series only (Dow, S&P 500, Nifty 50) as a declared adaptation (R4 #166/#380, #340): the 3 points are 3 percent of the old top or bottom, one fixed unit; UNVERIFIED (hindsight chart examples, no result table)");} // lane K2 19 Dec 2026 D067566
    if def.id=="stspread_ma4020" {return index("Stanzione, Making Money from Financial Spread Trading (2002), My Moving Average Rules: the 40-day and 20-day simple average rule on daily closes of any index, share or currency (the book shows the Dow, Tesco and an FX pair); run on the Nifty 50 and Bank Nifty daily index series as a declared adaptation (R4 #340), percentages only, the spread-betting stake is not read; UNVERIFIED (the book prints one dated example, no result table)");} // lane K2 18 Dec 2026 D050923
    if def.id==crate::books::corlsh::HIK {return stock("Corcoran, Long/Short Market Dynamics, Ch.5 Hikkake (the book scans a 500-stock universe and shows Foundry Networks on daily bars): daily bars on actual stocks (US S&P 500 and NSE Nifty 50 baskets), prices as given, no fixed amount is read; UNVERIFIED (one printed example, no result table)");} // lane K2 18 Dec 2026 D041856
    if def.id==crate::books::vidpt::PAIR {return requirement("etf",&["etf"],crate::books::vidpt::POLICY_TEXT);} // lane K5 17 Dec 2026 D057137
    if def.id==crate::books::revdk::PAIR {return requirement("etf",&["etf"],"Reverre, The Complete Arbitrage Deskbook, Chapter 10 pp.474-480: the Royal Dutch / Shell ratio pair on the two-leg spread engine (books::revdk): the two ADRs read from extra_data/us/RDSH.csv on the SPY calendar (SPY is the calendar and the benchmark, never a stand-in). UNVERIFIED: the printed two-year totals are not reproduced.");}
    if def.id==crate::books::revdk::DOW {return requirement("etf",&["etf"],"Reverre, The Complete Arbitrage Deskbook, Chapter 10 pp.481-486: five Dow stock pairs on the two-leg spread engine (books::revdk): the stocks' own daily files are joined by exact date with the SPY calendar, traded from 1 December 1999 (the month after the pairs were picked). UNVERIFIED.");}
    if def.id==crate::books::kfatsp::PAIR || def.id==crate::books::kfatsp::RATIO || def.id==crate::books::kfatsp::STRESS || def.id==crate::books::kfatsp::FUT || crate::books::kfatsp::is_neutral(def.id) {return requirement("etf",&["etf"],crate::books::kfatsp::POLICY_TEXT);} // lane K4 R4 #1310
    if def.id==crate::books::aqfin::PAIR {return requirement("etf",&["etf"],crate::books::aqfin::POLICY_TEXT);} // lane K5 17 Dec 2026 D050741
    if def.id==crate::books::pliuqt::PAIR {return requirement("etf",&["etf"],"Liu, Quantitative Trading Strategies Using Python, ch.8 pp.250-254: the Google / Microsoft z-score pairs trade on the two-leg spread engine (books::pliuqt, lane K6): the stocks' own daily files are joined by exact date with the SPY calendar; the index or ETF is the calendar and the benchmark, never a stand-in for the stocks.");} // lane K6 18 Dec 2026 D041750
    if def.id==crate::books::corlsh::PAIR {return requirement("etf",&["etf"],"Corcoran, Long/Short Market Dynamics, Ch.8 GM/Ford pairs trade (pp.188-190, note 10 p.331) on the two-leg spread engine (books::corlsh, lane K3): two actual stocks read from the S&P 500 basket files on the SPY calendar (SPY is the calendar and the benchmark, never a stand-in). The vault holds General Motors only from 2010-11-18 (the post-bankruptcy company), so the book's 2004 trade is not reproducible: a declared data adaptation (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D041856
    if def.id==crate::books::zvts::ID {let mut p=requirement("index_or_etf",&["index","etf"],"Zerodha Varsity Module 10, regression and residual pair trading (pdf pp.96-114) on the two-leg spread engine (books::zvts, lane K3): actual NSE bank stocks (HDFC Bank, ICICI Bank, Kotak, Axis, SBI) read from the Nifty 50 basket files on the NIFTY 50 calendar (the index is the calendar and the benchmark, never a stand-in); the book own pairs include stocks the vault does not hold, so this is a declared substitution (R4 #340); UNVERIFIED");p.market_adaptation=true;return p;} // lane K3 17 Dec 2026 D000735
    if def.id=="apbtm_weekly_breadth" {return requirement("index_or_etf",&["index","etf"],"Appel, Beat the Market, Ch5 Weekly Breadth Signal (pdf pp.81-107): NYSE advances and declines (held extra_data/us NYSE_ADV_DEC) time the US market; run on the S&P 500 index and SPY, US only, a declared application of the book NYSE Index.");} // lane K3 D016340
    if def.id=="jjmvi_ema1334" {return requirement("index_or_etf",&["index","etf"],"Murphy, The Visual Investor, 13/34 EMA crossover on the S&P 500 (pdf pp.99, 106-107): an index trend rule; run on actual indices and index ETFs as a declared application.");} // lane K3 D042150
    if def.id=="omtb_dma_25x5" {return requirement("index_or_etf",&["index","etf"],"Moore, Option Magic, displaced moving average method (25X5 and 3X3, p.33): the signal is read on the OEX and S&P index; run on actual indices and index ETFs as a declared application of the index-option method.");} // lane K3 D057350
    if def.id=="osok_pullback3" || def.id=="osok_blowoff_short" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"One Shot One Kill (pdf 144-146, 219-221, 241): daily swing rules of a stock and index trader; US and Indian stocks, indices and index ETFs, declared application (R4 #1307).");} // lane K1
    if def.id=="dvent_entry12" || def.id=="dvent_entry17" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Davey, Entry and Exit Confessions, Entry #12 and #17 (pdf 55, 72): the book names stocks; also run on actual indices and ETFs, declared application (R4 #1312).");} // lane K1
    if def.id=="osok_ma15_fib_short" {return requirement("index_or_etf",&["index","etf"],"One Shot One Kill Ch.12, 15-period average failed rally with a Fibonacci expansion target (pdf 294-301): an index swing rule, the book example is the Nasdaq 100; run on actual indices and index ETFs.");} // lane K3 D055448
    if def.id=="rvsw_swing_chart" || def.id=="rvsw_hedge_a" || def.id=="rvsw_hedge_b" || def.id.starts_with("rvpnf_") {return requirement("index_or_etf",&["index","etf"],"Rivalland, Marc Rivalland on Swing Trading, modified Gann swing chart, equity-percent version (pp.43-59, 78-79, 208): a swing-trading rule on daily index or large stock bars; run on actual indices and index ETFs as a declared adaptation of the Rio Tinto and NASDAQ 100 examples.");} // lane K3 D044396
    if def.id=="capttm_haurlan" {return requirement("index_or_etf",&["index","etf"],"Arnold, Timing the Market ch.16 p.103: the Haurlan Index reads NYSE advances and declines; a market-breadth signal, run on US index series and index ETFs as a declared application.");}
    if def.id=="capttm_haurlan_nse" {return requirement("index_or_etf",&["index","etf"],"Arnold, Timing the Market ch.16 p.103 with NSE advances and declines: a labelled India adaptation, run on Indian indices and index ETFs.");}
    if def.id=="ndbrm_prime_reversal" {return index("Ned Davis, Being Right or Making Money chart 4-8 times the Dow Jones Industrials with the prime rate; runs on indices only: the Dow, with the S&P 500 index as a declared application and the NASDAQ-100 as a labelled adaptation (R4 #750)");}
    if def.id==crate::books::mrbpw::JL {return requirement("index_or_etf",&["index","etf"],"Merrill, Behavior of Prices on Wall Street, Fig. 8.1 (printed p.12): July Fourth to Labor Day on the Dow Jones Industrials from 1897; SPX is a declared application");} // lane K1
    if def.id=="ndbrm_cpi_smoothing" {return index("Ned Davis, Being Right or Making Money charts 2-23 and 3-5 time the Dow Jones Industrials with CPI inflation; runs on the Dow and, as a declared application, the S&P 500; the Nasdaq 100 is a labelled adaptation");}
    if def.id=="mrbpw_five_pct" {return requirement("index_or_etf",&["index","etf"],"Merrill, Behavior of Prices on Wall Street, Ch20 five percent penetration method (pdf p.33): a trend rule for the Dow Jones Industrials; run on actual indices and index ETFs as a declared application (the book period 1897-1939 is not the vault period).");} // lane K3 D013826
    if def.id=="dnsds_darvas_box" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Donnelly, Secrets of the Darvas Trading System, Ch4 traditional Darvas box (pdf pp.40-44): the book applies it to a single stock chart (ISRG 2005-06); run on index, ETF and stock daily bars as a declared application.");} // lane K3 D041917
    if def.id=="cgscy_yield_curve" {return requirement("etf",&["etf"],"Coghlan, Strategic Cycle Investing, yield-curve rule (pdf p.316): the asset is a bond, so it runs on the Treasury ETFs (TLT, IEF) from the held FRED DGS10 and DTB3 yields; an equity index or stock is a different asset class.");} // lane K3 D015912
    if def.id=="fmnr7_followthrough" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, overnight follow-through (pdf pp.64, 195-196): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_macd_pullback" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, MACD histogram pullback (pdf p.77): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_band_fade" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, Bollinger extreme fade (pdf pp.111-112): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_second_rise" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, second rise into a double top (pdf p.82): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_silent_alarm" {return requirement("etf_or_stock",&["etf","individual_stock"],"Farley, The Master Swing Trader, silent alarm (pdf p.103): a signal from the volume of one stock; ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_bear_rally" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, bear rally short (pdf p.120): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_rsi_rollover" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, long-term RSI rollover (pdf p.174): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_38_62_dip" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, 38-62 dip (pdf pp.228-229): the book trades US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_first_pullback" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, first pullback (pdf pp.234-236): the book trades US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_breakdown_spike" {return requirement("etf_or_stock",&["etf","individual_stock"],"Farley, The Master Swing Trader, breakdown spike (pdf pp.281-284): needs volume; the book trades US stocks, ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_pullback_spike" {return requirement("etf_or_stock",&["etf","individual_stock"],"Farley, The Master Swing Trader, pullback spike (pdf pp.284-286): needs volume; the book trades US stocks, ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_swing_watch" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, swing watch (pdf p.316): the book trades US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_six_out" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, 6-out rule (pdf p.330): the book trades US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_third_watch" {return requirement("etf_or_stock",&["etf","individual_stock"],"Farley, The Master Swing Trader, 3rd watch breakout (pdf pp.306-308): needs the volume of the breakout bar; the book trades US stocks, ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_nr72" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, NR7-2 (pdf pp.238, 242): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_2b" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, 2B reversal (pdf pp.111, 212-216, 257-261): the book trades liquid US stocks; indices and ETFs are a declared application.");} // lane K5
    if def.id=="fmnr7_coil" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Farley, The Master Swing Trader, Coiled Spring bilateral NR7 breakout (pdf pp.238-241): the book trades 60-minute and longer charts of liquid US stocks; run on daily bars of an index, ETF or stock as a declared application (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D001545
    if def.id=="tagaps_down_long"||def.id=="tagaps_up_long" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Dahlquist and Bauer, Technical Analysis of Gaps, Ch.4 (printed pp.72-76): the book runs it on US stocks with a dollar-volume floor; run on daily bars of an index, ETF or stock as a declared application (R4 #340); Table 4.1 averages are not reproduced on the held data; UNVERIFIED");} // lane K4 19 Dec 2026 D041701
    if def.id=="vbpt_bracket_day" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Jones, Value Based Power Trading Ch.5 (printed pp.123, 139-140): a TPO bracket and octant rule the book runs on futures ticks; HELD, a card that publishes nothing; the audit names SPY and NIFTY 30-minute bars from minute data as the adaptation");} // lane K4 19 Dec 2026 D057315
    if def.id=="mgsys_ma150" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Magee, Introduction to the Magee System of Technical Analysis, Ch.8 150-day moving average rule (pdf pp.123, 125): the book runs it on the Dow Jones Industrials; run on daily bars of an index, ETF or stock as a declared application (R4 #340); the book 1897-1986 result is not reproducible on the held data; UNVERIFIED");} // lane K3 16 Dec 2026 D055460
    if def.id=="ksodd_ma_screen" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Kase, Trading With the Odds, Ch.4 permission screen (pdf pp.65-68, p.13): the book shows futures; run on daily bars of an index, ETF or stock as a declared application (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D049742
    if def.id=="tflp_turtle55" {return stock("Trend Following Manifesto LEAPS module (trendfollowing.com), the stock leg of the Turtle 55-day breakout (LEAPS_2 pdf pp.31-32, 38-47; LEAPS_1 pdf pp.36-44): the signals are the underlying stock; the LEAPS contracts are not run (no option chains, declared R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D072699
    if def.id=="tfbib_breakout" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Abraham, The Trend Following Bible, Ch.6 Trend Breakout (pdf pp.138, 142-155): the book trades liquid futures and IBD50 stocks; run on daily bars of an index, ETF or stock as a declared application without the market-ranking and sizing steps (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D012234
    if def.id=="lzlvr_resume_plain" {return requirement("etf_or_stock",&["etf","individual_stock"],"Leizman, Short-Term Trading, Long-Term Profits, Ch.6 Resume Trend (pdf p.152): US stocks (the 1/8 is a US dollar amount); US ETFs are a declared application.");}
    if def.id=="lzlvr_resume_trend" {return stock("Leizman, Short-Term Trading, Long-Term Profits, Ch.6 Low-Volume Resume Trend (pdf pp.152-154): US stocks only (the point stops and increments are US dollar amounts); a daily set-up on actual stocks with point stops (the book prefers listed stocks under 200,000 shares a day, not applied, declared R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D055490
    if def.id=="kpidb_inside_day" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Koppel, The Mentally Tough Online Trader, Part 3 inside-day breakout (pdf pp.202, 213, 221): the book trades stocks on daily bars; run on daily bars of an index, ETF or stock as a declared application (R4 #340); the book states no profit exit (close of the entry day is a labelled choice); UNVERIFIED");} // lane K3 16 Dec 2026 D054019
    if def.id=="hywkd_hint26" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Hoyle, The Game in Wall Street, Hint 26 weekday rule with the Hint 21 seasons (pp.69, 73): the book trades the big pool stocks; run on daily bars of an index, ETF or stock as a declared application (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D044672
    if def.id=="fgsmc_dca" {return etf("Fontanills & Gentile, The Stock Market Course (pdf pp.111-113): monthly purchases of an aggressive growth fund, which is not held; QQQ and SPY stand in (declared adaptation, R4 #1192).");}
    if def.id=="fgsmc_util_yield" {return etf("Fontanills & Gentile, The Stock Market Course (pdf p.124): utility stocks against bond yields; run on XLU against the 30-year Treasury yield (R4 #1192).");}
    if matches!(def.id,"fgsmc_mom60"|"fgsmc_day30"|"fgsmc_stoch_pullback") {return stock("Fontanills & Gentile, The Stock Market Course (pdf pp.135, 374): screens of US stocks; run on real US stocks only (R4 #1192).");}
    if def.id=="vlpbs_buy_setup" {return stock("Velez, Strategies for Profiting on Every Trade, daily Pristine Buy Set-up (pp.22-25, 73-78, 91, 217-222): US stocks only (the 0.01 tick and the 0.625 gap are US dollar amounts, user mandate that dollar-amount rules are US only); a swing set-up on daily bars of actual stocks (the book screens stocks over $4 with over 1 million shares a day; the price file carries no such screen here, declared R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D038123
    if def.id=="pptrw_ttt_weekly" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Piper, The Way to Trade, Ch.10 TTT weekly system (p.74): the book runs it on the FTSE 100 and S&P 500 weekly charts; run on weekly bars built from the daily bars of an index, ETF or stock as a declared application (R4 #340), the 50-point breakeven scaled to 1 percent of the entry price (#380); UNVERIFIED");} // lane K3 16 Dec 2026 D001010
    if def.id=="mgswng_bb2050" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Migliorino, Swing Trading, Ch.8 (p.53): Bollinger 20/50 band contacts on daily closes; the book runs Italian stocks, run on daily bars of an index, ETF or stock as a declared application (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D056792
    if def.id=="cahdta_stoch_macd" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Cahen, Dynamic Technical Analysis, investor rule (pp.23, 61, 66-67): the book triptych (daily major, hourly control) is run one step up as week / day / month on daily bars of an index, ETF or stock, a declared adaptation (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D012625
    if def.id=="alxtt_presidential" {return requirement("index_or_etf",&["index","etf"],"Alexander, Timing Techniques for Commodity Futures Markets, ch.16 Table 16-1 (the presidential cycle: buy the Dow Jones Industrial Average in the last week of October two years before the election, sell in the first week of January after it): a US calendar rule on the Dow; it runs on the Dow Jones Industrial Average (DJI) and its ETF (DIA), a declared index application, unverified.");}
    if ["alxtt_wm_close","alxtt_price_rules","alxtt_lindahl","alxtt_double_reversal","alxtt_three_bars_open","alxtt_bollinger"].contains(&def.id) {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Alexander, Timing Techniques for Commodity Futures Markets, price rules and gaps (pdf pp.31-55, 107-112): commodity futures book; run on daily bars of an index, ETF or stock (declared application) and on the futures series");}
    if def.id=="hdnrsi_mdrp" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Hayden, RSI: The Complete Guide, Momentum Discrepancy Reversal Points (pp.73-81, 85): a rule the book shows on futures at any timeframe, run on daily bars of an index, ETF or stock as a declared application (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D055965
    if def.id=="dtmom_gap" {return requirement("index_etf_or_stock",&["index","etf","individual_stock"],"Dalton, Mind Over Markets, Special Situation gap (p.292-293, flat at the close p.326): a day-timeframe futures rule run on daily OHLC of an index, ETF or stock as a declared application (R4 #340); UNVERIFIED");} // lane K3 16 Dec 2026 D001154
    if crate::books::gsfl::home(def.id).is_some() {let mut p=etf("Gary Smith, How I Trade for a Living (p.83, 114-116): momentum patterns on the Dow, Nasdaq and small caps, run on the tradable ETF standing in (declared, R4 #1211); UNVERIFIED");p.market_adaptation=true;return p;} // lane K1
    if def.id=="gsfl_mtorb" {return etf("Smith, How I Trade for a Living, S&P day trade System #1 (p.210-211): the book trades the S&P 500 futures day session in 1996-1998; run on SPY one-minute bars only, the tradable ETF standing in for the futures (declared adaptation R4 #340; a cash index cannot substitute for futures prices, so SPX is not offered) with the 300-hundredth-point stop carried price-relative (3.00 points x previous close / 1,300, #380); the printed Futures Truth result (1996-1998) is not reproducible on ETF minutes that start in 2000; UNVERIFIED");} // lane K3 16 Dec 2026 D001230
    if def.id=="jcmtr_stoch_reversal" {return etf("Clever, MasterTrader, stochastic reversals (p.34-35): the book trades individual US stocks of about 13 to 18 dollars on 1-minute charts with a 15-cent stop; run on the actual SPY ETF minute bars with the stop carried price-relative (0.15 x previous close / 15), a declared ETF application (R4 #340/#380); UNVERIFIED (the book prints no test result)");} // lane K3 16 Dec 2026 D056107/D001124
    if def.id=="ltbo_green_day" {return stock("Le tecniche di breakout, Green Day system: a breakout system for shares and indices that needs volume (volume > 1.5 times its 50-day average); run on actual stocks only (NSE Nifty 50 constituents with volume), a declared adaptation of the Italian shares (R4 #340/#364); UNVERIFIED (no printed test result)");} // lane K3 15 Dec 2026 D050981
    if def.id=="mcripple_dip" {let mut p=stock("McNamara and Brozyna, Contrarian Ripple Trading, Chapter 5 (p.72-75): a stock method (the stock's own 52-week range and a profit target), market = the Dow Jones Industrial Average; run on US stocks only (S&P 500 basket, the Norgate Dow close ends 2020-09-04) with the book's dollar profit scaled to a percentage of the purchase price, a declared adaptation (R4 #340); UNVERIFIED (the diary trades are not reproducible)"); p.preferred_basket=Some("us_sp500"); return p;} // lane K6 15 Dec 2026 D001549
    if def.id=="jkgmp_reversal_bar" {return index("Jenkins, The Geometry of Stock Market Profits, Trading Tip 2 (pp.123-124): the reversal bar on any standard bar chart (his figure is a daily Industrials chart); run on the daily bars of the actual US index series (SPX, DJI), a declared adaptation (R4 #340)");} // lane K2 19 Dec 2026 D042491
    if def.id=="stdow_primary" {return index("Stanzione, Dow Theory, Part 3 (pp.1-8): the primary trend of the Dow Jones Industrial and Transportation averages, long the index while bullish; run on actual US index and ETF closes with the Norgate $DJI and $DJT closes (to 2020-09-04), a declared adaptation (R4 #340); UNVERIFIED (the book's 1929-1998 figures come from a neural-network study of the rules and are not reproducible here)");} // lane K2 16 Dec 2026 D068480
    if def.id=="tzone_zones" {return stock("A Better Way to Make Money (Triple Zone System): the zones are drawn on single stocks (New York Central, U.S. Steel); run on one actual stock at a time, an index cannot substitute for a stock universe (R4 #340).");}
    if def.id=="hmdma_dual" {return stock("Heydt, Mastering pandas for Finance, chapter 7 (pp.192-194): the Zipline dual moving average demonstration algorithm is run on one stock (AAPL, 1990-2001 in the book); run on actual US individual-stock daily closes, a declared adaptation (R4 #340); UNVERIFIED (the book prints no performance figure)");} // lane K2 17 Dec 2026 D000737
    if def.id==crate::books::elcim_new::ANGEL {return stock("Elder, The New Trading for a Living pp.218-219: fallen angels is a scan of single stocks (R4 #1183); delisted stocks count only as far as they are held.");} // lane K3
    if def.id=="fpjis_dow_lines" {return index("Jackson, I-S Method, Summary of Dow Theory page 2 (PDF 14-16; page 1 is missing from the scan): stated for the two Dow averages; run on the Dow Jones Industrial Average with the Norgate $DJT series, a declared adaptation (R4 #340); UNVERIFIED (no printed result)");} // lane K3, R4 #1200
    if def.id=="dowch_colby" || def.id=="dowch_dow" {return index("Edwards, Magee and Bassetti, Technical Analysis of Stock Trends, Ch.5 (pdf p.100): the Colby rule is stated for the Dow industrials (INDU) and transports (TRAN); run on the Dow Jones Industrial Average with the Norgate $DJT series, a declared adaptation (R4 #340); UNVERIFIED (no printed result)");} // lane K4 19 Dec 2026 D012578/D042147
    if def.id=="prunden_ptp" {return index("Pruden, The Three Skills of Top Trading, Appendix A (PDF p.42): the Primary Trend Projector is stated for the three Dow averages (industrials, transportation, utilities); run on the Dow Jones Industrial Average with the Norgate $DJT and $DJU series, a declared adaptation (R4 #340); UNVERIFIED (no printed result)");} // lane K6 15 Dec 2026 D056726
    if def.id=="tdnmtt_leader" {return stock("DeMark, New Market Timing Techniques pp.298-300: a stock against its market; single stocks only.");}
    if def.id==crate::books::rgcts::KODAK {let mut p=requirement("individual_stock", &["individual_stock"], "Ruggiero, Cybernetic Trading Strategies, pp.39-40 and Table 1.12: a model for one stock, Eastman Kodak (EKDKQ in the S&P 500 current and past basket), with silver as the second series; other stocks give no trades; UNVERIFIED (the printed table is not reproduced)."); p.preferred_basket=Some("us_sp500_past"); return p;}
    if def.id==crate::books::rgcts::USLIFE {let mut p=requirement("individual_stock", &["individual_stock"], "Ruggiero, Cybernetic Trading Strategies, p.40: a model for one stock, U.S. Life Corporation (USH-199706 in the S&P 500 current and past basket), with T-Bonds as the second series; UNVERIFIED (no test period is printed)."); p.preferred_basket=Some("us_sp500_past"); return p;}
    if def.id=="revdk_close_fade" {let mut p=requirement("individual_stock", &["individual_stock"], "Reverre, The Complete Arbitrage Deskbook, Chapter 10 pp.493-497: the 2.5 percent close-to-close fade on the 30 Dow Jones stocks 1998-99 (Table 10-9 counts and both dollar profits agree on 11 of 30 names; unverified); here the US Dow 30 basket is the stock route (dated 1997-99 membership is not held), one share per stock."); p.preferred_basket=Some("us_dow30"); return p;}
    if def.id=="revdk_gap_fade" {let mut p=requirement("individual_stock", &["individual_stock", "index"], "Reverre, The Complete Arbitrage Deskbook, Chapter 10 (printed p.486-490): the 2.5 percent close-to-open fade is run on the 30 Dow Jones stocks 1997-99; here the US Dow 30 basket is the stock route (dated 1997-99 membership is not held, today's constituents are used), one share per stock; NSE index series are a declared adaptation (R4 #340/#364); UNVERIFIED (the printed counts are for other stocks and years)"); p.preferred_basket=Some("us_dow30"); return p;}
    if def.id=="gmsmc_january"||def.id=="gmsmc_half_high" {return requirement("declared_ohlc_adaptation", &["index","etf","individual_stock"], "Gann, The W.D. Gann Master Stock Market Course (pdf p.222 January periods, p.24 half of the highest price): rules on daily highs and lows of stocks and averages; no tested result printed (R4 #1017).");}
    if def.id=="gmsmc_half_way"||def.id=="gmsmc_four_weeks" {return requirement("declared_ohlc_adaptation", &["index","etf","individual_stock"], "Gann, The W.D. Gann Master Stock Market Course (pdf p.265 half-way point, p.286 fourth higher weekly close): rules on prices of stocks and averages; no tested result printed (R4 #1021).");}
    if def.id=="gmsmc_put_call" {return requirement("declared_ohlc_adaptation", &["etf"], "Gann, The W.D. Gann Master Stock Market Course (pdf p.461-463): puts and calls on U.S. Steel; SPY and its real listed options stand in (declared, R4 #340, #1017).");}
    if def.id=="gmsmc_trendline" {return index("Gann, The W.D. Gann Master Stock Market Course, Chapter 8 (printed p.243): the weekly Green/Red Trend Line is studied on the Dow-Jones 20 Railroad averages 1896-1914; run on index price series only at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (the book prints no trade list for the rule)")}
    if def.id=="gmsmc_overnight" {return stock("Gann, The W.D. Gann Master Stock Market Course, Chapter 3 Overnight Chart (printed pp.69-72): the book trades U.S. Steel 1915-1930; run on actual stocks only (NSE Nifty 50 basket), the 1/4 point is scaled to a percentage of the chart bottom (0.5), no fixed price amount is read; UNVERIFIED, the printed U.S. Steel record is discretionary and not reproduced (lane K3 18 Dec 2026, D033645)");}
    if def.id=="tgfa_newmoon" {return index("Pesavento and Smoleny, A Trader's Guide to Financial Astrology, Chapter 8 (PDF pp.134-137, Table 8.1): the New Moon window is tested on the Dow Jones 1885-2013; run on the index series we hold at one fixed unit, a declared adaptation (R4 #340); UNVERIFIED, the printed table is not reproducible (the vault holds the DJI from 1970) (lane K3 18 Dec 2026, D013608)");}
    if crate::books::tgfa::DATE_IDS.contains(&def.id) {return index("Pesavento and Smoleny, A Trader's Guide to Financial Astrology, Table 10.1 and Appendices B and C: calendar dates printed for the Dow Jones and the S&P 500; run on the index series we hold at one fixed unit, a declared adaptation (R4 #340, #1329); UNVERIFIED (no comparable printed result)");}
    if def.id=="bbmm_sun_moon" {return index("Bates and Chrzanowska Bowles, Money and the Markets, Chapter 4 (PDF pp.71-72): the Sun-sign and Moon-phase rule is tested on the UK stock market; run on the index series we hold at one fixed unit, a declared adaptation (R4 #340, #502); UNVERIFIED, the book prints average-move tables only, which are not reproduced (lane K3 19 Dec 2026, D056818)");}
    if matches!(def.id,"pnf_highlow"|"pnf_ad10"|"pnf_pct10"|"pnf_bullish_pct") {return etf("Dorsey, Point and Figure Charting pp.244-250, and Dorsey's Trading Tips pp.44-47: NYSE / S&P 500 breadth signals, run on US index ETFs only (SPY, QQQ, DIA, IWM, MDY) as a declared application; UNVERIFIED (no printed result compared).");}
    if def.id=="dotip_double_top" {return etf("Dorsey, Dorsey's Trading Tips, Rule 1 (PDF pp.32-40): the standard point-and-figure box scale is a table of fixed dollar prices, so it runs on the US ETFs whose prices are real dollar prices (a fixed dollar scale on split-adjusted stock prices is not read, R4 #166); the book's Dow Jones 20 Bond Average is not in the vault; UNVERIFIED, the book prints 14 bond signals, 11 profitable (lane K3 19 Dec 2026, D051139)");}
    if def.id=="dopfc_long_tail_down" {return etf("Dorsey, Point and Figure Charting, Long Tail Down (PDF pp.100-102): the standard point-and-figure box scale is a table of fixed dollar prices, so it runs on the US ETFs whose prices are real dollar prices (a fixed dollar scale on split-adjusted stock prices is not read, R4 #166); the book prints the Apple example only; UNVERIFIED (lane K5 19 Dec 2026, D051140)");}
    if def.id=="pnf_market_lows" {return stock("Dorsey's Trading Tips p.119: stocks making higher bottoms while the market makes lower lows; US and Indian stocks against the served benchmark; UNVERIFIED (no printed result compared).");}
    if def.id=="pnf_pullback" {return stock("Dorsey's Trading Tips pp.138-152: buy a stock in an uptrend at its point-and-figure bullish support line; US and Indian stocks; UNVERIFIED (no printed result compared).");}
    if def.id=="pnf_selling_climax" {return stock("Dorsey's Trading Tips pp.155-156: weekly selling climax in a single stock; UNVERIFIED (no printed result compared).");}
    if def.id=="pnf_short_rally" {return stock("Dorsey's Trading Tips pp.160-162: short a weak stock on its rally after a triple bottom; US and Indian stocks against the served benchmark; UNVERIFIED (no printed result compared).");}
    if def.id=="pnf_stock_rs" {return stock("Dorsey's Trading Tips pp.115-119: each stock's relative strength against the market; US and Indian stocks against the served benchmark; UNVERIFIED (no printed result compared).");}
    if def.id.starts_with("pnf_") && def.id!="pnf_column_ma" && def.id!="pnf_highlow" && def.id!="pnf_ad10" && def.id!="pnf_pct10" && def.id!="pnf_bullish_pct" && def.id!="pnf_stock_rs" && def.id!="pnf_market_lows" && def.id!="pnf_pullback" && def.id!="pnf_selling_climax" && def.id!="pnf_short_rally" && def.id!="pnf_sector_bp" {return etf("Dorsey, Point and Figure Charting pp.83-109, and Kirkpatrick and Dahlquist pp.367-375: three-box pattern rules on Dorsey's standard box scale, a table of fixed dollar prices, so they run on the US ETFs whose prices are real dollar prices.");}
    if def.id=="tfg_cootner_5" {return stock("Teweles, Jones and Warwick, The Futures Game, ch.4 (printed p.119, PDF p.153): Cootner's 40-week moving-average rule with a 5 percent band was studied on weekly closes of 45 NYSE stocks about 1956-60, so it runs on actual US individual stocks (an index does not substitute for a stock universe); the held universe is the current S&P 500 (survivorship, #239); no printed number to compare");} // lane K6 20 Dec 2026 D012544
    if def.id=="dpfgp_bp_filter" {return stock("du Plessis, The Definitive Guide to Point and Figure (PDF p.425): members of an index bought while the index's Bullish Percent chart is bullish; S&P 500 Bullish Percent, so US stocks only; UNVERIFIED (no printed result compared).");}
    if def.id=="dpfgp_rolling" {return stock("du Plessis, The Definitive Guide to Point and Figure (PDF pp.394-397): box size chosen from the past year of each share; US and Indian stocks; UNVERIFIED (no printed result compared).");}
    if def.id=="dpfgp_obv" {return stock("du Plessis, The Definitive Guide to Point and Figure (PDF p.382): point and figure of a share's on-balance volume, read with the share price; US and Indian stocks; UNVERIFIED (no printed result compared).");}
    if def.id=="dpfgp_ch7_sp100" {return stock("du Plessis, The Definitive Guide to Point and Figure, ch.7 (PDF pp.125-130, 394-401): the rule is the book's own per-stock optimisation, Table 7-4 gives the box size, chart type and stop of each S&P 100 stock, so it runs only on those individual stocks (a ticker outside the table trades nothing); the table is in-sample 1998-2005 and the held universe is the current S&P 500 (survivorship, #239); WITHHELD, five counted readings (R4 #484)");} // lane K5 19 Dec 2026 D016386
    if def.id=="bcep_island" {return stock("Bulkowski, Encyclopedia of Chart Patterns, island reversals (2nd ed. pp.487-502, 1005-1014): US stocks only (the gap sizes 0.25 and 0.13 are US dollar amounts, scaled to percent of price); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 19 Dec 2026 D010777 D012490
    if def.id=="bcec_eight" {return stock("Bulkowski, Encyclopedia of Candlestick Charts, eight new price lines (pdf pp.51-61): US stocks only; daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 20 Dec 2026 D010801
    if def.id=="mmc_3c_cheat" {return stock("Minervini, Think and Trade Like a Champion, 3-C cup completion cheat (PDF p.132-134): actual individual stocks only, US and Indian; four counted choices, unverified (R4 #1341)");} // lane K3 31 Dec 2026 D012252
    if def.id=="canslim_bear_buy" {return requirement("index_or_etf", &["index","etf"], "O'Neil, How to Make Money in Stocks (2009) p.403 (pdf): add to a fund 30 percent off its peak; run on an index or index ETF as the fund (R4 #1166)");} // lane K2 row 2101
    if def.book=="canslim" && def.id.starts_with("canslim_") {return stock("O'Neil, How to Make Money in Stocks (2009) pdf pp.117-146, 265-266: chart bases on individual stocks; daily bars of actual stocks (current membership, survivorship); price rules only (R4 #1166)");} // lane K2 rows 2084-2094
    if def.id=="bcgs_hightight" {return stock("Bulkowski, Getting Started in Chart Patterns, high and tight flag (pdf pp.68-73): US stocks only; daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 20 Dec 2026 D010849
    if def.id=="cpab_big_m" {return stock("Bulkowski, Chart Patterns: After the Buy, big M short (PDF pp.20-24, 26, 30, 40): US stocks only (the penny above the pattern top is a US dollar amount); daily bars of actual stocks, the book's statistics come from 1,323 big Ms and the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 19 Dec 2026 D010800
    if def.id=="cpab_big_w" {return stock("Bulkowski, Chart Patterns: After the Buy, big W (PDF pp.47-50, 53): US stocks only (the penny below the pattern bottom is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_big_w_early" {return stock("Bulkowski, Chart Patterns: After the Buy, big W early entry (PDF pp.47-53, 61): US stocks only (the penny below the pattern bottom is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_busted_big_m" {return stock("Bulkowski, Chart Patterns: After the Buy, busted big M (PDF pp.25-26): US stocks only (the penny below the pattern bottom is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_bottom_up" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening bottom (PDF pp.74, 78-79, 93): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); three counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_bottom_down" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening bottom (PDF pp.74, 79-80): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); three counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_bottom_busted" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening bottom (PDF pp.73-77): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); three counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_top_busted_down" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening top (PDF pp.105-108): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); three counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_top_up" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening top (PDF pp.109-111): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_top_busted_up" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening top (PDF pp.114-116): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_broad_top_down" {return stock("Bulkowski, Chart Patterns: After the Buy, broadening top (PDF pp.116-117): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); four counted choices, unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_double_bottom_high" {return stock("Bulkowski, Chart Patterns: After the Buy, double bottoms and tops (PDF pp.139-142): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_double_bottom_resistance" {return stock("Bulkowski, Chart Patterns: After the Buy, double bottom buy to overhead resistance (PDF pp.144-145): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); three counted choices, unverified (R4 #1239)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_busted_double_bottom" {return stock("Bulkowski, Chart Patterns: After the Buy, double bottoms and tops (PDF pp.146-147): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_busted_double_top" {return stock("Bulkowski, Chart Patterns: After the Buy, double bottoms and tops (PDF pp.166-169): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_hs_bottom_high" {return stock("Bulkowski, Chart Patterns: After the Buy, head-and-shoulders (PDF pp.224-227, 241-242): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_hs_bottom_trend" {return stock("Bulkowski, Chart Patterns: After the Buy, head-and-shoulders (PDF pp.230-231, 241-242): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_busted_hs_bottom" {return stock("Bulkowski, Chart Patterns: After the Buy, head-and-shoulders (PDF pp.233-234): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_busted_hs_top" {return stock("Bulkowski, Chart Patterns: After the Buy, head-and-shoulders (PDF pp.251-253): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_hs_top" {return stock("Bulkowski, Chart Patterns: After the Buy, head-and-shoulders (PDF pp.250-257, 264-265): US stocks only (the penny stop is a US dollar amount); daily bars of actual stocks, the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152)");} // lane K5 29 Dec 2026 D010800
    if def.id=="cpab_countertrend"||def.id=="cpab_countertrend_count" {return stock("Bulkowski, Chart Patterns: After the Buy, bullish countertrend setups (PDF pp.395-397): stocks against the S&P 500; US stocks only (the S&P 500 series is served to US contexts only); UNVERIFIED, the book prints median-move tables only.");}
    if def.book=="vgcp" {return stock("Bulkowski, Visual Guide to Chart Patterns, chart patterns and the basic buy setups (PDF pp.71-145, 205-253): US stocks only (the penny above and below the pattern is a US dollar amount); daily bars of actual stocks, the book tests about a thousand stocks and the held universe is the current S&P 500 (survivorship, #239); unverified (R4 #1152, #1278)");} // lanes K5 19 Dec, K6 31 Dec 2026 D010799
    if def.id=="dwfa_solar_ingress" {return index("Williams, Financial Astrology, Chapter 13 Solar Ingress Method (PDF pp.155-161): the book forecasts the Dow Jones averages; run on the index series we hold at one fixed unit, a declared adaptation (R4 #340, #502); UNVERIFIED, the book prints its own forecast record (Table 32, 71 forecasts, 76 percent) which is not a record of this rule (lane K3 19 Dec 2026, D057531)");}
    if def.book=="gnmcc"&&def.id!="gnmcc_trendline_stop" {return future("Gann, The Master Commodities Course: daily-bar rules for grains and cotton, run on the continuous futures of the markets the same-bar count admits (lane K5, R4 #1217)");}
    if def.id=="gnmcc_trendline_stop" {return future("Gann, The Master Commodities Course Rule 1: the daily Trend Line stop and reverse on the grains in cents per bushel (soybeans, corn, wheat), a held card that publishes nothing (lane K3 19 Dec 2026, D033606)");}
    if def.id=="jjmtafm_crb_bond" {return future("Murphy, Technical Analysis of the Financial Markets, pdf p.473-475: the CRB / Treasury bond futures ratio; run on the T-bond (Norgate &ZB), unverified (lane K4 29 Dec 2026, D001014)");}
    if def.id=="tfg_cootner_soy" {return future("Teweles, Jones and Warwick, The Futures Game, Table 4-4 (p.130): Cootner's soybean season, on Norgate &ZS, unverified (lane K4 24 Dec 2026, D012544)");}
    if def.id=="gnhpc_swing7" {return future("Gann, How to Make Profits Trading in Commodities: the 7-day swing chart stop-and-reverse on soybeans (Norgate &ZS), unverified (lane K3 19 Dec 2026, D033632)");}
    if def.id=="gnyw_swing_charts" {return index("Gann, 45 Years in Wall Street: the 9-point swing chart stop-and-reverse on the Dow-Jones 30 Industrials, unverified (the 3-day chart is not coded) (lane K3 19 Dec 2026, D067551 and D033659)");}
    if def.id=="catap_venus_axis_wmt" {return stock("Catapult, the Venus axis system (PDF pp.240-242): the book prints its trades on Walmart (WMT) only, the dated list is WMT-specific and the 1 point stop is a fixed dollar amount on real WMT prices (no split between 2001 and 2003); run on WMT only; UNVERIFIED, results kept apart (lane K3 19 Dec 2026, D056799)");}
    if def.id=="halai_ror" {return stock("Hull, Active Investing, Chapter 7 Rate of Return (printed pp.90-92): a search over individual blue-chip shares; run on actual stocks only, share selection by fundamentals and liquidity is not coded; UNVERIFIED (lane K2 D001542)");}
    if def.id=="halai_range" {return stock("Hull, Active Investing, Chapter 9 Range Indicator (PDF pp.66-69): the book trades Australian shares on weekly charts; run on actual stocks only (NSE Nifty 50 basket), percentages only, share selection by fundamentals is not coded, a declared adaptation (R4 #340); UNVERIFIED, the book prints no trade list (lane K3 18 Dec 2026, D001542)");}
    if def.book==crate::books::carrbs::BOOK {let mut p=stock("Carr, Trend Trading for a Living, Chapters 9 and 10 (setups) and Chapter 11 (p.228-237): a stock setup (the 52-week low, on-balance volume and the pivot high need the stock's own series), run on US stocks (S&P 500 basket), a fixed dollar entry offset scaled to a percentage (R4 #340); UNVERIFIED (the book prints chart examples only, no trade list)"); p.preferred_basket=Some("us_sp500"); return p;} // lane K6 16 Dec 2026 D013527
    if def.id=="singce_lame_duck" {return index("Singer, Trade the Congressional Effect, ch.10 (printed pp.167-170): the lame duck period of the US Congress, measured on the DJIA; a US political calendar, run on the US index series only (DJI, SPX) at one fixed unit; UNVERIFIED (the book prints no days; election day close to year end reproduces 20 of 21 rows of Table 10-1, 1970-2010)");} // lane K2 23 Dec 2026 D015251
    if def.id=="cataldo_merrill_tom" {return index("Cataldo and Savage, The January Effect and Other Seasonal Anomalies, Chapter 11 (PDF p.211, Merrill 1966 quoted): the turn-of-the-month window is studied on the DJIA 1885-1998; run on index price series only (SPX, DJI daily) at one fixed unit, a declared application (R4 #340/#364); UNVERIFIED (the book prints no trade result for the rule)");} // lane K6 16 Dec 2026 D015926
    if def.id=="drepo_double_repo" || def.id=="drepo_double_repo_failure" {return index("DiNapoli, Trading with DiNapoli Levels, Chapter 6 (printed p.72-74), Chapter 8 (p.141) and the Chapter 12 example (p.206-207): the Double RePo is a Directional signal for any market on daily, weekly and monthly bars; run on index price series only at one fixed unit, a declared application (R4 #340/#364); UNVERIFIED (the book prints hindsight chart examples, no trade list)");} // lane K6 16 Dec 2026 D056008 D001116
    if def.id=="cbotsc_price_scalper" {return index("Carter, CBOT Trading Lessons Workbook, Section 9 Price Scalper Momentum Plays (rules for buys, sells reversed; daily examples on the mini-Dow, gold and the 30-year bond): the three-closes rule is stated for any market and time frame; run on index price series at one fixed unit and on the Norgate gold, silver and T-bond continuous contracts (&GC, &SI, &ZB), daily bars, a declared application (R4 #340/#364); UNVERIFIED (the printed gold and bond trades were re-run on the Norgate &GC and &ZB futures and do not match; the mini-Dow (&YM) is not a registered engine market and was not run)");} // lane K6 16 Dec 2026 D071168
    if def.id=="jenkbr_close_high" {return stock("Jenkins, Basic Day Trading Techniques, p.38: buy a stock that closes on its high after a one-day breakout, sell the next open; individual stocks, daily bars; UNVERIFIED (no printed result).");}
    if def.book==crate::books::jenkbr::BOOK && def.id!="jenkbr_reversal_bars" {return requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Jenkins, Basic Day Trading Techniques (stocks and S&P / Dow futures): indices, ETFs and stocks are a declared application; the minute rules run only where 1-minute bars are stored; UNVERIFIED (no printed result).");}
    if def.id=="jenkbr_reversal_bars" {return requirement("index", &["index","etf"], "Jenkins, Basic Day Trading Techniques, p.10-12 and the worked trades p.58-59: the reversal-bar signals and the two-bars-back stop are stated for stocks and futures on any time frame; run on index price series only at one fixed unit, daily bars, a declared application (R4 #340/#364); UNVERIFIED (chart examples only, the 70 percent figure is the author's own estimate)");} // lane K6 16 Dec 2026 D042496
    if def.id=="rfcfcp_fib618" {return index("Fischer, The New Fibonacci Trader Workbook Ch.3 (S&P 500 daily 61.8% correction system): runs on the S&P 500 index daily bars with the book's 80 points scaled to a percent of price (R4 #380); HELD with 7 labelled readings (R4 #339, #484), no result published");}
    if def.id=="donch_5_20" {return future("Trend Following Manifesto, Donchian 5 & 20 system sheet pp.2-4 (stated for commodity futures): runs on the Norgate commodity continuous contracts (corn, soybeans, wheat, coffee, sugar, copper, gold) only, the price-unit table applied to the held back-adjusted prices (R4 #293 (1), #414); 2 labelled choices (R4 #1207); UNVERIFIED (the sheet prints no results)");} // lane K6 17 Dec 2026 D072696
    if def.id=="balmm_dual_ma" {return future("Balsara, Money Management Strategies for Futures Traders (1992) ch.9 p.152, 157: the always-in 4 and 9 day moving-average crossover, studied on gold, Japanese yen, Treasury bonds and soybeans futures: runs on the Norgate continuous contracts of those four markets only; UNVERIFIED (the book's contracts, roll and data are not printed, the printed optima are hindsight bests)");} // lane K6 20 Dec 2026 D012668 D056509
    if def.id=="dmast_fadmem1" {return future("Meyers, Advanced Short-Term Systems & Indicators ch. IV: the printed program and its thresholds are stated for Japanese yen futures (price points), so it runs on the Norgate yen continuous contract (&6J) only, with the price unit converted");}
    if def.id=="lwmil_momentum" {return future("Larry Williams, How I Made One Million Dollars (1973) pp.66-67: the momentum index crossing its own 10-day average, stated for commodities; run on the Norgate back-adjusted continuous contracts of thirteen commodities, a declared adaptation: pp.66-67 name only pork bellies (not held), so the list is our choice (it includes cotton pp.33/41, orange juice pp.37/42 and soybean meal pp.29/49, discussed elsewhere in the book) (R4 #293 (1), #340, #414); no printed result, no costs; UNVERIFIED");} // lane K1 25 Dec 2026
    if def.id=="rjmil_bigtrend" {return future("Ryan Jones, $1 Million Advanced Course workbook p.66-71 (Big Trend): T-bond, 10-year note, crude oil and wheat futures only, because the 12-point stop is in each market's price unit");}
    if def.id=="lwstc_ma18_two_bar" || def.id=="lwstc_soy_oct30" || def.id=="lwstc_lumber_oct" {return future("Larry Williams, Sure Thing Commodity Trading (2006) p.62-63 (18-day average two-bar system, thirteen-market futures results table) and p.42 (soybean 30 October and lumber end of October seasonals): commodity and currency futures rules run on the Norgate continuous contracts; UNVERIFIED (the printed dollar results have no stated test years, costs or roll; the seasonal counts run from 1959)");} // lane K6 16 Dec 2026 D038705
    if def.id=="dhankar_india_tom" {return index("Dhankar and Chakravarty, Calendar Anomalies in Stock Markets, printed p.111-121 (pdf p.7-10): the SENSEX turn-of-the-month effect (calendar days 30, 31, 1, 2) and the conclusion to buy in the second half of a month and sell in the first half; the SENSEX is not held, run on the NSE index series at one fixed unit, a declared application (R4 #340/#364); UNVERIFIED (the chapter prints return statistics, no trade list)");} // lane K6 16 Dec 2026 D014881
    if def.id=="peters_vaga_breadth" {return index("Peters, Chaos and Order in the Capital Markets, Chapter 14 (p.198-199): Vaga's NYSE breadth signals are applied to the S&P 500; run on index price series only (SPX from 1983, DJI from 1965, NYSE advancing and declining issues held to Feb 2020) at one fixed unit, a declared application (R4 #340/#364); UNVERIFIED (the book prints event averages, no trade list)");} // lane K6 16 Dec 2026 D001283
    if def.id=="mtism_ma60" {return index("Chakrabarti and Sen, Momentum Trading on the Indian Stock Market, Chapter 4 (sections 4.5, 4.7.2, 4.8.2): the 60-day average rule is tested on BSE and NSE sector indices; run on index price series only (NSE NIFTY 50 / NIFTYBANK / NIFTYIT) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (the printed regression coefficients are not trades and the BSE sector series are not held)");} // lane K6 15 Dec 2026 D012174
    if def.id=="lhqi_ma30_5" {return index("Lhabitant, Hedge Funds: Quantitative Insights, section 8.5.2: a simplified trading rule illustrated on a stock index; run on index price series only (SPX, NSE NIFTY 50 / NIFTYBANK) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (no printed result)");} // lane K3 15 Dec 2026 D057175
    if def.id=="aqmt_ema50" {return index("Dunis, Laws and Naim, Applied Quantitative Methods for Trading and Investment, section 6.4.6: the EMA trading model is tested on spot exchange rates; run on index price series only (SPX, NSE NIFTY 50 / NIFTYBANK) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (the printed spot-rate results are not reproducible on the vault data)");} // lane K3 15 Dec 2026 D057754
    if def.id=="dlqt_macd3" {return index("Zhang and Zohren, Deep Learning in Quantitative Trading, Chapter 5 (eq. 72-74): the MACD benchmark is run on a futures portfolio with volatility-target scaling; run on index price series only (SPX, NSE NIFTY 50 / NIFTYBANK) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (the printed portfolio tables are not reproducible on the vault data)");} // lane K3 15 Dec 2026 D060593
    if def.id=="lrmb_ad_buster" {return index("Raschke, Advance/Decline Market Buster: the book trades the S&P 500 market on NYSE breadth; run on the S&P 500 index (SPX) with the vault NYSE advances and declines (to Feb 2020), a declared adaptation (R4 #340/#364); UNVERIFIED (no printed table)");} // lane K3 15 Dec 2026 D012789
    if def.id=="clnw_ma_cross" || def.id=="clnw_breakout" {return index("Clenow, Following the Trend, Chapter 4 (p.53-54): the book runs the 10/100-day average cross and the 50/25-day breakout on about 60 futures markets with ATR sizing; run on index price series only (SPX, NSE NIFTY 50 / NIFTYBANK) at one fixed unit, a declared adaptation (R4 #340/#364); UNVERIFIED (the printed futures statistics are not reproducible on the vault data)");} // lane K3 15 Dec 2026 D000957
    if def.id=="gtpt_trendpoint" {return stock("Grennan, TrendPoint!: the percentage filter is for individual stocks (the book works Nortel and the DJIA); run on actual stocks only (NSE Nifty 50 basket), percentages only, no fixed dollar amount is read; UNVERIFIED (the book prints no results for a fixed percentage)");} // lane K3 14 Dec 2026 D050828
    if def.id=="dvycc_darcard" {return stock("Darvas, You Can Still Make It in the Market: the DAR-CARD is drawn for individual stocks (Darvas traded rapidly rising stocks); run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), percentages only, no fixed dollar amount is read; UNVERIFIED (the book prints no results for the card)");} // lane K3 14 Dec 2026 D054721
    if def.id=="kmtldpp_50day_pullback" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: pullback to the 50-day line in a leading stock (pdf pp.203, 338).");}
    if def.id=="kmtldpp_handle_tight" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: four tight weeks in a leading stock (pdf p.295).");}
    if def.id=="kmtldpp_sixth_week" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: sixth-week pullback in a leading stock base (pdf p.308).");}
    if def.id=="kmtldpp_punchbowl_short" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: punchbowl-of-death short in a former leading stock (pdf pp.228-241).");}
    if def.id=="kmtldpp_shakeout_three" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: shakeout plus three in a leading stock's base (pdf pp.94, 339-340).");}
    if def.id=="kmtldpp_stair_step" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: three small stair-step bases in leading stocks (pdf pp.315-316).");}
    if def.id=="kmtldpp_failed_base_short" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: failed late-stage bases are shorted in former leading stocks (pdf pp.212, 221-222).");}
    if def.id=="kmtldpp_ascending_base" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: ascending bases are bought in individual growth stocks (pdf pp.313-314).");}
    if def.id=="kmtldpp_rocket_short" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: rocket stocks are individual hot stocks shorted after a climax run (pdf pp.241-244).");}
    if def.id=="kmtldpp_base_breakout" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: weekly base breakouts are bought in individual growth stocks (pp.97-98, 154-155, 309).");}
    if def.id=="kmtldpp_mdm" {return requirement("index_or_etf",&["index","etf"],"Morales & Kacher, Trade Like an O'Neil Disciple: the market direction model reads a market index or its ETF (pp.248-256).");}
    if def.book==crate::books::gassp::BOOK && def.id!="gassp_strategies" {return stock("George Angell, Small Stocks for Big Profits (Wiley 2008): rules for buying low-priced individual stocks.");}
    if def.id=="kmitc_buyable_gap_up" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: buyable gap-ups are bought in leading individual stocks (pdf pp.186-188).");}
    if def.id=="kmtldpp_sevenweek" {return stock("Morales & Kacher, Trade Like an O'Neil Disciple: pocket pivots are bought in individual growth stocks (book examples are single stocks with volume); run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), percentages and volume only, no fixed dollar amount is read; UNVERIFIED (the book prints no results for the rule)");} // lane K3 14 Dec 2026 D013513
    if def.id=="ecalg_opgap" {return index("Chan, Algorithmic Trading (2013), Example 7.1 opening gap strategy: the book trades the STOXX 50 index future (and GBPUSD); run on actual indices only (NIFTY 50, NIFTYBANK and other index series on daily open and close), a declared adaptation (R4 #340); index shorts are hypothetical exposure; UNVERIFIED");} // lane K3 14 Dec 2026 D012928
    if def.id=="jslcm_pivot" {return index("Jerry Stewart, The Laws of Charts and Men (registered section): a market-agnostic daily 3-bar pivot reversal with limit entries (the book shows a stock, an FX pair and says every chart works the same); run on the Nifty 50 and Bank Nifty daily index series as a declared adaptation (R4 #340/#381), prices are used as given (no point amounts are printed); UNVERIFIED (the book prints no results)");} // lane K2 18 Dec 2026 D044780
    if def.id=="aswrsi_trend" {return stock("Alton Swanson, Relative Strength Index (Zantrio 2014): RSI trend rule for stocks or currency pairs; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); percentages only, no fixed amount is read; UNVERIFIED (the book prints no results)");} // lane K3 14 Dec 2026 D080849
    if def.id=="stgdg_swing" {return stock("Kevin Brown, Definitive Guide to Swing Trading Stocks (SwingTraderGuide.com Rev 4.0): a stock-selection and swing system for individual stocks; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets); percentages only, no fixed dollar amount is read; UNVERIFIED (the book prints no results)");} // lane K3 14 Dec 2026 D037955
    if def.book==crate::books::singst::BOOK {return stock("Singer High-Low stop-entry reading (Stocks & Commodities V21:8, AmiBroker listing 2): the page backtests one stock (Real Media, TFSM); labelled adaptation of the printed entry (stop trigger, no close condition); run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554c
    if def.book==crate::books::singrg::BOOK {return stock("Singer High-Low strategy (Stocks & Commodities V21:8, AmiBroker listing 2): the page backtests one stock (Real Media, TFSM) and the rule is the author's daytrade on gapping stocks; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::trixsc::BOOK {return stock("TRIX system S&C (Omega Research Traders' Tips, Stocks & Commodities V15:8): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::ehitl::BOOK {return stock("Ehlers instantaneous trendline (Stocks & Commodities V24:8, Traders' Tips strategy): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::sarsi::BOOK {return stock("Self-adjusting RSI (Sepiashvili, Stocks & Commodities V24:2, Traders' Tips strategy): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::zzpct::BOOK {return stock("Percent zigzag reversal (Vervoort, Stocks & Commodities V25:9, Traders' Tips strategy): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::panini::BOOK {return stock("Panini systems (Stocks & Commodities V25:4 Traders' Tips strategies): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::evbb::BOOK {return stock("Evens Bollinger Bands with RSI confirmation (Stocks & Commodities V17:3, Traders' Tips TechniFilter strategy): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::sileader::BOOK {return stock("Siligardos Leader of the MACD (Stocks & Commodities V26:7, Traders' Tips system): the instrument is not stated; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::dmatai::BOOK {return stock("Derivative moving average (White, Stocks & Commodities June 1996; V14:6): the article illustrates it on the daily S&P 500 index; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::saitpv::BOOK {return stock("Saitta price- and volume-based system (Stocks & Commodities V14:3): the instrument is not stated on the Traders' Tips page; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets), a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q554
    if def.book==crate::books::tcetfv::BOOK {return index("Tortoise Capital ETF Volatility Swing System: the slides trade the US index ETFs (DIA, SPY, QQQQ, MDY, IWM, SMH); run on actual indices only (NSE indices, SPX / NDX / DJI) as a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 Q544 T825
    if def.book==crate::books::crmts::BOOK {return stock("Crisp Momentum Trading System (stressfreetrading.com): a stock method, run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets); India is a declared adaptation (R4 #340); UNVERIFIED");} // lane K1 row 9002
    if def.book==crate::books::ilass::BOOK {return index("James DePorre, Invest Like a Shark ch.10 p.129: the 50-day average timing rule is shown on the Nasdaq index (Fig. 10.4-10.6); an index rule, run on actual indices only; UNVERIFIED");}
    if def.book==crate::books::vmmm::BOOK {return index("Ralph Vince, The Mathematics of Money Management ch.1 p.60: the 20-day channel breakout is shown on the 1987 OEX index; an index rule, run on actual indices only (SPX and the other US and NSE indices) as a declared adaptation (R4 #340, #364); UNVERIFIED");} // lane K5
    if def.book==crate::books::crssh::BOOK {let mut p=stock("Connors Research, Short Selling Stocks with ConnorsRSI Section 3 p.12: the short rules carry a US dollar price floor and a US share-volume floor (shares to borrow), so the card is a US stock rule (default basket S&P 500); NSE baskets are held; UNVERIFIED"); p.preferred_basket=Some("us_sp500"); return p;}
    if def.id==crate::books::ajafl::BB||def.id==crate::books::ajafl::TP { // R4 #642: no market is printed, so index and ETF runs open as an adaptation
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Ajan K K, Beginner's Guide To AmiBroker AFL Programming (printed exercise programs, pdf p.170-171 and p.178-179): no market is named, so the NIFTY 50 default is our pick and index and ETF runs are a labelled adaptation, not the author's test; UNVERIFIED");
        p.preferred_basket=Some("nifty50"); p.market_adaptation=true; return p;
    }
    if def.book==crate::books::ajafl::BOOK {let mut p=stock("Ajan K K, Beginner's Guide To AmiBroker AFL Programming section 9.4 (pdf p.165): the worked back test runs on the 50 Nifty 50 shares, so the card is an NSE stock rule (default basket NIFTY 50); a US stock runs the same rule as a market adaptation outside the book; UNVERIFIED"); p.preferred_basket=Some("nifty50"); return p;}
    if def.book==crate::books::crsel::BOOK {
        if def.id==crate::books::crsel::ETF {return etf("Connors Research, The ConnorsRSI Selective Strategy for ETFs and Stocks (2014) p.8: the ETF rules (share-volume liquidity floors in the book's US ETF universe); run on actual ETFs only; UNVERIFIED");}
        let mut p=stock("Connors Research, The ConnorsRSI Selective Strategy for ETFs and Stocks (2014) p.11: the stock rules carry a US dollar price floor and a US share-volume floor, so the card is a US stock rule (default basket S&P 500); NSE baskets are held; UNVERIFIED"); p.preferred_basket=Some("us_sp500"); return p;
    }
    if def.book==crate::books::tsoma::BOOK {let mut p=stock("Connors Research, Trading Stocks and Options with Moving Averages (2013) p.9-12: back-tested on a US stock watchlist; the printed $5 price and 250,000-share volume filters are dollar and US-share amounts, so the card is a US stock rule (default basket S&P 500); the NSE Nifty 50 baskets are not a run of the book rule (rupee prices and NSE volumes make both filters inert) and are held; UNVERIFIED"); p.preferred_basket=Some("us_sp500"); return p;} // lane K5 (REV-1215-K5-cat)
    if def.book==crate::books::htbws::BOOK {return stock("JB Marwood, How to Beat Wall Street ch.6 (p.172-200): twenty systems tested on S&P 500 stocks (a 10-stock portfolio); a stock method, run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets); India is a declared adaptation (R4 #340); UNVERIFIED");} // lane K5
    if def.book==crate::books::jmtwc::BOOK {return stock("JB Marwood, Trading with Candlesticks p.19-22, p.38-41: candlestick patterns, tested on S&P 100 stocks and on 21 futures/forex markets 2000-2016; runs on actual stocks (US S&P 500 and NSE Nifty 50 baskets, India a declared adaptation, R4 #340); UNVERIFIED");} // lane K1
    if def.book==crate::books::mmpoulos::BOOK {return stock("Poulos Market Mastery Methods 1 to 4 (Profits Run): stock methods, run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets); India is a declared adaptation (R4 #340); UNVERIFIED");} // lane CV5
    if def.book==crate::books::mrgbi::BOOK {return index(crate::books::mrgbi::index_only());} // lane K2 19 Dec 2026 D001194
    if def.book==crate::books::gmsi::BOOK {return index(crate::books::gmsi::index_only());} // lane K1
    if def.book==crate::books::hpat::BOOK {return index(crate::books::hpat::index_only());} // lane K4, D054028
    if def.book==crate::books::ukalm::BOOK {return index(crate::books::ukalm::index_only());} // lane K4, D013817 / D041119
    if def.book==crate::books::ewtrin::BOOK {return index(crate::books::ewtrin::index_only());} // lane K1
    if def.book==crate::books::mwpm::BOOK {return index(crate::books::mwpm::index_only());} // lane K1 Q381
    if def.book==crate::books::fxsolo::BOOK {return index(crate::books::fxsolo::index_only());} // lane K1 Q381
    if def.book==crate::books::fxgap::BOOK {return index(crate::books::fxgap::index_only());} // lane K1 Q381
    if def.book==crate::books::agdmi::BOOK {return index(crate::books::agdmi::index_only());} // lane K1 Q381
    if def.book==crate::books::invcr::BOOK {return index(crate::books::invcr::index_only());} // lane K1 Q381
    if def.book==crate::books::kpdr::BOOK {return index("Kaeppel discount-rate timing: an index rule (the S&P 500 in the article), run on actual indices only: US indices with the held discount rate, NIFTY 50 and NIFTY BANK with the RBI repo-rate change list in its place (declared adaptation, R4 #340); UNVERIFIED");} // lane K1
    if def.book==crate::books::thvl::BOOK {return index("Hayes 30-week momentum of the Value Line Composite: an index rule, run on actual indices only (US and NSE); the Value Line itself is not held, so any index is a declared adaptation (R4 #340); UNVERIFIED");} // lane K1
    if def.book=="atm01" && def.id=="atm01_beta" {return stock("Trading System Lab Oct 2001 beta system: a stock method (the rule needs the stock's beta against its market index, above or below 1), run on actual stocks only (US and NSE baskets; benchmark SPX or NIFTY 50); an index or ETF is its own benchmark or has no beta of its own (R4 #442); UNVERIFIED");} // lane K2
    if def.book==crate::books::tmcap::BOOK {return stock("TradingMarkets Capital Appreciation Program (TMCAP): a stock method (volatility twice the market's), run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets; benchmark SPX or NIFTY 50); India is a declared adaptation (R4 #340); UNVERIFIED");} // lane K1
    if def.book==crate::books::hpfin::BOOK {return stock("Hilpisch, Python for Finance, Chapter 15 pp.485-488: the SMA(42) / SMA(252) crossover is shown on Apple stock; run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets; the India run is a declared application); UNVERIFIED");} // lane K4 D000739
    if def.book==crate::books::bdarv::BOOK {return stock("Burns, How I Made Money Using the Nicolas Darvas System, Chapter 9 Rules: a stock method (the 52-week and all-time high, the two-times-the-low screen and the volume test need the stock's own series), run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets; the India run is a declared application); UNVERIFIED");} // lane K4 D080666
    if def.book==crate::books::csgts::BOOK && def.id!=crate::books::csgts6::ID {return stock("Alexander, Streetsmart Guide to Timing the Stock Market, pp.92-94: OBV is a stock volume indicator (the book applies it to stocks such as General Electric), run on actual stocks only (US S&P 500 and NSE Nifty 50 baskets; the India run is a declared application); UNVERIFIED");} // lane K4 D039296
    // R4 #984 ADD 2 / #962: single stocks refused, the order inside the day decides over 5 % of their trades
    if def.id=="kzmzn_key_rev" {return requirement("index_or_etf",&["index","etf"],"Not published for single stocks: the stop and the sell limit are both reached within one day in 5.7 % of US stock trades and 7.2 % of India stock trades (limit 5 %), and daily prices do not show which came first. Indices and ETFs only.");}
    if let (Some(a),"ovmig")=(admission(def),def.book) {let mut p=requirement("etf_or_stock",&["etf","individual_stock"],a.basis);p.preferred_basket=Some("nifty50");p.market_adaptation=true;return p;} // REV-1219l: no cash indices, their volume column has no instrument behind it
    if let (Some(a),"swhot_high52")=(admission(def),def.id) {return requirement("individual_stock",&["individual_stock"],a.basis);} // p.218-219: stocks by their own share volume
    if let (Some(a),"swhot_pcr")=(admission(def),def.id) {return requirement("index_or_etf",&["index","etf"],a.basis);} // a market-wide ratio
    if let Some(a)=admission(def) {let mut p=requirement("index_etf_or_stock",&["index","etf","individual_stock"],a.basis);p.preferred_basket=Some("nifty50");p.market_adaptation=true;return p;} // per-book ADMISSION table
    if let Some(p)=schaap_policy(def) {return p;} // Schaap block
    if let Some(p)=dgagne_policy(def) {return p;} // Dave Gagné block
    if let Some(p)=downs_policy(def) {return p;} // Walter T. Downs block
    if let Some(p)=k2_policy(def) {return p;} // overnight K2 block
    if let Some(p)=a2_policy(def) {return p;} // day lane A2 block
    if let Some(p)=lanec_policy(def) {return p;} // Lane C singles block
    if let Some(p)=lanec2_policy(def) {return p;} // Lane C2 singles block
    if let Some(p)=tk1_policy(def) {return p;} // titles K1 block
    if let Some(p)=landry_policy(def) {return p;} // Landry block
    if let Some(p)=hirsch_policy(def) {return p;} // Hirsch block
    if let Some(p)=gregoriou_policy(def) {return p;} // Gregoriou block
    // ---- Joe Ross block (authors/ross admission, 2026-10-23) ----
    if let Some(p)=joe_ross_policy(def) {return p;}
    // ---- end Joe Ross block ----
    if jb_g3_reviewed(def) {
        if def.id=="jbhsms_fri_mon" {let mut p=requirement("etf_or_stock", &["etf","individual_stock"], "Hot Stock Market Strategies ch.8 pp.142-150: the Friday-Monday pattern on stocks, SPY, QQQ and DIA; penetration and stop are our labelled choices.");p.preferred_basket=Some("us_sp500");p.market_adaptation=true;return p;}
        if jb_g3_gap(def) {let mut p=stock(JBHSMS_GAP_BASIS);p.preferred_basket=Some("us_sp500");p.market_adaptation=true;return p;}
        if def.book==crate::books::jbeft::BOOK {let mut p=index(JBEFT_BASIS);p.market_adaptation=true;return p;}
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], if def.book==crate::books::jbsmsw::BOOK {JBSMSW_BASIS} else if def.book==crate::books::jbtywr::BOOK || def.book==crate::books::jbhpp::BOOK {JBTYWR_BASIS} else if def.book==crate::books::jbtifm::BOOK {JBTIFM_BASIS} else {JBHSMS_KD_BASIS});
        p.preferred_basket=Some("nifty50");p.market_adaptation=true;return p;
    }
    if reviewed_kestner_stock(def) && crate::books::lkqts::macs_candidate(def.id) {
        let mut p=stock("Kestner printed207 MACS, exact close-SMA n/4n for n1..20 and RAW native-decimal vote comparisons. Detailed-prose inclusive score>=60/<=40 is the named primary; strict summary and systems-on-long-trades equality ambiguity remain disclosed. Daily pair ties contribute zero long votes as a declared convention. Complete80 actual closes/first state79/fill80, genuine prefix, flat selected start and next actual open opposite reversal are declared research conventions. Both fixed AAPL1990–2001/RELIANCE2001–2010 full-prefix source comparisons matched unchanged exact references across all20 pairs with zero mismatches. Shared-author mechanical corroboration is not blind independence. Fixed AAPL1990-01-01..2001-12-31 and RELIANCE2001-01-01..2010-12-31: MACS and TIAR each matched four ordinary normalized-account cases (fees/slippage0/0 and3/2bps per side, rollover0) and16 direct production-function responses (detail, readiness, selected summary, singleton optimizer) against unchanged source/account references with zero mismatches (combined32responses/eightaccounts). Selected API states and earlier full-prefix source evidence have separate scope. HTTP transport/request-matrix, browser and deployment are separate acceptance gates. Every requested run still needs its own source/data/account checks; data readiness alone does not certify account support. Source agreement and these stock checks do not reproduce original mixed-instrument volatility-dollar sizing or book performance. Actual server-qualified single stocks only: no index/ETF/derivative/basket substitution, quote-unit/adjustment/calendar/borrow/margin/financing/dividend/historical-membership certification. Terminal open marks stay outside closed trade stats and retain separately labelled legacy liquidation-cost estimates.");
        p.execution_scope="single_symbol_stock_price_research";p.market_adaptation=true;return p;
    }

    if reviewed_kestner_stock(def) && crate::books::lkqts::tiar_candidate(def.id) {
        let mut p=stock("Kestner, Quantitative Trading Strategies (2003), printed222/227. Exact fixed TIAR step5 means strict close>close5>close10>close15 for long, reverse for short; equality has no new direction. Source levels recur; no crossover requirement. Genuine full prefix, first state15/earliest next actual open16, flat selected start and Chapter7 completed-close/next-actual-open opposite reversal are declared Chapter8 research conventions. Fixed AAPL1990–2001/RELIANCE2001–2010 source states/ledgers, four ordinary accounts at fees/slippage0/0 and3/2bps per side (rollover0), and16 production-function responses matched unchanged source/account references with zero comparison mismatches. Selected API states are checked; prior genuine-prefix source evidence remains separate. This shared-author mechanical corroboration is not blind independence. HTTP transport/request-matrix, browser and deployment are separate acceptance gates. Every requested run still requires source/data/account checks. This is single actual-stock price research, not original mixed-instrument volatility-dollar sizing or book dollar-performance reproduction. No index, ETF, derivative or basket substitution; complete calendars, quote adjustments, historical membership, borrow, margin, financing and dividends remain unverified. Terminal open marks stay outside closed-trade statistics; ordinary accounting retains separately disclosed estimated liquidation costs.");
        p.execution_scope="single_symbol_stock_price_research";p.market_adaptation=true;return p;
    }

    if reviewed_kestner_stock(def) && crate::books::lkqts::sob_candidate(def.id) {
        let mut p=stock("Kestner, Quantitative Trading Strategies (2003), printed185/190/191. Exact fixed SOB80/40/20, profile sob_close_max80_current_inclusive_channel40_tie_inclusive_strict20. The formal strict20 entry paragraph conflicts with the Intel exactly+20/-20 narrative; this named interpretation retains that conflict. Current-inclusive complete80-close horizons and40-statistic channel, inclusive ties, equal high/low horizons neutral0, initialization79/118/119, genuine prefix, flat selected start, Chapter7 completed-close/next-actual-open adaptation and opposite-entry reversal are declared conventions. No same-side pyramiding, independent stop or fabricated terminal exit. Selected actual AAPL/RELIANCE source events and four zero/nonzero-cost ordinary normalized accounts matched separate source/account references. Every requested run still needs its own source/data/account checks. This is individual-stock percentage research, not original mixed-instrument volatility-dollar sizing, a funded/risk account or published book-performance reproduction. No index, ETF, derivative or basket substitution; quote adjustments, complete calendars, historical membership, borrow, margin, financing and dividends remain unverified. Terminal open marks stay outside closed-trade statistics; retained ordinary accounting discloses an estimated liquidation-cost side.");
        p.execution_scope="single_symbol_stock_price_research";p.market_adaptation=true;return p;
    }
    if reviewed_kestner_stock(def) && crate::books::lkqts::next_candidate(def.id) {
        let mut p=stock("Kestner, Quantitative Trading Strategies (2003), printed41,57,66,68,139,155,165,170,175. Only fixed volatility100/2, declared Wilder-RMA14 level35/65 and the two named MACD coefficient profiles are reviewed here; source rules and declared conventions are separated in docs/kestner-next-stock-candidates.md. Completed-close signals fill at the next actual stock open, with genuine full-prefix indicators and a flat selected start. Volatility uses current-inclusive100-change population variance and strict squared thresholds. RSI smoothing, arithmetic14-change seed, flat50 and level startup are declared conventions. Period MACD2/13,2/27 conflicts with the printed literal .15/.075; both named profiles retain a declared .2 signal, first-close seed and increment-form EMA, without choosing a winner from returns. Selected AAPL/RELIANCE source-event ledgers matched separate references. Volatility/MACD normalized accounts matched at zero and nonzero costs; the checked RSI accounts remain withheld because the model becomes nonpositive. Every requested account still requires its own calculation checks. These are individual-stock percentage research applications, not original volatility-dollar sizing or published performance reproduction. No index, ETF, derivative, basket, historical membership, complete exchange calendar, quote adjustment, borrow, margin, financing or dividend certification. Terminal open marks are not closed trades and retain separately disclosed estimated liquidation costs.");
        p.execution_scope="single_symbol_stock_price_research";p.market_adaptation=true;return p;
    }
    if reviewed_kestner_stock(def) {
        let mut p=stock("Kestner, Quantitative Trading Strategies (2003), printed139–140,145,150: only channel40/20, SMA10/40 and momentum80 at fixed source settings. Source and declared conventions: docs/kestner-stock-candidates.md. Completed-close signals fill at the next actual stock open; selected start is flat with genuine earlier indicator history. Inclusive channel bounds/ties, exit-first collision priority and SMA equality edges are declared interpretations. Independent selected AAPL/MSFT/RELIANCE/HDFCBANK source-event and normalized percentage-account comparisons do not reproduce original mixed-instrument volatility-scaled dollar sizing, source populations or book performance. Actual individual stocks only; no index, ETF, derivative or basket substitution. Price adjustments, complete exchange calendars and historical membership remain qualified. Shorts are hypothetical without certified borrow, margin, financing or dividends. Terminal open marks stay outside closed-trade statistics and include an explicitly estimated liquidation-cost side in the retained ordinary model.");
        p.execution_scope="single_symbol_stock_price_research";p.market_adaptation=true;return p;
    }
    if reviewed_dema_index(def) {
        let mut p=index(crate::books::hbqts::reviewed::DEMA_INDEX_BASIS);
        p.execution_scope="single_symbol_index_timing_research";p.market_adaptation=true;return p;
    }
    if def.book=="hbiab" && crate::books::hbiab_reviewed::reviewed(def.id) {
        let mut p=requirement("stock_or_equity_etf", &["individual_stock","etf"], crate::books::hbiab_reviewed::basis(def.id));
        p.execution_scope="single_symbol_source_account";p.market_adaptation=true;return p;
    }
    if def.book=="kfsc" && crate::books::kfsc::reviewed_hv_rule(def.id) {
        let mut p=stock("Kaufman, A Short Course in Technical Trading, printed 70, 83, 243–255: one selected four-rule high-volatility stock continuation subsystem. Source and declared reconstruction: library/kfsc/REVIEW-2026-10-19-HV.md. Fixed 65 genuine inclusive simple true ranges, strict factor 2, upper/lower deciles (explicit correction of printed upper 90 percent), actual Friday ban, idealized finalized signal-close entry and next genuine session OPEN exit chosen from Figure 17.4 caption despite shortly-after prose. MOC/MOO first/last 60 seconds do not certify OHLC fills. Required warmup and selected native-session calendar coverage must match actual stock observations; missing sessions are held. Terminal entries stay open. Actual individual stocks only; no index, ETF, basket, target/stop or source capital/sizing inheritance. Normalized unit-allocation price-return research with modeled per-side costs; hypothetical shorts lack certified borrow/margin/financing. Selected AAPL/RELIANCE ledgers do not reproduce AOL figures, original stock population, reliability or book performance; quotes/adjustments and historical membership remain qualified.");
        p.market_adaptation=true;return p;
    }
    if def.book=="kfsc" && crate::books::kfsc::reviewed_momentum_rule(def.id) {
        let mut p=stock("Kaufman, A Short Course in Technical Trading, printed57-58,70,201-205,230-233: only the exact literal .0476/.0243/.10 MACD crossing or10-day momentum double-smoothed with literal .0476. These constants are not exact1/(N+1) and conflict with the MACD general2/(N+1) formula. Source and chosen conventions: library/kfsc/REVIEW-2026-10-15-MOMENTUM.md. Actual individual stocks only; selected AAPL/RELIANCE research applications, not the AOL/Microsoft charts, historical populations or source performance. All genuine earlier source history is retained; first actual close seeds MACD price smoothings, first actual10-day momentum seeds both DSM passes. Flat selected start waits for a subsequent crossing/turn; DSM equality holds the last nonzero slope, first slope initializes direction. Completed-close same-close fills and opposite-signal reversals are declared idealized conventions; terminal entries remain open. Shorts are hypothetical without certified borrow, margin or financing. Natural signal exits do not reproduce the discretionary combined methods or full game capital/risk programme. Quote adjustments and historical membership remain qualified. No index, ETF or basket substitution; stochastic regime selection remains held.");
        p.market_adaptation=true;return p;
    }
    if def.book=="kfsc" && crate::books::kfsc::reviewed_stock_rule(def.id) {
        let mut p=stock("Kaufman, A Short Course in Technical Trading: only the exact 80/10 SMA agreement, 20/5 divided percentage band and 20/2 literal price-level Excel sample-SD interpretation. Printed52,70,97-102,123-124; source/hash and selected-stock evidence scope: library/kfsc/REVIEW-2026-10-15-THREE.md. Actual individual stocks only; these are declared selected-stock research applications, not original AMR/Amazon charts, historical populations or book-performance reproduction. The fixed source convention explicitly chooses completed-close signals with idealized same-close fills, flat start, full observed warmup, one position, equality and opposite-band reversal conventions. The Bollinger prose/formula conflict is disclosed rather than silently resolved. Terminal-close entries remain open; estimated open liquidation costs are separate from filled exits. Band shorts are hypothetical without certified borrow, margin or financing. Adjusted quote sources and historical membership remain qualified; no index/ETF or basket portfolio admission is inherited.");
        p.market_adaptation=true;return p;
    }
    if def.book=="sbma" && crate::books::sbma::four_reviewed_stock_rule(def.id) {
        let mut p=stock("Burns Moving Averages 101, physical PDF58-60/64/67: four exact long/cash moving-average pairs. Source rules and full chronological selected AAPL/RELIANCE ledgers independently reviewed; native host/API integration checked separately in library/sbma/INDEPENDENT-FOUR-LONG-REVIEW-2026-10-15.md. Actual individual stocks only. Full supplied earlier history is retained; EMA first-n SMA seed, strict equality, flat test start and idealized signal-close/next-actual-open fills are declared conventions. Truncating EMA150 warmup changes selected signals. Original charts, historical stock population, capital sizing and book performance are not reproduced; quote adjustments, membership and execution remain qualified. Final open liquidation estimates are separate from actual filled exit orders.");
        p.market_adaptation=true;return p;
    }
    // Exact source/account composition only, before generic multi-instrument
    // review handling. Basket execution has no corresponding event contract.
    if def.book=="elcim" && def.id==crate::books::elcim_account::ID {
        let mut p=stock("Elder Come Into My Trading Room pp158-161,171-180,220-227 and primary Study Guide answers55/77-80. Independently accepted protected daily Impulse research composition on actual selected AAPL/RELIANCE: next actual open, completed-week EMA26, daily EMA13/MACD12-26-9, unrounded fixed SafeZone10/2 and source2%/6% cost-aware normalized cash/risk account. Fixed worksheet lookback omits p179 discretionary turning-point resets. Source-account-aware page/export basis and exact default guards remain mandatory. Actual stocks only; no index/ETF or basket inheritance. Hypothetical shorts, fractional units, continuous stops, supplied adjustment qualification and flat selected start are declared conventions. Gross retains the same quantities; open marks pay actual entry costs only. No source-study reproduction, monetary capital, real lot/borrow or tax certification. See library/elcim/INDEPENDENT-BACKEND-REVIEW-2026-10-15.md and API-FIELD-CONTRACT.md.");
        p.execution_scope="single_symbol_source_account";p.market_adaptation=true;return p;
    }
    if def.book=="sbma" && crate::books::sbma::next_reviewed_stock_rule(def.id) {
        let mut p=stock("Burns Moving Averages 101, physical PDF54-60 and67: exact source-default selected-stock research configurations. See library/sbma/INDEPENDENT-NEXT-REVIEW-2026-10-15.md. EMA SMA seeding, flat test start, strict ties and idealized same-close/next-observed-open fills are declared implementation conventions. Original chart populations/performance are not reproduced. Actual stocks are required; current snapshots do not establish unbiased historical membership. The 200-SMA short is a hypothetical price-return study without certified borrowing/margin/overnight feasibility. Platform final open-mark liquidation estimates remain separate from filled orders.");
        p.market_adaptation=true; return p;
    }
    if def.book=="sbma" && member(def.id,&["sbma_sma50_long","sbma_x_5s20s"]) {
        let mut p=stock("Burns Moving Averages 101 (2015), physical PDF pages 10/16/42/58/60/63/67. Default 50-SMA long and 5-SMA/20-SMA long/cash contracts independently source-checked and compared on selected actual AAPL/RELIANCE data at 0/5 bps and declared idealized-close/next-actual-open fills. These are deliberate individual-stock research applications, not original Monster-stock selection, ETF/index chart or book portfolio/performance reproduction. Flat test start, full actual SMA warmup and terminal open/pending orders retained. Quote adjustments and historical population remain qualified. See library/sbma/INDEPENDENT-REVIEW-2026-10-15.md.");
        p.market_adaptation=true;return p;
    }
    // Keep this exact rule before the generic reviewed multi-instrument branch.
    if def.book=="radge" && def.id=="radge_oc_long" {
        let mut p=index("Successful Stock Trading Chapter1, PDF17 / printed16: buy each session open and exit that session close. Review scope: library/radge/REVIEW-2026-10-15.md. Only the plain stop-free method was independently checked on actual selected NIFTY50 and policy-qualified SPX prices. This is a declared cash-index price-return research application, with modeled per-side return deductions. The source index/history and original performance are not reproduced; vendor opening-print authenticity and executable trading are not certified. Open-equals-close remains an observed flat session, not proof of missing data. Existing price validation, symbol limits and open cutoffs remain required; no stock, ETF, futures, stop or money-sizing permission is inherited.");
        p.market_adaptation=true;return p;
    }
    if def.book=="bllstr" && crate::books::bllstr::reviewed_daily_index(def.id) {
        let mut p=index("Brock, Lakonishok and LeBaron (1992), exact zero-band 1/50 VMA/FMA defaults. Source and complete independent Nifty 2000-2026 ledgers reviewed in library/bllstr/REVIEW-2026-10-15.md. Actual cash-index close prices are a declared research application; other instruments cannot substitute. Signal-close fills, flat test start, fixed units, equality/terminal conventions and normalized-allocation costs with open liquidation estimates are explicit model assumptions. Paper conditional log-return observations are separate from hypothetical account results; original Dow study, financing/dividends and executable shorting are not reproduced. Other IDs inherit no admission.");
        p.market_adaptation=true;return p;
    }
    if def.book=="hbqts" && reviewed_cash_rule(def) {
        if def.id=="hbqts_cmo" {
            let mut p=etf("QTS Figure20.2, printed pp263-264, was used on XLB, an actual Materials ETF. The bounded reviewed ledger uses actual SPY ETF prices as a declared ETF research application with literal companion defaults, not the source XLB walk-forward study or its optimized results. Individual stocks and cash indices cannot substitute for ETF prices. See library/bandy/REVIEW-2026-10-13.md.");
            p.market_adaptation=true;return p;
        }
        let mut p=stock("Bandy QTS (2007), exact companion AFL and both local errata reviewed in library/bandy/REVIEW-2026-10-13.md. Bounded individual-stock research on actual AAPL and RELIANCE; these samples do not establish historical source-population membership. Literal signal timing and defaults with declared indicator seeds; full-history arrays and chronological ledgers independently checked. No source portfolio sizing or reported performance is reproduced. Independent source review and final compiled-ledger evidence are recorded there; publisher acceptance remains required.");
        p.market_adaptation=true;return p;
    }
    if def.book=="spmt" && crate::books::spmt::REVIEWED_AUX.contains(&def.id) {
        let mut p=requirement("declared_index_timing", &["index","etf"], "S&P Market Timing Course (2007), VIX, TRIN, NYSE advancers and EOM put-sale underlying rules (pp.50-72, 87-111, 133-141, 151-154, 168-169) reviewed in connors/spmt2-admission/SOURCE-CONTRACT.md with independent chronological SPY/SPX/NIFTY 50 ledgers. The book signalled on SPY with the ^VIX and NYSE TRIN/advancers and traded the E-mini. SPY uses actual ETF prices and the CBOE VIX; SPX cash-index timing is a declared application; NIFTY 50 with India VIX (close-only VIX rules; VIX (2) and VIX (7) read the VIX open, which on India VIX repeats the previous close, and stay US-only) and with NSE TRIN / NSE advancing issues at the book's unchanged thresholds is a declared adaptation, not book data. NYSE breadth in the vault ends 2020-02-10. The EOM underlying exit (RSI(2) > 65, out at the next open) is read from the p.169 example. Close fills, one position, no entry on the last bar and the open terminal position are explicit conventions. Cash-index shorts are hypothetical exposure. No E-mini dollars, option P&L or book performance is claimed.");
        p.market_adaptation=true; return p;
    }
    if def.book=="spmt" && crate::books::spmt::reviewed_daily(def.id) {
        let mut p=requirement("declared_index_timing", &["index","etf"], "S&P Market Timing Course (2007), exact daily rules reviewed in library/connors-spmt/REVIEW.md and source-based independent SPY/Nifty ledgers. SPY uses actual ETF prices; cash-index timing is a declared research application and cash-index shorts are hypothetical exposure. Indicator initialization, one sequential position and flat test start are explicit research conventions. These retained STC IX duplicates do not add new algorithms. No E-mini contract dollars, option P&L, portfolio allocation or book-performance reproduction is claimed.");
        p.market_adaptation=true; return p;
    }
    if def.book=="vixr" && crate::books::vixr::reviewed_daily(def.id) {
        let mut p=requirement("declared_index_timing", &["index","etf"], "Trading Connors VIX Reversals (2001), CVR 1-11 daily rules (book pp.19-81) reviewed in pilot-vixr/SOURCE-CONTRACT.md with independent chronological SPY/SPX/NIFTY 50 ledgers. The book traded one S&P 500 futures contract on the OEX-based VIX (today's VXO), 1993-2001. SPY uses actual ETF prices and the CBOE VIX; SPX cash-index timing is a declared research application; NIFTY 50 with India VIX is admitted only for CVR 2, 3 and 6. Cash-index shorts are hypothetical exposure. Close fills, one position with stop-and-reverse, the restart of the hold count on a same-direction exit-bar signal and the open terminal position are explicit conventions. Book exit ranges (2-3 days) and source inconsistencies are disclosed open items, not resolved. No futures contract dollars, VXO, option P&L, multi-contract portfolio or book-performance reproduction is claimed.");
        p.market_adaptation=true; return p;
    }
    if def.book=="ptjmt" && crate::books::ptjmt::reviewed_daily(def.id) {
        let mut p=requirement("declared_index_timing", &["index","etf"], "The Best of the Professional Traders Journal: Market Timing (Connors, 1997-98), CVR I/II/III/V, TRIN Reversals (30/20-day), TRIN Thrusts and PADI (book pp.3-42) reviewed in connors/ptjmt-admission/SOURCE-CONTRACT.md with independent chronological SPY/SPX/NIFTY 50 ledgers. The book traded one S&P 500 futures contract on the OEX VIX (today's VXO) and NYSE TRIN / advance-decline data. SPY uses actual ETF prices and the CBOE VIX (VXO only with the labelled p.src=1 option); SPX cash-index timing is a declared research application; NIFTY 50 with India VIX is admitted for CVR II and III only; the NSE TRIN / NSE advance-decline versions on NIFTY 50 are declared adaptations, not book data. Cash-index shorts are hypothetical exposure. Close fills, one position with stop-and-reverse, the restart of the hold count on a same-direction exit-bar signal and the open terminal position are explicit conventions. Book exit ranges and source inconsistencies are disclosed open items, not resolved. No futures contract dollars, option spreads or book-performance reproduction is claimed.");
        p.market_adaptation=true; return p;
    }
    if def.book==crate::books::ss::BOOK && crate::books::ss::STOCK_ALSO.contains(&def.id) {
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Street Smarts (Raschke & Connors, 1995), daily rules reviewed in connors/ss-admission/SOURCE-CONTRACT.md with independent chronological ledgers (stocks: stocks-admission). The book shows this setup on futures and on an individual stock (Turtle Soup Plus One: Delta/Texas Instruments p.41-42; Holy Grail: Citicorp p.81; ID/NR4: Abbott p.148; Historical Volatility: Micron p.157). Actual stocks are admitted (user decision 2026-10-21); index runs stay on SPX, NDX, DJI, SPY, NIFTY 50 and NIFTYBANK as a declared application, not the authors' test. 1 tick = 0.01% of price on an index/ETF; on an actual stock the stock's real tick, 0.05 INR on NSE and 0.01 USD on US stocks (adaptation: the book used 1/8-dollar ticks). Daily-bar fill conventions, the labelled exits and every [Not from the book] option are disclosed. Cash-index and stock shorts are hypothetical exposure. No futures dollars or book performance is reproduced.");
        p.market_adaptation=true; return p;
    }
    // ---- Bernstein g2 (30 Days / Ultimate Day Trader / Compleat Day Trader II), 22 Oct 2026
    if bernstein_g2_reviewed(def) {
        let mut p=if bernstein_g2_spx_points(def.id) {index(BERNSTEIN_G2_SPX_LABEL!())} else {requirement("index_etf_or_stock", &["index","etf","individual_stock"], BERNSTEIN_G2_ANY_LABEL!())};
        p.market_adaptation=true; return p;
    }
    // ---- end Bernstein g2
    if def.book==crate::books::ss::BOOK && crate::books::ss::reviewed_daily(def.id) {
        let stock=crate::books::ss::STOCK_SHOWN.contains(&def.id);
        let mut p=if stock {
            requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Street Smarts (Raschke & Connors, 1995), daily rules reviewed in connors/ss-admission/SOURCE-CONTRACT.md with independent chronological ledgers. The book shows this setup on futures and on individual stocks (2-period ROC: Micron p.64; The Anti: 'all equities and futures markets' p.77; Three-Day Unfilled Gap: Motorola pp.99-101). Actual stocks are admitted; actual index/ETF runs are a declared application, not the authors' test. 1 tick = 0.01% of price on an index/ETF; on an actual stock the stock's real tick, 0.05 INR on NSE and 0.01 USD on US stocks (adaptation: the book used 1/8-dollar ticks). Exits the chapter leaves to judgement ('trail a stop') use the labelled 2-bar channel from Appendix p.232. No futures dollars or book performance is reproduced.")
        } else {
            requirement("declared_index_timing", &["index","etf"], "Street Smarts (Raschke & Connors, 1995), daily rules reviewed in connors/ss-admission/SOURCE-CONTRACT.md with independent chronological SPY/SPX/NIFTY ledgers. The book traded S&P, bond, currency and grain futures (Moore studies: 25 US futures 1986-1995). Actual SPX, NDX, DJI, NIFTY 50 and NIFTYBANK cash-index runs and actual SPY are a declared application; cash-index shorts are hypothetical exposure. 1 tick = 0.01% of price. Daily-bar fill conventions, the labelled 2-bar channel trail (Appendix p.232) and every [Not from the book] option are disclosed; NIFTY opens before late 2010 lie close to the previous close (official NSE data, kept). No futures dollars, contract rolls or book performance is reproduced.")
        };
        p.market_adaptation=true; return p;
    }
    if def.id=="mtsys_pivot" {return stock("Momentum Trading System (Mts.pdf): the pivot system is for individual stocks (volume surge, all-time high, three-day pivots); run on actual stocks only, percentages only, no fixed dollar amount is read; UNVERIFIED (the book prints charts, not a results table)");} // lane K6 15 Dec 2026 D038549
    if let Some(p)=bernstein_g1_policy(def) {return p;}
    if def.book==crate::books::cwin::BOOK && crate::books::cwin::reviewed_daily(def.id) {
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("The TradingWindows Strategy (Connors, 2002) and its course pages, rules reviewed in connors/cwin-admission/SOURCE-CONTRACT.md with independent chronological stock/index/ETF ledgers. ",CWIN_INDEX_LABEL!()," Profit taking is discretionary in the book (p31, p41 'there is no mechanical science to this'): the coded exit (1/3 at the first close beyond SMA4 then breakeven stop, 1/3 on a profitable day-2 close, rest at the day-3 close) is a declared mechanical reading of p31/p38/p56 and the course, not the author's exact exit; trailing stops beyond breakeven are not coded. The two-rule exit test is the book's own mechanical exit. On actual stocks the p56 Q&A volume suggestion (\"at least 100,000 shares traded on average each day\") is a default filter, averaged over 20 days [Not from the book] (min_avg_vol 0 = off); index/ETF runs have no volume filter. Rules that read the open start where SPX/NDX/DJI opens are real (2014/2001/2016); NIFTY opens before 2011 are close to the prior close and are disclosed. Cash-index shorts are hypothetical exposure. 1 unit, prices in points; no futures dollars or book performance are claimed."));
        p.market_adaptation=true; return p;
    }
    if def.book==crate::books::ccl08::BOOK && crate::books::ccl08::reviewed_daily(def.id) {
        let mut p=if crate::books::ccl08::day_trade(def.id) {
            requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("Chairman's Club 2008 (TradingMarkets) CR Equity / CRDT Equity day trades, slide rules re-read and checked with independent chronological ledgers (connors/newrules-cc/SOURCE-CONTRACT.md). Limit entry X% beyond the setup close, exit at a 10% stop beyond the fill or at that day's close: exact on daily OHLC. The decks show US stocks (Bloomberg/TradeStation examples) and print only seminar-reported results (S2 s14: 15-25 Sep 2008), which are not reproduced. Actual US and NSE stocks run the rule as printed; the Liquidity Filter and HV formulas are vault definitions [Not from the book]. ",CCL08_INDEX_LABEL!()))
        } else {
            requirement("index_or_etf", &["index","etf"], "Chairman's Club 2008 (TradingMarkets) Session 2 TPS rules (s93, s95-s96), re-read from the slides and checked with independent chronological ledgers (connors/newrules-cc/SOURCE-CONTRACT.md). The deck lists S&P 500 TPS trades (s99); SPX and SPY are the deck's market, other indices/ETFs (NIFTY 50 included) are a declared application. S2 s100 adds 'This can be used high liquidity stocks'; stock runs are not admitted yet. Scale-in weights are shares of the full 1-2-3-4 (or 2-4-6-8) position; cash-index shorts are hypothetical exposure. No book performance is claimed.")
        };
        if crate::books::ccl08::day_trade(def.id) {p.preferred_basket=Some("nifty50");}
        p.market_adaptation=true; return p;
    }
    if def.book==crate::books::ats::BOOK && crate::books::ats::reviewed_daily(def.id) && !CONNORS_INDEX_IDS.contains(&def.id) {
        let timing=!matches!(def.id,"ats_1234"|"ats_8day_hl_reversal"|"ats_smtp"|"ats_two_for_one"|"ats_gipsons");
        let mut p=if timing {
            requirement("declared_index_timing", &["index","etf"], "Connors on Advanced Trading Strategies (1998), daily rules reviewed in connors/ats-admission/SOURCE-CONTRACT.md with independent chronological ledgers. The book traded one S&P 500 futures contract on the 1993-97 CBOE VIX (today's VXO), NYSE TRIN and NYSE advance-decline data. SPY uses actual ETF prices and the CBOE VIX; SPX cash-index timing is a declared application; NIFTY 50 with India VIX is admitted for CVR II and III only; the NSE TRIN / NSE breadth versions on NIFTY 50 and the HV Thrust on SPX/NDX/DJI/SPY/NIFTY 50/NIFTYBANK are declared adaptations. Cash-index shorts are hypothetical exposure. Book exit ranges are coded at the published test value; the HV Thrust has no book exit, so the user's standard exits are labelled options [Not from the book]. No futures dollars or book performance is claimed.")
        } else {
            requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("Connors on Advanced Trading Strategies (1998), patterns reviewed in connors/ats-admission/SOURCE-CONTRACT.md with independent chronological index and stock ledgers (stocks-admission). ",STOCK_TICK_LABEL!()," ",BTP_INDEX_LABEL!()," On an index/ETF the one-tick offset stays a fixed 0.05 price unit, so the accuracy gate limits index runs to NSE indices. Where the book gives no exit ('trail your stops'), the user's standard exits are labelled options [Not from the book]; Gipsons keeps the book's exit (c) with a labelled trail. Cash-index shorts are hypothetical exposure. No futures dollars or book performance is claimed."))
        };
        p.market_adaptation=true; return p;
    }
    if def.book==crate::books::alpha::BOOK && def.id=="alpha_trend_6m" {
        let mut p=requirement("index_or_etf", &["index","etf"], concat!("The Alpha Formula (Connors & Cain, 2019/2020) Appendix A1 six-month trend rule, reviewed in connors/rest-admission/SOURCE-CONTRACT.md with independent chronological index/ETF ledgers. ",ALPHA_TREND_LABEL!()," The out-of-market leg (SHY in the book) is idle cash here; vault prices are not dividend-adjusted total returns. The book calls the rule a risk-reduction illustration, not a stand-alone strategy. Cash-index exposure is hypothetical; the book's sector-ETF averages are not reproduced."));
        p.market_adaptation=true; return p;
    }
    if def.id=="hfm_ndxspx" { // D1 CUD-06 (decision 186): the NDX-vs-SPX signal also trades QQQ, IWM, MDY and US stocks; symbols in hfm::admitted_symbol
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Investment Secrets of a Hedge Fund Manager (Connors & Hayward, 1995) Ch.6 NDX-SPX: the NASDAQ 100 vs S&P 500 cash-index signal, traded on SPX, SPY and DJI (connors-leftovers) and, as a declared application (D1 CUD-06, decision 186), on QQQ, IWM, MDY and US stocks with the same signal; India is not run (a different index pair would be a different signal). Independent check authors/titles-1030/K34w/k34_ref.py.");
        p.market_adaptation=true; return p;
    }
    if hfm_otvt_reviewed(def) {
        let mut p=requirement("declared_index_timing", &["index","etf"], "Investment Secrets of a Hedge Fund Manager (Connors & Hayward, 1995) CHADTP (Ch.5) and The Best of the Professional Traders Journal: Options Trading and Volatility Trading (Connors, 1999) CVR I buys / sells and HV Thrusts, daily rules reviewed in connors/hfm-admission/SOURCE-CONTRACT.md with independent chronological ledgers; NDX-SPX (hfm Ch.6) reviewed in authors/connors-leftovers with an independent SPX/SPY/DJI ledger check (signal = NASDAQ 100 vs S&P 500 cash closes, traded at the next open on SPX, SPY or DJI; the book showed the DJIA too). The books traded S&P 500 futures (CHADTP on NYSE advancing/declining issues; CVR I on the OEX VIX, today's VXO). SPY uses actual ETF prices and the CBOE VIX; SPX cash-index timing is a declared application; the NSE-breadth CHADTP on NIFTY 50 (book's fixed +/-400 issues) and the HV Thrust on SPX/NDX/DJI/SPY/NIFTY 50/NIFTYBANK are declared adaptations. The CHADTP .10-point trigger is coded as 0.03% of price. The HV Thrust has no book exit, so the user's standard exits are labelled options [Not from the book]. Cash-index shorts are hypothetical exposure. No futures dollars or book performance is claimed.");
        p.market_adaptation=true; return p;
    }
    if def.book=="btp" && crate::books::btp::STOCK_ADMITTED.contains(&def.id) {
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("Best Trading Patterns I & II (Connors, PTJ 1998/1999), exact daily rules reviewed in btp-admission/SOURCE-CONTRACT.md with independent chronological index/ETF and stock ledgers (stocks-admission). ",STOCK_TICK_LABEL!()," ",BTP_INDEX_LABEL!()," Rules that read the open start where SPX/NDX/DJI opens are real (2014/2001/2016); NIFTY opens before 2011 are close to the prior close and are disclosed, not clamped. Every 'trail your stops' exit in the book is undefined: the coded trailing stop, 2-for-1 half exits and tick offsets marked [Not from the book] are declared conventions. Cash-index and stock shorts are hypothetical exposure. No futures dollars or book performance are claimed."));
        p.market_adaptation=true; return p;
    }
    if def.book=="btp" && crate::books::btp::reviewed_daily(def.id) {
        let mut p=requirement("index_or_etf", &["index","etf"], concat!("Best Trading Patterns I & II (Connors, PTJ 1998/1999), exact daily rules reviewed in btp-admission/SOURCE-CONTRACT.md with independent chronological index/ETF ledgers. ",BTP_INDEX_LABEL!()," Rules that read the open start where SPX/NDX/DJI opens are real (2014/2001/2016); NIFTY opens before 2011 are close to the prior close and are disclosed, not clamped. Every 'trail your stops' exit in the book is undefined: the coded trailing stop, 2-for-1 half exits and tick offsets marked [Not from the book] are declared conventions. Cash-index shorts are hypothetical exposure. Single-stock runs are held: the book's 1/8-USD stock tick offsets have no reviewed INR/NSE or decimal-USD specification. No futures dollars or book performance are claimed."));
        p.market_adaptation=true; return p;
    }
    if def.book==crate::books::ws5::BOOK && crate::books::ws5::reviewed_daily(def.id) {
        let mut p=if crate::books::ws5::TIMING.contains(&def.id) {
            requirement("declared_index_timing", &["index","etf"], "Connors 5-Week Live Web Seminar (2003), Session 4 market timing (Non-VIX and VIX III, PDF pp.106-108, 129-131) reviewed in connors/ws5-admission/SOURCE-CONTRACT.md with independent chronological SPY/SPX/NIFTY 50 ledgers. The seminar times the S&P 500 and trades SPY/S&P futures. SPY uses actual ETF prices and the CBOE VIX; SPX cash-index timing is a declared research application; NIFTY 50 (India VIX for VIX III; the SPX 2.0% Non-VIX threshold unchanged) is a declared application, not the author's test. The 3-point SPY stop is 1.18% of price per point (SPY at $85 in the sizing slide). Close fills, the stop checked before the reversion exit and the open terminal position are explicit conventions; the Non-VIX sell exit 'below' and the VIX III literal 'above' exit are disclosed open items. Cash-index shorts are hypothetical exposure. No futures dollars or performance claim is reproduced.")
        } else {
            requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("Connors 5-Week Live Web Seminar (2003), Daily Momentum Windows (Sessions 1-2) and Weekly Windows (Session 3) reviewed in connors/ws5-admission/SOURCE-CONTRACT.md with independent chronological index/ETF and stock ledgers (stocks-admission). ",WS5_STOCK_LABEL!()," ",WS5_INDEX_LABEL!()," Points scale by ATR(90) (pt_mode 2, labelled); the daily-bar path (adverse extreme first), gap fills at the open and the Intraday/Outside Window readings are declared conventions. Rules that read the open start where SPX/NDX/DJI opens are real (2014/2001/2016). Cash-index and stock shorts are hypothetical exposure. The workbook publishes no statistics; no performance claim is reproduced."))
        };
        p.market_adaptation=true; return p;
    }
    if def.book=="chbta2" && member(def.id,&["ch_bta2_ma_stack","ch_bta2_65sma_ravi"]) {
        let mut p=requirement("declared_ohlc_adaptation", &["index","etf","individual_stock"], "Chande, Beyond Technical Analysis (1997), printed pp.20-21 and pp.80,94-97,99. Only the exact stop-free SMA-agreement and RAVI-filtered reversal contracts were source-reviewed and checked against independent chronological ledgers; see library/chande/REVIEW-2026-10-13.md. Actual selected prices are a declared research application, flat at the test start with available historical warmup and one position per symbol. Cash-index short exposure is hypothetical. No futures dollar stops/costs, contract ticks/rollovers, portfolio allocation or source performance are reproduced. Other Chande IDs remain under their existing policy.");
        p.market_adaptation=true;return p;
    }
    if def.book=="ehrs" && crate::books::ehrs::reviewed_sinetrend(def.id) {
        let mut p=requirement("declared_ohlc_adaptation", &["index","etf","individual_stock"], "Ehlers Rocket Science for Traders p.119 identifies Fig.12.1 (pp.120-123) as a complete theoretical automatic signal system before adding a separate Treasury-bond dollar stop. Only the exact reviewed SineTrend configurations are admitted. Trend-only removes Cycle Mode orders without flattening holdings (p.124); CycPart1.15 uses Fig.12.4's trendline (p.126). Source review and selected real-price ledger scope: library/ehlers/REVIEW-2026-10-13.md and REVIEW-2026-10-15-VARIANTS.md. Selected actual daily OHLC is a declared research application; The three additional configurations require exact reviewed CycPart/MaxBarsBack pairs1/50 or1.15/57; alternate settings remain held. The previously reviewed base preserves its parameter contract. Zero-state startup and next-open fills are explicit conventions. No dollar stops, original futures contracts, roll history, portfolio or source-study performance are reproduced. Cash-index short exposure is hypothetical.");p.market_adaptation=true;return p;
    }
    if def.book==crate::books::hpetf::BOOK && crate::books::hpetf::reviewed_daily(def.id) {
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("High Probability ETF Trading seminar manuals (Connors, 2009), Session 2 RSI 14 TPS (pp.9, 17-20) reviewed in connors/newrules-misc/SOURCE-CONTRACT.md with independent chronological index/ETF/stock ledgers. ",NEWRULE_ANY_LABEL!()," The optional 200-day rule is off by default (the seminar shows both); 'closes lower' for the adds is read as below the previous purchase price [Not from the book]. The seminar's results are on a spreadsheet not in the PDF: no performance is claimed."));
        p.preferred_basket=Some("nifty50");p.market_adaptation=true;return p;
    }
    if def.book=="etfss" && crate::connors::ETFSS_REVIEWED.contains(&def.id) {
        let mut p=requirement("index_etf_or_stock", &["index","etf","individual_stock"], concat!("The ETF Sweet Spot Trading System (Connors Research, 2004), conservative 'trade only the 2nd signal' variation (printed p.32, Rules #5-#6 p.10-11, p.15) reviewed in connors/newrules-misc/SOURCE-CONTRACT.md with independent chronological index/ETF/stock ledgers. ",NEWRULE_ANY_LABEL!()," The book itself advises ETFs only (p.12). Book tests SPY/QQQ/IWM/SMH/MDY 1/3/00-6/16/04; only '77.5% of the second signals were profitable' is printed, so no claim is shown."));
        p.preferred_basket=Some("nifty50");p.market_adaptation=true;return p;
    }
    if def.book==crate::books::ststw::BOOK && crate::books::ststw::reviewed_daily(def.id) {
        let mut p=requirement("declared_index_timing", &["index","etf"], "Short Term Trading Strategies That Work (Connors & Alvarez, 2008) Ch.12 VIX RSI Strategy (pp.96-98) reviewed in connors/newrules-misc/SOURCE-CONTRACT.md with independent chronological SPY/SPX ledgers on the CBOE VIX. The book signals on SPY ('or use the SPX'). SPY uses actual ETF prices; SPX cash-index timing is the book's own alternative. The rule reads today's VIX open, so it runs only with the CBOE VIX from 1992 (close-only bars before); India VIX opens repeat the previous close, so NIFTY is not admitted. Close fills, one position, no entry on the last bar and the open terminal position are explicit conventions. No book performance is reproduced.");
        p.market_adaptation=true;return p;
    }
    // Kaufman catch-all; reviewed Connors stock rules keep their index/ETF/stock route below.
    if reviewed_cash_rule(def) && !CONNORS_INDEX_IDS.contains(&def.id) {
        let allowed=if matches!(def.id,"kftsm_month_end"|"kftsm_hirsch"){&["index","etf"][..]}else{&["index","etf","individual_stock"][..]};
        let basis=if reviewed_adaptive_rule(def) {
            "Kaufman, New Trading Systems and Methods Fourth Edition (2005), reviewed book sections and companion CD. Source contracts/defaults and selected-baseline-ledger-check scope are recorded in library/kaufman/REVIEW-2026-10-13-ADAPTIVE.md. Actual selected index/ETF/stock prices are a declared research application. Flat at the test start, actual warmup, one position per symbol, no portfolio sizing. Initial-history conventions, zero-division handling, causal close/next-open orders and outside-day zero-offset stop approximation remain declared assumptions. Cash-index short exposure is hypothetical; source futures dollars, financing, dividends and original study performance are not reproduced."
        } else {
            "Kaufman, New Trading Systems and Methods Fourth Edition (2005), reviewed book sections and companion CD. Source rules/defaults and selected independent trade-ledger checks are recorded in library/kaufman/REVIEW-2026-10-13.md. Actual selected cash/ETF prices are a declared research application. Flat at the test start, full source warmup, one position per symbol, no portfolio sizing. Cash-index short exposure is hypothetical; source futures dollars, financing, dividends and original study performance are not reproduced."
        };
        let mut p=requirement("declared_ohlc_adaptation", allowed, basis);p.market_adaptation=true;return p;
    }
    let id=def.id;
    match def.book {
        "ehmd" if id=="ehmd_mama" => stock("Ehlers MESA Adaptive Moving Averages, S&C19:9 pp.30-35, explicitly tests a long-only MAMA/FAMA crossover on100 stocks. Review and independent ledgers: library/ehlers/REVIEW-2026-10-13.md. Actual individual stocks are required. One selected stock is not the original unnamed100-stock population; configurable MaxBarsBack50 and next-open execution are declared research conventions, and the pooled source performance is not reproduced."),
        "stc9" if member(id,&["f1a","f3a","f4a","f4c","f4d","rsi2_5d"]) => connors_any!("STC IX Session 1 foundation studies concern a pooled US individual-stock population. A native single-stock run uses one actual constituent at a time; it does not reproduce the pooled published counts, universe or performance."),
        "stc9" if member(id,&["tps_stocks","x555","h10"]) => connors_any!("STC IX Sessions 2-3 specify stocks with volatility, ADX and Liquidity Filter population restrictions. Actual constituent OHLC/volume is necessary; this type check does not supply missing liquidity denominators, historical membership or portfolio slots."),
        "stc9" if id=="r3" => index("STC IX Session 1 R3 explicitly uses an index; the reference is the S&P 500. A selected Indian index is a separate market application."),
        "stc9" if member(id,&["tps_long","tps_short"]) => etf("STC IX Session 4 presents ETF TPS rules. Cash-index OHLC cannot substitute for actual ETF prices or implementation of the ETF's exposure."),
        "stc9" if id=="s12345" => requirement("leveraged_etf", &[], "STC IX Session 7 specifies 2x/3x leveraged ETFs. No designated leveraged-ETF price series and exposure validation is currently admitted. An index or unleveraged ETF is not a substitute."),
        "stc9" if member(id,&["lev_calls","busted"]) => requirement("options", &[], "STC IX Session 8 requires exact traded option contracts, strikes, expiries and option-position accounting, plus earnings data where specified."),
        "stc9" if member(id,&["eom_co","eom_rsi","eom_cc","rsi2_4","rsi4_25","rsi_div8","rsi_div2","rsi_1","rsi_2","rsi_3","price","pctb_1","pctb_2","dmi_1","dmi_2","dmi_3","dmi_4","dmi_5","short_4up","short_strong","vix200","vix2","vix4","vix7","vix8","vix53_short","vix101_short","trin4","trin4_12","trin3_10","trin3_11","trin2_11"]) => {
            let mut p=requirement("index_or_etf", &["index","etf"], "STC IX Session 7 market-timing studies reference SPY. Applying the percentage/indicator timing rules to an observed cash index is an explicitly declared market adaptation, not ETF performance reproduction. Required market-specific VIX/TRIN and execution checks remain mandatory.");p.market_adaptation=true;p
        },
        "etfss" if member(id,&["ss_long","ss_short","ss_both"]) => etf("ETF Sweet Spot Part III pp.10-11 specifies ETF entries and exits; the reference instruments are SPY, QQQ, IWM, SMH and MDY. Published trade counts use units; this engine counts closed positions."),
        "rsi25" if member(id,&["r25_rsi25_basic_no_filter","r25_rsi25_official_sma200","r25_rsi25_vix","r25_rsi25_15","r25_rsi25_15_vix"]) => index("RSI 25 Explosions Part I/II studies NDX, SPX and SOX cash indices. The selected index is a new market run; scale-in reference counts may be per unit rather than per closed position."),
        "pctb" if member(id,&["pbs_percent_b_swing","pbs_percent_b_plus_one"]) => requirement("index_etf_or_stock", &["index","etf","individual_stock"], "%b Swing Part I/II tests SPX/NDX/SOX and explicitly suggests SPY/QQQ/SMH or component stocks. Only the selected actual price series is tested; no pooled portfolio or source-performance reproduction is implied."),
        "ststw" if member(id,&["ststw_10d_high_buy","ststw_10d_high_short","ststw_10d_low_buy","ststw_rsi2_under5"]) => index("Short Term Trading Strategies That Work Chapter 2 pp.11-14 and Chapter 9 pp.61-65 explicitly study the S&P500 cash index. Selected Indian-index outcomes are separate from those SPX studies."),
        "ststw" if member(id,&["ststw_overnight","ststw_intraday","ststw_cum_rsi_35","ststw_cum_rsi_50","ststw_double7"]) => etf("Short Term Trading Strategies That Work Chapter 7 pp.36-38, Chapter 9 pp.66-68 and Chapter 10 pp.75-80 reference actual SPY/QQQ or other ETFs. Actual ETF opens and closes are required; cash-index swaps are not silently admitted."),
        "ststw" if member(id,&["ststw_vix_stretch","ststw_sp_short"]) => requirement("index_or_etf", &["index","etf"], "Short Term Trading Strategies That Work Chapter 12 pp.93-95 and pp.106-108 explicitly names SPY or SPX. Market-specific VIX and all other rule/data checks remain required; a single stock is not the timed index/ETF."),
        "hpetf" if member(id,&["hpetf_3dhl_long","hpetf_3dhl_long_aggr","hpetf_3dhl_short","hpetf_3dhl_short_aggr","hpetf_rsi25_long_aggr","hpetf_rsi75_short","hpetf_rsi75_short_aggr","hpetf_r3_long","hpetf_r3_long_aggr","hpetf_r3_short","hpetf_r3_short_aggr","hpetf_pctb_long_aggr","hpetf_pctb_short_aggr","hpetf_mdd_long","hpetf_mdd_long_aggr","hpetf_mdu_short","hpetf_mdu_short_aggr","hpetf_rsi10_6_long","hpetf_rsi90_94_short","hpetf_tps_long","hpetf_tps_short"]) => etf("High Probability ETF Trading (2009), Chapters 2-8, explicitly trades 20 non-leveraged ETFs. Actual ETF prices are required. DJI is an index, not DIA; an Indian constituent or cash index cannot be silently substituted."),
        "afactor" if id=="afactor_baseline" => connors_any!("Alvarez Factor workbook pp.13-14 and Stats.xls baseline specify one stock's gap, OHLC and share volume. A selected Indian stock is an instrument/currency adaptation; literal US dollar price thresholds, corporate-action treatment and the absent pooled US universe remain limitations."),
        "afactor" if id=="afactor_spx_down" => connors_any!("Alvarez Factor S&P-down-days market-timing filter (AF_DownSP_RSfilter_Summary.xls, Stats.xls Variations, workbook pp.52-53) on the baseline rules (workbook pp.13-14), reviewed in connors/newrules-misc/SOURCE-CONTRACT.md with independent chronological stock/index ledgers. The S&P 500 down closes come from the SPX on US instruments; on Indian stocks/indices NIFTY 50 stands in for the S&P 500 (declared adaptation). Down closes are counted through the setup day (yesterday) and 'X days' means at least X in a row; default X = 2 [Not from the book]. Windows without a benchmark close on a setup day, or (SPX/NDX/DJI) before real opens, are refused."),
        "afactor" if id=="afactor_portfolio" => portfolio("Alvarez Factor Stats.xls portfolio uses simultaneous stock signals, 1/10 slots and day-level allocation. Independent-symbol returns cannot be compounded into the published portfolio without the verified universe and allocation engine."),
        "r3r4" if member(id,&["r3r4_midcap","r3r4_midcap_scale"]) => stock("R3/R4 Mid Cap Rules (guide pp.6-8, appendices pp.28-29) require a Liquidity Filter between 3 and 30. On an index the filter compares the index with its own volume (about 1,000,000), so the upper bound of 30 is never met and an index/ETF run could only return zero trades; index/ETF runs are therefore refused. Actual stocks only; the 6,000+ US-stock study is not reproduced."),
        "r3r4" if member(id,&["r3r4_base","r3r4_base_scale","r3r4_bigcap","r3r4_bigcap_scale","r3r4_bigcap_deck","r3r4_bigcap_deck_scale","r3r4_midcap","r3r4_midcap_scale","r3r4_lowprice","r3r4_lowprice_scale"]) => connors_any!("R3/R4 guide pp.6-8 and appendices pp.28-29 explicitly require stocks, share-volume liquidity, HV and ADX filters. Native constituent data alone cannot establish the missing benchmark volume or reproduce the 6,000+ US-stock study."),
        "jc5dm" if member(id,&["jc5dm_long","jc5dm_short"]) => stock("Five Day Momentum pp.10-12 and p.39 specifies individual stocks, US dollar price thresholds and a 1/16-point tick. Instrument-type compatibility does not approve a currency/tick conversion or waive the existing fixed-amount accuracy gate."),
        "brooksh2" if id=="brooks_gapbar_fade" => requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Brooks, Trading Price Action Reversals p.432: a daily chart and puts; the index, ETF or share is sold short in their place, a declared application."),
        "brooksh2" if id=="brooks_volume_reversal" => requirement("etf_or_stock", &["etf","individual_stock"], "Brooks, Trading Price Action Reversals pp.265-266: single stocks on daily charts with their volume; a cash index has no own volume here."),
        "ats" if id=="ats_cbp" => stock("Advanced Trading Strategies Chapter 11 selects momentum stocks from an IBD Relative Strength 98-99 scan (a cross-sectional stock ranking). Index prices are not stock substitutes for that selected population."),
        "ats" if member(id,&["ats_dvmtm","ats_cvr_equities","ats_15min_adx_breakout_equities"]) => connors_any!("Advanced Trading Strategies Chapters 13-14 and the equities ADX variant concern individual stocks. Volume, intraday data, currency-specific offsets and incomplete discretionary exits remain separate source/data requirements."),
        "lwrsr" if member(id,&["lwrsr_oct_apr","lwrsr_apr_oct"]) => index("The Right Stock at the Right Time Chapter 3, Table 3.2 printed pp.32-34, explicitly times the DJIA index. Nifty is a new index application, not the Dow's historical results."),
        "lwrsr" if id=="lwrsr_fund_timing" => requirement("index_or_etf", &["index","etf"], "The Right Stock at the Right Time Ch.11 pp.189-191: a fund timed by the Dow Industrials, Transportation and Utilities averages; run on actual US index and index-fund closes with the Norgate $DJI, $DJT and $DJU closes (to 2020-09-04), a declared adaptation (R4 #340); UNVERIFIED (run outside the site on the held $DJI, $DJT and $DJU, the 1929-1993 results are far below the print)"),
        "lwrsr" if id=="lwrsr_stock_selection" => portfolio("The Right Stock at the Right Time Chapters 8-11 selects Dow/Utilities members using point-in-time fundamentals and portfolio rules. Present cash constituents do not supply these historical inputs."),
        "sedt" if matches!(id,"sedt_ema12_breakout"|"sedt_ema3_12_short"|"sedt_rsi75_short") => requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Deel, The Strategic Electronic Day Trader, D012581 pdf p.50, 65-70: daily EMA and RSI rules for US stocks; indices and ETFs are a declared application, shorts on a cash index are hypothetical (R4 #1336)."),
        "tfcyu" if matches!(id,"tfcyu_hammer"|"tfcyu_pup"|"tfcyu_minipup") => requirement("index_etf_or_stock", &["index","etf","individual_stock"], "Yu, D000732 pdf p.99-101, 114-123, 224-225: daily hammer and pup setups for stocks, ETFs and index futures; index, ETF or one stock on daily bars."),
        "tfcyu" if matches!(id,"tfcyu_gapfill"|"tfcyu_stoch"|"tfcyu_cross"|"tfcyu_panic"|"tfcyu_tighten") => requirement("declared_index_timing", &["index","etf"], "Yu, D001140 pdf p.33-38, 80-81, 93 and D000732 pdf p.106, 195-196: intraday setups the pages trade on stocks; run on SPY and index futures 1-minute bars as a declared application."),
        "tfcyu" if id=="tfcyu_squeeze20" => requirement("declared_index_timing", &["etf"], "Yu, D000732 pdf p.107, 197-199: 0.20 beyond the Bollinger band is a dollar amount, so SPY only (R4 #1260)."),
        "tfcyu" if id=="tfcyu_gap_overnight" => stock("Yu, D001140 pdf p.61-62 (gap plays): hold a stock that closes at its high on volume overnight; individual stocks, daily bars."),
        "tfcyu" if matches!(id,"tfcyu_gartley"|"tfcyu_butterfly"|"tfcyu_abc"|"tfcyu_abcd") => requirement("declared_index_timing", &["index","etf"], "Yu, Trading Full Circle, Appendix A (Duddella, pdf p.239-252): daily harmonic patterns, shown on US stocks and indexes; run on SPY and indexes with the tick of the market (R4 #1260 (5)); US stocks refused, the tick offsets are fixed amounts on split-adjusted data (R4 #166, #488a)."),
        "fmi5" if id=="fmi5_reverse_scale_highs" => stock("Glett, The Five Minute Investor, Ch.7 pp.53-55 and Ch.9 pp.67-72: the Reverse Scale Strategy buys individual stocks on the 52-week highs list and reads the S&P 500 for the re-entry gate. Runs one US stock at a time on daily bars; ETFs and indices are not the author's market."),
        "oneils" if id=="oneils_market" => requirement("index_or_etf", &["index","etf"], "O'Neil, How to Make Money Selling Stocks Short pp.61-84 counts distribution days and follow-through days on the major indexes; the card runs on one index or index ETF with volume."),
        "oneils" if id=="oneils_short_50dma" => stock("O'Neil, How to Make Money Selling Stocks Short pp.161-247 shorts former leaders: a stock that rose at least 100 percent to its peak and then broke the 50-day average on volume after rallies above it. The rule is about individual stocks (R4 lane K6 REV-1216l, REVIEWED); it is not run on an index or ETF, where there is no former-leader screen or stock volume."),
        "mbsot" if matches!(id,"mbsot_yield_curve"|"mbsot_simple_prime") => index("Boucher, The Science of Trading workbook, Timing Models pp.2-3 times the S&P with interest rates; runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbsot" if id=="mbsot_nhnl_tbill" => index("Boucher, The Science of Trading workbook, Timing Models p.20 times the stock market with NYSE new highs / lows and the S&P dividend yield; S&P 500 only"),
        "mbsot" if id=="mbsot_renshaw_divcon" => index("Boucher, The Science of Trading workbook, Timing Models p.19 times the S&P 500 with its dividend yield and the T-bill rate; S&P 500 only"),
        "mbsot" if id=="mbsot_trim_yield" => index("Boucher, The Science of Trading workbook, Timing Models p.21 times S&P futures with the NYSE Arms Index and the S&P dividend yield; S&P 500 only"),
        "mpts" if id=="mpts_sp_cp_yield" => index("Pring, Trading Systems Explained (2003) Ch.17 pp.161-170 times the S&P Composite with the 3-month commercial paper yield; index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2))."),
        "mzwws" if matches!(id,"mzwws_installment_debt"|"mzwws_monetary_model"|"mzwws_super_model"|"mzwws_double_barreled") => index("Zweig, Winning on Wall Street Ch.4 pp.64-69 (Tables 7-8) time the Zweig Unweighted Price Index and the S&P 500 with US consumer installment debt; index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2))."),
        "mzwws" if id=="mzwws_fed_indicator" => index("Zweig, Winning on Wall Street Ch.4 Tables 3-5 (pp.58-60) time the Zweig Unweighted Price Index and the S&P 500 with Federal Reserve rate and reserve changes; index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2))."),
        "mzwws" if id=="mzwws_prime_rate" => index("Zweig, Winning on Wall Street Ch.4 Tables 1-2 time the Zweig Unweighted Price Index and the S&P 500 with the US prime rate; index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)). It reads the US prime rate (FRED DPRIME), so the India engine, which holds none, refuses it."),
        "ramtm" if id=="ramtm_stock_model" => index("Anderson, Market Timing Models chapters 4 and 9 forecast the S&P 500 with US monthly series; S&P 500 index only (R4 #364 (2))."),
        "sgfun" if id=="sgfun_prime_dow" => index("Schwager, Fundamental Analysis Ch.33 pp.590-591 / Figure 33.9 times the Dow Jones Industrial Average with the US prime rate; index market-timing rule: runs on actual indices (DJIA where held, else SPX), not ETFs or stocks (R4 #364 (2)). It reads the US prime rate (FRED DPRIME), so the India engine, which holds none, refuses it."),
        "mbhfe" if member(id,&["mbhfe_tbill_roc","mbhfe_tbond_roc","mbhfe_yield_curve"]) => index("Boucher, The Hedge Fund Edge Ch.2 p.64-73 (Spreadsheets 2.1-2.8) time the S&P 500 with US interest-rate gauges. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_cpi_fast_slow" => index("Boucher, The Hedge Fund Edge Ch.2 p.86-88 (Spreadsheets 2.18-2.19) time the S&P 500 with a US consumer-price gauge. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_consumer_sentiment" => index("Boucher, The Hedge Fund Edge Ch.4 p.140-142 (Spreadsheets 4.4-4.5) time the S&P 500 with the University of Michigan Consumer Sentiment Index. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_capacity_util" => index("Boucher, The Hedge Fund Edge Ch.2 p.78 (Spreadsheets 2.10-2.11) time the S&P 500 with US capacity utilization. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_ind_production" => index("Boucher, The Hedge Fund Edge Ch.2 p.80-81 (Spreadsheets 2.12-2.13) time the S&P 500 with US industrial production. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_unemployment" => index("Boucher, The Hedge Fund Edge Ch.2 p.82-83 (Spreadsheets 2.14-2.15) time the S&P 500 with the US unemployment rate. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_crb_roc" => index("Boucher, The Hedge Fund Edge Ch.2 p.86-91 (Spreadsheets 2.20-2.22) time the S&P 500 with the CRB commodity index. Index market-timing rule: runs on the S&P index (SPX) only (R4 #364 (2)); ETFs and single stocks are not tested by the book."),
        "mbhfe" if id=="mbhfe_sp_40wk_rates" => index("Boucher, The Hedge Fund Edge Ch.2 p.102 / Spreadsheet 2.25 times the S&P 500 with the US T-bill and T-bond yields; it runs on actual indices only (R4 #364 (2)). It reads US Treasury yields, so the India engine, which holds none, refuses it."),
        "nfgu" if id=="nfgu_pal_model" => index("Freeburg TAG XVIII p.6 / Figs 60-63: the PAL timing model is a market-timing model of the S&P 500 (and the NASDAQ Composite on the same model); it runs on actual indices only (R4 #364 (2)). It reads US Treasury yields, so the India engine, which holds none, refuses it."),
        "mmft" if id=="mmft_three_oscillators" => index("Market & Mutual Fund Timing Week 2 times the S&P 500 (SPY / S&P futures); other index runs are a declared application. The put-call premium ratio is not held."),
        "mmft" if id=="mmft_nasdaq79" => index("Market & Mutual Fund Timing Week 3 Model 1 uses the Nasdaq Composite index. Other observed index applications are separate market experiments; the absent source index and its 1963-1997 result are not reproduced."),
        // radge_ma220: admitted on indices, ETFs and stocks as a declared application (lane K74, R4 #277 (2); radge::ADMISSION_MA220)
        "radge" if member(id,&["radge_oc_long_stop","radge_oc_short_stop"]) => review(),
        "kftsm" if id=="kftsm_keyrev_day" => future("Kaufman, The New Commodity Trading Systems and Methods (1987) p.295-297, Tables 13-14 and 13-15: a commodity futures study; no share or cash-index result"),
        "lwdg2" if member(id,&["lwdg2_updown_daytrade","lwdg2_0105","lwdg2_vol_up_up","lwdg2_vol_dn_up","lwdg2_vol_up_dn","lwdg2_vol_dn_dn","lwdg2_weekly_entry","lwdg2_vco_test2"]) => future("Definitive Guide to Futures Trading Volume II Chapters 3/8, printed pp.34-39 and pp.124-152, trades S&P/Value Line futures. Cash OHLC does not supply the actual futures basis, fixed stops/ticks, contracts or roll history."),
        "hmrw" if id=="hmrw_sp500_rotation" => portfolio("How Markets Really Work Chapter 13 pp.159-162 requires all historical S&P500 members including removed/delisted names, a separate index regime, candidate ranking and up to ten simultaneous slots. A current snapshot and one-symbol runner cannot reproduce this portfolio."),
        "alpha" if member(id,&["alpha_weekly_mr","alpha_etf_avalanches","alpha_formula_portfolio"]) => portfolio("The Alpha Formula Chapters 5-9 require specific stock/ETF universes, cross-sectional selection and simultaneous portfolio allocations. Current Indian cash snapshots do not establish these source universes or portfolio accounting."),
        "alpha" if member(id,&["alpha_spy_rsi4_mr","alpha_dyn_treasuries_sleeve","alpha_etf_avalanches_single"]) => {
            // A Treasury sleeve is not interchangeable with an equity ETF. No
            // required Treasury instrument is currently on the admitted whitelist.
            if id=="alpha_dyn_treasuries_sleeve" {requirement("treasury_etf", &[], "The Alpha Formula Chapter 7 requires actual IEI/IEF/TLH/TLT Treasury ETF prices. Equity ETFs or Indian stock prices cannot replace a Treasury sleeve.")}
            else {etf("The Alpha Formula Chapters 4/8 uses actual ETF prices and dividend-adjusted source returns. The selected real ETF is a separate price-series test; no portfolio or dividend-source reproduction is implied.")}
        },
        "ch_bta" if member(id,&["ch_65sma3cc","ch_cbpb_time"]) => {
            let mut p=requirement("declared_ohlc_adaptation", &["index","etf","individual_stock"], "Supplied partial Chande 1997 text, printed pp.75-80 and pp.101-111. These two rules are explicitly named OHLC return-based adaptations on actual selected prices; they do not reproduce the original futures contracts, dollar stops, 23-market portfolio or intraday drawdown.");p.market_adaptation=true;p
        },
        _ => review(),
    }
}

/// `native_stock` is a provenance assertion by the caller AFTER a successful
/// constituent catalogue lookup/load, never a client-supplied flag.
pub fn selected_type(ticker:&str,native_stock:bool)->&'static str {
    if native_stock {return "individual_stock";}
    match ticker {
        "NIFTY 50"|"NIFTY BANK"|"NIFTYBANK"|"NIFTY IT"|"NIFTYIT"|"NIFTY MIDCAP 100"|"NIFTYMIDCAP100"|"NIFTYMIDCAPSELECT"|"NIFTY MIDCAP SELECT"|"SPX"|"NDX"|"DJI" => "index",
        t if US_ETFS.contains(&t) => "etf",
        t if crate::futures::is_futures(t) => "futures", // lane F1 (R4 #293): Norgate continuous futures
        _ => "unknown",
    }
}
/// Ruggiero's stock intermarket models are one stock each: any other symbol would be an empty run.
fn one_stock_issue(def:&StrategyDef,ticker:&str)->Option<Issue> {
    let (file,note)=match def.id {
        crate::books::rgcts::KODAK=>("EKDKQ","This card runs on Eastman Kodak only: choose EKDKQ."),
        crate::books::rgcts::USLIFE=>("USH-199706","This card runs on U.S. Life Corporation only: choose USH-199706."),
        "kftsm_season_windows" if !crate::futures::is_futures(ticker)=>("UAL","The page's windows are for heating oil, soybeans and United Airlines: choose UAL."),
        "kftsm_season_windows" if !ticker.contains("&HO") && !ticker.contains("&ZS")=>return Some(Issue{status:"needs_data",note:"The page's windows are for heating oil, soybeans and United Airlines only.".into()}),
        _=>return None,
    };
    (!ticker.rsplit(':').next().unwrap_or(ticker).starts_with(file)).then(||Issue{status:"needs_data",note:note.into()})
}
/// R4 #814 (4): a signal from a New York close cannot fill at the same day's close of a market that closed earlier.
pub(crate) fn us_signal_only(def:&StrategyDef,ticker:&str,us:bool)->Option<Issue> {
    // lane K6, R4 #1026: the book's $1500 stop is a US-dollar amount
    if def.id=="putg_bollinger_a" && !us {return Some(Issue{status:"needs_data",note:format!("The book's $1500 stop is a US-dollar amount on the S&P future, so this card runs on US markets only; {ticker} is not offered.")});}
    // R4 #1082: the same for cmtl2's two US breadth cards
    let signal=match def.id {"kbttm_pilot"|"kbttm_pilot24"|"kbttm_stoch_avg"=>"a US index","apwms_ma10_nyse"|"apwms_osc10_28"=>"the NYSE Composite","apwms_nvi1200"=>"NYSE advances, declines and volume","cmtl2_breadth_thrust"=>"NYSE advances and declines","cmtl2_above50"=>"the share of S&P 500 stocks above their 50-day average","masmt_above200"=>"the share of S&P 500 stocks above their 200-day average","masmt_above10w"=>"the share of S&P 500 stocks above their 50-day average",_=>return None};
    (!us).then(||Issue{status:"needs_data",note:format!("US markets only: the signal is {signal}, known at the New York close, after the Indian market has closed on that date, so a same-day fill on {ticker} would use a price from the future.")})
}
const ATR_PULLBACK_HELD:&str="Not published here: the first target is also reached on the entry day in more than 5 % of trades (US and NIFTY 50 stocks included), and daily prices do not show which came first.";
pub fn check(def:&StrategyDef,ticker:&str,native_stock:bool)->Option<Issue> {
    if let Some(issue)=us_signal_only(def,ticker,!native_stock && crate::preloaded_market(ticker)!=Some(Market::India) && !ticker.starts_with("NIFTY")){return Some(issue);}
    if crate::books::apwms::HALF_HOUR.contains(&def.id) && ticker!="NIFTY 50" {return Some(Issue{status:"needs_data",note:format!("This half-hour rule is ported to NIFTY 50 minute data (the US minutes of the book are not held) and runs on NIFTY 50 only; {ticker} is not offered.")});}
    if def.id=="kbttm_stoch_avg" && ticker.rsplit(':').next()!=Some("CVX") {return Some(Issue{status:"needs_data",note:format!("This card trades Chevron with the basket printed on PDF p.129: choose CVX; {ticker} is not offered.")});}
    if def.id=="kftsm_cot_jiler" && ticker!="SPY" {return Some(Issue{status:"needs_data",note:format!("This card reads the S&P 500 futures positions report and runs on SPY only; {ticker} is not offered.")});}
    if def.id=="jpcppt_cot" && ticker!="SPY" {return Some(Issue{status:"needs_data",note:format!("Person reads the futures positions report; this card runs on SPY with the S&P 500 futures positions; {ticker} is not offered.")});}
    if def.id=="bscot_cot_ma" && ticker!="SPY" {return Some(Issue{status:"needs_data",note:format!("Briese tests the large-speculator COT crossover on S&P 500 futures; this card runs on SPY only (R4 #799); {ticker} is not offered.")});}
    if def.id=="dpfgp_bp_filter" && (crate::preloaded_market(ticker)==Some(Market::India) || ticker.starts_with("NIFTY")){return Some(Issue{status:"needs_data",note:"This card reads the S&P 500 Bullish Percent, so it runs on US stocks only.".into()});}
    if let Some(issue)=one_stock_issue(def,ticker){return Some(issue);}
    // lane K1 row sweep: cmtl1 rules whose signal belongs to one market
    {
        use crate::books::cmtl1 as c1;
        let only:&[&str]=if def.id==c1::DJTA_BAND || def.id==c1::THRUST || def.id==c1::ROC {&["SPX","SPY"]} else if def.id==c1::DOW200 {&["DJI","DIA"]} else if def.id==c1::SLOPE {&[crate::futures::COMP_TICKER]} else {&[]};
        if !only.is_empty() && (native_stock || !only.contains(&ticker)) {return Some(Issue{status:"needs_data",note:format!("This CMT Level I rule reads a US market series and is printed for one market ({}); {ticker} is not offered.",only[0])});}
    }
    // R4 #240, #1374, #1375: same-bar order unknown above 5 % on these US series; Indian markets are refused as a whole (check_native has the stocks)
    if def.id=="fpjis_ma3" && (matches!(ticker,"QQQ"|"SMH"|"SPX"|"NDX"|"DJI"|"LQD"|"AGG"|"XLU"|"DIA") || ticker.starts_with("NIFTY") || crate::preloaded_market(ticker)==Some(Market::India)) {return Some(Issue{status:"not_testable",note:"Not published here: the entry and the exit level are both reached on the entry day in more than 5 % of trades (Indian markets: measured on the NIFTY 50 stocks), and daily prices do not show which came first.".into()});}
    // R4 #240: the first target is reached on the entry day, order unknown, in over 5 % of trades (US stocks 7.0 %, NIFTY 50 stocks 9.1 %, these ten US series 5.7 to 7.4 %)
    if def.id=="elcim_atr_pullback" && (native_stock || matches!(ticker,"QQQ"|"SPX"|"NDX"|"DJI"|"VNQ"|"LQD"|"EWW"|"XLK"|"XLP"|"XLU") || ticker.starts_with("NIFTY") || crate::preloaded_market(ticker)==Some(Market::India)) {return Some(Issue{status:"not_testable",note:ATR_PULLBACK_HELD.into()});}
    if matches!(def.id,"pnf_highlow"|"pnf_ad10"|"pnf_pct10"|"pnf_bullish_pct") && (native_stock || !matches!(ticker,"SPY"|"QQQ"|"DIA"|"IWM"|"MDY")) {return Some(Issue{status:"needs_data",note:format!("This breadth rule reads US market breadth and is admitted on US index ETFs only (SPY, QQQ, DIA, IWM, MDY); {ticker} is not offered.")});}
    if def.book=="apta" && def.id=="apta_nhnl_nse" && (!matches!(ticker,"NIFTY 50"|"NIFTYBANK"|"NIFTY BANK"|"NIFTYMIDCAP100"|"NIFTY MIDCAP 100") || native_stock) {return Some(Issue{status:"needs_data",note:"This declared NSE adaptation of the Appel new-high/new-low rule runs on the actual NIFTY 50, NIFTYBANK or NIFTYMIDCAP100 index contexts with the NSE's own 52-week counts; no other instrument is admitted.".into()});}
    // lane K1, R4 #1022: US data against the S&P 500; the earnings yield needs the index level itself
    if crate::books::cmtl2::CARDS.contains(&def.id) && (native_stock || !(ticker=="SPX" || (ticker=="SPY" && def.id!="cmtl2_earnings_yield_rates"))) {return Some(Issue{status:"needs_data",note:format!("This CMT Level II indicator reads US market data against the S&P 500 (the earnings-yield rule needs the index itself); {ticker} is not offered.")});}
    if def.id==crate::books::elsss::NH_ID && (native_stock || !matches!(ticker,"SPX"|"SPY")) {return Some(Issue{status:"needs_data",note:format!("This rule reads US new highs and new lows against the S&P 500; {ticker} is not offered.")});}
    if def.book=="apta" && def.id=="apta_nhnl" && (ticker!="SPX" || native_stock) {return Some(Issue{status:"needs_data",note:"This local Appel application requires the actual SPX index context and NYSE new-high/new-low counts; no other instrument is admitted.".into()});}
    // R4 #893 (7): these two had no futures route, and the cash admission gives them none
    if crate::futures::is_dual(def.id) && crate::futures::is_futures(ticker) && !matches!(def.id,"tywew_ema15_30"|"winston_ma15m") {return None;} // R4 #367 (2): futures contract admitted; readiness (futures::home) keeps it to the book's own market
    let p=policy(def);let selected=selected_type(ticker,native_stock);
    if let Some(issue)=tradable_check_issue(def,ticker,native_stock){return Some(issue);} // decisions #177/#179
    if def.id=="ndbrm_nasdaq_ad" && ticker!=crate::futures::COMP_TICKER {return Some(Issue{status:"needs_data",note:"Ned Davis chart 2-30 (p.47) times the NASDAQ Composite with NASDAQ breadth: runs on the Nasdaq Composite (Norgate $COMP) only.".into()});}
    if ticker==crate::futures::COMP_TICKER {return (!crate::futures::COMP_CARDS.contains(&def.id)).then(||Issue{status:"needs_data",note:format!("{ticker} is loaded for Appel's close-only Nasdaq Composite systems only (Technical Analysis p.59-61, lane U4): Norgate's $COMP open/high/low equal the close in its early years, and no other card is reviewed on it. No results are published.")});} // lane U4 (Q30)
    if ticker==crate::futures::SPX_TICKER {return (!crate::futures::SPX_CARDS.contains(&def.id)).then(||Issue{status:"needs_data",note:format!("{ticker} is loaded for Masonson's close-fill S&P 500 1950-1995 seasonal and presidential-cycle systems (All About Market Timing, R4 #394) and Hirsch's Labor Day week table only: Norgate's $SPX is the price index and its open/high/low equal the close in the early years, and no other card is reviewed on it. No results are published.")});} // lane I2
    if ticker==crate::futures::DOW_TICKER {return (!crate::futures::dow_card(def.id)).then(||Issue{status:"needs_data",note:format!("{ticker} is loaded for the close-to-close cards reviewed on it only (the Kirkpatrick seasonal kpss cards, lane K2, R4 #394, the Brock-Lakonishok-LeBaron bllstr cards, Q426d, Hirsch's Labor Day week table, and the Clasing card, lane K1): Norgate $DJI open/high/low equal the close in its early years, and no other card is reviewed on it. No results are published.")});} // lane K2
    if ticker==crate::futures::CRB_TICKER {return (def.id!="mpts_crb_gold").then(||Issue{status:"needs_data",note:format!("{ticker} is loaded for Pring's CRB versus gold system only (Trading Systems Explained Ch.18, R4 #643). No results are published.")});}
    if ticker==crate::futures::NTHEX_TICKER {return (!crate::futures::NTHEX_CARDS.contains(&def.id)).then(||Issue{status:"needs_data",note:format!("{ticker} is a high-yield mutual fund loaded for the two Appel fund-timing rules only. No results are published.")});}
    if ticker==crate::futures::NYA_TICKER {return (!crate::futures::NYA_CARDS.contains(&def.id)).then(||Issue{status:"needs_data",note:format!("{ticker} is loaded for the close-only NYSE Composite systems only (Holt, R4 #319; Appel & Hitschler, lane PF): Norgate's $NYA has real closes and volume, but its open/high/low equal the close before 1988-12-07, and no other card is reviewed on it. No results are published.")});} // lane PE
    if let Some(issue)=intraday_p1_symbol_issue(def,ticker,native_stock){return Some(issue);} // intraday phase 1
    if let Some(issue)=options_p2_symbol_issue(def,ticker,native_stock){return Some(issue);} // options phase 2
    if let Some(issue)=connors_final_symbol_issue(def,ticker,native_stock,native_stock.then_some(false)){return Some(issue);} // connors-final block
    if let Some(issue)=lanec_symbol_issue(def,ticker,native_stock,native_stock.then_some(false)){return Some(issue);} // Lane C singles block
    if let Some(issue)=lanec2_symbol_issue(def,ticker,native_stock,native_stock.then_some(false)){return Some(issue);} // Lane C2 singles block
    if vix_india(def) {return vix_india_held(def,ticker,ticker.starts_with("NIFTY")).or_else(||check_selected(p,def.id,ticker,selected));} // VIX India block
    if open_all(def) {return open_all_symbol_issue(def,ticker,native_stock.then_some(false)).or_else(||check_selected(p,def.id,ticker,selected));} // open-all block
    if let Some(issue)=dema_index_symbol_issue(def,ticker,selected){return Some(issue);}
    if let Some(issue)=nse_breadth_held(def,ticker){return Some(issue);}
    if let Some(issue)=chntt_symbol_issue(def,ticker,native_stock){return Some(issue);} // R4 #306
    if let Some(issue)=vixr_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=spmt_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ptjmt_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ss_symbol_issue(def,ticker,native_stock){return Some(issue);}
    if let Some(issue)=ws5_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ststw_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ats_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);}
    if let Some(issue)=hfm_otvt_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);}
    if let Some(issue)=bernstein_g1_symbol_issue(def,ticker,native_stock){return Some(issue);}
    if let Some(issue)=bernstein_g2_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);}
    if let Some(issue)=jenkbr_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);}
    if let Some(issue)=jb_g3_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=lwilliams_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Larry Williams block
    if let Some(issue)=kaeppel_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Kaeppel block
    if let Some(issue)=fosback_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Fosback (K5)
    if let Some(issue)=itatw_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // INVESTools (K7)
    if let Some(issue)=phbttk_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // BTTK option expiry (K30)
    if let Some(issue)=gtlypt_symbol_issue(def,ticker,native_stock,native_stock.then_some(false)){return Some(issue);} // Gately (K1)
    if let Some(issue)=downs_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Walter T. Downs block
    if let Some(issue)=schaap_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Schaap block
    if let Some(issue)=landry_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Landry block
    if let Some(issue)=dgagne_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Dave Gagné block
    if let Some(issue)=hirsch_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // Hirsch block
    if let Some(issue)=stkch_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // lane R2A stkch_preholiday
    if let Some(issue)=k2_symbol_issue(def,ticker,native_stock.then_some(false)){return Some(issue);} // overnight K2 block
    if native_stock {
        if let Some(reason)=p.native_currency_constraint {
            return Some(Issue {status:"needs_data",note:format!("Source currency/tick data missing. {reason} USD amounts cannot silently become INR amounts. A source-supported Indian specification or dated FX treatment and verified local tick rules are required before admission; editing the numeric parameter alone does not establish those inputs. Selected actual stock: {ticker}. No results are published.")});
        }
    }
    check_selected(p,def.id,ticker,selected)
}
/// Native type/currency comes from the fixed server catalogue, never from a
/// request flag or a ticker spelling. USD compatibility does not certify the
/// source's historical adjusted-price basis or its original execution ticks.
pub fn check_native(def:&StrategyDef,ticker:&str,evidence:&NativeEvidence)->Option<Issue> {
    if let Some(issue)=us_signal_only(def,ticker,evidence.market()==Market::UnitedStates){return Some(issue);}
    if def.id=="dpfgp_bp_filter" && evidence.market()!=Market::UnitedStates{return Some(Issue{status:"needs_data",note:"This card reads the S&P 500 Bullish Percent, so it runs on US stocks only.".into()});}
    if let Some(issue)=one_stock_issue(def,ticker){return Some(issue);}
    if def.id=="elcim_atr_pullback" {return Some(Issue{status:"not_testable",note:ATR_PULLBACK_HELD.into()});}
    // R4 #240, lead review of 246c749a3: the next reversal level is also reached within the entry day too often on India stocks (US stocks 0.1 %)
    if def.id=="gnwss_ten_point" && evidence.market()==Market::India {return Some(Issue{status:"not_testable",note:"Not published for Indian stocks: the next 10-point reversal level is also reached within the entry day in 6.3 to 7.5 % of trades (limit 5 %), and daily prices do not show which came first.".into()});}
    if def.id=="sdtcp_wr7od" && evidence.market()==Market::India {return Some(Issue{status:"not_testable",note:"Not published for Indian stocks: the target and the stop are both inside one day in 5.4 % of trades (limit 5 %), and daily prices do not show which came first.".into()});}
    if def.id=="sdtcp_crab" && evidence.market()==Market::India {return Some(Issue{status:"not_testable",note:"Not published for Indian stocks: a target and the stop are both inside one day in 12.5 % of trades (3 of 24; limit 5 %), and daily prices do not show which came first.".into()});}
    if def.id=="sdtcp_fib_bands" && evidence.market()==Market::India {return Some(Issue{status:"not_testable",note:"Not published for Indian stocks: the target and the stop are both inside one day in 5.3 % of trades (limit 5 %), and daily prices do not show which came first.".into()});}
    // R4 #240 / #1374: K3's count on the NIFTY 50 stocks, 856 of 6303 entry days (US stocks 4.58 %)
    if def.id=="fpjis_ma3" && evidence.market()==Market::India {return Some(Issue{status:"not_testable",note:"Not published for Indian markets: on NIFTY 50 stocks the entry and the exit level are both reached on the entry day in 13.6 % of trades (limit 5 %), and daily prices do not show which came first.".into()});}
    let p=policy(def);
    if let Some(issue)=intraday_p1_symbol_issue(def,ticker,true){return Some(issue);} // intraday phase 1
    if let Some(issue)=options_p2_symbol_issue(def,ticker,true){return Some(issue);} // options phase 2
    if let Some(issue)=connors_final_symbol_issue(def,ticker,true,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // connors-final block
    if let Some(issue)=lanec_symbol_issue(def,ticker,true,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Lane C singles block
    if let Some(issue)=lanec2_symbol_issue(def,ticker,true,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Lane C2 singles block
    if vix_india(def) {return vix_india_held(def,ticker,evidence.market()==Market::India).or_else(||check_selected(p,def.id,ticker,evidence.asset_type()));} // VIX India block
    if open_all(def) {return open_all_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)).or_else(||check_selected(p,def.id,ticker,evidence.asset_type()));} // open-all block
    if let Some(issue)=dema_index_symbol_issue(def,ticker,evidence.asset_type()){return Some(issue);}
    if let Some(issue)=nse_breadth_held(def,ticker){return Some(issue);}
    if let Some(issue)=chntt_symbol_issue(def,ticker,evidence.asset_type()=="individual_stock"){return Some(issue);} // R4 #306
    if let Some(issue)=vixr_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=spmt_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ptjmt_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ss_symbol_issue(def,ticker,evidence.asset_type()=="individual_stock"){return Some(issue);}
    if let Some(issue)=ws5_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ststw_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=ats_symbol_issue(def,ticker,Some(evidence.market()==crate::baskets::Market::UnitedStates)){return Some(issue);}
    if let Some(issue)=hfm_otvt_symbol_issue(def,ticker,Some(evidence.market()==crate::baskets::Market::UnitedStates)){return Some(issue);}
    if let Some(issue)=bernstein_g1_symbol_issue(def,ticker,evidence.asset_type()=="individual_stock"){return Some(issue);}
    if let Some(issue)=bernstein_g2_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);}
    if let Some(issue)=jenkbr_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);}
    if let Some(issue)=jb_g3_symbol_issue(def,ticker){return Some(issue);}
    if let Some(issue)=lwilliams_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Larry Williams block
    if let Some(issue)=kaeppel_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Kaeppel block
    if let Some(issue)=fosback_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Fosback (K5)
    if let Some(issue)=itatw_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // INVESTools (K7)
    if let Some(issue)=phbttk_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // BTTK option expiry (K30)
    if let Some(issue)=gtlypt_symbol_issue(def,ticker,evidence.asset_type()=="individual_stock",Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Gately (K1)
    if let Some(issue)=downs_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Walter T. Downs block
    if let Some(issue)=schaap_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Schaap block
    if let Some(issue)=landry_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Landry block
    if let Some(issue)=dgagne_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Dave Gagné block
    if let Some(issue)=hirsch_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // Hirsch block
    if let Some(issue)=stkch_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // lane R2A stkch_preholiday
    if let Some(issue)=k2_symbol_issue(def,ticker,Some(evidence.market()==Market::UnitedStates)){return Some(issue);} // overnight K2 block
    if let Some(issue)=check_selected(p,def.id,ticker,evidence.asset_type()){return Some(issue);}
    if matches!((def.book,def.id),("r3r4","r3r4_lowprice"|"r3r4_lowprice_scale")) && evidence.market()!=Market::UnitedStates {
        return Some(Issue{status:"not_testable",note:format!("{R3R4_LOWPRICE_HELD} Selected actual stock: {ticker}.")});
    }
    if let Some(reason)=p.native_currency_constraint.filter(|_|!usd_price_rule_on_us_stock(def,evidence.market()) && !inr_price_filter_omitted(def,evidence.market())) {
        return Some(Issue{status:"needs_data",note:format!("Source currency/price-unit/tick review is pending. {reason} Selected actual stock: {ticker}; trusted source market {} and currency {}. Matching USD currency alone cannot establish the author's historical adjusted-price basis, absolute price thresholds or execution ticks; no reviewed source-unit proof is staged. No results are published.",evidence.market().code(),evidence.currency())});
    }
    None
}
/// Check actual context identities before coverage checks on derived arrays.
/// These inputs are server-owned loaded-series identities, not query values.
/// Even a matching identity still needs actual finite close/volume and date
/// coverage checked by the caller; this function supplies no synthetic data.
pub fn check_native_market_inputs(def:&StrategyDef,evidence:&NativeEvidence,benchmark_ticker:Option<&str>,volatility_ticker:Option<&str>)->Option<Issue> {
    if evidence.market()!=Market::UnitedStates{return None;}
    if crate::connors::params(def.id).iter().any(|p|p.key=="lf")&&benchmark_ticker!=Some("SPX") {
        return Some(Issue{status:"needs_data",note:"The US stock Liquidity Filter requires actual source S&P500 (SPX) benchmark close and volume with covered dates. Nifty close/volume, a basket-specific index, individual-stock volume and unknown auxiliary fields cannot replace that denominator. No results are published.".into()});
    }
    let requires_vix=def.needs_vix||def.needs_series.iter().any(|s|s.starts_with("VIX.")||s.starts_with("VIX_OHLC."));
    if requires_vix&&volatility_ticker!=Some("CBOE VIX") {
        return Some(Issue{status:"needs_data",note:"This US-market method requires actual CBOE VIX data and covered dates. India VIX or a generic series named VIX cannot establish the required US volatility-index context. No results are published.".into()});
    }
    None
}
/// Plain-language reason for Connors rules that stay unadmitted on every instrument (admission records, 21 Oct 2026).
pub fn held_reason(id:&str)->Option<&'static str> {
    if intraday_p1_id(id) {return None;} // intraday phase 1: admitted on 1-minute bars
    if crate::options::is_option_rule(id) {return None;} // options phase 2: admitted on real option prices
    // intraday phase 1: minute data now exists for these, so the hold says what still blocks them
    match id {
        "spmt_dt_gapdown"|"spmt_dt_unch"|"spmt_dt_gapup"=>return Some("Held: needs NYSE TICK data. Real 15-minute bars are now built from 1-minute data (SPY 2000-2025, SPX 2008-2026, NIFTY 50 2008-2026), but these day trades are taken only on days the course's 30-signal Market Timing count gives a buy bias, and one of the 30 signals is the NYSE TICK, which the vault does not have; counting only the other signals changes the strategy."),
        "fxloop_loophole"=>return Some("Held: the result depends on the order of events inside a daily bar (decisions #175/#240): with the 60-pip target and 40-pip stop, 17.1 percent of the 3,118 trades (Canadian dollar futures run as the exactly inverted USD/CAD quote, 1979-2020) change when the bar path is taken the other way round; no Canadian-dollar futures minute data exists. The rule also leaves six choices unstated (the meaning of last Friday's close, the Friday exit session, the gap-open fill, the bar path, one position at a time, the levels staying at the order price), more than the limit of 4 (decision #400)."),
        "fxgap_weekly"=>return Some("Held: the result depends on the order of events inside a daily bar (decisions #175/#240). On the Indian and US indices the 150-pip stop and the retrace to the previous week's close fall in the same daily bar in up to 5.9 percent of gap trades, and the retrace and a fall back to the entry (the breakeven stop the guide makes live as soon as the previous close is hit, p.23 and p.32) in 51-60 percent; resolving it needs the 1-minute path (NIFTY 50 and SPX from 2008): built as the separate card fxgap_m (24 Nov 2026, lane K1), which publishes; this daily card stays withheld. The rule is coded and its daily-bar reference matches (0 mismatches over 13,720 trades) but no results are published."),
        "cwin_vix_gap_window"=>return Some("Held: needs data, not rules (decision #244; the rule is coded from the Connors Windows course, VIX Gap Window): waiting for the rebuilt India VIX daily file. India VIX and NIFTY 50 1-minute bars are now cleaned (2015-2026), but the rule compares today's VIX minutes with yesterday's VIX high and low, which must come from the same rebuilt daily India VIX that a separate review is producing. There is no intraday CBOE VIX, so US runs stay held."),
        _=>{}
    }
    Some(match id {
        // ---- Larry Williams block (23 Oct 2026): held Live rules
        "lwnl_july4_sell"|"lwnl_keyrev_sell"=>"Held: no stop in the newsletter. The only exit is the first profitable opening, so a short that never gets one stays open: on every index, ETF and stock tested the short ran for years and lost more than the whole account, which no account can carry.",
        "lwlts_mon_vb"=>"Held: needs intraday data. The trade enters on a stop above Monday's open and is stopped out or closed the same day; daily bars cannot show whether the stop or the entry came first, and the accuracy check found most of the gain comes from such same-day trades.",
        "lwdg2_0105"=>"Held: needs intraday data. The day trade enters on whichever of two stops (the close plus or minus 1.05%) is hit first and exits on the close; when a day reaches both, daily bars cannot show which came first, and the accuracy check found its whole gain comes from such same-day trades.",
        // ---- end Larry Williams block
        // ---- Active Trader 2000-2002 block (26 Oct 2026): held Live rules
        // atm00_fourplay: on the multi-unit account since lane K44 (books::units)
        // ---- end Active Trader 2000-2002 block
        // ---- Futures Magazine block (26 Oct 2026): held Live rules
        // ftm_rg_oops: admitted by lane K54 (decision #233: 2 ticks of the instrument)
        // ---- end Futures Magazine block
        // ---- Active Trader block (26 Oct 2026): held Live rules
        // ---- end Active Trader block
        // ---- Crabel block (26 Oct 2026): held Live rules
        // ---- end Crabel block
        // ---- STAD block (26 Oct 2026): held Live rules
        // ---- end STAD block
        // ---- Lane A singles block (26 Oct 2026, lane B): held Live rules
        "elcim_fi2"=>"Held: the Force Index section of Come Into My Trading Room (p.109-114) gives no entry order and no protective stop, and the book says a stop must be placed with every trade (p.169). The same signal with a stop is admitted as the Triple Screen version (elcim_ts_fi) and as Trading for a Living's Force Index rule (eltfl_fi2).",
        // "nftm_accutrack": admitted by lane K51 (EP4 second series, decision #223)
        // lane K74 (R4 #277 (3)): the Fig. 44 header reads "S&P 500 Futures (2 Lots; $250/pt; $150 S&C) Performance: 1982 to 2000", so the
        // test's $500 stops are exactly 2.0 points for the whole run (#240 (2) no longer holds); nfhp_quadram_tf: admitted on SPX only (nfhp::ADMISSION_SPX)
        // "nfhp_quadram_ct": runs on the Norgate S&P 500 futures contract (lane PF, R4 #293 (4); futures::CARDS_PF), where #179 does not apply
        "nfhp_quadram_ct_nse"|"nfhp_quadram_tf_nse"=>"Held: no exact conversion on NIFTY. The book's $500 initial and trailing stops are exactly 2.0 points of the S&P 500 futures it tested ($250 a point, Building High-Performance Trading Systems Fig. 44 p.21), so they mean what the book meant only on the S&P 500 index (decision #196(2)); on NIFTY 50 / NIFTYBANK 2 points is a different, much tighter stop, and the book gives no NIFTY amount.",
        // jhs35_spike35: admitted by lane K54 (SPX only, decision #229 (6))
        "pstc_20_40_75"=>"Held: needs option prices. The course trades this signal by buying long-dated call options (LEAPS) on S&P 100 / Nasdaq 100 stocks (Professional Swing Trading College, Week 8 notes); the vault holds no history of those option prices, and a stock or index price cannot stand in for them. The course's table also reports the move in the underlying stock, and our independent check of the signal on the underlying matched with 0 differences, but the course's trade is the LEAPS, so the stock leg is not the course's result and is not published (decision #277 (6), lane K74).",
        // ---- end Lane A singles held
        // ---- Lane A newsletters block (26 Oct 2026, lane B): held Live rules
        // "wmny_nhnl_ratio"|"wmny_nhnl_cci": admitted by lane F3 (R4 #294 (2)): Norgate Nasdaq new highs/lows (#NASHI/#NASLO, 2005-10-27..2020-09-04)
        // "wmny_pct_nh": admitted by lane PB batch 2 (NYSE new highs/lows from Norgate; gate list US indices/ETFs)
        // ---- end Lane A newsletters held
        // ---- Lane A vendor1 block (26 Oct 2026, lane B): held Live rules
        "gunsl_gunslinger"=>"Held: the entry stops are tomorrow's open plus or minus 0.81 x (range plus or minus 'thrustTax' 0.6), and thrustTax is a fixed price amount in the vendor code (Gunslinger Code.txt) with no market named. On indices, ETFs and stocks a fixed 0.6 means something different on each instrument, so the vault's accuracy gate blocks it everywhere; publishing needs your decision on how to scale it.",
        // ---- end Lane A vendor1 held
        // ---- Lane A vendor2 block (26 Oct 2026, lane B): held Live rules
        "bfm2c_es"=>"Held: the code itself is reproduced exactly (0 differences on every US and India window), but run on SPY for the guide's own test period 1/1/98-6/25/02 it does not reproduce the User's Guide result for the E-mini S&P (MiniMaxIIv2UG.pdf, Fig. 1, printed p.13): 246 trades, 38.2% winners, net -$6,524 after $75 per trade, profit factor 0.93, against the printed 242 trades, 47.93% winners, net +$42,450, profit factor 1.58. Same situation as the Nasdaq version, which is already Not testable.",
        // ---- end Lane A vendor2 held
        // ---- Lane A elmtrader block (26 Oct 2026, lane B): held Live rules
        // ---- end Lane A elmtrader held
        // ---- Guppy MetaStock Formula Index block (26 Oct 2026, lane B): held Live rules
        // ---- end Guppy MetaStock Formula Index held
        // ---- Jason Perl block (26 Oct 2026, lane B): held Live rules
        // tdperl_setup_long / _short: admitted by tdperl::ADMISSION (lane R2B, R4 #297: rule 3 read as not applied)
        // tdperl_rebo: runs on 1-minute bars (K25, 3 Nov 2026), admitted by the intraday block
        // ---- end Jason Perl held
        // ---- STAD leftovers block (26 Oct 2026, lane B): held Live rules
        // "stad1_volex": admitted SPX only by lane K58 (decision #202, books::stad::ADMISSION_SPX)
        // "stad13_volex": admitted SPX only by lane K58 (decision #202, books::stad2::ADMISSION_SPX)
        // "stad13_tripleplay": admitted by lane K60 (decision #244 (1): the literal Value1 = 0 reading is the default)
        // "stad6_asi": admitted by lane K62 (decision #243: its same-day order resolved on 1-minute bars, EP6; 0% ambiguous)
        // ---- end STAD leftovers held
        // ---- Chande block (26 Oct 2026, lane B): held Live rules
        "ch_bta2_adx_burst"=>"Held: fixed dollar stop on futures. Chande tests this system on a group of futures markets with a $5,000 initial stop per contract (Beyond Technical Analysis, Ch 4); a dollar stop per contract has no equivalent on an index, ETF or stock, and leaving the stop out would not be his test.",
        "ch_bta2_adx30"|"ch_bta2_adx_rising"|"ch_bta2_cbo_trail5"|"ch_bta2_cbo_volexit"|"ch_bta2_cbo_inside"|"ch_bta2_cbo_ref"|"ch_bta2_cbo_20tick"|"ch_bta2_pullback"=>"Held: fixed dollar stop on futures. Chande tests this system on a group of futures markets (currencies, metals, grains, bonds, oil) with a $1,500 initial stop per contract (Beyond Technical Analysis, Ch 5); a dollar stop per contract has no equivalent on an index, ETF or stock, and leaving the stop out would not be his test.",
        // "ch_bta2_bottom_fish_generic": admitted SPX only by lane K58 (decision #202, books::chbta2::ADMISSION_SPX)
        "ch_bta2_65sma_two_exits"=>"Held: data not held. Chande shows this system on Deutsche mark futures only (Beyond Technical Analysis p.187), with a $5,000 stop per contract; no Deutsche mark series is held and no other market is put in its place.",
        "ch_bta2_cbo_dmi50"=>"Held: data not held. Chande shows this system on Deutsche mark futures only (Beyond Technical Analysis p.201), with a $1,500 stop per contract; no Deutsche mark series is held and no other market is put in its place.",
        "ch_bta2_vol2x"=>"Held: fixed dollar stop on futures. Chande tests the 2x-range volatility system on Swiss franc futures (1989-95) with a $3,000 initial stop per contract (p.236-239); a dollar stop per contract has no equivalent on an index, ETF or stock.",
        "ch_bta2_long_bomb"=>"Held: futures sizing and dollar stop. The Long Bomb buys a number of contracts set by $10,000 of risk per contract point value, with a $1,500 stop per contract, on 10 futures markets (p.173-177); neither the sizing nor the dollar stop has an equivalent on an index, ETF or stock.",
        // "ch_bta2_bottom_fish": admitted SPX only by lane K58 (decision #202, books::chbta2::ADMISSION_SPX)
        "ch_bta2_bottom_fish_case2"=>"Held: S&P futures points. Chande tests this exit on S&P 500 futures with a $2,000 stop and a $1,000 profit trigger per contract (Beyond Technical Analysis, p.137); the card runs on the S&P 500 futures contract only.",
        "ftm2_rg_corn_seas"=>"Held: corn futures. Ruggiero's dates come from the corn crop year (Futures Magazine Feb 2002 p.52); the card runs on the corn futures contract only.",
        "ftm2_rg_seasonal_fut"=>"Held: corn futures. Ruggiero's window breakout is dated by the corn crop year (Futures Magazine Feb 2002 p.52); the card runs on the corn futures contract only.",
        "ftm2_rg_tnote_seas"=>"Held: T-note futures. Ruggiero's dates come from US Treasury seasonality (Futures Magazine Feb 2002 p.54); the card runs on the 10-year T-note futures contract only.",
        "atm10_sma30_soy"=>"Held: soybean futures. Davey tests the 30-day average crossover with a $1,000 per contract loss exit on soybean continuous futures (Active Trader, April 2010, p.26-31).",
        "atm10_soy_extended"=>"Held: soybean futures. Davey tests the extended 30-day average crossover (target, added contract, 20-day exit) on soybean continuous futures (Active Trader, April 2010, p.28-31).",
        "jb30d_cot_mac"=>"Held: commodity futures. Bernstein says the COT method works best on markets other than the financials (30 Days to Market Mastery p.141); the card runs on commodity futures contracts only.",
        "jb624_cot"=>"Held: commodity futures. Bernstein says the COT commercials method works best on markets other than the financials (p.91); the card runs on commodity futures contracts only.",
        "dmst2_noisechannel2"=>"Held: bond futures points. Meyers prints a 0.625 point filter and a 1/32 tick for US Treasury Bond futures (ch. XIII); the card runs on the T-bond contract only.",
        "ptjmt_cvr4"|"ptjmt_cvr4_friday"=>"Held: S&P futures open. Connors CVR IV exits at the next day-session open and was tested on S&P 500 futures (p.17-19); the card runs on the S&P 500 futures contract only.",
        "rgc_cot"=>"Held: futures model. Ruggiero prints COT settings for T-bond and coffee futures only (p.90-91).",
        "rgc_mon_tb26"=>"Held: futures model. Ruggiero tests it on S&P 500 futures filtered by T-bond futures (p.120); the card runs on the S&P 500 futures contract only.",
        "lebcafm_envelope"=>"Held: futures model. LeBeau & Lucas p.56 prints values for eight futures markets (corn, soybeans, wheat, sugar, copper, cocoa, live cattle, hogs); the card runs on those only.",
        "rgc_dark_cloud"=>"Held: futures model. Ruggiero tests it on Comex gold futures (p.202-204); the card runs on the gold contract only.",
        "rgc_cl_dx_ma40"=>"Held: futures model. Ruggiero tests it on crude oil futures (p.30); the card runs on the crude oil contract only.",
        "rgc_cl_dx_corr"=>"Held: futures model. Ruggiero tests it on crude oil futures (p.119-120); the card runs on the crude oil contract only.",
        "rgc_cl_dx_div"=>"Held: futures model. Ruggiero tests it on crude oil futures (p.36); the card runs on the crude oil contract only.",
        "rgc_tb_ed_div"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.33); the card runs on the T-bond contract only.",
        "rgc_tb_hg_div"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.33); the card runs on the T-bond contract only.",
        "rgc_tb_xau_div"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.33); the card runs on the T-bond contract only.",
        "rgc_tb_uty_div"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.34); the card runs on the T-bond contract only.",
        "rgc_cl_xoi_div"=>"Held: futures model. Ruggiero tests it on crude oil futures (p.37); the card runs on the crude oil contract only.",
        "rgc_gc_xau_dm"=>"Held: futures model. Ruggiero tests it on gold futures (p.35); the card runs on the gold contract only.",
        "rgc_6j_tb_mom"=>"Held: futures model. Ruggiero tests it on Japanese yen futures (p.37); the card runs on the Japanese yen contract only.",
        "rgc_ga1197"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.304); the card runs on the T-bond contract only.",
        "rgc_ga1909"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.304); the card runs on the T-bond contract only.",
        "rgc_ga2329"=>"Held: futures model. Ruggiero tests it on T-bond futures (p.304); the card runs on the T-bond contract only.",
        "lg3k_tb_rev"=>"Held: T-bond futures. Gettess gives the 120%-of-one-day range setting for T-Bond futures only (The $3000 Secret, p.16); the card runs on the T-bond futures contract only.",
        // "ch_bta2_ma1011_anti": admitted SPX only by lane K58 (decision #202, books::chbta2::ADMISSION_SPX)
        "ch_bta2_ma1011_trend"=>"Held: the S&P cash index flatters this rule. Chande's $2,000 stop is 4 points of the S&P-500 contract ($500 a point, p.133-134), so the rule could run only on the S&P 500 index (SPX); decision #179's two-window check finds SPX better than the tradable SPY (points scaled) in both 2010-2020 and 1993-2026, because SPX daily open/high/low come from stale component prints. No result is published (lane K58).",
        // "ch_bta2_tat": admitted SPX only by lane K58 (decision #202, books::chbta2::ADMISSION_SPX)
        // "ch_bta2_xopp"|"ch_bta2_xopp_trail": admitted SPX only by lane K58 (decision #202, books::chbta2::ADMISSION_SPX)
        // ch_ntt_to_buy: admitted on SPX, SPY, DJI, DIA, NDX, QQQ only (lane R2E, R4 #297/#306; chntt::ADMISSION + gate list)
        "ch_ntt_vidya_cmo"=>"Held: fixed dollar stop on futures. The VIDYA system is tested on futures with orders one contract tick beyond the day's high or low and a $1,500 initial stop per contract (p.181-183); a contract tick and a dollar stop have no equivalent on an index, ETF or stock.",
        // ch_pbs_cbpb_trail3: admitted on SPX only with the workshop's $1,500 / $500 = 3.00-point initial stop (lane K74, R4 #277; chpbs::ADMISSION_SPX)
        // ---- end Chande block
        // ---- Joe Krutsinger block (26 Oct 2026, lane B): held Live rules
        "jkbwts_gettess30"=>"Held: no exact conversion. The Gettess30 sheet trades S&P 500 futures with a $4,000 money-management stop (p.12-13) over 01/05/87-12/26/97, a test that spans the contract's change from $500 to $250 a point (Nov 1997): $4,000 is 8 points before and 16 after, so no single exact point amount exists on a cash index (decisions #196(2), #240 (2)). Held on SPX, SPY, NDX, DJI and the other cash contexts; the card runs only on the Norgate S&P 500 contract, 1982-04-21..1995-07-31 (mhstp::OPEN_WINDOW), where $4,000 = 8.0 points (lane D3, R4 #340).",
        // ---- end Joe Krutsinger held
        // ---- Murray Ruggiero block (26 Oct 2026, lane B): held Live rules
        "rgt_taylor"=>"Held: incomplete system. Ruggiero prints the Taylor trading code as a shell that is 'missing two patterns ... plus several filters' for the reader to complete (Traders' Secrets p.181-182), and its declared buy and sell filters are unused in the printed code; testing the shell would not be the author's system.",
        // ---- end Murray Ruggiero held
        // ---- Dennis Meyers block (26 Oct 2026, lane B): held Live rules
        // "dmtad_turbo": admitted by lane PB (NYSE new highs/lows from Norgate; dmtad::ADMISSION, gate list US indices/ETFs)
        // ---- end Dennis Meyers held
        // ---- Thomas Stridsman block (26 Oct 2026, lane B): held Live rules
        // "strmm_rs1"|"strmm_rsbands"|"strmm_rotation": admitted by lane K51 (EP4 second series, decision #223)
        // ---- end Thomas Stridsman held
        // ---- Perry Kaufman block (26 Oct 2026, lane B): held Live rules
        // ---- end Perry Kaufman held
        // ---- Michael Harris block (26 Oct 2026, lane B): held Live rules
        // mhs_sp830825_1 / _830120_1 / _830330_1: admitted on SPX only, resolved on 1-minute bars (lane K74, R4 #277; mhstp::ADMISSION_SPX)
        // ---- end Michael Harris held
        // ---- Charles LeBeau block (26 Oct 2026, lane B): held Live rules
        "lebsp_prudent"|"lebsp_remarkable"=>"Held: fixed amounts set for the S&P futures contract. The Prudent and Remarkable S&P systems exit with dollar stops per S&P contract ($1,500 and $4,500 loss stops, $1,000 and $500 break-even stops, i.e. fixed S&P index points at $250 a point) (traderclub manuals, TradeStation code); a fixed point amount has no equivalent on other indices, ETFs or stocks. Running them on SPX with those points is a decision for the user.",
        // ---- end Charles LeBeau held
        // ---- Leslie Payne block (26 Oct 2026, lane B): held Live rules
        "lpgap_fade"=>"Held: needs intraday data. The Opening Gap Strategy trades E-mini futures on 1-minute bars: it enters at the 9:30 open and exits the same day at a target, a stop or the close (Gap Strategy documents); daily bars cannot show whether the target or the stop came first, and the gap is measured on the futures' own prior close.",
        // ---- end Leslie Payne held
        // ---- Richard L. Weissman block (26 Oct 2026, lane B): held Live rules
        // rwtlc_rsix: admitted on SPX only, $7,500 / $50 = 150 E-mini points (lane K74, R4 #277; rwtlc::ADMISSION_SPX)
        // ---- end Richard L. Weissman held
        // ---- Bruce Babcock block (26 Oct 2026, lane B): held Live rules
        // ---- end Bruce Babcock held
        // ---- Masonson block (26 Oct 2026): held Live rules
        "masmt_vakkur_lev_seasonal"|"masmt_vakkur_lev_all"|"masmt_pres_lev2"|"masmt_pres_lbm"|"masmt_pres_optimal"|"masmt_merriman_lev"|"masmt_vl4_lev"=>"Held: this 2:1 margin card runs on the S&P 500 index (Norgate $SPX) only; other tickers are not admitted (the margin and T-bill rates are US rates).",
        // ---- end Masonson block
        // ---- Art Collins block (26 Oct 2026): held Live rules
        // ---- end Art Collins block
        // ---- Bernstein g2 held Live rules
        "jb30d_rev_sell_fpo"=>"Held: no stop in the book. The only exit is the first profitable opening, so a trade that never gets one stays open: on SPY a short entered in 1995 is still open in 2026 and has lost more than the whole account, which no account can carry. The book's own table shows losing trades this exit cannot produce, so its test used an exit it does not print.",
        "jb30d_gap_tick"|"jb30d_gap_pct"|"jbcdt_gap_go"=>"Held: needs intraday data. The trade enters on a stop and is stopped out or closed on the same day; daily bars cannot show whether the stop or the entry came first, and the accuracy check found all of its gain comes from such same-day trades.",
        // ---- end Bernstein g2
        // ---- Faith block (25 Oct 2026): held Live rules
        // cov_turtle_s1 / _s2: admitted on the multi-unit account with the same-day order on 1-minute bars (lane K74, R4 #277; covel::ADMISSION_TURTLE)
        // ---- end Faith block
        // ---- Dunnigan block (25 Oct 2026): held Live rules
        "wdowf_plan"=>"Held: the engine cannot hold the plan's four lots together. The One-Way Formula Operating Plan buys up to four separate lots (Fund L and Fund S) at different prices, each with its own stop, and sizes the stops from a dollar square-root table that stops at a $150 stock price; index levels are far outside that table.",
        "wdowf_commodity"=>"Held: the engine cannot hold the plan's four lots together. The commodity plan uses the One-Way Formula Operating Plan, which buys up to four separate lots (Fund L and Fund S) at different prices, each with its own stop.",
        "wdowf_reversal"=>"Held: not the book's plan. Reversal signals with no stop are Plan #1, which Dunnigan tested and rejected (\"It is not good practice to buy and then sit back and do nothing until a sell signal appears\", p.224); the recommended Operating Plan is held for its four lots and dollar table.",
        // ---- end Dunnigan block
        // ---- Katsanos block (25 Oct 2026): held Live rules
        // "mkits_rs_fut"|"mkits_rs_etf": admitted by lane K51 (EP4 second series, decision #223)
        // ---- end Katsanos block
        "ss_adx_gapper_no_gap"=>"Held: rules not fully defined. Street Smarts (p.93) presents this as Larry's discussion and calls it \"more subjective\"; it gives no objective entry, so any coded entry would be the vault's, not the book's.",
        "hfm_hv"=>"Held: rules not fully defined. The book (Ch. 3) gives a volatility warning with no direction, entry, exit or stop (\"a personal choice\"); the coded breakout entry and 20-day exit would be vault choices.",
        "btp_bottom_reversal_long"=>"Held: rules not fully defined. \"Bottom\", \"near the bottom of the range\" and \"a fairly tight stop\" are not quantified in the book, so the entry and stop would be the vault's.",
        "btp_momentum_gap"=>"Held: rules not fully defined. The book does not say what counts as a gap (open above yesterday's close, or above yesterday's high) and gives no stop or trailing-stop level, so both the entry and the exit would be the vault's choice.",
        // connors-leftovers (22 Oct 2026): plain card reasons for the remaining held Connors rules
        "ss_momentum_pinball"=>"Held: needs intraday data. Momentum Pinball buys or sells a break of the first trading hour's high or low; the vault holds daily bars only, so the first-hour range of each day is unknown.",
        "oiss_plus_three_put"|"oiss_plus_three_call"=>"Held: needs option prices. OISS Plus Three sells index options; the vault has no US option prices, and for India the engine cannot yet value open option positions, so the result would not be the option trade the book describes.",
        "spmt_tick"=>"Held: needs NYSE TICK data. This rule reads the NYSE TICK at the close each day; the vault has no TICK history for the US or India.",
        "spmt_multi5"|"spmt_multi9"|"spmt_mts"=>"Held: needs NYSE TICK data. The Market Timing System counts how many of the course's 30 daily signals fire, and one of those signals is the NYSE TICK, which the vault does not have; counting only the other signals would be a different system.",
        "spmt_dt_gapdown"|"spmt_dt_unch"|"spmt_dt_gapup"=>"Held: needs intraday data. These day trades are built on 15-minute bars of the trading day; the vault holds daily bars only.",
        // connors-final 26 Oct 2026: cwin_vix_gap_window is admitted on NIFTY 50 (India VIX 1-minute series); this text is no longer reached.
        "ss_morning_news_reversal"=>"Held: needs data. Morning News Reversals (Ch 17, p.135-139) trades the first move after an 8:30 ET economic report (the book trades bond and currency futures, which react before the stock market opens): the vault has only daily bond and currency futures (no intraday bars), dated lists of report days only for the employment report and CPI (none for producer prices, GDP or other reports), and on stock indices the report comes an hour before the open, so the book's \"lifts the market four ticks above yesterday's high\" cannot be seen as it happened. Reviewed 26 Oct 2026; choices for you in authors/connors-final/USER-DECISIONS.md.",
        "alpha_weekly_mr_single"=>"Held: ranking method. The book (Ch. 6) buys the 10 lowest-volatility candidates from the 500 most liquid US stocks each week and reads the market regime from SPY; a single index, ETF or stock cannot reproduce that selection. The full method needs a stock universe (see the portfolio entry).",
        _=>return None,
    })
}
fn check_selected(p:Policy,id:&str,ticker:&str,selected:&str)->Option<Issue> {
    if p.requirement=="declared_index_timing" && selected=="etf" && ticker!="SPY" {
        return Some(Issue{status:"needs_data",note:"The reviewed SPMT ETF signal instrument is actual SPY. Other ETFs require a declared and separately reviewed adaptation; they cannot silently replace SPY.".into()});
    }
    if p.allowed_types.contains(&selected) {return None;}
    if p.requirement=="source_review_required" {
        if let Some(reason)=held_reason(id) {return Some(Issue{status:"not_testable",note:format!("{reason} Selected {ticker}: {selected}. No results are published.")});}
    }
    let (status,explanation)=match p.requirement {
        "source_review_required" => ("not_testable","Source review required before publishing this method on any instrument."),
        "individual_stock" => ("needs_data","This method requires a validated individual stock from a source-qualified constituent basket. A cash index or ETF cannot stand in for its stock population."),
        "index" => ("needs_data","This method requires an actual index price series. A constituent stock or ETF is a different instrument."),
        "etf" => ("needs_data","This method requires real ETF prices. An index, including DJI in place of DIA, or an individual stock is not the ETF."),
        "futures" => ("needs_data","Actual dated futures contracts, contract-specific tick/point values, execution prices and roll history are required; cash-stock/index prices cannot replace them."),
        "options" => ("needs_data","Exact traded option contract/leg prices and validated option-position accounting are required; underlying prices cannot replace premiums."),
        "portfolio" => ("needs_data","Historical universe membership, required stock/asset data, cross-sectional selection and simultaneous portfolio accounting are unavailable. Independent symbol tests are not an aggregate portfolio."),
        "leveraged_etf" => ("needs_data","Actual designated leveraged-ETF prices/exposure are unavailable. Unleveraged ETFs, indices and stocks are not substitutes."),
        _ => ("needs_data","The selected instrument does not meet the explicitly reviewed source requirement; no substitute is inferred."),
    };
    Some(Issue{status,note:format!("{explanation} Selected {ticker}: {selected}. {}",p.source_basis)})
}
pub fn metadata_json(def:&StrategyDef)->String {
    let p=policy(def);
    fn escape(s:&str)->String {s.chars().flat_map(|c|match c {'"'=>"\\\"".chars().collect::<Vec<_>>(),'\\'=>"\\\\".chars().collect(),'\n'=>"\\n".chars().collect(),'\r'=>"\\r".chars().collect(),'\t'=>"\\t".chars().collect(),c if c.is_control()=>format!("\\u{:04x}",c as u32).chars().collect(),c=>vec![c]}).collect()}
    let mut json=format!("{{\"requirement\":\"{}\",\"allowed_types\":[{}],\"preferred_basket\":{},\"execution_scope\":\"{}\",\"source_basis\":\"{}\",\"market_adaptation\":{},\"source_performance_reproduced\":false,\"limitations\":\"Compatibility is only an instrument check. Required source filters, data, currency/tick units, corporate actions, fill ordering and accounting must pass separate checks. Current constituent snapshots do not establish historical membership; retrospective selection has survivorship bias.\"}}",p.requirement,p.allowed_types.iter().map(|s|format!("\"{s}\"")).collect::<Vec<_>>().join(","),p.preferred_basket.map_or("null".into(),|s|format!("\"{s}\"")),p.execution_scope,escape(p.source_basis),p.market_adaptation);
    json.pop();
    if def.book=="hbiab" && crate::books::hbiab_reviewed::reviewed(def.id) {json.push_str(&format!(",\"source_convention\":\"{}\",\"account_model\":\"{}\"",crate::books::hbiab_reviewed::convention(def.id),crate::books::hbiab_reviewed::MODEL));}
    if reviewed_dema_index(def) {json.push_str(&format!(",\"source_convention\":\"{}\"",crate::books::hbqts::reviewed::DEMA_INDEX_CONVENTION));}
    if reviewed_kestner_stock(def) && crate::books::lkqts::next_candidate(def.id) {
        let convention=crate::books::lkqts::next_source_convention(def.id).expect("Exact next-profile predicate");
        let profile=match def.id {
            "lkqts_volbo"=>"volbo_current_inclusive_population100_k2",
            "lkqts_rsi14"=>"rsi_wilder_rma14_level35_65_seed14_flat50",
            "lkqts_macd"=>"macd_period_alpha_first_close",
            "lkqts_macd_literal_alpha"=>"macd_literal_alpha_first_close",
            _=>unreachable!("Exact next-profile predicate"),
        };
        let account_checks=if def.id=="lkqts_rsi14" {"Selected AAPL/RELIANCE source events matched; the four checked normalized-account cost cases are correctly withheld for nonpositive equity. Source-ledger agreement does not certify a supported funded account."} else {"Selected AAPL/RELIANCE source events and four zero/nonzero-cost normalized-account cases matched. Other requested runs still require their own account-domain checks; no original book performance is certified."};
        json.push_str(&format!(",\"source_convention\":\"{}\",\"source_profile\":\"{}\",\"selected_account_checks\":\"{}\",\"normalized_account_model\":\"sequential_full_allocation_price_returns\"",escape(convention),profile,escape(account_checks)));
    }
    if reviewed_kestner_stock(def) && crate::books::lkqts::sob_candidate(def.id) {
        json.push_str(&format!(",\"source_convention\":\"{}\",\"source_profile\":\"{}\",\"selected_account_checks\":\"Selected AAPL/RELIANCE source events and four zero/nonzero-cost normalized-account cases matched separate source/account references. Other requested runs still need individual source/data/account checks; original book performance is not reproduced.\",\"normalized_account_model\":\"sequential_full_allocation_price_returns\"",escape(crate::books::lkqts::sob_source_convention()),crate::books::lkqts::SOB_PROPOSED_PROFILE));
    }
    if reviewed_kestner_stock(def) && crate::books::lkqts::tiar_candidate(def.id) {
        json.push_str(&format!(",\"source_convention\":\"{}\",\"source_profile\":\"{}\",\"selected_account_checks\":\"Fixed AAPL1990–2001/RELIANCE2001–2010: four ordinary accounts (fees/slippage0/0 and3/2bps per side; rollover0) and16 production-function responses (detail, readiness, selected summary, singleton optimizer) matched unchanged references with zero comparison mismatches. Selected API states and prior full-prefix source evidence are separately qualified. Shared-author mechanical checks are not blind independence. HTTP transport/request-matrix, browser and deployment are separate acceptance gates; other runs need their own source/data/account checks. Data readiness alone does not prove a financially supported account.\",\"normalized_account_model\":\"sequential_full_allocation_price_returns\"",escape(crate::books::lkqts::tiar_source_convention()),crate::books::lkqts::TIAR_SOURCE_PROFILE));
    }
    if reviewed_kestner_stock(def) && crate::books::lkqts::macs_candidate(def.id) {
        json.push_str(&format!(",\"source_convention\":\"{}\",\"source_profile\":\"{}\",\"numeric_convention\":\"{}\",\"selected_account_checks\":\"Fixed AAPL/RELIANCE full-prefix source states/events and all20 pairs matched unchanged exact references with zero mismatches. Fixed AAPL1990-01-01..2001-12-31 and RELIANCE2001-01-01..2010-12-31: MACS and TIAR each matched four ordinary normalized-account cases (fees/slippage0/0 and3/2bps per side, rollover0) and16 direct production-function responses (detail, readiness, selected summary, singleton optimizer) against unchanged source/account references with zero mismatches (combined32responses/eightaccounts). Selected API states and earlier full-prefix source evidence have separate scope. HTTP transport/request-matrix, browser and deployment are separate acceptance gates. Every requested run still needs its own source/data/account checks; data readiness alone does not certify account support. Shared-author mechanical checks are not blind independence. Data readiness alone does not prove account support.\",\"normalized_account_model\":\"sequential_full_allocation_price_returns\"",escape(crate::books::lkqts::macs_source_convention()),crate::books::lkqts::MACS_SOURCE_PROFILE,crate::books::lkqts::MACS_RAW_NUMERIC_CONVENTION));
    }
    let reviewed=reviewed_cash_rule(def)||reviewed_dema_index(def)||(def.book=="apta" && matches!(def.id,"apta_nhnl"|"apta_nhnl_nse")); // source read; checked samples do not certify arbitrary selections
    let ledger_checked=reviewed && !(def.book=="apta" && matches!(def.id,"apta_nhnl"|"apta_nhnl_nse")) && !(def.book==crate::books::nkms2::BOOK && def.id==crate::books::nkms2::CHAIKIN_ID) && !(def.book==crate::books::bstar_candidate::BOOK && def.id==crate::books::bstar_candidate::ID);
    json.push_str(&format!(",\"source_rule_reviewed\":{},\"independent_selected_ledger_checked\":{}",reviewed,ledger_checked));
    if p.requirement=="index_etf_or_stock" && CONNORS_INDEX_IDS.contains(&def.id) {json.push_str(concat!(",\"declared_application\":\"",CONNORS_INDEX_LABEL!(),"\""));}
    if let Some(label)=bernstein_g1_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));}
    if let Some(label)=schwager_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));} // Schwager block
    if let Some(label)=elder_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));} // Elder block
    if let Some(label)=lwilliams_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));} // Larry Williams block
    if let Some(label)=pring_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));} // Pring block
    if let Some(a)=admission(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",a.label));} // per-book ADMISSION table
    if schaap_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",SCHAAP_LABEL));} // Schaap block
    if dgagne_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",DGAGNE_LABEL));} // Dave Gagné block
    if downs_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",DOWNS_LABEL));} // Walter T. Downs block
    if k2_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",match def.book {"dwsr"=>WOODING_LABEL,"djcs"=>JENNINGS_LABEL,"essw5"=>SKYBA_LABEL,_=>LOWRY_LABEL}));} // overnight K2 block
    if a2_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",match def.book {"vrsdd"=>RIBAKOV_LABEL,"rdhft"=>DORFMAN_LABEL,_=>DEATON_LABEL}));} // day lane A2 block
    if let Some(l)=lanec_label(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",l));} // Lane C singles block
    if lanec2_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",lc2_label(def)));} // Lane C2 singles block
    if tk1_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",if def.book=="nkms" {NKMS_LABEL} else {TLSUC_LABEL}));} // titles K1 block
    if landry_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",LANDRY_LABEL));} // Landry block
    if hirsch_reviewed(def) {json.push_str(&format!(",\"declared_application\":\"{}\"",HIRSCH_LABEL));} // Hirsch block
    if let Some(label)=gregoriou_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));} // Gregoriou block
    if def.book==crate::books::cwin::BOOK && crate::books::cwin::reviewed_daily(def.id) {json.push_str(concat!(",\"declared_application\":\"",CWIN_INDEX_LABEL!(),"\""));}
    if let Some(label)=connors_final_label(def) {json.push_str(&format!(",\"declared_application\":\"{label}\""));} // connors-final block
    if def.book==crate::books::ccl08::BOOK && crate::books::ccl08::day_trade(def.id) {json.push_str(concat!(",\"declared_application\":\"",CCL08_INDEX_LABEL!(),"\""));}
    if def.book==crate::books::ats::BOOK && crate::books::ats::reviewed_daily(def.id) && (p.requirement=="index_or_etf" || (crate::books::ats::STOCK_TICK_IDS.contains(&def.id) && !CONNORS_INDEX_IDS.contains(&def.id))) {json.push_str(concat!(",\"declared_application\":\"",BTP_INDEX_LABEL!(),"\""));}
    if def.book==crate::books::alpha::BOOK && def.id=="alpha_trend_6m" {json.push_str(concat!(",\"declared_application\":\"",ALPHA_TREND_LABEL!(),"\""));}
    if def.book=="btp" && crate::books::btp::reviewed_daily(def.id) {json.push_str(concat!(",\"declared_application\":\"",BTP_INDEX_LABEL!(),"\""));}
    if (def.book=="btp" && crate::books::btp::STOCK_ADMITTED.contains(&def.id)) || (def.book==crate::books::ats::BOOK && crate::books::ats::STOCK_TICK_IDS.contains(&def.id)) {json.push_str(concat!(",\"stock_adaptation\":\"",STOCK_TICK_LABEL!(),"\""));}
    if def.book==crate::books::ws5::BOOK && crate::books::ws5::reviewed_daily(def.id) && !crate::books::ws5::TIMING.contains(&def.id) {json.push_str(concat!(",\"stock_adaptation\":\"",WS5_STOCK_LABEL!(),"\""));}
    if def.book=="afactor" && crate::books::afactor::stock_rule(def.id) {json.push_str(concat!(",\"stock_adaptation\":\"",AFACTOR_STOCK_LABEL!(),"\""));}
    if matches!((def.book,def.id),("r3r4","r3r4_lowprice"|"r3r4_lowprice_scale")) {json.push_str(concat!(",\"stock_adaptation\":\"",USD_PRICE_US_LABEL!(),"\""));}
    if let Some(l)=nse_count_label(def) {json.push_str(&format!(",\"declared_application\":\"{l}\""));}
    if nse_breadth(def) && def.book!="spmt" {json.push_str(&format!(",\"declared_application\":\"{NSE_BREADTH_LABEL}\""));} // R4 #340 (spmt: SPMT_BREADTH_LABEL below)
    if let Some(label)=open_instrument_label(def) {
        // open-all block: a book label already present is kept and the 23 Oct scope sentence is appended to it (one key).
        let key="\"declared_application\":\"";
        match json.find(key).filter(|_|open_all(def)) {
            Some(i)=>{let start=i+key.len();let end=start+json[start..].find('"').unwrap();json.insert_str(end,&format!(" {label}"));}
            None=>json.push_str(&format!(",\"declared_application\":\"{label}\"")),
        }
    }
    if jb_g3_reviewed(def) && !jb_g3_gap(def) && def.book!=crate::books::jbeft::BOOK {json.push_str(if def.book==crate::books::jbsmsw::BOOK {concat!(",\"declared_application\":\"",JBSMSW_LABEL!(),"\"")} else if def.book==crate::books::jbtifm::BOOK {",\"declared_application\":\"Systems tested on FTSE-100 futures (2000ST) or shown on a monthly CAC-40 chart (9/18 crossover); index, ETF and stock runs (US and India) on daily bars are a declared application, not the author's test.\""} else if def.id=="jbtywr_crude_outside" {",\"declared_application\":\"Pattern tested on crude oil futures; index, ETF and stock runs (US and India) are a declared application, not the author's test.\""} else {concat!(",\"declared_application\":\"",JBHSMS_KD_LABEL!(),"\"")});}
    if jb_g3_reviewed(def) && def.book==crate::books::jbeft::BOOK {json.push_str(",\"declared_application\":\"S&P 500 futures rule run on the S&P 500 cash index (SPX) from 2014, not the author's test.\"");}
    if newrules_misc(def) && matches!(def.book,"hpetf"|"etfss") {json.push_str(concat!(",\"declared_application\":\"",NEWRULE_ANY_LABEL!(),"\""));}
    if def.book==crate::books::ws5::BOOK && crate::books::ws5::reviewed_daily(def.id) && !crate::books::ws5::TIMING.contains(&def.id) {json.push_str(concat!(",\"declared_application\":\"",WS5_INDEX_LABEL!(),"\""));}
    if def.book=="kfsc" && crate::books::kfsc::reviewed_hv_rule(def.id) {
        json.push_str(&format!(",\"source_convention\":\"{}\"",escape(crate::books::kfsc::HV_CONVENTION)));
    }
    if def.book=="kfsc" && crate::books::kfsc::reviewed_momentum_rule(def.id) {
        let convention=if def.id=="kfsc_macd" {"Fixed literal .0476/.0243/.10 despite the general formula conflict; first actual close seeds both price smoothings and MACD/signal start at zero; full observed history; idealized completed-close same-close crossings and reversals; terminal entries remain open."} else {"Fixed10-day current-minus-prior momentum double-smoothed with literal .0476; first actual momentum seeds both passes; first slope initializes direction, nonzero turns reverse and equality holds; full observed history; idealized completed-close same-close fills; terminal entries remain open."};
        json.push_str(&format!(",\"source_convention\":\"{}\"",escape(convention)));
    }
    if def.book=="kfsc" && crate::books::kfsc::reviewed_stock_rule(def.id) {
        let convention=if def.id=="kfsc_bollinger" {
            "Fixed chosen printed price-level sample-SD formula despite conflicting changes prose; completed-close signals and idealized same-close fills; center equality and same-close opposite-band reversal; terminal entries remain open."
        } else if def.id=="kfsc_pct_band" {
            "Fixed divided lower band MA/1.05; strict completed-close penetration and idealized same-close fills; center equality and same-close opposite-band reversal; terminal entries remain open."
        } else {
            "Fixed selected80/10 SMA example; both slopes up enters, either down exits, equality holds; completed-close signals and idealized same-close fills; terminal entries remain open."
        };
        json.push_str(&format!(",\"source_convention\":\"{}\"",escape(convention)));
    }
    let currency_admitted=if def.book=="afactor" && crate::books::afactor::stock_rule(def.id){"true"}else if p.native_currency_constraint.is_some(){"false"}else if p.allowed_types.contains(&"individual_stock"){"true"}else{"null"};
    json.push_str(&format!(",\"source_price_unit\":{},\"native_india_currency_admitted\":{currency_admitted},\"native_currency_constraint\":{}}}",p.source_price_unit.map_or("null".into(),|s|format!("\"{}\"",escape(s))),p.native_currency_constraint.map_or("null".into(),|s|format!("\"{}\"",escape(s)))));
    json
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connors::{Status, StrategyDef};
    fn def(id: &'static str, book: &'static str) -> StrategyDef {
        StrategyDef { id, book, name: "Test", group: "Test", session: 0, dir: "Long", status: Status::Live,
            needs_volume: false, needs_vix: false, needs_series: &[], rules: &[], notes: "", claim: None }
    }
    // ---- per-book ADMISSION table (31 Oct 2026, lane ST): replaces one copied test per block ----
    /// Every table entry admits at least one strategy; inside its books it admits exactly what reviewed_cash_rule admits;
    /// the policy, label and source basis come from the entry; the rule runs on US and Indian indices, ETFs and stocks.
    #[test]
    fn every_admission_entry_admits_its_ids_on_indices_etfs_and_stocks() {
        let all=crate::books::catalogue();let (mut other,mut refused)=(Vec::new(),Vec::new());
        for a in crate::books::ADMISSIONS {
            let admitted:Vec<&StrategyDef>=all.iter().filter(|d|(a.reviewed)(d)).collect();
            assert!(!admitted.is_empty(),"ADMISSION entry admits nothing: {}",a.label);
            let books:Vec<&str>=admitted.iter().map(|d|d.book).collect();
            // Books where another rule or a second entry also admits strategies (31 Oct 2026); in every other book the
            // entry must be the only route, so nothing else in the book is admitted by accident.
            // ccl07, jcsis: a second entry (ADMISSION_K5, 31 Oct 2026) admits the K5 ids with their own label, so the K3 ids keep theirs.
            // tdperl: tdperl_tdline_short is admitted by the intraday block on 1-minute bars (intraday wave 3, 3 Nov 2026).
            // agtsic: the lane C2 special block admits the eight daily rules; ADMISSION_BREADTH admits the K25 breadth-filtered RSI ids.
            // phbttk: phbt's Headley entry admits the Percent R ids; ADMISSION_K30 admits the shipped System Tester records (K30, 3 Nov 2026).
            // acbff, atm04: the intraday block admits their N-minute-bar ids (intraday_ep, lane K39, 4 Nov 2026); stad: stad3_idbf (lane K42).
            // chbta2: the Chande block admits ch_bta2_ma_stack / ch_bta2_65sma_ravi; ADMISSION_SPX admits the S&P-point rules (lane K58, #202).
            // stkch: the intraday block admits the three first-hour gap cards (intraday_ep::K75, lane K75, 11 Nov 2026).
            // kets, phbt: ADMISSION_I1 admits the Indian applications on NSE F&O data (lane I1, 13 Nov 2026) with their own label.
            // alfrd: the intraday block admits alfrd_onyx_intraday (intraday_ep::IDS, lane Q15, 19 Nov 2026).
            const SHARED:&[&str]=&["kltmv" /* the option cards (R4 #1198) keep their own route */,"djhta" /* ADMISSION_SHORT, R4 #1254 */,"jjmtafm" /* ADMISSION_PIVOT, R4 #1234 */,"jdmtd" /* ADMISSION_TIMING, R4 #1287 */,"mcmop","alfrd","pspec","lebsp","mbsot","baboops","kets","phbt","stkch","atm03","as51ts","acbff","chbta2","agtsic","atm04","bab80","bllstr","ccl07","covel","hbqts","hbiab","jcsis","jkbwts","upg18","kftsm","lkqts","mhpst","phbttk","putg","stad","stad2","tcdt","tdnmtt","tdperl","atm00","pbwts","jbeft","fot08","mkits","strmm","mlhpt","rwmts","rwtlc","hcta","radge","scachobs","scarmx","jcmtt","gfstsb","kdta","elcim" /* elcim_impulse and elcim_ts_fi have their own routes; elcim_new::ADMISSION takes its twelve ids */]; // jcmtt: the minute cards come in by the intraday block. pspec: ADMISSION_YEAR admits pspec_second_year with its own label (lane K1, R4 #746.1). scachobs, scarmx: ADMISSION_NSE admits the NSE-breadth twin with its own label (lane C7, R4 #347); radge: ADMISSION_MA220 admits radge_ma220 (lane K74, #277 (2)), the radge_oc_long special line the open-to-close rule; hcta: ADMISSION_GLD admits the April-gold seasonal on GLD (lane K74, #277 (5)), jperson's entry the S&P trades; rwtlc: ADMISSION_SPX admits rwtlc_rsix, SPX only (lane K74, R4 #277), rwmts::ADMISSION the rest; as51ts: Singhal's four minute rules (intraday EP block, lane K70, 8 Nov 2026), the five daily rules by its ADMISSION; mlhpt, rwmts: mlhpt_ma3 and the Weissman ch.5 Nasdaq-100 tables on minute bars (intraday EP block, lane K53, 5 Nov 2026); fot08: fot08_fib_pivots on 5-minute bars (intraday_ep, lane K48, 5 Nov 2026); mkits, strmm: a second entry ADMISSION_RS admits the relative-strength ids fed by EP4 (lane K51, decision #223); stad, stad2, tcdt: books::units::ADMISSION admits their multi-unit ids (lane K43); atm00: atm00_fourplay (lane K44); pbwts: pbwts_super_combo on 5-minute bars (intraday block, lane K44); jbeft: jbeft_oc_osc on 15-minute bars (intraday block, lane K45)
            // R4 #309 (6): ids admitted by a second, newer entry in a book that already had other routes (lanes R2B/R2E, R4 #297):
            // the newer entry must admit only these ids, and the book's other routes must not admit them.
            const NEW_IDS:&[&str]=&["sbma_p73_rsi34","sbma_p73_rsi51_short","sbma_p73_200_rsi65","fejmma_barnes_5pct","kfsc_stoch","ch_ntt_qstick_zero","ch_ntt_cmo_zero","ch_ntt_cmo_ma",crate::books::nkms2::CHAIKIN_ID,"gtlypt_rsi12_ma45","gtlypt_obv_ma39" /* R4 #1018: gtlypt::ADMISSION_OSC */,"kfsc_regression_band","sbma_ema10_sma50","kfsc_trendline","kfsc_dow_theory","kfsc_momentum_trend","kfsc_macd_divergence","kfsc_stoch_divergence","kfsc_channel","kfsc_fib_time","jpcgt_ma_test","jpcgt_star_engulf","jpcgt_pillar","skmi_pe10","skmi_sector_rotation","skmi_five_signals","pnwmm_volume_movers"];
            let new_entry=admitted.iter().all(|d|NEW_IDS.contains(&d.id));
            for d in all.iter().filter(|d|books.contains(&d.book) && !SHARED.contains(&d.book) && d.id!="jpcppt_cot" /* SPY-only report rule, checked in the Person test */ && d.id!="jctra_joint_high" /* R4 #1210: own route, DJI and DIA only */ && d.id!="lovfx_strangle_swap" /* R4 #1252: real options, own route */ && !crate::intraday_ep::m1(d.id) && !(matches!(d.book,"atm10"|"fmstk"|"jpcppt" /* K2 R4 #1194 day cards */) && crate::intraday_ep::id(d.id)) && reviewed_cash_rule(d)!=(a.reviewed)(d)
                && !(new_entry && NEW_IDS.contains(&d.id) && crate::books::ADMISSIONS.iter().any(|o|!std::ptr::eq(*o,*a) && (o.reviewed)(d))) && !(new_entry && !NEW_IDS.contains(&d.id)) && !(!new_entry && NEW_IDS.contains(&d.id))) {other.push((d.book,d.id));}
            for d in admitted {
                assert_eq!(admission(d).map(|x|x.label),Some(a.label),"{}",d.id);
                if d.book == crate::books::bstar_candidate::BOOK && d.id == crate::books::bstar_candidate::ID {
                    let p=policy(d);
                    assert_eq!(p.requirement,"declared_index_timing");
                    assert_eq!(p.allowed_types,&["index","etf"]);
                    assert!(p.market_adaptation && p.preferred_basket.is_none());
                    assert!(metadata_json(d).contains("\"independent_selected_ledger_checked\":false"));
                    assert_eq!(crate::gate::get(d.id).unwrap().allowed,Some(&["NIFTY 50","SPY"][..]));
                    continue;
                }
                if d.book == crate::books::nkms2::BOOK && d.id == crate::books::nkms2::CHAIKIN_ID {
                    let p=policy(d);
                    assert_eq!(p.requirement,"declared_index_timing");
                    assert_eq!(p.allowed_types,&["index","etf"]);
                    assert!(p.market_adaptation && p.preferred_basket.is_none());
                    assert!(metadata_json(d).contains("\"independent_selected_ledger_checked\":false"));
                    let g=crate::gate::get(d.id).unwrap();
                    assert_eq!(g.allowed,Some(&["NIFTY 50","SPY"][..]));
                    continue; // the separately scoped readiness tests check each symbol and its history
                }
                if d.id=="ovmig_vol_cycle" { // REV-1219l: ETFs and stocks with their own volume; the cash indices SPX, NDX, DJI are refused
                    assert_eq!(policy(d).requirement,"etf_or_stock");
                    for t in ["SPX","NDX","DJI"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
                    assert!(check(d,"SPY",false).is_none() && check(d,"AAPL",true).is_none());
                    continue;
                }
                if d.id=="dlost_micro_cup" { // R4 #1245 (5)
                    for t in ["SPY","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none(),"{t}");}
                    assert!(check(d,"QQQ",false).is_some() && check(d,"AAPL",true).is_some());
                    continue;
                }
                if d.id=="rrlft_commando2" { // R4 #1092: vendor code for the S&P 500 future only
                    assert_eq!(policy(d).requirement,"futures");
                    continue;
                }
                if d.id=="ndbrm_cpi_smoothing" { // charts 2-23 / 3-5: the Dow; SPX is the declared application
                    assert_eq!(policy(d).requirement,"index");
                    for t in ["SPY","QQQ","AAPL"] {assert!(check(d,t,t=="AAPL").is_some(),"{} {t}",d.id);}
                    assert_eq!(crate::gate::get(d.id).unwrap().allowed,Some(&["DJI","SPX","NDX","Dow Jones Industrial Average (Norgate $DJI 1896-2020)"][..]));
                    continue;
                }
                if d.id=="ndbrm_prime_reversal" { // chart 4-8: the Dow; SPX is the declared application
                    assert_eq!(policy(d).requirement,"index");
                    for t in ["SPY","QQQ","AAPL"] {assert!(check(d,t,t=="AAPL").is_some(),"{} {t}",d.id);}
                    assert_eq!(crate::gate::get(d.id).unwrap().allowed,Some(&["DJI","SPX","NDX","Dow Jones Industrial Average (Norgate $DJI 1896-2020)"][..]));
                    continue;
                }
                if d.id=="ndbrm_nasdaq_ad" { // NASDAQ breadth times the NASDAQ Composite only
                    for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","AAPL"] {assert!(check(d,t,t=="AAPL").is_some(),"{} {t}",d.id);}
                    assert!(check(d,crate::futures::COMP_TICKER,false).is_none());
                    continue;
                }
                if d.id==crate::books::rgcts::KODAK { // Table 1.12 is one stock (Eastman Kodak)
                    assert_eq!(policy(d).requirement,"individual_stock");
                    for t in ["SPY","SPX","NIFTY 50","AAPL"] {assert!(check(d,t,t=="AAPL").is_some(),"{} {t}",d.id);}
                    assert!(check(d,"EKDKQ-201309",true).is_none());
                    continue;
                }
                if d.id==crate::books::rgcts::USLIFE {
                    for t in ["SPY","EKDKQ-201309","USHC-199607"] {assert!(check(d,t,true).is_some(),"{} {t}",d.id);}
                    assert!(check(d,"basket:us_sp500_past:USH-199706",true).is_none());
                    continue;
                }
                if d.id=="swhot_high52" { // p.218-219: a stock chosen by its own share volume
                    assert_eq!(policy(d).requirement,"individual_stock");
                    continue;
                }
                if d.id=="atm01_beta" { // R4 #442: stock-only rule (beta against the market index): refused on indices and ETFs, admitted on actual stocks
                    assert_eq!(policy(d).requirement,"individual_stock");
                    for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
                    assert!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none());
                    continue;
                }
                if d.id=="kzmzn_key_rev" { // R4 #984 ADD 2: order-dependent on over 5 % of single-stock trades, so indices and ETFs only
                    assert_eq!(policy(d).requirement,"index_or_etf");
                    for t in ["AAPL","RELIANCE"] {assert!(check(d,t,true).is_some(),"{t}");}
                    for t in ["SPY","QQQ","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none(),"{t}");}
                    continue;
                }
                if d.id=="bobb_m1_straddle" || d.id=="fgtofd_butterfly" || matches!(d.id,"mtpos_collar"|"mtpos_covered_straddle"|"mtpos_covered_spread") || matches!(d.id,"fgsmc_short_option"|"fgsmc_covered_put"|"fgsmc_iv_hv")||crate::books::kltmv::OPTS.contains(&d.id) { // real options: underlying with a chain
                    assert_eq!(policy(d).requirement,"options_underlying");
                    continue;
                }
                if matches!(d.id,"fgsmc_max_pain"|"fgsmc_premium_ratio") { // R4 #1192: needs option data, held for SPY, QQQ, IWM only
                    for t in ["SPY","QQQ","IWM"] {assert!(check(d,t,false).is_none(),"{t}");}
                    for t in ["SPX","NIFTY 50","AAPL"] {assert!(check(d,t,t=="AAPL").is_some(),"{t}");}
                    continue;
                }
                if d.id=="jcmtt_high_fade" { // R4 #1044: US stocks only (a 25-cent stop)
                    assert_eq!(policy(d).requirement,"individual_stock");
                    for t in ["SPY","NIFTY 50"] {assert!(check(d,t,false).is_some(),"{t}");}
                    continue;
                }
                if matches!(d.id,"masmt_above200"|"masmt_above10w") { continue; } // US-signal only, checked in the Masonson test
                if d.id=="jpcppt_cot" { continue; } // SPY-only report rule, checked in the Person test
                if d.id=="hgrail_bracket" { // R4 #986: SPY only
                    assert_eq!(policy(d).requirement,"declared_index_timing");
                    assert!(check(d,"SPY",false).is_none());
                    for t in ["SPX","NIFTY 50","NIFTYBANK","QQQ","NDX","DJI","NIFTYMIDCAP100"] {assert!(check(d,t,false).is_some(),"{t}");}
                    assert!(check(d,"AAPL",true).is_some());
                    continue;
                }
                if d.id.starts_with("capttm_haurlan") || d.id=="swhot_pcr" { // market breadth times an index or index ETF, never one stock
                    assert_eq!(policy(d).requirement,"index_or_etf");
                    assert!(check(d,"AAPL",true).is_some());
                    continue;
                }
                let p=policy(d);assert_eq!(p.requirement,"index_etf_or_stock","{}",d.id);assert!(p.market_adaptation,"{}",d.id);
                assert!(metadata_json(d).contains(&format!("\"declared_application\":\"{}\"",a.label)),"{}",d.id);
                for (t,stock) in [("SPY",false),("QQQ",false),("SPX",false),("NDX",false),("DJI",false),("NIFTY 50",false),("NIFTYBANK",false),("AAPL",true),("RELIANCE",true)] {
                    // Kaeppel's US-only rules keep their own symbol check (kaeppel_symbol_issue; kaeppel_review_... test).
                    // Fosback's Seasonality Indicator likewise (fosback_symbol_issue; fosback_seasonality_runs_on_us_instruments_only test).
                    if check(d,t,stock).is_some() && !m3_withdrawn(d.id,t) && !(d.id=="elcim_atr_pullback" && matches!(t,"QQQ"|"SPX"|"NDX"|"DJI"|"NIFTY 50"|"NIFTYBANK"|"AAPL"|"RELIANCE")) && !(d.id=="sdtcp_wr7od" && matches!(t,"QQQ"|"NDX"|"NIFTY 50")) && !(d.id=="sdtcp_fractal" && matches!(t,"SPY"|"IWM"|"SPX")) && !(d.id=="sdtcp_spike_ledge" && t=="DIA") && !(d.id=="sdtcp_fib_bands" && matches!(t,"SPY"|"QQQ"|"DIA"|"SPX"|"NDX"|"DJI"|"NIFTY 50")) && !(d.id=="fpjis_ma3" && matches!(t,"QQQ"|"SPX"|"NDX"|"DJI"|"NIFTY 50"|"NIFTYBANK")) && !(matches!(d.id,"apwms_nvi1200"|"apwms_osc10_28") && matches!(t,"NIFTY 50"|"NIFTYBANK"|"AAPL"|"RELIANCE")) && !(crate::books::apwms::HALF_HOUR.contains(&d.id) && t!="NIFTY 50") && crate::intraday_ep6::held_note(d.id,t).is_none() && !crate::books::kpss::US_ONLY.contains(&d.id) && !crate::books::stwiz::US_ONLY.contains(&d.id) && !crate::books::ha6mk::US_ONLY.contains(&d.id) && !crate::books::nfsml::US_ONLY.contains(&d.id) && !crate::books::itatw::US_ONLY.contains(&d.id) && !crate::books::sckcal::US_ONLY.contains(&d.id) && !crate::books::phbttk::US_ONLY.contains(&d.id) && !(crate::books::gtlypt::ADMISSION.reviewed)(d) && d.id!="cgtdd_put_call" /* R4 #1286: the US put/call series times SPX and SPY only */ && d.id!="fgtofd_putvol" /* R4 #1056: needs option volume, held for five symbols */ && d.id!="ch_ntt_to_buy" /* R4 #306: US gate list only */ && d.id!="apwms_ma10_nyse" /* R4 #814: US only, ma10_nyse_is_refused_outside_the_us */ && d.id!="putg_bollinger_a" /* R4 #246: the dollar stop, US only */ && !crate::books::stkch::US_ONLY.contains(&d.id) /* lane R2A: own test */ {refused.push((d.id,t));}
                }
            }
        }
        assert_eq!(refused,Vec::<(&str,&str)>::new(),"refused on an instrument");
        assert_eq!(other,Vec::<(&str,&str)>::new(),"admitted by another rule in a book that has an ADMISSION entry");
    }
    /// The table is read at one position in each chain, so no strategy may match two entries, or an entry and a block
    /// that is still code (the chains would otherwise depend on the order).
    #[test]
    fn w59_bci_admits_stocks_and_index_bars() { // R4 #893 (7)
        let d = crate::books::w59bci::catalogue().remove(0);
        for (t, stock) in [("IBM", true), ("AAPL", true), ("SPY", false), ("NIFTY 50", false)] { assert!(check(&d, t, stock).is_none(), "{t}"); }
    }

    #[test]
    fn cash_admitted_index_and_etf_cards_get_no_futures() { // R4 #893 (7)
        for d in crate::books::catalogue().into_iter().filter(|d| matches!(d.id, "tywew_ema15_30" | "winston_ma15m")) {
            assert!(check(&d, "E-mini S&P 500 (Norgate &ES)", false).is_some(), "{}", d.id);
            assert!(check(&d, "SPY", false).is_none(), "{}", d.id);
        }
    }

    #[test]
    fn no_strategy_matches_two_admission_blocks() {
        let special:&[(&str,fn(&StrategyDef)->bool)]=&[("connors_final",connors_final_reviewed),("bernstein_g1",bernstein_g1_reviewed),("bernstein_g2",bernstein_g2_reviewed),("jb_g3",jb_g3_reviewed),("hfm_otvt",hfm_otvt_reviewed),("lwilliams",lwilliams_reviewed),("schwager",schwager_reviewed),("elder",elder_reviewed),("pring",pring_reviewed),("gregoriou",gregoriou_reviewed),("landry",landry_reviewed),("hirsch",hirsch_reviewed),("schaap",schaap_reviewed),("dgagne",dgagne_reviewed),("downs",downs_reviewed),("k2",k2_reviewed),("a2",a2_reviewed),("lc_palets",lc_palets_reviewed),("lc_sprfs",lc_sprfs_reviewed),("lc_cbpst",lc_cbpst_reviewed),("lanec",lanec_reviewed),("lc2_agtsic",lc2_agtsic_reviewed),("lc3",lc3_reviewed),("lanec2",lanec2_reviewed),("tk1",tk1_reviewed)];
        for d in crate::books::catalogue() {
            let n=crate::books::ADMISSIONS.iter().filter(|a|(a.reviewed)(&d)).count();
            assert!(n<=1,"{} matches {n} ADMISSION entries",d.id);
            if n==1 {for (name,f) in special {assert!(!f(&d),"{} matches an ADMISSION entry and the {name} block",d.id);}}
        }
    }
    // ---- end per-book ADMISSION table ----
    // ---- Larry Williams block (2026-10-23) ----
    #[test]
    fn lwilliams_review_admits_exact_ids_with_their_instrument_scope() {
        use crate::books::*;
        let all:Vec<StrategyDef>=[lwlts::catalogue(),lwicw::catalogue(),lwmdc::catalogue(),lwpro::catalogue(),lwcot::catalogue(),lwdtfo::catalogue(),lwdg2::catalogue(),
            lwcmc::catalogue(),lwnl::catalogue(),lwfc10::catalogue(),lwic6::catalogue(),lwinb::catalogue()].into_iter().flatten().collect();
        let want:Vec<&str>=[lwlts::REVIEWED,lwicw::REVIEWED,lwmdc::REVIEWED,lwpro::REVIEWED,lwcot::REVIEWED,lwdtfo::REVIEWED,lwdg2::REVIEWED,lwcmc::REVIEWED,
            lwnl::REVIEWED,lwfc10::REVIEWED,lwic6::REVIEWED,lwinb::REVIEWED].concat();
        let mut admitted:Vec<&str>=all.iter().filter(|d|lwilliams_reviewed(d)).map(|d|d.id).collect();
        let mut w=want.clone();admitted.sort();w.sort();assert_eq!(admitted,w);
        for d in all.iter().filter(|d|want.contains(&d.id)) { if crate::intraday_ep6::held_note(d.id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            assert!(reviewed_cash_rule(d),"{}",d.id);assert!(policy(d).market_adaptation,"{}",d.id);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            match crate::books::lw_admit::only_ticker(d.id) {
                Some(t) => { assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);
                    for o in ["SPY","QQQ","NIFTY 50","NIFTYBANK",if t=="SPX" {"NDX"} else {"SPX"}] {assert!(check(d,o,false).is_some(),"{} {o}",d.id);}
                    assert!(check(d,"AAPL",true).is_some() && check(d,"RELIANCE",true).is_some(),"{}",d.id); }
                None if crate::books::lw_admit::us_only(d.id) => {
                    for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
                    for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);} }
                None => { for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K59 #243 (c): window-only ids are refused on tickers without minutes
                    assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); } // K59 #243 (c)
            }
        }
        for id in ["lwnl_july4_sell","lwnl_keyrev_sell"/* lwlts_mon_vb, lwdg2_0105: intraday wave 1 admission */] {assert!(!want.contains(&id) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");}
        assert!(!lwilliams_reviewed(&def("lwlts_hh5","jbudt")));
    }
    // ---- end Larry Williams block
    // ---- Elder block (2026-10-23) ----
    #[test]
    fn elder_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{eltfl,elcim};
        let all:Vec<StrategyDef>=eltfl::catalogue().into_iter().chain(elcim::catalogue()).collect();
        let mut want:Vec<&str>=eltfl::REVIEWED.iter().chain(elcim::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|elder_reviewed(d)).map(|d|d.id).collect();
        want.sort();admitted.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d));assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
        assert!(!elder_reviewed(&def("eltfl_fi2","elcim")));
    }
    // ---- end Elder block ----
    // ---- Schwager block (2026-10-23) ----
    #[test]
    fn schwager_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{jscgf,jsgsta,jsats,sofmt,nmwbk};
        let all:Vec<StrategyDef>=jscgf::catalogue().into_iter().chain(jsgsta::catalogue()).chain(jsats::catalogue()).chain(sofmt::catalogue()).chain(nmwbk::catalogue()).collect();
        let want:Vec<&str>=jscgf::REVIEWED.iter().chain(jsgsta::REVIEWED).chain(jsats::REVIEWED).chain(sofmt::REVIEWED).chain(nmwbk::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        let mut w=want.clone();admitted.sort();w.sort();assert_eq!(admitted,w);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
        for d in all.iter().filter(|d|!want.contains(&d.id)) {assert!(!reviewed_cash_rule(d));assert!(d.status!=crate::connors::Status::Live||jscgf::PENDING.contains(&d.id),"{}",d.id);}
        assert!(!reviewed_cash_rule(&def("jscgf_ma","jbudt")));
    }
    // ---- end Schwager block ----
    // ---- open-all block (23 Oct 2026) ----
    #[test]
    fn open_all_runs_listed_ids_on_every_instrument_type_and_keeps_vix_open_limits() {
        let us=NativeEvidence::us_test_fixture();let india=NativeEvidence::india_test_fixture();
        let vix_open=["spmt_vix2","spmt_vix7","vixr_cvr1","vixr_cvr5_1d","vixr_cvr5_3d","vixr_cvr7","vixr_cvr9","vixr_cvr10","ptjmt_cvr1","ptjmt_cvr5","ststw_vix_rsi","otvt_cvr1_long","otvt_cvr1_short"];
        // (STC IX vix2/vix7 already ran on NIFTY 50 before 23 Oct; that existing route is reported, not changed here.)
        for &(book,id) in OPEN_ALL_RULES {
            let d=def(id,book);
            assert!(open_all(&d) && open_instrument_label(&d)==Some(if vix_india(&d) {VIX_INDIA_LABEL} else {OPEN_ALL_LABEL}),"{id}");
            assert_ne!(policy(&d).requirement,"source_review_required","{id}");
            let m=metadata_json(&d);assert!(m.contains("user decision 23 Oct 2026"),"{id}");assert_eq!(m.matches("\"declared_application\"").count(),1,"{id}");
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(&d,t,false).is_none(),"{id} {t}");}
            assert!(check_native(&d,"AAPL",&us).is_none(),"{id} AAPL");
            // VIX India block (24 Oct 2026): the VIX-open rules also run on Indian instruments (real India VIX opens)
            assert!(!vix_open.contains(&id) || vix_india(&d),"{id}");
            for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(&d,t,false).is_none(),"{id} {t}");}
            assert!(check_native(&d,"RELIANCE",&india).is_none(),"{id} RELIANCE");
        }
        // An unlisted sibling keeps its old route; a source-review hold is never opened.
        assert!(!open_all(&def("vixr_cvr8","vixr")) && vix_india(&def("vixr_cvr8","vixr")) && check(&def("vixr_cvr8","vixr"),"QQQ",false).is_none());
        assert!(check(&def("radge_oc_long_stop","radge"),"SPY",false).is_some());
    }
    // ---- end open-all block ----
    // ---- Pring block (2026-10-23) ----
    #[test]
    fn pring_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{mpts,mpmm,mpcse,mpsel,mpasi,mptae};
        let all:Vec<StrategyDef>=mptae::catalogue().into_iter().chain(mpts::catalogue()).into_iter().chain(mpmm::catalogue()).chain(mpcse::catalogue()).chain(mpsel::catalogue()).chain(mpasi::catalogue()).collect();
        let want:Vec<&str>=mptae::REVIEWED.iter().chain(mpasi::REVIEWED).chain(mpts::REVIEWED).chain(mpmm::REVIEWED).chain(mpcse::REVIEWED).chain(mpsel::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        let mut w=want.clone();admitted.sort();w.sort();assert_eq!(admitted,w);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(d.status==crate::connors::Status::Live,"{}",d.id);
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
        for d in all.iter().filter(|d|!want.contains(&d.id)) {assert!(!reviewed_cash_rule(d),"{}",d.id);}
        assert!(!reviewed_cash_rule(&def("mpts_triple","jbudt")));
    }
    // ---- end Pring block ----
    // ---- Schaap block (2026-10-24) ----
    #[test]
    fn schaap_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{cbsiws};
        let all:Vec<StrategyDef>=cbsiws::catalogue().into_iter().collect();
        let mut want:Vec<&str>=cbsiws::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !crate::books::mkits::GOLD_DXY.contains(&d.id)).map(|d|d.id).collect(); // lane K1: mkits::ADMISSION_GOLD_DXY (GLD only, readiness home())
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            let us_only=SCHAAP_US_ONLY.contains(&d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).is_some(),us_only,"{} {t}",d.id);}
            // check() has no market for a native stock (treated as non-US); the served path uses the stock's real market
            if !us_only {assert!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none(),"{}",d.id);}
        }
    }
    // ---- end Schaap block ----
    // ---- Active Trader Trading System Lab 2000-2002 block (2026-10-25) ----
    #[test]
    fn activetrader2_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{atm00, atm01, atm02, atm10};
        let all:Vec<StrategyDef>=atm00::catalogue().into_iter().chain(atm01::catalogue()).chain(atm02::catalogue()).chain(atm10::catalogue()).collect();
        // + atm00_fourplay, admitted by books::units::ADMISSION (multi-unit account, lane K44)
        let mut want:Vec<&str>=atm00::REVIEWED.iter().chain(atm01::REVIEWED.iter()).chain(atm02::REVIEWED.iter()).chain(atm10::REVIEWED.iter()).chain(["atm00_fourplay"].iter()).copied().collect();
        assert!(!atm00::REVIEWED.contains(&"atm00_fourplay") && held_reason("atm00_fourplay").is_none());
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !crate::intraday_ep::id(d.id) && !crate::intraday_ep::m1(d.id)).map(|d|d.id).collect(); // atm10 minute cards come in by the intraday block; lane I2: M1 futures cards are admitted by the M1 route, not this table
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            if d.id=="atm01_beta" { // R4 #442: stock-only rule (beta against the market index): refused on indices and ETFs, admitted on actual stocks
                assert_eq!(policy(d).requirement,"individual_stock");
                for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
                assert!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none());
                continue;
            }
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Active Trader Trading System Lab 2000-2002 block ----
    // ---- Futures Magazine block (2026-10-25) ----
    #[test]
    fn futuresmag_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{ftm, ftm2};
        let all:Vec<StrategyDef>=ftm::catalogue().into_iter().chain(ftm2::catalogue()).collect();
        let mut want:Vec<&str>=ftm::REVIEWED.iter().chain(ftm2::REVIEWED.iter()).copied().collect();
        assert!(want.contains(&"ftm_rg_oops") && held_reason("ftm_rg_oops").is_none()); // lane K54, decision #233: 2 ticks on every ticker
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Futures Magazine block ----
    // ---- Newsletters and magazines (SFO, StockCharts, Working Money, CTCN) block (2026-10-25) ----
    #[test]
    fn newsletters_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{sfo, stkch, wmny, ctcn};
        let all:Vec<StrategyDef>=sfo::catalogue().into_iter().chain(stkch::catalogue()).chain(wmny::catalogue()).chain(ctcn::catalogue()).collect();
        let mut want:Vec<&str>=sfo::REVIEWED.iter().chain(stkch::REVIEWED.iter()).chain(wmny::REVIEWED.iter()).chain(ctcn::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // stkch first-hour cards: intraday EP block (K75), own test
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            if stkch::US_ONLY.contains(&d.id) { // lane R2A (R4 #297): US holiday calendar
                for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
                for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none(),"{} {t}",d.id);} // R4 #364: derived NSE closures
                assert!(check_native(d,"AAPL",&NativeEvidence::us_test_fixture()).is_none(),"{}",d.id);
                assert!(check_native(d,"RELIANCE",&NativeEvidence::india_test_fixture()).is_none(),"{}",d.id);
                continue;
            }
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Newsletters and magazines (SFO, StockCharts, Working Money, CTCN) block ----
    // ---- Active Trader Magazine block (2026-10-25) ----
    #[test]
    fn activetrader_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{atm03, atm04, atmmisc, atmrc, atmcsa};
        let all:Vec<StrategyDef>=atm03::catalogue().into_iter().chain(atm04::catalogue()).chain(atmmisc::catalogue()).chain(atmrc::catalogue()).chain(atmcsa::catalogue()).collect();
        let mut want:Vec<&str>=atm03::REVIEWED.iter().chain(atm04::REVIEWED.iter()).chain(atmmisc::REVIEWED.iter()).chain(atmrc::REVIEWED.iter()).chain(atmcsa::REVIEWED.iter()).copied().collect();
        for id in ["atm03_gap_closer","atm04_blues"] {assert!(want.contains(&id) && held_reason(id).is_none(),"{id}");} // D1-03 fold fix (decision 186)
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // atm04_60min: intraday EP (K39), own test
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Active Trader Magazine block ----
    // ---- Crabel block (2026-10-25) ----
    #[test]
    fn crabel_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{tcdt};
        let all:Vec<StrategyDef>=tcdt::catalogue().into_iter().collect();
        let mut want:Vec<&str>=tcdt::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        // tcdt also holds intraday-admitted ids (intraday phase 1); every reviewed id must be admitted
        admitted.sort();want.sort();for w in &want {assert!(admitted.contains(w),"{w}");}
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Crabel block ----
    // ---- STAD block (2026-10-25) ----
    #[test]
    fn stad_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{stad, stad2};
        let all:Vec<StrategyDef>=stad::catalogue().into_iter().chain(stad2::catalogue()).collect();
        // + the multi-unit ids admitted by books::units::ADMISSION (lane K43)
        let mut want:Vec<&str>=stad::REVIEWED.iter().chain(stad2::REVIEWED.iter()).chain(["stad2_obv","stad2_stoch","stad8_stampede","stad9_luxor","stad13_luxor"].iter()).copied().collect();
        want.extend(stad::SPX_PTS.iter().chain(stad2::SPX_PTS)); // lane K58 (#202): ADMISSION_SPX entries, SPX only through the gate list
        want.extend(stad::ETF_USD.iter()); // lane H3: stad1_spread, dollar-priced no-split US ETFs only through the gate list
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !intraday_p1(d)).map(|d|d.id).collect(); // stad3_idbf: the intraday block (K42)
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end STAD block ----
    // ---- Lane A singles held (2026-10-26, lane B) ----
    #[test]
    fn la_singles_held_rules_have_plain_card_reasons() {
        use crate::books::{elcim, jhs35, nfhp, nftm, pstc};
        let all:Vec<StrategyDef>=elcim::catalogue().into_iter().chain(jhs35::catalogue()).chain(nfhp::catalogue()).chain(nftm::catalogue()).chain(pstc::catalogue()).collect();
        for id in ["elcim_fi2", /* nftm_accutrack: admitted (K51, #223) */ /* nfhp_quadram_ct: futures card (lane PF) */ "nfhp_quadram_ct_nse", /* nfhp_quadram_tf: admitted SPX only (K74, #277 (3)) */ "nfhp_quadram_tf_nse", /* jhs35_spike35: admitted (K54, #229) */ "pstc_20_40_75"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Lane A singles held ----
    // ---- Guppy MetaStock Formula Index held (2026-10-26, lane B) ----
    #[test]
    fn guppyf_held_rules_have_plain_card_reasons() {
        use crate::books::{dgmf};
        let all:Vec<StrategyDef>=dgmf::catalogue().into_iter().collect();
        // decision 184 (3 Nov 2026): MetaStock reverses on an opposite entry, so these four are complete and admitted
        for id in ["dgmf_21d_rev_di", "dgmf_katz_cyclical", "dgmf_roc_ma", "dgmf_stoch_ma"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
        }
    }
    // ---- end Guppy MetaStock Formula Index held ----
    // ---- Jason Perl held (2026-10-26, lane B) ----
    #[test]
    fn perl_held_rules_have_plain_card_reasons() {
        use crate::books::{tdperl};
        let all:Vec<StrategyDef>=tdperl::catalogue().into_iter().collect();
        // lane R2B (R4 #297); R4 #1227 lifted the four pattern holds
        for id in ["tdperl_setup_long", "tdperl_setup_short", "tdperl_diff_up", "tdperl_diff_down", "tdperl_clopwin_long", "tdperl_clopwin_short"] {
            let d=all.iter().find(|d|d.id==id).unwrap();
            assert!(reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
        }
    }
    // ---- end Jason Perl held ----
    // ---- STAD leftovers held (2026-10-26, lane B) ----
    // stad1_volex, stad13_volex: admitted SPX only (K58 #202); stad13_tripleplay: admitted by lane K60 (#244 (1))
    #[test]
    fn stadb_held_rules_have_plain_card_reasons() {
        use crate::books::{stad, stad2};
        let all:Vec<StrategyDef>=stad::catalogue().into_iter().chain(stad2::catalogue()).collect();
        for id in ["stad6_asi" /* lane K60 code; admitted by lane K62 (#243, EP6) */] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
        }
    }
    // ---- end STAD leftovers held ----
    // ---- Chande block (2026-10-26, lane B) ----
    #[test]
    fn chande_held_rules_have_plain_card_reasons_and_are_not_admitted() {
        use crate::books::{chbta2, chntt, chpbs};
        let all:Vec<StrategyDef>=chbta2::catalogue().into_iter().chain(chntt::catalogue()).chain(chpbs::catalogue()).collect();
        for id in ["ch_bta2_adx_burst","ch_bta2_adx30","ch_bta2_adx_rising","ch_bta2_cbo_trail5","ch_bta2_cbo_volexit","ch_bta2_cbo_inside","ch_bta2_cbo_ref","ch_bta2_cbo_20tick","ch_bta2_pullback",
                   /* K58 #202: bottom_fish(_generic), ma1011_anti, tat, xopp x2 admitted SPX only */ "ch_bta2_vol2x","ch_bta2_long_bomb","ch_bta2_ma1011_trend",
                   /* ch_ntt_to_buy: admitted on the US gate list by lane R2E (chntt::ADMISSION, R4 #297/#306) */ "ch_ntt_vidya_cmo" /* ch_pbs_cbpb_trail3: admitted SPX only (lane K74, #277) */] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(!reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Chande block ----
    // ---- Joe Krutsinger held (2026-10-26, lane B) ----
    #[test]
    fn krutsinger_held_rules_have_plain_card_reasons() {
        use crate::books::{jkbwts};
        let all:Vec<StrategyDef>=jkbwts::catalogue().into_iter().collect();
        for id in ["jkbwts_gettess30"] { // K58 admitted it SPX only; held again by decision #240 (2)
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Joe Krutsinger held ----
    // ---- Murray Ruggiero held (2026-10-26, lane B) ----
    #[test]
    fn ruggiero_held_rules_have_plain_card_reasons() {
        use crate::books::{rgtsec};
        let all:Vec<StrategyDef>=rgtsec::catalogue().into_iter().collect();
        for id in ["rgt_taylor"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Murray Ruggiero held ----
    // ---- Dennis Meyers held (2026-10-26, lane B) ----
    #[test]
    fn meyers_held_rules_have_plain_card_reasons() {
        use crate::books::{dmadr, dmadw, dmtad, dmtbb, dmtfly, dmvrs, thnhl}; // lane PB: dmtad_turbo admitted with the NYSE new highs/lows; the NYSE-breadth cards stay US-only (+ lane PF)
        for d in dmtad::catalogue().into_iter().chain(dmtfly::catalogue()).chain(thnhl::catalogue()).chain(dmadr::catalogue()).chain(dmadw::catalogue()).chain(dmvrs::catalogue()).chain(dmtbb::catalogue()) {
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(&d) && held_reason(d.id).is_none(),"{}",d.id);
            if d.id.ends_with("_nse") {assert!(crate::gate::get(d.id).is_some_and(|g|g.allowed.is_none()),"{}",d.id);continue;} // lane CV6 Q9: the NSE twin runs on Indian indices and stocks (NSE_NHNL), US instruments are refused by the missing series
            assert!(crate::gate::get(d.id).is_some_and(|g|g.allowed==Some(&["SPX","SPY","DJI","DIA","NDX","QQQ"][..])),"{}",d.id);
        }
    }
    // ---- end Dennis Meyers held ----
    // ---- Thomas Stridsman held (2026-10-26, lane B) ----
    #[test]
    fn stridsman_held_rules_have_plain_card_reasons() {
        use crate::books::{strmm};
        let all:Vec<StrategyDef>=strmm::catalogue().into_iter().collect();
        for id in ["strmm_rs1", "strmm_rsbands", "strmm_rotation"] { // admitted by lane K51 (EP4, decision #223)
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
        }
    }
    // ---- end Thomas Stridsman held ----
    // ---- Perry Kaufman held (2026-10-26, lane B) ----
    #[test]
    fn kaufmanb_held_rules_have_plain_card_reasons() {
        use crate::books::{kftsm, kfst};
        let all:Vec<StrategyDef>=kftsm::catalogue().into_iter().chain(kfst::catalogue()).collect();
        for id in ["kftsm_pf"] { // kfst_ama admitted (D1-05, decision 186); kftsm_pf admitted by lane K75 (R4 #277 (1): percent box)
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
        }
    }
    // ---- end Perry Kaufman held ----
    // ---- Michael Harris held (2026-10-26, lane B) ----
    #[test]
    fn harrisb_held_rules_have_plain_card_reasons() {
        use crate::books::{mhstp};
        let all:Vec<StrategyDef>=mhstp::catalogue().into_iter().collect();
        for id in ["mhs_sp830825_1", "mhs_sp830120_1", "mhs_sp830330_1"] { // lane K74 (R4 #277): admitted on SPX only, same-day order on minutes
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
            assert!(crate::gate::get(id).is_some_and(|g|g.allowed==Some(&["SPX"][..]) && g.clamp_open),"{id}");
        }
    }
    // ---- end Michael Harris held ----
    // ---- Charles LeBeau held (2026-10-26, lane B) ----
    #[test]
    fn lebeaub_held_rules_have_plain_card_reasons() {
        use crate::books::{lebsp};
        let all:Vec<StrategyDef>=lebsp::catalogue().into_iter().collect();
        for id in ["lebsp_prudent", "lebsp_remarkable"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Charles LeBeau held ----
    // ---- Leslie Payne held (2026-10-26, lane B) ----
    #[test]
    fn payneb_held_rules_have_plain_card_reasons() {
        use crate::books::{lpgap};
        let all:Vec<StrategyDef>=lpgap::catalogue().into_iter().collect();
        for id in ["lpgap_fade"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Leslie Payne held ----
    // ---- Richard L. Weissman held (2026-10-26, lane B) ----
    #[test]
    fn weissmanb_held_rules_have_plain_card_reasons() {
        use crate::books::{rwtlc};
        let all:Vec<StrategyDef>=rwtlc::catalogue().into_iter().collect();
        for id in ["rwtlc_rsix"] { // lane K74 (R4 #277): admitted on SPX only
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && reviewed_cash_rule(d) && held_reason(id).is_none(),"{id}");
            assert!(crate::gate::get(id).is_some_and(|g|g.allowed==Some(&["SPX"][..]) && g.clamp_open),"{id}");
        }
    }
    // ---- end Richard L. Weissman held ----
    // ---- Bruce Babcock held (2026-10-26, lane B) ----
    #[test]
    fn babcock_held_rules_have_plain_card_reasons() {
        use crate::books::{bab80};
        let all:Vec<StrategyDef>=bab80::catalogue().into_iter().collect();
        // R4 #380 (lane K2, 24 Nov 2026): the two stop pages and the short-term system are re-opened on the NSE indices (bab80::ADMISSION_NSE)
        for id in ["bab80_novapr_stop10k", "bab80_novapr_stop5k", "bab80_shortterm"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && held_reason(id).is_none() && bab80::nse_scaled(id) && check(d,"NIFTY 50",false).is_none() && check(d,"NIFTYBANK",false).is_none(),"{id}");
        }
    }
    // ---- end Bruce Babcock held ----
    // ---- Leslie Masonson block (2026-10-25) ----
    #[test]
    fn masonson_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{masmt};
        let all:Vec<StrategyDef>=masmt::catalogue().into_iter().collect();
        let mut want:Vec<&str>=masmt::REVIEWED.iter().copied().collect();
        for id in ["masmt_vakkur_lev_seasonal","masmt_vakkur_lev_all","masmt_pres_lev2","masmt_pres_lbm","masmt_pres_optimal","masmt_merriman_lev","masmt_vl4_lev"] {assert!(!want.contains(&id) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");}
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            if matches!(d.id,"masmt_above200"|"masmt_above10w") { // R4 #814 (4): New York close signal
                for t in ["SPY","QQQ","DJI"] {assert!(check(d,t,false).is_none(),"{} {t}",d.id);}
                for (t,stock) in [("NIFTY 50",false),("RELIANCE",true)] {assert!(check(d,t,stock).is_some(),"{} {t}",d.id);}
                continue;
            }
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Leslie Masonson block ----
    // ---- Art Collins block (2026-10-25) ----
    #[test]
    fn collins_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{acbff};
        let all:Vec<StrategyDef>=acbff::catalogue().into_iter().collect();
        let mut want:Vec<&str>=acbff::REVIEWED.iter().copied().collect();
        assert!(!want.contains(&"acbff_forever_long") && held_reason("acbff_forever_long").is_none()); // lane K73 (#276): ADMISSION_SPX
        want.extend(acbff::SPX_PTS); // SPX only through the gate list
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // Ch 31-39 minute ids: intraday EP (K39), own test
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Art Collins block ----
    // ---- Dave Gagné block (2026-10-26, lane B) ----
    #[test]
    fn dgagne_review_admits_exact_ids() {
        use crate::books::{dgtmp};
        let all:Vec<StrategyDef>=dgtmp::catalogue().into_iter().collect();
        let mut want:Vec<&str>=dgtmp::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|dgagne_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
            assert!(check(d,"RELIANCE",true).is_some(),"{}",d.id);
        }
    }
    // ---- end Dave Gagné block ----
    // ---- Walter T. Downs block (2026-10-26, lane B) ----
    #[test]
    fn downs_review_admits_exact_ids() {
        use crate::books::{wtdfg, wtdtt};
        let all:Vec<StrategyDef>=wtdfg::catalogue().into_iter().chain(wtdtt::catalogue()).collect();
        let mut want:Vec<&str>=wtdfg::REVIEWED.iter().chain(wtdtt::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|downs_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            let us_only=wtdtt::US_ONLY.contains(&d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).is_some(),us_only,"{} {t}",d.id);}
            if !us_only {assert!(check(d,"AAPL",true).is_none(),"{}",d.id);} assert_eq!(check(d,"RELIANCE",true).is_some(),us_only,"{}",d.id);
        }
    }
    // ---- end Walter T. Downs block ----
    // ---- overnight K2 block (2026-10-29) ----
    #[test]
    fn k2_review_admits_exact_ids() {
        use crate::books::{djcs, dwsr, essw5, slmma};
        let all:Vec<StrategyDef>=slmma::catalogue().into_iter().chain(dwsr::catalogue()).chain(djcs::catalogue()).chain(essw5::catalogue()).collect();
        let mut want:Vec<&str>=slmma::REVIEWED.iter().chain(dwsr::REVIEWED.iter()).chain(djcs::REVIEWED.iter()).chain(essw5::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|k2_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(policy(d).market_adaptation,"{}",d.id);assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            if d.book=="dwsr" {
                assert_eq!(policy(d).requirement,"etf_or_stock");
                for t in ["SPY","QQQ"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
                for t in ["SPX","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
                assert!(check(d,"RELIANCE",true).is_some(),"{}",d.id);
                assert!(check_native(d,"AAPL",&NativeEvidence::us_test_fixture()).is_some_and(|i|i.note.contains("#208")),"{}",d.id); // #166/#208: withheld on US stocks
            } else {
                assert_eq!(policy(d).requirement,"index_etf_or_stock");
                for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
                assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
            }
        }
    }
    // ---- end overnight K2 block ----
    // ---- day lane A2 block (2026-10-30) ----
    #[test]
    fn a2_review_admits_exact_ids() {
        use crate::books::{mdstm, rdhft, vrsdd};
        let all:Vec<StrategyDef>=vrsdd::catalogue().into_iter().chain(rdhft::catalogue()).chain(mdstm::catalogue()).collect();
        let mut want:Vec<&str>=vrsdd::REVIEWED.iter().chain(rdhft::REVIEWED.iter()).chain(mdstm::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|a2_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end day lane A2 block ----
    // ---- titles K1 block (2026-10-30) ----
    #[test]
    fn tk1_review_admits_exact_ids() {
        use crate::books::{nkms, tlsuc};
        let all:Vec<StrategyDef>=nkms::catalogue().into_iter().chain(tlsuc::catalogue()).collect();
        let mut want:Vec<&str>=nkms::REVIEWED.iter().chain(tlsuc::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|tk1_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end titles K1 block ----
    // ---- Lane C singles block (2026-10-29, lane C) ----
    #[test]
    fn lanec_review_admits_exact_ids() {
        use crate::books::{cbpst, palets, sprfs};
        let all:Vec<StrategyDef>=palets::catalogue().into_iter().chain(sprfs::catalogue()).chain(cbpst::catalogue()).collect();
        let mut want:Vec<&str>=palets::REVIEWED_LANEC.iter().chain(sprfs::REVIEWED_LANEC).chain(cbpst::REVIEWED_LANEC).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|lanec_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(d.status==crate::connors::Status::Live,"{}",d.id);
            assert!(policy(d).market_adaptation,"{}",d.id);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            if d.id=="cbpst_n" {assert_eq!(policy(d).requirement,"individual_stock");for t in ["SPY","SPX","NIFTY 50"] {assert!(check(d,t,false).is_some(),"{t}");} continue;}
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            if lc_palets_reviewed(d) || (lc_cbpst_reviewed(d) && d.id!="cbpst_v") {
                for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).map(|i|i.status),Some("needs_data"),"{} {t}",d.id);}
                assert!(check(d,"RELIANCE",true).is_some(),"{}",d.id);
            } else {
                for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
                assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
            }
        }
    }
    // ---- end Lane C singles block ----
    // ---- Lane C2 singles block (2026-10-29, lane C) ----
    #[test]
    fn lanec2_review_admits_exact_ids() {
        use crate::books::agtsic;
        let all:Vec<StrategyDef>=agtsic::catalogue().into_iter().collect();
        let mut want:Vec<&str>=agtsic::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|lanec2_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(d.status==crate::connors::Status::Live,"{}",d.id);
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            if d.id=="agtsic_expiry" {
                for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).map(|i|i.status),Some("needs_data"),"{} {t}",d.id);}
                assert!(check(d,"RELIANCE",true).is_some(),"{}",d.id);
            } else {
                for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
                assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
            }
        }
    }
    #[test]
    fn lc3_review_admits_exact_ids() {
        use crate::books::{cfwtab,bsichi,ggcharts,awcpf,astk3,krgann,mdssc,mcdpms,tscb2};
        let all:Vec<StrategyDef>=cfwtab::catalogue().into_iter().chain(bsichi::catalogue()).chain(ggcharts::catalogue()).chain(awcpf::catalogue()).chain(astk3::catalogue()).chain(krgann::catalogue()).chain(mdssc::catalogue()).chain(mcdpms::catalogue()).chain(tscb2::catalogue()).collect();
        let mut want:Vec<&str>=[cfwtab::REVIEWED,bsichi::REVIEWED,ggcharts::REVIEWED,awcpf::REVIEWED,astk3::REVIEWED,krgann::REVIEWED,mdssc::REVIEWED,mcdpms::REVIEWED,tscb2::REVIEWED].concat();
        let mut admitted:Vec<&str>=all.iter().filter(|d|lanec2_reviewed(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(d.status==crate::connors::Status::Live,"{}",d.id);
            if d.id=="ggcharts_stoch5" { assert_eq!(policy(d).requirement,"declared_index_timing"); continue; } // five-minute card
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            if !(matches!(d.book,"awcpf"|"mdssc") || d.id=="tscb2_smash") {assert!(check(d,"AAPL",true).is_none(),"{}",d.id);}
            if matches!(d.book,"awcpf"|"mdssc") || d.id=="tscb2_smash" {
                for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).map(|i|i.status),Some("needs_data"),"{} {t}",d.id);}
                assert!(check(d,"RELIANCE",true).is_some(),"{}",d.id);
            } else {
                for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
                assert!(check(d,"RELIANCE",true).is_none(),"{}",d.id);
            }
        }
        for id in ["cfwtab_rangeleader","krgann_pro","tscb2_balloon"] /* astk3_outside admitted: lane R2A, R4 #297 */ {assert!(!all.iter().any(|d|d.id==id && lanec2_reviewed(d)),"{id}");}
    }
    // ---- end Lane C2 singles block ----
    // ---- Lane A newsletters block (2026-10-26, lane B) ----
    #[test]
    fn la_newsletters_review_admits_exact_ids() {
        use crate::books::{mrina, tsx, jrfsp, bpqst, wmmts};
        let all:Vec<StrategyDef>=mrina::catalogue().into_iter().chain(tsx::catalogue()).chain(jrfsp::catalogue()).chain(bpqst::catalogue()).chain(wmmts::catalogue()).collect();
        let mut want:Vec<&str>=mrina::REVIEWED_LANEA.iter().chain(tsx::REVIEWED_LANEA.iter()).chain(jrfsp::REVIEWED_LANEA.iter()).chain(bpqst::REVIEWED_LANEA.iter()).chain(wmmts::REVIEWED_LANEA.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::mrina::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Lane A newsletters block ----
    // ---- Lane A vendor1 held (2026-10-26, lane B) ----
    #[test]
    fn la_vendor1_held_rules_have_plain_card_reasons() {
        use crate::books::{gunsl};
        let all:Vec<StrategyDef>=gunsl::catalogue().into_iter().collect();
        for id in ["gunsl_gunslinger"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Lane A vendor1 held ----
    // ---- Lane A vendor1 block (2026-10-26, lane B) ----
    #[test]
    fn la_vendor1_review_admits_exact_ids() {
        use crate::books::{tscom, alfar, axsym, barra, ltcoat, pwadcs, ltsfut, qsfund, rvecl};
        let all:Vec<StrategyDef>=tscom::catalogue().into_iter().chain(alfar::catalogue()).chain(axsym::catalogue()).chain(barra::catalogue()).chain(ltcoat::catalogue()).chain(pwadcs::catalogue()).chain(ltsfut::catalogue()).chain(qsfund::catalogue()).chain(rvecl::catalogue()).collect();
        let mut want:Vec<&str>=tscom::REVIEWED_LANEA.iter().chain(alfar::REVIEWED_LANEA.iter()).chain(axsym::REVIEWED_LANEA.iter()).chain(barra::REVIEWED_LANEA.iter()).chain(ltcoat::REVIEWED_LANEA.iter()).chain(pwadcs::REVIEWED_LANEA.iter()).chain(ltsfut::REVIEWED_LANEA.iter()).chain(qsfund::REVIEWED_LANEA.iter()).chain(rvecl::REVIEWED_LANEA.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::tscom::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Lane A vendor1 block ----
    // ---- Lane A vendor2 held (2026-10-26, lane B) ----
    #[test]
    fn la_vendor2_held_rules_have_plain_card_reasons() {
        use crate::books::{bfm2c};
        let all:Vec<StrategyDef>=bfm2c::catalogue().into_iter().collect();
        for id in ["bfm2c_es"] {
            let d=all.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"));
            assert!(d.status==crate::connors::Status::Live && !reviewed_cash_rule(d) && held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
    }
    // ---- end Lane A vendor2 held ----
    // ---- Lane A vendor2 block (2026-10-26, lane B) ----
    #[test]
    fn la_vendor2_review_admits_exact_ids() {
        use crate::books::{sktbw, dtwxp, tchnl, jhsto, bfmmx, tcsyn, tttt1, msmom, mxswg, tltdr};
        let all:Vec<StrategyDef>=sktbw::catalogue().into_iter().chain(dtwxp::catalogue()).chain(tchnl::catalogue()).chain(jhsto::catalogue()).chain(bfmmx::catalogue()).chain(tcsyn::catalogue()).chain(tttt1::catalogue()).chain(msmom::catalogue()).chain(mxswg::catalogue()).chain(tltdr::catalogue()).collect();
        let mut want:Vec<&str>=sktbw::REVIEWED_LANEA.iter().chain(dtwxp::REVIEWED_LANEA.iter()).chain(tchnl::REVIEWED_LANEA.iter()).chain(jhsto::REVIEWED_LANEA.iter()).chain(bfmmx::REVIEWED_LANEA.iter()).chain(tcsyn::REVIEWED_LANEA.iter()).chain(tttt1::REVIEWED_LANEA.iter()).chain(msmom::REVIEWED_LANEA.iter()).chain(mxswg::REVIEWED_LANEA.iter()).chain(tltdr::REVIEWED_LANEA.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::sktbw::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Lane A vendor2 block ----
    // ---- Lane A elmtrader held (2026-10-26, lane B) ----
    #[test]
    fn la_elmtrader_held_rules_have_plain_card_reasons() {
        use crate::books::{bcsts, elmts4};
        let all:Vec<StrategyDef>=bcsts::catalogue().into_iter().chain(elmts4::catalogue()).collect();
        // lane R2E (R4 #297): the bcsts Latch same-bar rule is a labelled reading; admitted by bcsts::ADMISSION
        for id in ["bcsts_a2", "bcsts_a4", "bcsts_a11"] {
            let d=all.iter().find(|d|d.id==id).unwrap();
            assert!(reviewed_cash_rule(d) && held_reason(id).is_none() && metadata_json(d).contains("declared_application"),"{id}");
        }
        // lane K73 (R4 #276 (1), #71): elmts4_first_day admitted on DJI only (elmts4::ADMISSION_DJI + gate allowed [DJI])
        let d=all.iter().find(|d|d.id=="elmts4_first_day").unwrap();
        assert!(reviewed_cash_rule(d) && held_reason(d.id).is_none() && crate::gate::get(d.id).is_some_and(|g|g.allowed==Some(&["DJI"][..])));
    }
    // ---- end Lane A elmtrader held ----
    // ---- Lane A elmtrader block (2026-10-26, lane B) ----
    #[test]
    fn la_elmtrader_review_admits_exact_ids() {
        use crate::books::{mjthir, pwabal, jwbent, fcfail, kfaber, mstt, ts247, fsi23};
        let all:Vec<StrategyDef>=mjthir::catalogue().into_iter().chain(pwabal::catalogue()).chain(jwbent::catalogue()).chain(fcfail::catalogue()).chain(kfaber::catalogue()).chain(mstt::catalogue()).chain(ts247::catalogue()).chain(fsi23::catalogue()).collect();
        let mut want:Vec<&str>=mjthir::REVIEWED_LANEA.iter().chain(pwabal::REVIEWED_LANEA.iter()).chain(jwbent::REVIEWED_LANEA.iter()).chain(fcfail::REVIEWED_LANEA.iter()).chain(kfaber::REVIEWED_LANEA.iter()).chain(mstt::REVIEWED_LANEA.iter()).chain(ts247::REVIEWED_LANEA.iter()).chain(fsi23::REVIEWED_LANEA.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::mjthir::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Lane A elmtrader block ----
    // ---- Headley block (2026-10-25) ----
    #[test]
    fn headley_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{phbt, phbttk};
        let all:Vec<StrategyDef>=phbt::catalogue().into_iter().chain(phbttk::catalogue()).collect();
        let mut want:Vec<&str>=phbt::REVIEWED.iter().chain(phbttk::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !crate::books::phbttk::reviewed_k30(d.id) && !phbt::REVIEWED_I1.contains(&d.id)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Headley block ----
    // ---- Gettess block (2026-10-25) ----
    #[test]
    fn gettess_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{lg3k, lgtt30, lgsc};
        let all:Vec<StrategyDef>=lg3k::catalogue().into_iter().chain(lgtt30::catalogue()).chain(lgsc::catalogue()).collect();
        let mut want:Vec<&str>=lg3k::REVIEWED.iter().chain(lgtt30::REVIEWED.iter()).chain(lgsc::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Gettess block ----
    // ---- Primo block (2026-10-25) ----
    #[test]
    fn primo_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{pstc, pstc08, prap2};
        let all:Vec<StrategyDef>=pstc::catalogue().into_iter().chain(pstc08::catalogue()).chain(prap2::catalogue()).collect();
        let mut want:Vec<&str>=pstc::REVIEWED.iter().chain(pstc08::REVIEWED.iter()).chain(prap2::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Primo block ----
    // ---- Meyers block (2026-10-25) ----
    #[test]
    fn meyers_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{dmast, dmst2};
        let all:Vec<StrategyDef>=dmast::catalogue().into_iter().chain(dmst2::catalogue()).collect();
        let mut want:Vec<&str>=dmast::REVIEWED.iter().chain(dmst2::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Meyers block ----
    // ---- Krutsinger block (2026-10-25) ----
    #[test]
    fn krutsinger_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{jkbwts, jkbk, upg18};
        let all:Vec<StrategyDef>=jkbwts::catalogue().into_iter().chain(jkbk::catalogue()).chain(upg18::catalogue()).collect();
        let mut want:Vec<&str>=jkbwts::REVIEWED.iter().chain(jkbk::REVIEWED.iter()).chain(upg18::REVIEWED.iter()).copied().collect();
        want.push("upg18_gearshift"); // re-opened 2 Nov 2026 (lane K20): its own entry upg18::ADMISSION_GEARSHIFT, same checks
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // intraday wave 2b: minute-path ids have their own test
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Krutsinger block ----
    // ---- Stendahl block (2026-10-25) ----
    #[test]
    fn stendahl_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{rinadz, hwdti};
        let all:Vec<StrategyDef>=rinadz::catalogue().into_iter().chain(hwdti::catalogue()).collect();
        let mut want:Vec<&str>=rinadz::REVIEWED.iter().chain(hwdti::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Stendahl block ----
    // ---- Boucher block (2026-10-25) ----
    #[test]
    fn boucher_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{mbhfe, mbsot};
        let all:Vec<StrategyDef>=mbhfe::catalogue().into_iter().chain(mbsot::catalogue()).collect();
        let mut want:Vec<&str>=mbhfe::REVIEWED.iter().chain(mbsot::REVIEWED.iter()).copied().collect();
        // the ten SD:5 / GTI pattern ids are admitted on the NSE indices only by mbsot::ADMISSION_NSE (lane K2, R4 #380), not by this block
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !mbsot::nse_pattern(d.id)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Boucher block ----
    // ---- Dunnigan block (2026-10-25) ----
    #[test]
    fn dunnigan_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{wdnbp, wdgig};
        let all:Vec<StrategyDef>=wdnbp::catalogue().into_iter().chain(wdgig::catalogue()).collect();
        let mut want:Vec<&str>=wdnbp::REVIEWED.iter().chain(wdgig::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Dunnigan block ----
    // ---- Katsanos block (2026-10-25) ----
    #[test]
    fn katsanos_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{mkits, mkfve};
        let all:Vec<StrategyDef>=mkits::catalogue().into_iter().chain(mkfve::catalogue()).collect();
        let mut want:Vec<&str>=mkits::REVIEWED.iter().chain(mkits::REVIEWED_RS).chain(mkfve::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !crate::books::mkits::GOLD_DXY.contains(&d.id)).map(|d|d.id).collect(); // lane K1: the GLD-only gold/DXY cards are admitted by mkits::ADMISSION_GOLD_DXY
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Katsanos block ----
    // ---- Pardo block (2026-10-25) ----
    #[test]
    fn pardo_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{rpdt, rpeo};
        let all:Vec<StrategyDef>=rpdt::catalogue().into_iter().chain(rpeo::catalogue()).collect();
        let mut want:Vec<&str>=rpdt::REVIEWED.iter().chain(rpeo::REVIEWED.iter()).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Pardo block ----
    // ---- Lakonishok block (2026-10-25) ----
    #[test]
    fn lakonishok_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{bllstr};
        let all:Vec<StrategyDef>=bllstr::catalogue().into_iter().collect();
        let mut want:Vec<&str>=bllstr::REVIEWED.iter().copied().chain(["bllstr_vma_1_50_0","bllstr_fma_1_50_0"]).collect(); // + the 15 Oct pair
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|bllstr::reviewed(d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Lakonishok block ----
    // ---- BWilliams block (2026-10-24) ----
    #[test]
    fn bwilliams_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{bwntd,bwtc1,bwtc2};
        let all:Vec<StrategyDef>=bwntd::catalogue().into_iter().chain(bwtc1::catalogue()).chain(bwtc2::catalogue()).collect();
        let mut want:Vec<&str>=bwntd::REVIEWED.iter().chain(bwtc1::REVIEWED).chain(bwtc2::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end BWilliams block ----
    // ---- Stridsman block (2026-10-24) ----
    #[test]
    fn stridsman_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{strtw,strmm};
        let all:Vec<StrategyDef>=strtw::catalogue().into_iter().chain(strmm::catalogue()).collect();
        let mut want:Vec<&str>=strtw::REVIEWED.iter().chain(strmm::REVIEWED).chain(strmm::REVIEWED_RS).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Stridsman block ----
    // ---- Weissman block (2026-10-24) ----
    #[test]
    fn weissman_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{rwmts,rwtlc};
        let all:Vec<StrategyDef>=rwmts::catalogue().into_iter().chain(rwtlc::catalogue()).collect();
        let mut want:Vec<&str>=rwmts::REVIEWED.iter().chain(rwtlc::REVIEWED).copied().collect();
        want.extend(rwmts::SPX_PTS); // lane K66 (#262): ADMISSION_SPX, SPX only through the gate list
        want.extend(rwtlc::SPX_PTS); // lane K74 (#277): rwtlc::ADMISSION_SPX, SPX only through the gate list
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !intraday_p1(d)).map(|d|d.id).collect(); // the ch.5 minute rules: intraday EP block (lane K53)
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Weissman block ----
    // ---- Lydon block (2026-10-24) ----
    #[test]
    fn lydon_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{lydetf,lydpes};
        let all:Vec<StrategyDef>=lydetf::catalogue().into_iter().chain(lydpes::catalogue()).collect();
        let mut want:Vec<&str>=lydetf::REVIEWED.iter().chain(lydpes::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Lydon block ----
    // ---- Landry block (2026-10-24) ----
    #[test]
    fn landry_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{dlost,dl10b};
        let all:Vec<StrategyDef>=dlost::catalogue().into_iter().chain(dl10b::catalogue()).collect();
        let mut want:Vec<&str>=dlost::REVIEWED.iter().chain(dl10b::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) { if crate::intraday_ep6::held_note(d.id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            let us_only=LANDRY_US_ONLY.contains(&d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some()||(d.id=="dlost_micro_cup"&&t=="QQQ"),"{} {t}",d.id);} // K62 #243 (c); R4 #1245 (5)
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).is_some(),us_only,"{} {t}",d.id);}
            // check() has no market for a native stock (treated as non-US); the served path uses the stock's real market
            if !us_only {assert!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none(),"{}",d.id);}
        }
    }
    // ---- end Landry block ----
    // ---- Pruitt block (2026-10-24) ----
    #[test]
    fn pruitt_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{pbwts,putg};
        let all:Vec<StrategyDef>=pbwts::catalogue().into_iter().chain(putg::catalogue()).chain(crate::books::putgm::catalogue().into_iter().filter(|d|putg::reviewed(d.id))).collect();
        let mut want:Vec<&str>=pbwts::REVIEWED.iter().chain(putg::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // intraday wave 2b: minute-path ids have their own test
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"].into_iter().filter(|t|d.id!="putg_bollinger_a"||!t.starts_with("NIFTY")) {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!(d.id=="putg_bollinger_a" || (check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Pruitt block ----
    // ---- Hirsch block (2026-10-24) ----
    #[test]
    fn hirsld_labor_week_runs_on_us_indices_only() {
        let d=crate::books::hirsld::catalogue().remove(0);
        for t in ["SPY","QQQ","DIA","DJI",crate::futures::DOW_TICKER,crate::futures::SPX_TICKER] {assert!(check(&d,t,false).is_none(),"{t}");}
        for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(&d,t,false).is_some_and(|i|i.note.contains("Labor Day")),"{t}");}
    }
    #[test]
    fn hirsch_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{hsta};
        let all:Vec<StrategyDef>=hsta::catalogue().into_iter().collect();
        let mut want:Vec<&str>=hsta::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            // R4 #1019: the sector windows are index-only
            if d.id=="hsta_sector" { assert_eq!(policy(d).requirement,"index"); continue; }
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            let us_only=HIRSCH_US_ONLY.contains(&d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).is_some(),us_only,"{} {t}",d.id);}
            // check() has no market for a native stock (treated as non-US); the served path uses the stock's real market
            if !us_only {assert!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none(),"{}",d.id);}
        }
    }
    // ---- end Hirsch block ----
    // ---- Bandy block (2026-10-24) ----
    #[test]
    fn bandy_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{hbqts,hbiab};
        let all:Vec<StrategyDef>=hbqts::catalogue().into_iter().chain(hbiab::catalogue()).collect();
        let mut want:Vec<&str>=hbqts::REVIEWED.iter().chain(hbiab::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::hbqts::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Bandy block ----
    // ---- Kestner block (2026-10-24) ----
    #[test]
    fn kestner_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{lkqts,lkcpt};
        let all:Vec<StrategyDef>=lkqts::catalogue().into_iter().chain(lkcpt::catalogue()).collect();
        let mut want:Vec<&str>=lkqts::REVIEWED.iter().chain(lkcpt::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::lkqts::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Kestner block ----
    // ---- Sperandeo block (2026-10-24) ----
    #[test]
    fn sperandeo_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{svtvc,svmws};
        let all:Vec<StrategyDef>=svtvc::catalogue().into_iter().chain(svmws::catalogue()).collect();
        let mut want:Vec<&str>=svtvc::REVIEWED.iter().chain(svmws::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Sperandeo block ----
    // ---- Gregoriou block (2026-10-24) ----
    #[test]
    fn gregoriou_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::gregoriou as g;
        let all=g::catalogue();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        let mut w=g::REVIEWED.to_vec();admitted.sort();w.sort();assert_eq!(admitted,w);
        // R4 #1231: these three have their own market (commodity futures; the CPPI pair), not the index/ETF/stock application.
        for (id,want) in [("ggeai_mom_3_6_12","futures"),("ggeai_weather_short","futures"),("ggeai_cppi","etf")] {assert_eq!(policy(all.iter().find(|d|d.id==id).unwrap()).requirement,want,"{id}");}
        for d in all.iter().filter(|d|g::reviewed(d.id)&&!matches!(d.id,"ggeai_mom_3_6_12"|"ggeai_weather_short"|"ggeai_cppi")) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
        assert!(!reviewed_cash_rule(&def("ggth_dmaco","mpts")));
    }
    // ---- end Gregoriou block ----
    // ---- Crisp block (2026-10-24) ----
    #[test]
    fn crisp_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{mccic,mcmts,mcstis};
        let all:Vec<StrategyDef>=mccic::catalogue().into_iter().chain(mcmts::catalogue()).chain(mcstis::catalogue()).collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        admitted.sort();assert_eq!(admitted,mccic::REVIEWED);
        for d in all.iter().filter(|d|mccic::reviewed(d.id)) {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Crisp block ----
    // ---- DeMark block (2026-10-24) ----
    #[test]
    fn demark_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{tdwb,tdnsta,tdnmtt};
        let all:Vec<StrategyDef>=tdwb::catalogue().into_iter().chain(tdnsta::catalogue()).chain(tdnmtt::catalogue()).collect();
        let mut want:Vec<&str>=tdwb::REVIEWED.iter().chain(tdnsta::REVIEWED).chain(tdnmtt::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::tdwb::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end DeMark block ----
    // ---- Kroll block (2026-10-24) ----
    #[test]
    fn kroll_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{skdab};
        let all:Vec<StrategyDef>=skdab::catalogue().into_iter().collect();
        let mut want:Vec<&str>=skdab::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::skdab::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Kroll block ----
    // ---- Kaeppel block (2026-10-24) ----
    #[test]
    fn kaeppel_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{kpss};
        let all:Vec<StrategyDef>=kpss::catalogue().into_iter().collect();
        let mut want:Vec<&str>=kpss::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::kpss::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            let us_only=kpss::US_ONLY.contains(&d.id)&&!kpss::INDIA_CLOSURE.contains(&d.id); // R4 #364
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c)
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).is_some(),us_only,"{} {t}",d.id);}
            assert_eq!(check(d,"RELIANCE",true).is_some(),us_only,"{}",d.id);
        }
    }
    // ---- end Kaeppel block ----
    #[test]
    fn investools_dollar_exits_run_on_us_instruments_only() {
        for d in crate::books::itatw::catalogue() {
            let us_only=crate::books::itatw::US_ONLY.contains(&d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI"] {assert!(check(&d,t,false).is_none(),"{} {t}",d.id);}
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(&d,t,false).is_some(),us_only,"{} {t}",d.id);}
            assert_eq!(check(&d,"RELIANCE",true).is_some(),us_only,"{}",d.id);
        }
    }
    #[test]
    fn fosback_seasonality_runs_on_us_and_indian_instruments() { // R4 #364: India on derived NSE closures
        for d in crate::books::nfsml::catalogue() {
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(&d,t,false).is_none(),"{} {t}",d.id);}
            assert!(check(&d,"RELIANCE",true).is_none(),"{}",d.id);
        }
    }
    // ---- Hamon block (2026-10-24) ----
    #[test]
    fn hamon_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{jhbct};
        let all:Vec<StrategyDef>=jhbct::catalogue().into_iter().collect();
        let mut want:Vec<&str>=jhbct::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::jhbct::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Hamon block ----
    // ---- Toghraie block (2026-10-24) ----
    #[test]
    fn toghraie_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{rgtsec};
        let all:Vec<StrategyDef>=rgtsec::catalogue().into_iter().collect();
        let mut want:Vec<&str>=rgtsec::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::rgtsec::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Toghraie block ----
    // ---- Harris block (2026-10-24) ----
    #[test]
    fn harris_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{mhpst,mhart};
        let all:Vec<StrategyDef>=mhpst::catalogue().into_iter().chain(mhart::catalogue()).collect();
        let mut want:Vec<&str>=mhpst::REVIEWED.iter().chain(mhart::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::mhpst::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Harris block ----
    // ---- Etzkorn block (2026-10-24) ----
    #[test]
    fn etzkorn_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{metwo};
        let all:Vec<StrategyDef>=metwo::catalogue().into_iter().collect();
        let mut want:Vec<&str>=metwo::REVIEWED.iter().copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::metwo::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Etzkorn block ----
    // ---- LeBeau block (2026-10-24) ----
    #[test]
    fn lebeau_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{lebcafm,lebtc,lebtcb,lebws};
        let all:Vec<StrategyDef>=lebcafm::catalogue().into_iter().chain(lebtc::catalogue()).chain(lebtcb::catalogue()).chain(lebws::catalogue()).collect();
        let mut want:Vec<&str>=lebcafm::REVIEWED.iter().chain(lebtc::REVIEWED).chain(lebtcb::REVIEWED).chain(lebws::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::lebcafm::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end LeBeau block ----
    // ---- Person block (2026-10-24) ----
    #[test]
    fn person_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{jperson,hcta};
        let all:Vec<StrategyDef>=jperson::catalogue().into_iter().chain(hcta::catalogue()).collect();
        let mut want:Vec<&str>=jperson::REVIEWED.iter().chain(hcta::REVIEWED).copied().filter(|i|!crate::intraday_ep::K6_SPY.contains(i)).collect(); // the minute day trades are admitted by the intraday block, checked below
        let mut admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d) && !hcta::GOLD_GLD.contains(&d.id) && !crate::intraday_ep::K6_SPY.contains(&d.id)).map(|d|d.id).collect(); // lane K74: hcta::ADMISSION_GLD (GLD only)
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|matches!(d.id,"jpcgt_p3t"|"jpcgt_fri1030")) {
            assert!(check(d,"SPY",false).is_none(),"{}",d.id);
            for t in ["QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
        }
        for d in all.iter().filter(|d|d.book=="jpcppt" && crate::intraday_ep::K6_SPY.contains(&d.id)) { // R4 #1197 day trades: SPY and NIFTY futures
            for t in ["SPY","NIFTY 50"] {assert!(check(d,t,false).is_none(),"{} {t} {:?}",d.id,check(d,t,false).map(|i|i.note));}
            for t in ["QQQ","SPX","NDX","DJI","NIFTYBANK"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
        }
        for t in ["QQQ","SPX","NIFTY 50"] {assert!(check(all.iter().find(|d|d.id=="jpcppt_cot").unwrap(),t,false).is_some(),"{t}");}
        for d in all.iter().filter(|d|want.contains(&d.id) && d.id!="jpcppt_cot") {
            assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Person block ----
    // ---- Kaufman block (2026-10-24) ----
    #[test]
    fn kaufman_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{kfgei,kfbpm,kfst,kfcd,kftsm};
        let all:Vec<StrategyDef>=kfgei::catalogue().into_iter().chain(kfbpm::catalogue()).chain(kfst::catalogue()).chain(kfcd::catalogue()).chain(kftsm::catalogue()).collect();
        let mut want:Vec<&str>=kfgei::REVIEWED.iter().chain(kfbpm::REVIEWED).chain(kfst::REVIEWED).chain(kfcd::REVIEWED).chain(kftsm::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::kfgei::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Kaufman block ----
    // ---- Appel block (2026-10-24) ----
    #[test]
    fn appel_review_admits_exact_ids_on_indices_etfs_and_stocks() {
        use crate::books::{apta,apmacd,apwms,apsmts,apoi};
        let all:Vec<StrategyDef>=apta::catalogue().into_iter().chain(apmacd::catalogue()).chain(apwms::catalogue()).chain(apsmts::catalogue()).chain(apoi::catalogue()).collect();
        let mut want:Vec<&str>=apta::REVIEWED.iter().chain(apmacd::REVIEWED).chain(apwms::REVIEWED).chain(apsmts::REVIEWED).chain(apoi::REVIEWED).copied().collect();
        let mut admitted:Vec<&str>=all.iter().filter(|d|(crate::books::apta::ADMISSION.reviewed)(d)).map(|d|d.id).collect();
        admitted.sort();want.sort();assert_eq!(admitted,want);
        for d in all.iter().filter(|d|want.contains(&d.id)) {
            if matches!(d.id,"apwms_ma10_nyse"|"apwms_osc10_28"|"apwms_nvi1200") || apwms::HALF_HOUR.contains(&d.id) {continue;} // R4 #814 / #1304: US only, own test in books/apwms.rs
            assert!(reviewed_cash_rule(d),"{}",d.id);assert_eq!(policy(d).requirement,"index_etf_or_stock","{}",d.id);assert!(policy(d).market_adaptation);
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
    }
    // ---- end Appel block ----
    // ---- Joe Ross block (authors/ross admission, 2026-10-23) ----
    #[test]
    fn joe_ross_reviewed_rules_run_on_indices_etfs_and_stocks_and_references_stay_held() {
        use crate::books::{joe_ross,joe_ross_rules as jr};
        let cat:Vec<_>=jr::catalogue().into_iter().filter(|d|d.status==crate::connors::Status::Live).collect();
        assert_eq!(cat.len(),jr::REVIEWED.len());
        for d in &cat { if crate::intraday_ep6::held_note(d.id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            let p=policy(d);
            assert_eq!((p.requirement,p.allowed_types,p.market_adaptation),("index_etf_or_stock",&["index","etf","individual_stock"][..],true),"{}",d.id);
            assert!(p.source_basis.contains("declared application"),"{}",d.id);
            let ep6=|t:&str| crate::intraday_ep6::held_note(d.id,t).is_some(); // K63 #243 (c): jr_zulu publishes the minute window only
            for t in ["SPX","NDX","DJI","SPY","QQQ","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||ep6(t),"{} {t}",d.id);}
            for t in ["AAPL","RELIANCE"] {assert!(check(d,t,true).is_none()||ep6(t),"{} {t}",d.id);}
        }
        for d in joe_ross::catalogue() {
            assert_eq!(policy(&d).requirement,"source_review_required","{}",d.id);
            assert!(check(&d,"SPX",false).is_some_and(|i|i.status=="not_testable"),"{}",d.id);
        }
    }
    // ---- end Joe Ross block ----
    #[test]
    fn exact_protected_elder_account_requires_actual_stocks_and_never_inherits(){
        let d=def("elcim_impulse","elcim");assert!(reviewed_cash_rule(&d));assert_eq!(policy(&d).allowed_types,&["index","etf","individual_stock"]);assert_eq!(policy(&d).execution_scope,"single_symbol_source_account");
        assert!(check(&d,"RELIANCE",true).is_none());assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
        for tk in ["NIFTY 50","SPX","SPY","QQQ"]{assert!(check(&d,tk,false).is_none());}
        assert!(check(&d,"RELIANCE",false).is_some());
        assert!(!reviewed_cash_rule(&def("elcim_impulse","other")));
        for id in ["elcim_fi2","elcim_new"]{let d=def(id,"elcim");assert!(!reviewed_cash_rule(&d));assert_eq!(policy(&d).requirement,"source_review_required");}
    }
    #[test]
    fn reviewed_burns_keys_require_real_stocks_without_opening_other_methods() {
        for id in ["sbma_sma50_long","sbma_x_5s20s"] {
            let d=def(id,"sbma");assert!(reviewed_cash_rule(&d));
            assert!(check(&d,"RELIANCE",true).is_none());
            assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            for symbol in ["NIFTY 50","SPY"] {assert!(check(&d,symbol,false).is_none());}
            assert!(check(&d,"RELIANCE",false).is_some());
            assert!(metadata_json(&d).contains("\"source_performance_reproduced\":false"));
            assert!(!reviewed_cash_rule(&def(id,"other_book")));
        }
        for id in ["sbma_x_10e30e_sar","sbma_new_rule"] {
            let d=def(id,"sbma");assert!(!reviewed_cash_rule(&d));
            assert_eq!(policy(&d).requirement,"source_review_required");
        }
    }
    #[test]
    fn reviewed_bandy_ids_require_real_stocks_and_do_not_open_held_methods() {
        for id in ["hbqts_ma5_25","hbqts_ma1_36","hbqts_limit_entry","hbqts_fixed_interval","hbqts_profit_target","hbqts_entry_id1","hbqts_bb_breakout","hbqts_cgo","hbqts_stoch_rsi","hbqts_dpo","hbqts_dom","hbqts_macd_daily"] {
            let d=def(id,"hbqts");assert!(reviewed_cash_rule(&d));
            assert!(check(&d,"RELIANCE",true).is_none());assert!(check(&d,"AAPL",true).is_none());
            let opened=open_instrument_label(&d).is_some();assert_eq!(opened,!matches!(id,"hbqts_ma5_25"|"hbqts_ma1_36"));
            assert_eq!(check(&d,"NIFTY 50",false).is_none(),opened&&!m3_withdrawn(id,"NIFTY 50"));assert_eq!(check(&d,"SPY",false).is_none(),opened);
        }
        let cmo=def("hbqts_cmo","hbqts");assert!(reviewed_cash_rule(&cmo));assert!(check(&cmo,"SPY",false).is_none());
        assert!(check(&cmo,"NIFTY 50",false).is_none());assert!(check(&cmo,"AAPL",true).is_none());
        // rotation is admitted by the rotation account (SPY calendar, ETF universe), not by the Bandy block
        assert_eq!(policy(&def("hbqts_rotation","hbqts")).requirement,"etf");
        assert!(!reviewed_cash_rule(&def("hbqts_ma5_25","another_book")));
    }
    #[test]
    fn spmt_review_is_exact_and_does_not_admit_stock_or_other_etf_substitutes() {
        for &id in crate::books::spmt::REVIEWED_DAILY {
            let d=def(id,"spmt");
            assert!(reviewed_cash_rule(&d));
            assert!(check(&d,"SPY",false).is_none());
            assert!(check(&d,"NIFTY 50",false).is_none());
            let open=open_all(&d); // open-all 23 Oct 2026: live ids run on stocks and every ETF too
            assert_eq!(check(&d,"AAPL",true).is_none(),open);
            assert_eq!(check(&d,"RELIANCE",true).is_none(),open);
            assert_eq!(check(&d,"QQQ",false).is_none(),open);
            assert!(!reviewed_cash_rule(&def(id,"stc9")));
        }
        for id in ["spmt_multi5","spmt_multi9","spmt_mts","spmt_tick","spmt_dt_gapdown","spmt_dt_unch","spmt_dt_gapup","spmt_future_method"] { // spmt_eom_puts: options phase 2
            assert!(!reviewed_cash_rule(&def(id,"spmt")),"{id}");
            assert!(check(&def(id,"spmt"),"SPY",false).is_some());
        }
    }
    #[test]
    fn spmt_second_admission_is_exact_and_symbol_scoped() {
        use crate::books::spmt;
        let cat=spmt::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)&&!options_p2(d)).map(|d|d.id).collect(); // spmt_eom_puts: options phase 2
        assert_eq!(admitted.len(),spmt::REVIEWED_DAILY.len()+spmt::REVIEWED_AUX.len());
        for &id in spmt::REVIEWED_AUX {
            let d=def(id,"spmt");
            assert_eq!(policy(&d).requirement,if open_all(&d) {"index_etf_or_stock"} else {"declared_index_timing"});assert!(policy(&d).market_adaptation);
            assert!(policy(&d).source_basis.contains("spmt2-admission"));
            for t in ["SPX","SPY"] {assert!(check(&d,t,false).is_none(),"{id} {t}");}
            // NIFTY 50 TRIN / advancers runs are held (user decision 2026-10-21: NYSE thresholds not calibrated for NSE)
            assert!(check(&d,"NIFTY 50",false).is_none(),"{id}"); // R4 #340: the TRIN / advancers runs read the held NSE breadth on India (labelled, UNVERIFIED)
            let open=open_all(&d); // open-all: VIX-open ids (vix2, vix7) stay off Indian instruments
            let india_ok=open; // R4 #340: the TRIN / advancers ids read the held NSE breadth on India // VIX India block (24 Oct 2026): vix2 / vix7 read real India VIX opens; NYSE breadth: US only
            assert_eq!(check(&d,"NIFTYBANK",false).is_none(),id=="spmt_eom_und" || india_ok,"{id}");
            assert_eq!(check(&d,"NDX",false).is_none(),id=="spmt_eom_und" || open,"{id}");
            assert_eq!(check(&d,"QQQ",false).is_none(),open,"{id}");
            assert_eq!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none(),open,"{id}");
            assert_eq!(check(&d,"RELIANCE",true).is_none(),india_ok,"{id}");
        }
        // The first batch keeps its policy text and any-index scope.
        assert!(policy(&def("spmt_rsi_2","spmt")).source_basis.contains("STC IX duplicates"));
        assert!(check(&def("spmt_rsi_2","spmt"),"NDX",false).is_none());
    }
    #[test]
    fn bernstein_g3_admits_exact_ids_on_reviewed_instruments() {
        use crate::books::{jbeft,jbhsms,jbsmsw,jbtifm,jbtywr};
        let cat:Vec<StrategyDef>=jbsmsw::catalogue().into_iter().chain(jbhsms::catalogue()).chain(jbeft::catalogue()).chain(jbtywr::catalogue()).chain(jbtifm::catalogue()).chain(crate::books::jbhpp::catalogue()).collect();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        assert_eq!(admitted.len(),4+2+23+3+2+3+2+1+1+1+1,"{admitted:?}"); // R4 #1074: + jbsmsw add/3610/two dca; + jbeft_oc_osc, admitted by the intraday EP block (lane K45); + jbhsms_stk_nem (lane K58, D1-33); + jbhsms_fri_mon (D038961)
        assert!(cat.iter().filter(|d|reviewed_cash_rule(d)).all(|d|d.status==Status::Live));
        let us=NativeEvidence::us_test_fixture();let ind=NativeEvidence::india_test_fixture();
        for d in cat.iter().filter(|d|reviewed_cash_rule(d) && !intraday_p1(d)) { // the EP minute rule: intraday_ep::ep_admission_and_tickers
            let any=!jb_g3_gap(d) && d.book!=jbeft::BOOK;
            // fri_mon: US per-share amounts, so no index or INR, but the book prints it on SPY and QQQ (pp.142-150)
            for t in ["SPY","QQQ","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert_eq!(check(d,t,false).is_none(),any || (d.id=="jbhsms_fri_mon" && matches!(t,"SPY"|"QQQ")),"{} {t}",d.id);}
            assert_eq!(check(d,"SPX",false).is_none(),!jb_g3_gap(d) && crate::intraday_ep6::held_note(d.id,"SPX").is_none(),"{} SPX",d.id); // K62 #246: jbeft_dow held
            assert_eq!(check_native(d,"AAPL",&us).is_none(),d.book!=jbeft::BOOK,"{} AAPL",d.id);
            assert_eq!(check_native(d,"RELIANCE",&ind).is_none(),any,"{} RELIANCE",d.id);
            assert!(metadata_json(d).contains("\"declared_application\"")||jb_g3_gap(d),"{}",d.id);
            assert!(!reviewed_cash_rule(&def(d.id,"jb624")));
        }
        // Held: not a complete rule, needs data we do not have, or a duplicate of another module.
        for id in ["jbhsms_sp_1027",/* jbhsms_stk_nem: admitted by K58 (D1-33, short as printed) */"jbhsms_mac","jbhsms_ma200",
            "jbtywr_lumber","jbtifm_jb_gap","jbtifm_dual_orbit","jbtifm_add","jbeft_dow_fm82","jbeft_parabolic","jbeft_mom_ma","jbeft_mom_rise_fall","jbeft_channel_break","jbeft_range_breakout","jbeft_3_3_channel","jbeft_dsi","jbeft_add"] {
            let d=cat.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id}"));
            assert!(!reviewed_cash_rule(d),"{id}");assert!(d.status!=Status::Live,"{id}");
        }
    }
    #[test]
    fn options_p2_admits_option_tickers_only() {
        let book=|id:&str|match &id[..4] {"kltm"=>"kltmv","ats_"=>"ats","skmi"=>"skmi","lovf"=>"lovfx","oiss"=>"oiss","otvt"=>"otvt","ccl0"=>"ccl08","mahr"=>"mahrs","rhoa"=>"rhoads","mtpo"=>"mtpos","wolf"=>"wolfhf","gmsm"=>"gmsmc","opte"=>"optecp","legl"=>"leglien","javi"=>"javivol","mcmi"=>"mcmil","sdwc"=>"sdwcs","tywe"=>"tywew","rvsw"=>"rvsw","rubp"=>"rubpi","oped"=>"opedge","foto"=>"fotol","hfm_"=>"hfm","as51"=>"as51ts","elm9"=>"elm98","fgto"=>"fgtofd","bobb"=>"bobb","font"=>"fontanills_tocw",_=>"spmt"};
        for &id in crate::options::RULES {
            let d=def(id,book(id));
            assert!(options_p2(&d)&&reviewed_cash_rule(&d)&&held_reason(id).is_none(),"{id}");
            for t in options_tickers(id) {assert!(check(&d,t,false).is_none(),"{id} {t}");}
            for t in ["SPX","NDX","DJI","MDY","SMH","NIFTYIT"] {assert!(check(&d,t,false).is_some(),"{id} {t}");}
            assert!(check(&d,"RELIANCE",true).is_some()&&check(&d,"AAPL",true).is_some(),"{id}: no stock option prices");
        }
        // the US file has no option high/open: OISS (2x stop on the high) and spmt_eom_puts (next-open exit) stay India-only
        assert!(check(&def("oiss_short_put","oiss"),"SPY",false).unwrap().note.contains("16:00 snapshot"));
        assert!(check(&def("spmt_eom_puts","spmt"),"SPY",false).is_some());
        assert!(check(&def("otvt_cvr1_sell_puts","otvt"),"NIFTY 50",false).is_some());
        // lane F2: Singhal's option rules run on NIFTY weekly 1-minute options only
        for id in crate::books::as51ts::OPT_IDS {
            if *id=="as51_opt_mom_sell" { // R4 #1228: Bank Nifty is the book's own variation
                for t in ["NIFTY 50","NIFTYBANK"] {assert!(check(&def(id,"as51ts"),t,false).is_none(),"{id} {t}");} continue;
            }
            let bnf=crate::books::as51ts::BNF_IDS.contains(id);
            // lane F4: the BANKNIFTY rules run on NIFTYBANK only, the NIFTY rules on NIFTY 50 only
            assert!(check(&def(id,"as51ts"),if bnf {"NIFTY 50"} else {"NIFTYBANK"},false).unwrap().note.contains(if bnf {"BANKNIFTY weekly"} else {"NIFTY weekly"}),"{id}");
            assert!(check(&def(id,"as51ts"),if bnf {"NIFTYBANK"} else {"NIFTY 50"},false).is_none(),"{id}");
        }
    }
    #[test]
    fn intraday_p1_admits_minute_tickers_only() {
        let cats:Vec<StrategyDef>=crate::books::ss::catalogue().into_iter().chain(crate::books::ats::catalogue()).chain(crate::books::ptjdt::catalogue()).chain(crate::books::alxtt::catalogue()).collect();
        for id in INTRADAY_P1.iter().filter(|id|!crate::intraday_w3::held(id)) { // intraday wave 3: ss_80_20 withheld (ambiguous minutes)
            let d=cats.iter().find(|d|d.id==*id).unwrap_or_else(||panic!("{id}"));
            assert!(reviewed_cash_rule(d)&&held_reason(id).is_none(),"{id}");
            assert_eq!(policy(d).requirement,"declared_index_timing");
            for t in INTRADAY_P1_TICKERS {assert_eq!(check(d,t,false).is_none(),intraday_tickers(id).contains(t),"{id} {t}");} // #177a: SPY-only ids
            for t in ["NDX","DJI","QQQ"] {assert_eq!(check(d,t,false).unwrap().status,"needs_data","{id} {t}");}
            assert!(check(d,"AAPL",true).is_some());
        }
        // the equities card and the other ATS day trades stay held
        for id in ["ats_15min_adx_breakout_equities","ptjdt_adx15_equities","ats_morning_call_reversal"] { // ats_10pct_oops: intraday wave 1
            let d=cats.iter().find(|d|d.id==id).unwrap();
            assert!(!intraday_p1(d),"{id}");
        }
    }
    #[test]
    fn intraday_w1_admits_minute_tickers_and_spx_points_only() { // intraday wave 1
        use crate::books as b;
        let cats:Vec<StrategyDef>=[b::ats::catalogue(),b::btp::catalogue(),b::hfm::catalogue(),b::tdnmtt::catalogue(),b::baboops::catalogue(),
            b::tcdt::catalogue(),b::lwdg2::catalogue(),b::lwlts::catalogue(),b::jb30d::catalogue()].into_iter().flatten().collect();
        let w1:Vec<&StrategyDef>=cats.iter().filter(|d|intraday_w1_id(d.id)).collect();
        assert_eq!(w1.len(),INTRADAY_W1.len()+INTRADAY_W1_SPX.len()+68);
        for d in w1.iter().filter(|d|!crate::intraday_w3::held(d.id)) { // intraday wave 3: >5% ambiguous minutes withheld (own test)
            assert!(intraday_p1(d)&&reviewed_cash_rule(d)&&held_reason(d.id).is_none(),"{}",d.id);
            assert_eq!(policy(d).requirement,"declared_index_timing");
            let spx=intraday_w1_spx_id(d.id);
            for t in INTRADAY_P1_TICKERS { if crate::fut1::applies(d.id,t) { continue; } /* R4 #416 */ assert_eq!(check(d,t,false).is_none(),(!spx||*t=="SPX")&&intraday_tickers(d.id).contains(t),"{} {t}",d.id);} // #177: SPY-only / SPX withheld ids
            for t in ["NDX","QQQ"] {assert_eq!(check(d,t,false).unwrap().status,"needs_data","{} {t}",d.id);}
            assert!(check(d,"AAPL",true).is_some());
        }
        // not converted: multi-day ORB rows, open-entry tables, the long WREG (admitted daily), STOOPS
        for id in ["tcdt_2bnr_p80_h1","tcdt_idp1","tcdt_oc_nr_re","btp2_wide_range_exhaustion_gap_long","baboops_stoops","ststw_intraday"] {assert!(!intraday_w1_id(id),"{id}");}
    }
    #[test]
    fn ss_review_admits_exact_ids_on_reviewed_symbols_only() {
        use crate::books::ss;
        let cat=ss::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // intraday phase 1 ids: own test
        assert_eq!(admitted.len(),35); // with the two Fresh ADX studies (R4 #889) and Wolfe waves
        assert!(admitted.iter().all(|id|ss::REVIEWED_DAILY.contains(id)));
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)) {
            let stock=ss::STOCK_SHOWN.contains(&d.id);let also=ss::STOCK_ALSO.contains(&d.id);
            let open=open_all(d); // open-all 23 Oct 2026
            assert_eq!(policy(d).requirement,if stock||also||open {"index_etf_or_stock"} else {"declared_index_timing"},"{}",d.id);
            let ep6=|t:&str| crate::intraday_ep6::held_note(d.id,t).is_some(); // K63 #243 (c): minute-window ids have no stock/QQQ result
            assert_eq!(check(d,"AAPL",true).is_none(),(stock||also||(open&&!nyse_breadth(d)))&&!ep6("AAPL"),"{}",d.id); // NYSE breadth: native US stocks go through check_native
            assert_eq!(check(d,"QQQ",false).is_none(),(stock||(open&&!nse_breadth_twin(d)))&&!ep6("QQQ"),"{}",d.id); // R1 audit: the NSE twin refuses US instruments
            let futures=["SPX","NDX","DJI","SPY","NIFTY 50","NIFTYBANK"];
            match d.id {
                "ss_ad_market_buster" | "ss_arms_index_5ma" => for t in futures {assert_eq!(check(d,t,false).is_none(),!t.starts_with("NIFTY"),"{t}");}, // NYSE breadth: every US instrument
                "ss_ad_market_buster_nse" | "ss_arms_index_5ma_nse" => for t in futures {assert_eq!(check(d,t,false).is_none(),t.starts_with("NIFTY"),"{t}");}, // R4 #340: NSE breadth on the NIFTY indices; R1 audit: also Indian stocks (check_native)
                _ => for t in futures {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||ep6(t),"{} {t}",d.id);},
            }
            assert!(!reviewed_cash_rule(&def(d.id,"vixr")));
        }
        // Held: gate-withheld, data-missing, discretionary or no trade rule in the book.
        for id in ["ss_turtle_soup","ss_adx_gapper_no_gap","ss_spike_and_ledge","ss_fakeout_shakeout","ss_three_little_indians","ss_morning_news_reversal","ss_big_picture_news_reversal",/* ss_smart_money_index: lane K75 minute admission */"ss_tick_divergence","ss_tick_extreme_next_day"] {
            let d=def(id,"ss");
            assert!(!reviewed_cash_rule(&d),"{id}");
            assert_eq!(policy(&d).requirement,"source_review_required");
        }
    }
    #[test]
    fn r376_cards_admit_indices_but_stay_withheld_outside_india() {
        for (id,book) in [("masmt_vakkur_may_oct","masmt"),("mjlbb_mae3_50","mjlbb")] {
            let d=def(id,book);
            assert!(check(&d,"NIFTY 50",false).is_none(),"{id}");
            assert!(check(&d,"SPY",false).is_some() && !reviewed_cash_rule(&d),"{id}");
        }
    }
    #[test]
    fn vixr_review_admits_exact_ids_on_reviewed_symbols_only() {
        let cat=crate::books::vixr::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        assert_eq!(admitted,["vixr_cvr1","vixr_cvr2","vixr_cvr3","vixr_cvr5_1d","vixr_cvr5_3d","vixr_cvr6","vixr_cvr7","vixr_cvr8","vixr_cvr9","vixr_cvr10","vixr_cvr11","vixr_all"]);
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)) {
            let open=open_all(d) || vix_india(d); // open-all 23 Oct 2026 + VIX India 24 Oct 2026
            let india=true; let stock_ok=d.id!="vixr_all"; // CVR 11 open on India (IN1, #347); vixr_all opened by lane N1 (wipe-out rule re-derived)
            assert_eq!(policy(d).requirement,if open {"index_etf_or_stock"} else {"declared_index_timing"});
            assert!(check(d,"SPY",false).is_none() && check(d,"SPX",false).is_none(),"{}",d.id);
            assert_eq!(check(d,"NIFTY 50",false).is_none(),india,"{}",d.id);
            for t in ["NDX","DJI","QQQ","DIA"] {assert_eq!(check(d,t,false).is_none(),open,"{} {t}",d.id);}
            assert_eq!(check(d,"NIFTY BANK",false).is_none(),open && india,"{}",d.id);
            assert_eq!(check_native(d,"AAPL",&NativeEvidence::us_test_fixture()).is_none(),open,"{}",d.id);
            assert_eq!(check_native(d,"RELIANCE",&NativeEvidence::india_test_fixture()).is_none(),open && india && stock_ok,"{}",d.id);
            assert!(!reviewed_cash_rule(&def(d.id,"spmt")));
        }
        for id in ["vixr_stocks","vixr_options","vixr_cvr4"] { // vixr_all: admitted with the CVRs since lane K43
            let d=def(id,"vixr");
            assert!(!reviewed_cash_rule(&d));
            assert_eq!(policy(&d).requirement,"source_review_required");
            assert!(check(&d,"SPY",false).is_some());
        }
    }
    #[test]
    fn ptjmt_review_admits_exact_ids_on_reviewed_symbols_only() {
        let cat=crate::books::ptjmt::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        assert_eq!(admitted,["ptjmt_cvr1","ptjmt_cvr2","ptjmt_cvr3","ptjmt_cvr5","ptjmt_trin_reversals","ptjmt_trin_reversals_nse","ptjmt_trin_reversals_20","ptjmt_trin_reversals_20_nse","ptjmt_trin_thrusts","ptjmt_trin_thrusts_nse","ptjmt_padi","ptjmt_padi_nse"]);
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)) {
            assert_eq!(policy(d).requirement,if open_all(d) {"index_etf_or_stock"} else {"declared_index_timing"});
            let nse=d.id.ends_with("_nse");
            assert_eq!(check(d,"SPY",false).is_none(),!nse,"{}",d.id);
            assert_eq!(check(d,"SPX",false).is_none(),!nse,"{}",d.id);
            assert_eq!(check(d,"NIFTY 50",false).is_none(),d.id.starts_with("ptjmt_cvr")||nse,"{}",d.id); // R4 #340: *_nse read the held NSE breadth; CVR rules: VIX India block
            let open=open_all(d); // open-all 23 Oct 2026
            let us_open=open && !nse_breadth_twin(d); // R1 audit: the NSE twin runs on Indian indices and stocks, never on US ones
            for t in ["NDX","DJI","QQQ","DIA"] {assert_eq!(check(d,t,false).is_none(),us_open,"{} {t}",d.id);}
            assert_eq!(check(d,"NIFTY BANK",false).is_none(),open && (d.id.starts_with("ptjmt_cvr")||nse_breadth_twin(d)),"{}",d.id);
            assert_eq!(check_native(d,"AAPL",&NativeEvidence::us_test_fixture()).is_none(),us_open,"{}",d.id);
            assert_eq!(check(d,"RELIANCE",true).is_none(),open && (d.id.starts_with("ptjmt_cvr")||nse_breadth_twin(d)),"{}",d.id);
        }
        for id in ["ptjmt_cvr4","ptjmt_cvr4_friday"] {
            let d=cat.iter().find(|d|d.id==id).unwrap();
            assert!(!reviewed_cash_rule(d));
            assert_eq!(policy(d).requirement,"futures");
            assert!(check(d,"SPY",false).is_some());
        }
    }
    #[test]
    fn bernstein_g1_review_admits_exact_ids_and_routes() {
        use crate::books::{jb624,jbcaf,jbssf};
        let all:Vec<StrategyDef>=jb624::catalogue().into_iter().chain(jbcaf::catalogue()).chain(jbssf::catalogue()).collect();
        let admitted:Vec<&str>=all.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        let want:Vec<&str>=jb624::REVIEWED.iter().chain(jbcaf::REVIEWED).chain(jbssf::REVIEWED).copied().collect();
        assert_eq!(admitted,want);
        for d in all.iter().filter(|d|reviewed_cash_rule(d)) {
            assert!(metadata_json(d).contains("\"declared_application\""),"{}",d.id);assert!(policy(d).market_adaptation);
            if d.id=="jb624_fri_mon" {
                assert!(check(d,"SPX",false).is_some_and(|i|i.note.starts_with("Held (decisions #177b, #246, lane K62)"))); // K62 #246: held
                for t in ["SPY","NDX","DJI","NIFTY 50"] {assert!(check(d,t,false).is_some(),"{t}");}
                assert!(check(d,"AAPL",true).is_some());continue;
            }
            assert_eq!(policy(d).requirement,"index_etf_or_stock");
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            assert!((check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none()) || crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K62 #243 (c)
        }
        // Held: discretionary, intraday, futures/COT data, or incomplete in the book.
        for d in all.iter().filter(|d|!want.contains(&d.id)&&d.id!="jb624_cot"&&crate::futures::card_markets(d.id).is_empty()) { // jb624_cot: commodity futures listing
            assert!(!reviewed_cash_rule(d));assert_eq!(policy(d).requirement,"source_review_required","{}",d.id);
        }
        assert!(!reviewed_cash_rule(&def("jb624_pop","jbudt")));
    }
    #[test]
    fn cwin_review_admits_exact_ids_on_stocks_and_index_etf() {
        let cat=crate::books::cwin::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        assert_eq!(admitted,crate::books::cwin::REVIEWED_DAILY);
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)) {
            let p=policy(d);assert_eq!(p.requirement,"index_etf_or_stock");assert!(p.market_adaptation);
            for t in ["SPY","QQQ","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K62 #243 (c) / #246
            let ep6=|t:&str| crate::intraday_ep6::held_note(d.id,t).is_some(); // K63 #243 (c): minute-window ids have no stock result
            assert!((check(d,"AAPL",true).is_none()||ep6("AAPL")) && (check(d,"RELIANCE",true).is_none()||ep6("RELIANCE")) && check(d,"NIFTY FUTURE",false).is_some());
            assert!(metadata_json(d).contains("\"declared_application\":\"The book and course show Windows"));
        }
        // connors-final 26 Oct 2026: admitted on NIFTY 50 only (India VIX 1-minute series); US / other instruments refused.
        let d=def("cwin_vix_gap_window","cwin");
        assert!(!reviewed_cash_rule(&d));assert_eq!(policy(&d).requirement,"declared_index_timing");
        assert!(check(&d,"NIFTY 50",false).is_none());
        for t in ["SPY","SPX","NIFTYBANK","QQQ"] {assert!(check(&d,t,false).is_some(),"{t}");}
        assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_some() && check_native(&d,"RELIANCE",&NativeEvidence::india_test_fixture()).is_some());
        assert!(metadata_json(&d).contains("India VIX in place of the CBOE VIX"));
    }
    #[test]
    fn ws5_review_admits_exact_ids_on_reviewed_symbols_only() {
        use crate::books::ws5;
        let cat=ws5::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)).map(|d|d.id).collect();
        assert_eq!(admitted,ws5::REVIEWED_DAILY);
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)) { if crate::intraday_ep6::held_note(d.id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            let timing=ws5::TIMING.contains(&d.id);let p=policy(d);
            let held=timing && !open_all(d); // open-all 23 Oct 2026: both timing rules run everywhere
            assert_eq!(p.requirement,if held {"declared_index_timing"} else {"index_etf_or_stock"},"{}",d.id);assert!(p.market_adaptation);
            for t in ["SPX","SPY","NIFTY 50"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
            for t in ["NDX","DJI","QQQ","NIFTYBANK"] {assert_eq!(check(d,t,false).is_none(),!held,"{} {t}",d.id);}
            // User decision 2026-10-21: Windows also run on actual stocks without the filters that cannot be applied.
            assert_eq!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none(),!held,"{}",d.id);
            assert_eq!(check_native(d,"AAPL",&NativeEvidence::us_test_fixture()).is_none(),!held,"{}",d.id);
            assert_eq!(metadata_json(d).contains("\"declared_application\":\"Seminar method for US stocks"),!timing);
            assert_eq!(metadata_json(d).contains("\"stock_adaptation\":\"Actual stocks are admitted without the filters"),!timing);
            assert!(!reviewed_cash_rule(&def(d.id,"vixr")));
        }
        let d=def("ws5_emini_spy_daytrade","ws5");
        assert!(!reviewed_cash_rule(&d));assert_eq!(policy(&d).requirement,"source_review_required");assert!(check(&d,"SPY",false).is_some());
    }
    #[test]
    fn ccl08_review_admits_day_trades_on_stocks_and_indices_tps_on_index_etf() {
        use crate::books::ccl08;
        let cat=ccl08::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)&&!options_p2(d)).map(|d|d.id).collect(); // options phase 2 apart
        assert_eq!(admitted.len(),ccl08::REVIEWED_DAILY.len());
        let ok=|id:&'static str,t:&str,stock:bool|check(&def(id,"ccl08"),t,stock).is_none();
        for id in ccl08::REVIEWED_DAILY {
            let dt=ccl08::day_trade(id);
            for t in ["SPX","SPY","NIFTY 50","NIFTYBANK"] {assert!(ok(id,t,false),"{id} {t}");}
            let open=dt || open_all(&def(id,"ccl08")); // open-all 23 Oct 2026: TPS also on stocks
            assert_eq!(ok(id,"RELIANCE",true),open,"{id}");
            assert!(check_native(&def(id,"ccl08"),"AAPL",&NativeEvidence::us_test_fixture()).is_none()==open,"{id}");
            assert_eq!(policy(&def(id,"ccl08")).requirement,if open {"index_etf_or_stock"} else {"index_or_etf"});
            assert_eq!(metadata_json(&def(id,"ccl08")).contains("\"declared_application\":\"Book shows these day trades on US stocks"),dt);
        }
        for id in ["ccl08_crdt_emini",/* ccl08_weekly_rsi_options, ccl08_quick_scalp: options phase 2 */"ccl08_busted_options"] {
            assert!(!reviewed_cash_rule(&def(id,"ccl08")),"{id}");
        }
    }
    #[test]
    fn ats_review_admits_exact_ids_on_reviewed_symbols_only() {
        use crate::books::ats;
        let cat=ats::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)&&!cbp_us(d)&&!options_p2(d)).map(|d|d.id).collect(); // intraday phase 1 ids: own test; CBP: connors-final
        assert_eq!(admitted.len(),ats::REVIEWED_DAILY.len());
        assert!(admitted.iter().all(|id|ats::REVIEWED_DAILY.contains(id)));
        let ok=|id:&'static str,t:&str|check(&def(id,"ats"),t,false).is_none();
        for t in ["SPX","SPY"] {for id in ["ats_cvr1","ats_cvr2","ats_cvr3","ats_trin_thrust","ats_padi","ats_hv_thrust","ats_cvr_equities"] {assert!(ok(id,t),"{id} {t}");}}
        for id in ["ats_cvr2","ats_cvr3","ats_hv_thrust"] {assert!(ok(id,"NIFTY 50"),"{id}");}
        for id in ["ats_trin_thrust_nse","ats_padi_nse"] {for t in ["NIFTY 50","NIFTYBANK","NIFTYMIDCAP100"] {assert!(ok(id,t),"{id} {t}");}} // R4 #340: NSE breadth adaptation
        for id in ["ats_trin_thrust","ats_padi"] {assert!(!ok(id,"NIFTY 50"),"{id}");}
        for id in ["ats_cvr1","ats_cvr_equities"] {assert!(ok(id,"NIFTY 50") && ok(id,"NIFTYBANK"),"{id}");} // VIX India block
        for id in ["ats_trin_thrust_nse","ats_padi_nse"] {assert!(!ok(id,"SPX") && !ok(id,"SPY"),"{id}");}
        for id in ["ats_cvr1","ats_cvr2"] {assert!(ok(id,"QQQ") && ok(id,"NIFTYMIDCAP100"),"{id}");} // VIX India block
        assert!(ok("ats_hv_thrust","QQQ") && ok("ats_hv_thrust","NIFTYMIDCAP100") && check(&def("ats_hv_thrust","ats"),"RELIANCE",true).is_none()); // open-all
        for id in ["ats_1234","ats_8day_hl_reversal","ats_smtp","ats_two_for_one","ats_gipsons"] {
            assert_eq!(policy(&def(id,"ats")).requirement,"index_etf_or_stock");
            let ep6=|t:&str| crate::intraday_ep6::held_note(id,t).is_some(); // K63 #243 (c): ats_8day_hl_reversal publishes the minute window only
            assert!(ok(id,"NIFTY 50") && (ok(id,"NIFTYMIDCAP100")||ep6("NIFTYMIDCAP100")) && !ok(id,"AAPL"),"{id}");
            assert!((check(&def(id,"ats"),"RELIANCE",true).is_none()||ep6("RELIANCE")) && (check_native(&def(id,"ats"),"AAPL",&NativeEvidence::us_test_fixture()).is_none()||ep6("AAPL")),"{id}");
            assert!(metadata_json(&def(id,"ats")).contains("\"stock_adaptation\":\"Actual stocks are admitted"));
            assert!(metadata_json(&def(id,"ats")).contains("\"declared_application\""));
        }
        // CVR I on stocks: US stocks (CBOE VIX) and, VIX India block (24 Oct 2026), Indian stocks (real India VIX opens)
        assert!(check_native(&def("ats_cvr_equities","ats"),"AAPL",&NativeEvidence::us_test_fixture()).is_none());
        assert!(check_native(&def("ats_cvr_equities","ats"),"RELIANCE",&NativeEvidence::india_test_fixture()).is_none());
        assert_eq!(policy(&def("ats_dvmtm","ats")).requirement,"index_etf_or_stock");
        for id in ["ats_hv_ratio_setup","ats_late_earnings","ats_torpedoes","ats_hv_ratio_short_strangle","ats_cvr_options","ats_split_call_selling","ats_sector_options_overpriced",/* ats_15min_adx_breakout: intraday phase 1 admission */"ats_15min_adx_breakout_equities",/* ats_10pct_oops, ats_wide_range_gap: intraday wave 1 */"ats_morning_call_reversal","ats_flag_within_a_flag","ats_short_term_decline_playbook","ats_after_losses"] {
            assert!(!reviewed_cash_rule(&def(id,"ats")),"{id}");
        }
    }
    #[test]
    fn hfm_otvt_review_admits_exact_ids_on_reviewed_symbols_only() {
        use crate::books::{hfm,otvt};
        let admitted:Vec<&str>=hfm::catalogue().iter().chain(otvt::catalogue().iter()).filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)&&!options_p2(d)).map(|d|d.id).collect(); // hfm_vix: intraday wave 1; otvt_cvr1_sell_puts: options phase 2
        assert_eq!(admitted,["hfm_chadtp","hfm_chadtp_nse","hfm_ndxspx","otvt_cvr1_long","otvt_cvr1_short"]); // otvt_hv_thrust: held, lead decision 197 (no exit)
        let ok=|id:&'static str,b:&'static str,t:&str|check(&def(id,b),t,false).is_none();
        for t in ["SPX","SPY"] {for (id,b) in [("hfm_chadtp","hfm"),("otvt_cvr1_long","otvt"),("otvt_cvr1_short","otvt")] {assert!(ok(id,b,t),"{id} {t}");}}
        for t in ["SPX","SPY","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(!ok("otvt_hv_thrust","otvt",t),"{t}");} // held, lead decision 197
        assert!(ok("hfm_chadtp_nse","hfm","NIFTY 50") && !ok("hfm_chadtp_nse","hfm","SPX") && !ok("hfm_chadtp","hfm","NIFTY 50"));
        // open-all 23 Oct 2026: CVR I sides run on every US instrument (CBOE VIX), never on Indian ones (VIX open)
        // VIX India block (24 Oct 2026): also on Indian instruments (real India VIX opens from 1-minute data)
        for id in ["otvt_cvr1_long","otvt_cvr1_short"] {assert!(ok(id,"otvt","NIFTY 50") && ok(id,"otvt","QQQ") && check(&def(id,"otvt"),"RELIANCE",true).is_none(),"{id}");}
        assert!(!ok("otvt_hv_thrust","otvt","QQQ") && ok("hfm_chadtp","hfm","QQQ")); // NYSE breadth block (26 Oct 2026): every US instrument
        // NDX-SPX: the NASDAQ 100 vs S&P 500 signal, traded on SPX, SPY and DJI (connors-leftovers), plus QQQ, IWM, MDY and US stocks (D1 CUD-06)
        for t in ["SPX","SPY","DJI","QQQ","IWM","MDY"] {assert!(ok("hfm_ndxspx","hfm",t),"{t}");}
        for t in ["NDX","DIA","NIFTY 50","NIFTYBANK"] {assert!(!ok("hfm_ndxspx","hfm",t),"{t}");}
        assert!(check(&def("hfm_ndxspx","hfm"),"AAPL",true).is_some()); // native flag without market evidence: refused
        assert!(check_native(&def("hfm_ndxspx","hfm"),"AAPL",&NativeEvidence::us_test_fixture()).is_none());
        assert!(check_native(&def("hfm_ndxspx","hfm"),"RELIANCE",&NativeEvidence::india_test_fixture()).is_some());
        for (id,b) in [("hfm_hv","hfm"),/* hfm_und*: options phase 2 (lane K34) *//* hfm_news: intraday wave 2b */ /* hfm_vix: intraday wave 1 */("otvt_cvr1","otvt")] { // otvt_cvr1_sell_puts: options phase 2 // ptjdt_adx15_breakout: intraday phase 1 admission
            assert!(!reviewed_cash_rule(&def(id,b)),"{id}");assert_eq!(policy(&def(id,b)).requirement,"source_review_required","{id}");
        }
    }
    #[test]
    fn connors_leftovers_open_exact_ids_and_hold_the_rest_with_card_reasons() {
        for (id,b) in [("s12345","stc9"),("ststw_cum_rsi_35","ststw"),("ststw_cum_rsi_50","ststw")] {
            let d=def(id,b);assert!(open_instrument_label(&d).is_some(),"{id}");
            assert_eq!(policy(&d).allowed_types,&["index","etf","individual_stock"],"{id}");
            for (t,native) in [("SPY",false),("SPX",false),("NIFTY 50",false),("AAPL",true),("RELIANCE",true)] {assert!(check(&d,t,native).is_none(),"{id} {t}");}
            assert!(metadata_json(&d).contains("declared_application"),"{id}");
        }
        assert!(open_instrument_label(&def("s12345","stc9")).unwrap().contains("leveraged"));
        assert!(open_instrument_label(&def("s12345","other")).is_none());
        for id in [/* ss_smart_money_index: lane K75 */ /* ss_momentum_pinball: intraday phase 1 admission *//* oiss_plus_three_*: options phase 2 admission */"spmt_tick","spmt_multi5","spmt_multi9","spmt_mts","spmt_dt_gapdown","spmt_dt_unch","spmt_dt_gapup","cwin_vix_gap_window","hfm_hv",/* hfm_und: options phase 2 (lane K34) */"btp_bottom_reversal_long","btp_momentum_gap"] {
            assert!(held_reason(id).is_some_and(|r|r.starts_with("Held: ")),"{id}");
        }
        for id in ["hfm_ndxspx","s12345","price","ststw_cum_rsi_35","ststw_cum_rsi_50","ststw_vix_stretch"] {assert!(held_reason(id).is_none(),"{id}");}
    }
    #[test]
    fn newrules_misc_admits_exact_ids_and_symbols() {
        let cat=crate::connors::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|newrules_misc(d)).map(|d|d.id).collect();
        assert_eq!(admitted.len(),5,"{admitted:?}");
        for d in cat.iter().filter(|d|newrules_misc(d)) {assert!(reviewed_cash_rule(d),"{}",d.id);}
        let ok=|id:&'static str,book:&'static str,t:&str,stock:bool|check(&def(id,book),t,stock).is_none();
        for (id,book) in [("hpetf_sem_rsi14_tps","hpetf"),("ss_long_2nd","etfss"),("ss_short_2nd","etfss")] {
            assert_eq!(policy(&def(id,book)).requirement,"index_etf_or_stock");
            for t in ["SPY","QQQ","SPX","NIFTY 50","NIFTYBANK"] {assert!(ok(id,book,t,false),"{id} {t}");}
            assert!(ok(id,book,"RELIANCE",true),"{id}");
            assert!(check_native(&def(id,book),"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            assert!(metadata_json(&def(id,book)).contains("\"declared_application\":\"Index, ETF and stock runs"));
        }
        for t in ["SPX","SPY"] {assert!(ok("ststw_vix_rsi","ststw",t,false));}
        // open-all 23 Oct 2026: every US instrument (CBOE VIX open); never Indian ones (India VIX open repeats the close)
        for t in ["QQQ","NDX"] {assert!(ok("ststw_vix_rsi","ststw",t,false),"{t}");}
        assert!(ok("ststw_vix_rsi","ststw","NIFTY 50",false)); // VIX India block (24 Oct 2026)
        assert!(ok("ststw_vix_rsi","ststw","RELIANCE",true));
        assert_eq!(policy(&def("ststw_vix_rsi","ststw")).requirement,"index_etf_or_stock");
        // the S&P-down-days variant shares the baseline's stock admission (US: USD price filter kept; India: omitted)
        let af=def("afactor_spx_down","afactor");
        assert_eq!(policy(&af).requirement,"index_etf_or_stock");
        assert!(check_native(&af,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
        assert!(check_native(&af,"RELIANCE",&NativeEvidence::india_test_fixture()).is_none());
        assert!(inr_price_filter_omitted(&af,Market::India) && usd_price_rule_on_us_stock(&af,Market::UnitedStates));
        assert!(metadata_json(&af).contains("\"native_india_currency_admitted\":true"));
        // held / not admitted
        assert!(!reviewed_cash_rule(&def("hpetf_sem_pairs","hpetf")));
        for (id,book) in [("ss_long","etfss"),("ststw_vix_stretch","ststw"),("hpetf_tps_long","hpetf"),("afactor_portfolio","afactor")] {assert!(!newrules_misc(&def(id,book)),"{id}");}
    }
    #[test]
    fn btp_review_admits_exact_ids_on_index_and_etf_only() {
        let cat=crate::books::btp::catalogue();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)&&!cbp_us(d)).map(|d|d.id).collect(); // intraday wave 1 ids: own test; CBP: connors-final
        assert_eq!(admitted,crate::books::btp::REVIEWED_DAILY);
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)&&!cbp_us(d)) { if crate::intraday_ep6::held_note(d.id,"SPY").is_some() {continue;} // K59 #243: held (intraday_ep6::HELD)
            let stock=crate::books::btp::STOCK_ADMITTED.contains(&d.id) || open_all(d); // open-all 23 Oct 2026
            let p=policy(d);assert_eq!(p.requirement,if stock {"index_etf_or_stock"} else {"index_or_etf"});assert!(p.market_adaptation);
            for t in ["SPY","QQQ","MDY","SPX","NDX","DJI","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t)||crate::intraday_ep6::held_note(d.id,t).is_some(),"{} {t}",d.id);} // K59 #243 (c): window-only ids are refused on tickers without minutes
            assert_eq!(check(d,"AAPL",true).is_none() && check(d,"RELIANCE",true).is_none(),stock && !crate::intraday_ep6::WINDOW_ONLY.contains(&d.id),"{}",d.id); // K59 #243 (c)
            assert!(check(d,"NIFTY FUTURE",false).is_some());
            assert_eq!(metadata_json(d).contains("1/8-dollar ticks"),crate::books::btp::STOCK_ADMITTED.contains(&d.id),"{}",d.id);
            assert!(metadata_json(d).contains("\"declared_application\":\"Book tested or illustrated on futures and US stocks"));
            assert!(!reviewed_cash_rule(&def(d.id,"ats")));
        }
        for id in ["btp_bottom_reversal_long","btp_momentum_gap","btp_large_range_day_strangle","btp_large_range_day_study"/* btp2 10% Oops x3, WREG sells: intraday wave 1 */] {
            let d=def(id,"btp");
            assert!(!reviewed_cash_rule(&d),"{id}");
            assert_eq!(policy(&d).requirement,"source_review_required");
            assert!(check(&d,"SPY",false).is_some());
        }
    }
    #[test]
    fn reviewed_chande_keys_are_exact_and_do_not_open_dollar_or_indicator_methods() {
        for id in ["ch_bta2_ma_stack", "ch_bta2_65sma_ravi"] {
            let d=def(id,"chbta2");
            assert!(reviewed_cash_rule(&d));
            assert!(check(&d,"NIFTY 50",false).is_none());
            assert!(check(&d,"SPY",false).is_none());
            assert!(check(&d,"RELIANCE",true).is_none());
            assert!(!reviewed_cash_rule(&def(id,"chntt")));
            assert!(policy(&d).source_basis.contains("Chande"));
        }
        for (id,book) in [/* ch_bta2_65sma_ravi_x14: admitted on the NSE indices (chbta2::ADMISSION_NSE, lane K2, R4 #380) */("ch_ntt_vidya_cmo","chntt")] {
            let d=def(id,book);
            assert!(!reviewed_cash_rule(&d));
            assert!(check(&d,"NIFTY 50",false).is_some());
        }
        assert!(reviewed_cash_rule(&def("ch_ntt_to_buy","chntt")) && held_reason("ch_ntt_to_buy").is_none()); // lane R2E, R4 #297
        // R4 #306: ch_ntt_to_buy only on the US gate list; the NSE mapping is withheld everywhere
        let to=def("ch_ntt_to_buy","chntt");
        for t in ["SPX","SPY","DJI","DIA","NDX","QQQ"] {assert!(check(&to,t,false).is_none(),"{t}");}
        for t in ["NIFTY 50","NIFTYBANK","RELIANCE","IWM"] {assert!(check(&to,t,false).is_some(),"{t}");}
        assert!(check(&to,"AAPL",true).is_some() && check(&to,"RELIANCE",true).is_some());
        let nse=def("ch_ntt_to_buy_nse","chntt");assert!(reviewed_cash_rule(&nse)); // R4 #340 (lane N1): the NSE twin runs on the three Nifty indices
        for t in ["NIFTY 50","NIFTYBANK","NIFTYMIDCAP100"] {assert!(check(&nse,t,false).is_none(),"{t}");}
        assert!(crate::gate::get("ch_ntt_to_buy_nse").is_some_and(|g|g.allowed==Some(&["NIFTY 50","NIFTYBANK","NIFTYMIDCAP100"][..]))); // US tickers stay out through the gate list
        // single stocks stay out through the gate list (readiness: "this card runs only on NIFTY 50, ...")
        assert!(crate::gate::get("ch_ntt_to_buy").is_some_and(|g|g.allowed==Some(&["SPX","SPY","DJI","DIA","NDX","QQQ"][..])));
        assert!(crate::gate::get("ch_ntt_to_buy_nse").is_some_and(|g|g.verdict=="unverified" && g.reason.contains("R4 #340")));
        assert!(check(&def("ch_65sma3cc","ch_bta"),"NIFTY 50",false).is_none());
        assert!(check(&def("ch_cbpb_time","ch_bta"),"SPY",false).is_none());
    }
    #[test]
    fn reviewed_kaufman_rules_use_explicit_cash_adaptations_without_opening_other_methods(){
        let reviewed=def("kftsm_ma","kftsm");
        assert!(check(&reviewed,"NIFTY 50",false).is_none());
        assert!(check(&reviewed,"SPY",false).is_none());
        assert!(check(&reviewed,"RELIANCE",true).is_none());
        assert!(metadata_json(&reviewed).contains("\"source_rule_reviewed\":true"));
        assert!(metadata_json(&reviewed).contains("\"source_performance_reproduced\":false"));
        assert_eq!(policy(&def("kftsm_new_adaptive_method","kftsm")).requirement,"source_review_required"); // kftsm_parabolic admitted 2026-10-24 (Kaufman block); kftsm_pf: lane K75
        assert_eq!(policy(&def("kftsm_ma","another_book")).requirement,"source_review_required");
    }
    #[test]
    fn adaptive_batch_review_is_exact_id_and_keeps_intraday_and_other_source_holds() {
        for id in ["kftsm_kama","kftsm_adapt_exp","kftsm_vidya","kftsm_adapt_r2","kftsm_adapt_rsi","kftsm_swg","kftsm_swing","kftsm_raschke_first_cross","kftsm_outside_day","kftsm_fc_bb_abx","kftsm_nofri","kftsm_directional_parabolic","kftsm_regression_channel"] {
            let d=def(id,"kftsm");
            for (symbol,native) in [("NIFTY 50",false),("SPY",false),("RELIANCE",true)] {
                assert!(check(&d,symbol,native).is_none());
            }
            assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            let json=metadata_json(&d);
            assert!(json.contains("\"source_rule_reviewed\":true"));
            assert!(json.contains("\"source_performance_reproduced\":false"));
            assert!(json.contains("selected-baseline-ledger-check"));
            assert_eq!(policy(&def(id,"another_book")).requirement,"source_review_required");
            // These price-return adaptations never admit contract or premium P&L.
            for ticker in ["NIFTY FUTURE", "SPY OPTION", "NIFTY SMALLCAP 250"] { // K58: NIFTYMIDCAPSELECT is now a known NSE index (#227)
                assert_eq!(check(&d,ticker,false).unwrap().status,"needs_data");
            }
        }
        // kftsm_parabolic, _donchian_4wk, _moon, _multi_tf admitted 2026-10-24 (Kaufman block test)
        for id in [/* kftsm_pf: lane K75 */"kftsm_new_adaptive_method"] {
            let d=def(id,"kftsm");
            assert_eq!(policy(&d).requirement,"source_review_required");
            assert!(metadata_json(&d).contains("\"source_rule_reviewed\":false"));
        }
        // open-all 23 Oct 2026: the calendar rules also run on actual stocks
        assert!(check(&def("kftsm_hirsch","kftsm"),"RELIANCE",true).is_none());
        assert!(check(&def("kftsm_month_end","kftsm"),"RELIANCE",true).is_none());
    }
    #[test]
    fn stock_studies_admit_stocks_and_declared_index_etf_and_keep_snapshot_limits() {
        for id in ["f1a", "f3a", "f4a", "f4c", "f4d", "rsi2_5d", "tps_stocks", "x555", "h10"] {
            let d=def(id,"stc9");
            // Declared index/ETF application (user decision 2026-10-21); unknown tickers still refused.
            assert!(check(&d,"NIFTY 50",false).is_none());
            assert!(check(&d,"SPY",false).is_none());
            assert!(check(&d,"RELIANCE",true).is_none());
            assert!(check(&d,"RELIANCE",false).is_some());
            let json=metadata_json(&d);
            assert!(json.contains("\"preferred_basket\":\"nifty50\""));
            assert!(json.contains("survivorship"));
        }
    }
    #[test]
    fn index_rules_and_real_etf_rules_are_distinct() {
        let d=def("r25_rsi25_official_sma200","rsi25");
        assert!(check(&d,"NIFTY 50",false).is_none());
        assert!(check(&d,"RELIANCE",true).is_none() && check(&d,"SPY",false).is_none()); // open-all 23 Oct 2026
        assert!(check(&def("r25_unlisted","rsi25"),"SPY",false).is_some());
        let etf=def("hpetf_3dhl_long","hpetf");
        assert!(check(&etf,"SPY",false).is_none());
        assert!(check(&etf,"IWM",false).is_none());
        assert!(check(&etf,"DJI",false).is_none());
        assert!(check(&etf,"NIFTY 50",false).is_none());
        assert!(check(&etf,"RELIANCE",true).is_none());
        // Only listed ids are opened: an unlisted rule of the same book keeps its old admission.
        let unlisted=def("ss_long_2nd","etfss");assert!(open_instrument_label(&unlisted).is_none());
        assert_eq!(policy(&unlisted).allowed_types,base_policy(&unlisted).allowed_types);
        let macs=def("lkqts_macs","lkqts");assert!(open_instrument_label(&macs).is_none());
    }
    #[test]
    fn radge_plain_review_does_not_admit_stops_or_other_instruments() {
        let d=def("radge_oc_long","radge");
        assert!(reviewed_cash_rule(&d));
        let p=policy(&d);
        assert_eq!(base_policy(&d).requirement,"index");
        assert_eq!(p.allowed_types,&["index","etf","individual_stock"]); // open-all 23 Oct 2026
        assert!(p.market_adaptation);
        for t in ["NIFTY 50","SPX","SPY","NIFTYBANK"] {assert!(check(&d,t,false).is_none(),"{t}");}
        assert!(check(&d,"RELIANCE",true).is_none());
        for id in ["radge_oc_long_stop","radge_oc_short_stop"] {
            assert!(!reviewed_cash_rule(&def(id,"radge")));
        }
        assert!(reviewed_cash_rule(&def("radge_ma220","radge"))); // lane K74 (#277 (2)): radge::ADMISSION_MA220
        assert!(!reviewed_cash_rule(&def("radge_oc_long","other_book")));
        assert!(metadata_json(&d).contains("\"source_performance_reproduced\":false"));
    }
    #[test]
    fn brock_review_is_exact_and_cannot_inherit_multi_asset_admission() {
        let reviewed=["bllstr_vma_1_50_0","bllstr_fma_1_50_0"];
        for d in crate::books::bllstr::catalogue() {
            if reviewed.contains(&d.id) {
                assert!(reviewed_cash_rule(&d));
                let p=policy(&d);
                assert_eq!(base_policy(&d).requirement,"index");
                assert_eq!(p.allowed_types,&["index","etf","individual_stock"]); // open-all 23 Oct 2026
                assert!(p.market_adaptation);
                for ticker in ["NIFTY 50","SPX","SPY","QQQ"] {assert!(check(&d,ticker,false).is_none());}
                for ticker in ["RELIANCE","AAPL"] {assert!(check(&d,ticker,true).is_none());}
                assert!(metadata_json(&d).contains("\"source_rule_reviewed\":true"));
                assert!(metadata_json(&d).contains("\"source_performance_reproduced\":false"));
                assert!(!reviewed_cash_rule(&def(d.id,"kftsm")));
                assert!(!reviewed_cash_rule(&def(d.id,"radge")));
            } else {
                // 25 Oct 2026: the other 24 specifications have their own review (Lakonishok block), not an inherited one
                assert!(crate::books::bllstr::reviewed(d.id) && (crate::books::bllstr::ADMISSION.reviewed)(&d),"{} inherited a review",d.id);
                assert_eq!(policy(&d).requirement,"index_etf_or_stock");
            }
        }
    }
    #[test]
    fn leverage_futures_options_and_portfolios_cannot_become_cash_backtests() {
        // s12345 is opened as a labelled declared application (connors-leftovers), see its own test
        // hmrw_sp500_rotation and alpha_weekly_mr run on the basket account since lane K56 (basket_rules_run_on_their_index_calendars)
        for (id,book) in [/* lwdg2_0105: intraday wave 1 */("lev_calls","stc9")] {
            let d=def(id,book);
            for (ticker,native) in [("NIFTY 50",false),("SPY",false),("RELIANCE",true)] {
                assert_eq!(check(&d,ticker,native).unwrap().status,"needs_data");
            }
        }
        assert_eq!(selected_type("FO CASH CURRENT",false),"unknown");
        assert_eq!(selected_type("RELIANCE",true),"individual_stock");
    }
    #[test]
    fn no_keyword_or_new_book_name_can_automatically_admit_a_method() {
        let d=def("future_new_method","hpetf");
        assert_eq!(policy(&d).requirement,"source_review_required");
        assert_eq!(check(&d,"SPY",false).unwrap().status,"not_testable");
        let spoof=def("f1a","new_unreviewed_book");
        assert_eq!(policy(&spoof).requirement,"source_review_required");
        assert!(check(&spoof,"RELIANCE",true).is_some());
        assert_eq!(selected_type("SPY_FAKE",false),"unknown");
        assert_eq!(selected_type("NIFTY SOMETHING",false),"unknown");
    }
    #[test]
    fn only_explicit_source_permission_or_declared_adaptation_allows_multiple_types() {
        let d=def("pbs_percent_b_swing","pctb");
        for (ticker,native) in [("NIFTY 50",false),("SPY",false),("RELIANCE",true)] {assert!(check(&d,ticker,native).is_none());}
        let d=def("ch_65sma3cc","ch_bta");
        assert!(policy(&d).market_adaptation);
        assert!(check(&d,"RELIANCE",true).is_none());
        assert!(check(&d,"DJI",false).is_none());
        assert!(metadata_json(&d).contains("\"source_performance_reproduced\":false"));
        assert!(check(&def("ch_cbpb_dollar","ch_bta"),"NIFTY 50",false).is_some());
    }
    #[test]
    fn per_rule_exceptions_avoid_a_misleading_book_title_classification() {
        assert_eq!(base_policy(&def("lwrsr_oct_apr","lwrsr")).requirement,"index");
        assert_eq!(policy(&def("lwrsr_stock_selection","lwrsr")).requirement,"portfolio");
        assert_eq!(policy(&def("alpha_spy_rsi4_mr","alpha")).requirement,"index_etf_or_stock");
        assert_eq!(policy(&def("alpha_weekly_mr_single","alpha")).requirement,"source_review_required");
        // Appendix A1 trend rule: single-instrument, no ranking -> actual ETF, index as a declared application; never a stock.
        let tf=def("alpha_trend_6m","alpha");
        assert!(reviewed_cash_rule(&tf));assert_eq!(base_policy(&tf).requirement,"index_or_etf");assert!(policy(&tf).market_adaptation);
        for t in ["SPY","QQQ","SMH","SPX","NIFTY 50","NIFTYBANK"] {assert!(check(&tf,t,false).is_none(),"{t}");}
        assert!(check(&tf,"RELIANCE",true).is_none()); // open-all 23 Oct 2026
        assert!(metadata_json(&tf).contains("\"declared_application\":\"Book tested on nine US sector ETFs"));
        for id in ["alpha_weekly_mr_single","alpha_weekly_mr"] {assert!(!reviewed_cash_rule(&def(id,"alpha")),"{id}");}
        assert_eq!(policy(&def("radge_ma220","radge")).requirement,"index_etf_or_stock"); // lane K74 (#277 (2))
        assert_eq!(base_policy(&def("radge_oc_long","radge")).requirement,"index");
        assert_eq!(policy(&def("jc5dm_long","jc5dm")).requirement,"individual_stock");
        assert!(check(&def("jc5dm_long","jc5dm"),"NIFTY 50",false).is_some());
    }
    #[test]
    fn mixed_stock_etf_and_index_book_uses_the_specific_rule_population() {
        assert!(check(&def("ststw_rsi2_under5","ststw"),"NIFTY 50",false).is_none());
        assert!(check(&def("ststw_rsi2_under5","ststw"),"SPY",false).is_none()); // open-all 23 Oct 2026
        assert!(check(&def("ststw_double7","ststw"),"SPY",false).is_none());
        assert!(check(&def("ststw_double7","ststw"),"NIFTY 50",false).is_none());
        assert!(check(&def("ststw_sp_short","ststw"),"SPY",false).is_none());
        assert!(check(&def("ststw_sp_short","ststw"),"NIFTY 50",false).is_none());
        assert!(check(&def("ststw_sp_short","ststw"),"RELIANCE",true).is_none()); // open-all 23 Oct 2026
        // Current snapshot stock prices do not enable the absent original pooled universe.
        assert!(check(&def("ststw_intraday_drops_highs","ststw"),"RELIANCE",true).is_some());
    }
    #[test]
    fn source_dollar_price_and_tick_rules_are_not_reinterpreted_as_rupees() {
        for (id,book) in [("afactor_baseline","afactor"),("jc5dm_long","jc5dm"),("jc5dm_short","jc5dm"),
            ("r3r4_lowprice","r3r4"),("r3r4_lowprice_scale","r3r4"),
            ("ats_15min_adx_breakout_equities","ats")] {
            let d=def(id,book);
            let issue=check(&d,"RELIANCE",true).expect("Native stock type must not bypass source currency");
            assert_eq!(issue.status,"needs_data");
            assert!(issue.note.contains("USD")&&issue.note.contains("INR"));
            let json=metadata_json(&d);
            // afactor_baseline: Indian stocks admitted with the USD price filter omitted (user decision 2026-10-21)
            assert!(json.contains(if id=="afactor_baseline" {"\"native_india_currency_admitted\":true"} else {"\"native_india_currency_admitted\":false"}));
            assert!(json.contains("\"source_price_unit\":\"USD\""));
            assert_eq!(policy(&d).preferred_basket,Some("nifty50"));
        }
    }
    #[test]
    fn price_independent_stock_rules_and_existing_ticker_aliases_stay_eligible() {
        for id in ["f1a","f3a","f4a","f4c","f4d","rsi2_5d","tps_stocks","x555","h10"] {
            assert!(check(&def(id,"stc9"),"RELIANCE",true).is_none());
        }
        assert!(check(&def("r3r4_base","r3r4"),"RELIANCE",true).is_none());
        for ticker in ["NIFTYBANK","NIFTYIT","NIFTYMIDCAP100","NIFTYMIDCAPSELECT"] /* K58 #227 */ {assert_eq!(selected_type(ticker,false),"index");}
        for ticker in ["MDY","SMH"] {assert_eq!(selected_type(ticker,false),"etf");}
        assert!(metadata_json(&def("f1a","stc9")).contains("\"native_india_currency_admitted\":true"));
    }
    #[test]
    fn trusted_us_company_stock_is_not_an_etf_or_index_and_does_not_certify_dollar_units() {
        let e=NativeEvidence::us_test_fixture();
        assert!(check_native(&def("f1a","stc9"),"AAPL",&e).is_none());
        assert!(check_native(&def("f3a","stc9"),"AABA-201910",&e).is_none());
        assert!(check_native(&def("r3","stc9"),"SPX",&e).is_some(),"Even an index-like ticker cannot change trusted stock type");
        assert!(check_native(&def("hpetf_3dhl_long","hpetf"),"SPY",&e).is_none(),"Opened 22 Oct 2026: a trusted stock is admitted");
        assert!(check_native(&def("ats_cbp","ats"),"AAPL",&e).is_none(),"connors-final: CBP runs on US stocks with the literal $20");
        for (id,book) in [("jc5dm_long","jc5dm")] {
            let issue=check_native(&def(id,book),"AAPL",&e).unwrap();assert_eq!(issue.status,"needs_data");assert!(issue.note.contains("USD"),"{id}");
        }
        // User decision 2026-10-21: a USD price filter is applied as printed on a US stock; the stock tick is the real one.
        for (id,book) in [("afactor_baseline","afactor"),("r3r4_lowprice","r3r4"),("r3r4_lowprice_scale","r3r4"),("ats_dvmtm","ats")] {
            assert!(check_native(&def(id,book),"AAPL",&e).is_none(),"{id}");
        }
        // Existing admission API has no client currency argument and preserves
        // Indian defaults even if a client adds a misleading ticker suffix.
        assert!(check(&def("afactor_baseline","afactor"),"RELIANCE?currency=USD",true).unwrap().note.contains("INR"));
        // 2026-10-21: afactor_baseline runs on Indian stocks (USD price filter omitted, labelled); the R3/R4 USD 1-15 band stays held.
        let inr=NativeEvidence::india_test_fixture();
        assert!(check_native(&def("afactor_baseline","afactor"),"RELIANCE",&inr).is_none());
        for id in ["r3r4_lowprice","r3r4_lowprice_scale"] {assert!(check_native(&def(id,"r3r4"),"RELIANCE",&inr).unwrap().note.contains("price band is the strategy itself"));}
    }
    #[test]
    fn ehlers_review_is_exact_and_mama_requires_actual_stock() {
        let mama=def("ehmd_mama","ehmd");
        for ticker in ["NIFTY 50","SPY"] {assert!(check(&mama,ticker,false).is_none());}
        assert!(check(&mama,"RELIANCE",true).is_none());
        assert!(check_native(&mama,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
        for id in ["ehrs_sinetrend","ehrs_sinetrend_trend","ehrs_sinetrend_cp115","ehrs_sinetrend_cp115_trend"] {
            let st=def(id,"ehrs");assert!(reviewed_cash_rule(&st));
            for ticker in ["NIFTY 50","SPY"] {assert!(check(&st,ticker,false).is_none());}
            assert!(check(&st,"RELIANCE",true).is_none());
            assert!(policy(&st).source_basis.contains("Ehlers"));assert!(!policy(&st).source_basis.contains("Kaufman"));
            assert_eq!(policy(&def(id,"other_book")).requirement,"source_review_required");
        }
        for (id,book) in [("ehrs_sinetrend_cp110","ehrs"),("ehrs_sinewave_cycle","ehrs"),("ehrs_optimum_predictor","ehrs"),("ehrs_adaptive_osc","ehrs"),("ehrs_snr_filter","ehrs"),("ehmd_new_unreviewed","ehmd")] {
            assert_eq!(policy(&def(id,book)).requirement,"source_review_required");
        }
        assert_eq!(policy(&def("ehmd_mama","other_book")).requirement,"source_review_required");
    }
    #[test]
    fn us_stock_filters_require_us_source_benchmark_and_cboe_vix_context() {
        let e=NativeEvidence::us_test_fixture();let lf=def("tps_stocks","stc9");
        for benchmark in [None,Some("NIFTY 50"),Some("NDX"),Some("DJI"),Some("RUT")] {
            let issue=check_native_market_inputs(&lf,&e,benchmark,None).unwrap();assert!(issue.note.contains("SPX")&&issue.note.contains("volume"));
        }
        assert!(check_native_market_inputs(&lf,&e,Some("SPX"),None).is_none());
        let mut vix=def("f1a","stc9");vix.needs_vix=true;
        for volatility in [None,Some("INDIA VIX"),Some("VIX")] {assert!(check_native_market_inputs(&vix,&e,None,volatility).unwrap().note.contains("CBOE VIX"));}
        assert!(check_native_market_inputs(&vix,&e,None,Some("CBOE VIX")).is_none());
        assert!(check_native_market_inputs(&def("f1a","stc9"),&e,None,None).is_none());
    }
}

#[cfg(test)]
mod next_burns_policy_tests {
    use super::*;
    #[test]
    fn four_burns_long_versions_require_actual_stock_and_do_not_admit_shorts() {
        for &id in crate::books::sbma::FOUR_REVIEWED_STOCK_IDS {
            let d=crate::books::sbma::catalogue().into_iter().find(|d|d.id==id).unwrap();
            let p=policy(&d);assert!(reviewed_cash_rule(&d));assert_eq!(p.allowed_types,&["index","etf","individual_stock"]);
            assert!(p.market_adaptation);assert!(p.source_basis.contains("FOUR-LONG"));
            assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            for ticker in ["NIFTY 50","SPX","SPY","QQQ"] {assert!(check(&d,ticker,false).is_none());}
            let mut wrong=d;wrong.book="unknown";assert!(!reviewed_cash_rule(&wrong));
        }
        for id in ["sbma_sma200_short","sbma_x_10e30e_sar"] {
            let d=crate::books::sbma::catalogue().into_iter().find(|d|d.id==id).unwrap();assert!(!reviewed_cash_rule(&d));
        }
    }
    #[test]
    fn exact_three_long_stock_ids_preserve_two_reviewed_and_short_hold() {
        let defs=crate::books::sbma::catalogue();
        for &id in crate::books::sbma::NEXT_REVIEWED_STOCK_IDS {
            let def=defs.iter().find(|d|d.id==id).unwrap();let p=policy(def);
            assert!(reviewed_cash_rule(def)); assert_eq!(p.allowed_types,&["index","etf","individual_stock"]);
            assert!(p.market_adaptation); assert!(p.source_basis.contains("hypothetical"));
            let mut wrong_book=crate::books::sbma::catalogue().into_iter().find(|d|d.id==id).unwrap();wrong_book.book="unknown";assert!(!reviewed_cash_rule(&wrong_book));
        }
        for id in ["sbma_sma50_long","sbma_x_5s20s"] {assert!(reviewed_cash_rule(defs.iter().find(|d|d.id==id).unwrap()));}
        for id in ["sbma_sma200_short","sbma_x_10e30e_sar","sbma_x_10e50e_rsi"] {
            let def=defs.iter().find(|d|d.id==id).unwrap();assert!(!reviewed_cash_rule(def));
            assert_eq!(policy(def).requirement,"source_review_required");
        }
    }
}

#[cfg(test)]
mod kestner_next_policy_tests {
    use super::*;
    fn definition(id:&str)->StrategyDef {crate::books::lkqts::catalogue().into_iter().find(|d|d.id==id).unwrap()}
    #[test]
    fn exact_next_profiles_remain_stock_only_with_qualified_account_claims() {
        for &id in crate::books::lkqts::NEXT_CANDIDATE_IDS {
            let d=definition(id);let p=policy(&d);
            assert!(reviewed_kestner_stock(&d));assert!(reviewed_cash_rule(&d));
            assert_eq!(p.allowed_types,&["index","etf","individual_stock"]);assert_eq!(p.execution_scope,"single_symbol_stock_price_research");
            assert!(p.source_basis.contains("declared conventions"));assert!(p.source_basis.contains("nonpositive"));
            for symbol in ["SPX","NDX","SPY","QQQ","NIFTY 50"] {assert!(check(&d,symbol,false).is_none());}
            for symbol in ["AAPL","NIFTY31JAN2008FUT"] {assert!(check(&d,symbol,false).is_some());}
            assert!(check_native(&d,"AAPL",&NativeEvidence::us_test_fixture()).is_none());
            let json=metadata_json(&d);assert!(json.contains("\"source_performance_reproduced\":false"));assert!(json.contains("\"source_convention\":"));
            let mut forged=d;forged.book="another_book";assert!(!reviewed_kestner_stock(&forged));assert!(!reviewed_cash_rule(&forged));
        }
        let rsi=metadata_json(&definition("lkqts_rsi14"));assert!(rsi.contains("four checked normalized-account cost cases are correctly withheld"));
        for id in ["lkqts_stoch14","lkqts_mom20","lkqts_cb_pyr"] {assert!(!reviewed_kestner_stock(&definition(id)));}
    }
    #[test]
    fn earlier_kestner_policy_keeps_its_own_source_basis() {
        for &id in crate::books::lkqts::STOCK_CANDIDATE_IDS {
            let d=definition(id);let p=policy(&d);assert!(p.source_basis.contains("only channel40/20, SMA10/40 and momentum80"));
            assert!(!metadata_json(&d).contains("selected_account_checks"));
        }
    }
}

#[cfg(test)]
mod connors_index_routing_tests {
    use super::*;
    fn find(id:&str)->StrategyDef {crate::connors::catalogue().into_iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id} missing"))}
    #[test]
    fn non_ranking_connors_stock_rules_also_admit_index_and_etf_with_visible_label() {
        assert_eq!(CONNORS_INDEX_IDS.len(),22);
        for &id in CONNORS_INDEX_IDS {
            let d=find(id);let p=policy(&d);
            assert_eq!(p.allowed_types,&["index","etf","individual_stock"],"{id}");
            assert_eq!(p.requirement,"index_etf_or_stock");assert!(p.market_adaptation);
            assert!(p.source_basis.contains("index/ETF runs are a declared application, not the author's test"),"{id}");
            assert!(p.source_basis.contains("always met there"));
            // VIX India block (24 Oct 2026): CVR I on stocks also runs on Indian instruments (real India VIX opens from 2015).
            for tk in ["NIFTY 50","NIFTYBANK","SPX","SPY","QQQ"] {assert!(check(&d,tk,false).is_none(),"{id} {tk}");}
            assert!(check(&d,"NIFTY FUTURE",false).is_some());
            let json=metadata_json(&d);assert!(json.contains("\"declared_application\":\"Book tested on US stocks"));assert!(json.contains("\"market_adaptation\":true")&&json.contains("\"source_performance_reproduced\":false"));
            // Native stocks keep the previous result, including the USD-unit holds.
            assert_eq!(check(&d,"RELIANCE",true).is_none(),p.native_currency_constraint.is_none(),"{id}"); // VIX India block: ats_cvr_equities too
        }
        for id in ["r3r4_midcap","r3r4_midcap_scale"] {
            let d=find(id);assert_eq!(policy(&d).allowed_types,&["individual_stock"]);
            for tk in ["NIFTY 50","SPX","SPY"] {assert!(check(&d,tk,false).unwrap().note.contains("upper bound of 30 is never met"),"{id} {tk}");}
            assert!(check(&d,"RELIANCE",true).is_none());
        }
    }
    #[test]
    fn rotation_rules_run_on_spy_only() {
        for id in crate::books::rotation::IDS.iter().filter(|id| **id!="kbttm_rotation") { // runs on the $COMP calendar
            let d=find(id);let p=policy(&d);
            assert_eq!((p.requirement,p.allowed_types),("etf",&["etf"][..]),"{id}");
            assert!(check(&d,"SPY",false).is_none(),"{id}");
            for tk in ["NIFTY 50","SPX"] {assert!(check(&d,tk,false).is_some(),"{id} {tk}");}
            assert_eq!(crate::gate::get(id).and_then(|g|g.allowed),Some(&["SPY"][..]),"{id}");
        }
    }
    #[test]
    fn basket_rules_run_on_their_index_calendars() {
        for id in crate::books::rotation::BASKET_IDS {
            let d=find(id);let p=policy(&d);
            assert_eq!((p.requirement,p.allowed_types),("index_or_etf",&["index","etf"][..]),"{id}");
            let allowed=crate::gate::get(id).and_then(|g|g.allowed).unwrap();
            assert_eq!(allowed,&["SPY"][..],"{id}"); // India withheld (#239 (2))
            for tk in allowed {assert!(check(&d,tk,false).is_none(),"{id} {tk}");}
        }
    }
    #[test]
    fn ranking_and_portfolio_methods_stay_stock_or_portfolio_only() {
        // connors-final 26 Oct 2026: ats_cbp now runs on US stocks, indices and ETFs ($20 kept, US only), see cbp_us
        assert!(policy(&find("ats_cbp")).allowed_types.contains(&"individual_stock") && check(&find("ats_cbp"),"NIFTY 50",false).is_some() && check(&find("ats_cbp"),"SPY",false).is_none());
        // alpha_rising_assets / alpha_dyn_treasuries run as ETF rotations on the SPY calendar since lane K28 (rotation_rules_run_on_spy_only)
        // alpha_weekly_mr and hmrw_sp500_rotation rank the stock baskets since lane K56 (basket_rules_run_on_their_index_calendars)
        for id in ["alpha_etf_avalanches","alpha_formula_portfolio","afactor_portfolio"] {
            let d=find(id);let p=policy(&d);
            assert!(!p.allowed_types.contains(&"index")&&!p.allowed_types.contains(&"etf"),"{id}");
            assert!(!CONNORS_INDEX_IDS.contains(&id));
            for tk in ["NIFTY 50","SPX","SPY"] {assert!(check(&d,tk,false).is_some(),"{id} {tk}");}
        }
    }
}
#[cfg(test)]
mod bernstein_g2_tests {
    use super::*;
    #[test]
    fn bernstein_g2_admits_exact_ids_on_their_instruments() {
        use crate::books::{jb30d,jbudt,jbcdt2};
        let cat:Vec<_>=jb30d::catalogue().into_iter().chain(jbudt::catalogue()).chain(jbcdt2::catalogue()).collect();
        let admitted:Vec<&str>=cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)).map(|d|d.id).collect(); // jb30d_gap_pct: intraday wave 1
        assert_eq!(admitted.len(),20); // R4 #1284: + jbcdt2_multigap // + jb30d_oc8_target; lane R2D (R4 #297): + jbudt_gap_fpo, jbudt_gap_split (labelled stop reading); R4 #1075: + jb30d_rev_simple, jb30d_sp_seasonal_trig
        let (us,india)=(NativeEvidence::us_test_fixture(),NativeEvidence::india_test_fixture());
        for d in cat.iter().filter(|d|reviewed_cash_rule(d)&&!intraday_p1(d)) {
            assert!(matches!(d.status,crate::connors::Status::Live),"{}",d.id);
            if crate::intraday_ep6::held_note(d.id,"SPX").is_some() {continue;} // K62 #246: held (intraday_ep6::HELD)
            if matches!(d.id,"jb30d_rev_buy_stop"|"jb30d_rev_buy_3pc"|"jbcdt2_dbo_mon"|"jbcdt2_dbo_thu"|"jbcdt2_multigap") {
                assert!(check(d,"SPX",false).is_none(),"{}",d.id);
                for t in ["SPY","NDX","NIFTY 50"] {assert!(check(d,t,false).is_some(),"{} {t}",d.id);}
                assert!(check_native(d,"AAPL",&us).is_some());
            } else if d.id=="jbcdt2_preholiday_oc" {
                for t in ["SPX","SPY","QQQ","DJI"] {assert!(check(d,t,false).is_none(),"{t}");}
                assert!(check_native(d,"AAPL",&us).is_none());
                assert!(check(d,"NIFTY 50",false).is_some()&&check_native(d,"RELIANCE",&india).is_some());
            } else {
                for t in ["SPX","SPY","QQQ","NIFTY 50","NIFTYBANK"] {assert!(check(d,t,false).is_none()||m3_withdrawn(d.id,t),"{} {t}",d.id);}
                assert!(check_native(d,"AAPL",&us).is_none()&&check_native(d,"RELIANCE",&india).is_none(),"{}",d.id);
            }
        }
        // R4 #1075: listed on the S&P futures series only; SPY and SPX stay refused
        let sell=cat.iter().find(|d|d.id=="jb30d_rev_sell_fpo").unwrap();
        for t in ["SPY","SPX"] {assert!(check(sell,t,false).is_some(),"{t}");}
        // Held: same-day gap stops, intraday, missing numbers, chart judgement.
        for d in cat.iter().filter(|d|matches!(d.id,/* jbudt_gap_fpo, jbudt_gap_split: lane R2D, R4 #297 *//* jb30d_gap_tick, jb30d_gap_pct: intraday wave 1 */"jbudt_dow"/* jbudt_pop: 5-minute bars, intraday_ep lane K55 */|"jbcdt2_inside_day"|"jbcdt2_or30")) {
            assert!(!reviewed_cash_rule(d),"{}",d.id);
            assert_eq!(policy(d).requirement,"source_review_required");
        }
        assert!(crate::books::jbcdt::catalogue().iter().all(|d|!reviewed_cash_rule(d)||intraday_p1(d))); // intraday wave 2b: jbcdt_gap_go on 1-minute bars
    }
}
#[cfg(test)]
mod held_reason_tests {
    use super::*;
    #[test]
    fn unadmitted_connors_rules_state_their_plain_reason_with_unchanged_status() {
        for (id,book,headline) in [("hfm_hv","hfm","Held: rules not fully defined."),("btp_momentum_gap","btp","Held: rules not fully defined."),("alpha_weekly_mr_single","alpha","Held: ranking method.")] {
            let d=crate::connors::catalogue().into_iter().find(|d|d.id==id&&d.book==book).unwrap();
            let issue=check(&d,"SPX",false).unwrap();
            assert_eq!(issue.status,"not_testable","{id}");assert!(issue.note.starts_with(headline),"{id}: {}",issue.note);
        }
        assert_eq!(crate::readiness::plain_gate_reason("x. checker: changed verified -> withheld W1. path_check SPX same_day_logret_share 1.0."),"x. The independent re-check changed this from matched to withheld. Same-day check, SPX share of gain from same-day trades 1.0.");
    }
}

#[cfg(test)]
mod connors_final_tests {
    use super::*;
    fn d(id:&str,book:&str)->StrategyDef {crate::guru_catalogue("connors").into_iter().find(|x|x.id==id&&x.book==book).unwrap()}
    #[test]
    fn nse_breadth_twins_run_on_every_indian_index_and_stock_and_never_on_us_ones() { // R1 audit 19 Nov 2026
        let (us,india)=(NativeEvidence::us_test_fixture(),NativeEvidence::india_test_fixture());
        for &(book,id) in NSE_BREADTH_TWINS {
            let x=d(id,book);
            assert_eq!(policy(&x).requirement,"index_etf_or_stock","{id}");assert!(nse_breadth(&x)&&nse_breadth_twin(&x),"{id}");
            let m=metadata_json(&x);assert!(m.contains("UNVERIFIED")&&m.contains("actual Indian stocks"),"{id}");
            for t in ["NIFTY 50","NIFTYBANK","NIFTYMIDCAP100"] {assert!(check(&x,t,false).is_none(),"{id} {t}");}
            assert!(check_native(&x,"RELIANCE",&india).is_none(),"{id} RELIANCE");
            for t in ["SPX","SPY","QQQ"] {assert!(check(&x,t,false).is_some(),"{id} {t}");}
            assert!(check_native(&x,"AAPL",&us).is_some(),"{id} AAPL");
        }
    }
    #[test]
    fn nyse_breadth_rules_run_on_every_us_instrument_and_never_on_indian_ones() {
        let (us,india)=(NativeEvidence::us_test_fixture(),NativeEvidence::india_test_fixture());
        for &(book,id) in NYSE_BREADTH_RULES {
            let x=d(id,book);
            assert_eq!(policy(&x).requirement,"index_etf_or_stock","{id}");assert!(metadata_json(&x).contains("NYSE breadth"),"{id}");
            for t in ["SPX","SPY","NDX","DJI","QQQ","IWM","EFA"] {assert!(check(&x,t,false).is_none(),"{id} {t}");}
            assert!(check_native(&x,"AAPL",&us).is_none(),"{id} AAPL");
            for t in ["NIFTY 50","NIFTYBANK"] {assert_eq!(check(&x,t,false).is_none(),book=="spmt","{id} {t}");} // R4 #340: spmt reads the held NSE breadth on India
            if book!="spmt" {assert!(check_native(&x,"RELIANCE",&india).is_some(),"{id} RELIANCE");}
        }
        for (id,book) in [("ats_padi_nse","ats"),("ptjmt_padi_nse","ptjmt"),("hfm_chadtp_nse","hfm"),("ss_ad_market_buster_nse","ss")] {assert!(nse_breadth_held(&d(id,book),"NIFTY 50").is_none(),"{id}");assert!(nse_breadth(&d(id,book)) && metadata_json(&d(id,book)).contains("UNVERIFIED"),"{id}");} // R4 #340
    }
    #[test]
    fn ststw_stock_tests_cbp_and_treasury_sleeve_scopes() {
        let (us,india)=(NativeEvidence::us_test_fixture(),NativeEvidence::india_test_fixture());
        for id in crate::books::ststw::STOCK_STUDIES {
            let x=d(id,"ststw");assert!(check_native(&x,"AAPL",&us).is_none() && check(&x,"SPY",false).is_none(),"{id}");
            assert_eq!(check_native(&x,"RELIANCE",&india).is_none(),!crate::books::ststw::usd_filter(id),"{id}");
            assert_eq!(check(&x,"NIFTY 50",false).is_none(),!crate::books::ststw::usd_filter(id),"{id}");
        }
        for (id,book) in [("ats_cbp","ats"),("btp_cbp_short","btp")] {
            let x=d(id,book);assert!(reviewed_cash_rule(&x) && check_native(&x,"AAPL",&us).is_none() && check(&x,"SPY",false).is_none(),"{id}");
            assert!(check_native(&x,"RELIANCE",&india).unwrap().note.contains("$20") && check(&x,"NIFTY 50",false).is_some(),"{id}");
        }
        let dt=d("alpha_dyn_treasuries_sleeve","alpha");
        for t in ALPHA_DT_ETFS {assert!(check(&dt,t,false).is_none(),"{t}");}
        for t in ["SPY","IEI","SPX","NIFTY 50"] {assert!(check(&dt,t,false).is_some(),"{t}");}
        assert!(check_native(&dt,"AAPL",&us).is_some());
        for t in US_ETFS {assert_eq!(selected_type(t,false),"etf","{t}");}
    }
}
#[cfg(test)]
mod decision_179_tests {
    use super::*;
    #[test]
    fn tradable_check_withdraws_flagged_cash_index_daily_results_and_is_decided_first() {
        let cat=crate::connors::catalogue();
        let find=|id:&str|cat.iter().find(|d|d.id==id).unwrap_or_else(||panic!("{id}"));
        assert_eq!((M3_SPX.len(),M3_NDX.len(),M3_DJI.len()),(74,18,45)); // + PA1 scrfobv_3ema (NDX) // + PA2 scuhnn_nnp (SPX, DJI) // + K70 as51_donchian_pb, as51_fractal_sma (SPX) // - K63 part C #255 re-admits (ss_hist_vol_crabel, ss_three_day_unfilled_gap) // - K63 #255 re-admits (ltcoat_coat_tails, scluisi_nr, stad2_adxdiff, stad6_adxmac; jrfsp_weekly_breakout, lgtt30_tt30, putg_pattern_vbo) // + K54 ftm_rg_oops (NDX) // + K47 jkbk_starting_point (SPX, DJI), tscom_imaster (SPX) // + K43 stad9_luxor, stad13_luxor (SPX) // M4 re-check (#200); K40 scluisi_nr (#207) and K41 scjleq_vol (SPX, DJI)
        for (list,x,y) in [(M3_SPX,"SPX","SPY"),(M3_NDX,"NDX","QQQ"),(M3_DJI,"DJI","DIA")] {
            for id in list {
                let d=find(id);
                if d.status!=crate::connors::Status::Live {continue;} // held since (K37: rarsys_trend_weaver, lead decision 199)
                if m3_released(id,x) {continue;} // Q420: re-tested on the clean window, published from m3_clean_from
                assert!(check(d,x,false).unwrap().note.contains(&format!("{}; on the tradable {y} over the same dates this rule fails the check (M3)",m3_reason(id,x))),"{id} {x}");
                assert!(tradable_check_issue(d,y,false).is_none(),"{id} {y}");
                assert!(tradable_check_issue(d,"AAPL",true).is_none() || crate::intraday_ep6::WINDOW_ONLY.contains(id),"{id}"); // K62 #243 (c)
                if let Some(g)=crate::gate::get(id) {assert!(g.ours.contains("M3 tradable-vs-cash daily check (#179, flagged)")&&g.reason.contains("Decision #179"),"{id}");}
            }
        }
        // Q420: the released pairs are subsets of the flagged lists, published only from their clean dates
        assert_eq!((M3_REL_SPX.len(),M3_REL_NDX.len(),M3_REL_DJI.len()),(38,6,11));
        assert!(M3_REL_SPX.iter().all(|i|M3_SPX.contains(i)) && M3_REL_NDX.iter().all(|i|M3_NDX.contains(i)) && M3_REL_DJI.iter().all(|i|M3_DJI.contains(i)));
        assert_eq!((m3_clean_from(M3_REL_SPX[0],"SPX"),m3_clean_from(M3_REL_SPX[0],"NIFTY 50"),m3_clean_from(M3_REL_SPX[0],"NIFTYBANK"),m3_clean_from(M3_REL_NDX[0],"NDX"),m3_clean_from(M3_REL_DJI[0],"DJI")),
            (Some("2014-01-01"),None,None,Some("2001-01-01"),Some("2016-01-01")));
        assert!(m3_clean_from(M3_REL_SPX[0],"NDX").is_none() && m3_clean_from("rarsys_trend_weaver","SPX").is_none());
        for id in M3_SPX {for t in ["NIFTY 50","NIFTYBANK"] {if crate::fut1::applies(id,t) {continue;} /* R4 #416 */ assert!(check(find(id),t,false).unwrap().note.contains("the US tradable check failed; the vault has no tradable India series"),"{id} {t}");}}
        for id in M3_NDX.iter().chain(M3_DJI).filter(|id|!M3_SPX.contains(id)) {assert!(tradable_check_issue(find(id),"NIFTY 50",false).is_none(),"{id}");}
        // reason order (K26 live check): the ticker-policy refusal wins over any coverage message, here no minute bars at all
        let rows=|t:&str|->Vec<crate::Row>{(0..300).map(|i|crate::Row{ticker:t.into(),date:format!("{}-{:02}-{:02}",2000+i/250,i%12+1,i%28+1),open:100.,high:101.,low:99.,close:100.,volume:Some(1.)}).collect()};
        for (id,t,want) in [("hfm_news","NIFTY 50","#177a"),("hfm_news","SPX","#177a"),("tcdt_ctl_m80","SPX","#177b"),(M3_SPX[0],"SPX","#179"),(M3_SPX[0],"NIFTY 50","#179")] {
            if crate::fut1::applies(id,t) {continue;} // R4 #416: a FUT1 re-opened pair is no longer refused by #179
            let r=rows(t);let ctx=crate::connors::Ctx::new(&r,&r,&[]);
            assert!(crate::readiness::check(&ctx,find(id),10,299,&crate::connors::Params::new()).unwrap().note.contains(want),"{id} {t}");
        }
        let r=rows("SPY");let ctx=crate::connors::Ctx::new(&r,&r,&[]);
        assert!(crate::readiness::check(&ctx,find("hfm_news"),10,299,&crate::connors::Params::new()).is_none_or(|i|!i.note.contains("decision #17")));
    }
}

#[cfg(test)]
mod nthex_tests {
    #[test]
    fn the_high_yield_cards_run_on_nthex_only() {
        let defs = crate::connors::catalogue();
        let card = |id: &str| defs.iter().find(|d| d.id == id).unwrap();
        for id in crate::futures::NTHEX_CARDS {
            assert!(super::check(card(id), crate::futures::NTHEX_TICKER, false).is_none(), "{id}");
            for t in ["SPX", "SPY"] { assert!(super::check(card(id), t, false).is_some(), "{id} {t}"); }
        }
        assert!(super::check(card("mahrs_muni_stop"), crate::futures::NTHEX_TICKER, false).is_some());
    }
}
#[cfg(test)]
#[test]
fn ste_per_stock_runs_on_us_stocks_only() {
    let d=crate::books::t2w::catalogue().into_iter().find(|d|d.id=="t2w_ste").unwrap();
    for t in ["SPY","SPX","NIFTY 50","RELIANCE"] {assert!(check(&d,t,t=="RELIANCE").is_some(),"{t}");}
}
