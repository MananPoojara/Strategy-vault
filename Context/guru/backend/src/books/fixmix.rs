//! Fixed asset mixes brought back to their weights once a year (R4 #679(3); precedent #632). Lane K4.
//! D072434 Tony Robbins, "MONEY Master the Game" (2014), ch.5.1-5.2, pdf pp.386-402: the All Seasons portfolio. Book id `rbmm`.
//! D044882 Craig L. Israelsen, "7Twelve" (2010), pdf pp.46-53, 77-80, 121-125, 194-201: twelve equal parts and three Life Stage mixes. Book id `cisr`.
//! D056013 John F. Merrill, "Outperforming the Market" (1998), ch.10, pdf pp.138-153: eight model portfolios. Book id `jfm`.
//! R4 #1037: D053741 Bodie, Kane, Marcus "Essentials of Investments" (age mix pdf p.610, safety-first p.626; book id `bkmess`);
//! D058237 "High-Powered Investing All-in-One For Dummies" (small value tilt p.133; book id `hpifd`).
//! Runs on the rotation account (books/rotation.rs). Independent reference: authors/code-1123/k4mix/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const SEASONS: &str = "rbmm_all_seasons";
/// Weights in `funds` order (pdf p.386).
pub const WEIGHTS: [f64; 5] = [0.30, 0.40, 0.15, 0.075, 0.075];
pub const TWELVE: &str = "cisr_7twelve";
pub const MODEL_MIX: &str = "jfm_model_portfolios";
pub const AGE: &str = "bkmess_age_mix";
pub const SAFETY: &str = "bkmess_safety_first";
pub const SMALL_VALUE: &str = "hpifd_small_value";
pub const ABROAD: &str = "bkmess_70_20_10";
pub fn has(id: &str) -> bool { [SEASONS, TWELVE, MODEL_MIX, AGE, SAFETY, SMALL_VALUE, ABROAD].contains(&id) }
/// pdf p.610: stocks "65-75%" in the 20s-40s (midpoint), 50% in the 50s, 40% once retired.
const AGE_STOCKS: [f64; 3] = [0.70, 0.50, 0.40];
fn age_weights(stage: usize, bills: f64) -> Vec<f64> { let s = AGE_STOCKS[stage.min(2)]; vec![s, (1. - s) * (1. - bills), (1. - s) * bills] }
/// p.626: (bar, stock share) at each decision bar. The account is valued close to close from `decisions[0]`; the floor is
/// `floor` of the starting value growing with the bill index; the share is `base` while the value is `band` or more above
/// the floor, falls in a straight line to nothing at the floor, and never rises again.
pub fn safety_first(stock: &[f64], bill: &[f64], decisions: &[usize], base: f64, floor: f64, band: f64) -> Vec<(usize, f64)> {
    let Some(&s) = decisions.first() else { return Vec::new() };
    let (mut v, mut w, mut last) = (1.0, base, s);
    decisions.iter().map(|&k| {
        v *= 1. + w * (stock[k] / stock[last] - 1.) + (1. - w) * (bill[k] / bill[last] - 1.);
        last = k;
        let f = floor * bill[k] / bill[s];
        w = w.min(base * ((v / f - 1.) / band).clamp(0., 1.));
        (k, w)
    }).collect()
}
/// pdf pp.139-140 (domestic) and 149-150 (global), per cent of: S&P 500, mid/small, micro, EAFE, REIT, 5-year Treasury, cash.
const MERRILL: [[[u8; 7]; 4]; 2] = [
    [[13, 15, 2, 0, 0, 50, 20], [21, 23, 3, 0, 0, 47, 6], [30, 33, 4, 0, 0, 28, 5], [44, 50, 6, 0, 0, 0, 0]],
    [[8, 10, 1, 6, 5, 50, 20], [14, 15, 2, 11, 5, 47, 6], [20, 24, 3, 16, 5, 27, 5], [31, 35, 4, 25, 5, 0, 0]]];
/// The funds of the chosen Merrill mix with their weights; asset classes at 0 % are left out.
fn merrill(p: &Params) -> Vec<(&'static str, f64)> {
    let get = |key, def: f64| p.get(key).copied().unwrap_or(def);
    let smid = if get("smid", 0.) >= 0.5 { "IJR" } else { "IJH" };
    let row = MERRILL[(get("global", 1.) >= 0.5) as usize][(get("mix", 1.) as usize).min(3)];
    ["SPY", smid, "IWC", "EFA", "VNQ", "IEI", "BIL"].into_iter().zip(row).filter(|x| x.1 > 0).map(|(t, w)| (t, w as f64 / 100.)).collect()
}
const MERRILL_SERIES: &[&str] = &["ETF_IJH.Open", "ETF_IJH.Close", "ETF_IJR.Open", "ETF_IJR.Close", "ETF_IWC.Open", "ETF_IWC.Close", "ETF_BIL.Open", "ETF_BIL.Close"];
/// Core: a twelfth each. Life Stage: the core shrinks to 80/60/40 % and TIPS (10th) and cash (11th) share the rest (Table 7.3).
fn twelve_weights(stage: usize) -> Vec<f64> {
    let e = [1.0, 0.8, 0.6, 0.4][stage.min(3)];
    (0..12).map(|a| e / 12. + if a >= 10 { (1. - e) / 2. } else { 0. }).collect()
}
pub fn weights(id: &str, p: &Params) -> Vec<f64> {
    let get = |key, def: f64| p.get(key).copied().unwrap_or(def);
    if id == AGE { return age_weights(get("stage", 0.) as usize, get("bills", 0.5)); }
    if id == SMALL_VALUE { let v = get("value", 0.70); return vec![v, 1. - v]; }
    if id == ABROAD { return vec![0.7, 0.2, 0.1]; }
    if id == MODEL_MIX { merrill(p).into_iter().map(|x| x.1).collect() }
    else if id == TWELVE { twelve_weights(p.get("stage").copied().unwrap_or(0.) as usize) } else { WEIGHTS.to_vec() }
}
const TWELVE_SERIES: &[&str] = &["ETF_IJH.Open", "ETF_IJH.Close", "ETF_VBR.Open", "ETF_VBR.Close", "ETF_IJS.Open", "ETF_IJS.Close", "ETF_IWN.Open", "ETF_IWN.Close", "ETF_VWO.Open", "ETF_VWO.Close",
    "ETF_IGE.Open", "ETF_IGE.Close", "ETF_DBC.Open", "ETF_DBC.Close", "ETF_GSG.Open", "ETF_GSG.Close", "ETF_BWX.Open", "ETF_BWX.Close", "ETF_TIP.Open", "ETF_TIP.Close", "ETF_BIL.Open", "ETF_BIL.Close"];
const SERIES: &[&str] = &["ETF_DBC.Open", "ETF_DBC.Close", "ETF_GSG.Open", "ETF_GSG.Close"];

pub fn funds(id: &str, p: &Params) -> Vec<&'static str> {
    if id == MODEL_MIX { return merrill(p).into_iter().map(|x| x.0).collect(); }
    if id == AGE { return vec!["SPY", "AGG", "TBILL"]; }
    if id == SAFETY { return vec!["SPY", "TBILL"]; }
    if id == ABROAD { return vec!["SPY", "EFA", "EEM"]; }
    if id == SMALL_VALUE { return vec![["VBR", "IJS", "IWN"][(p.get("smallcap").copied().unwrap_or(0.) as usize).min(2)], "IJT"]; }
    let on = |key| p.get(key).copied().unwrap_or(0.) >= 0.5;
    let commodity = if on("commodity") { "GSG" } else { "DBC" };
    if id == TWELVE { vec!["SPY", "IJH", ["VBR", "IJS", "IWN"][(p.get("smallcap").copied().unwrap_or(0.) as usize).min(2)], "EFA", "VWO", "VNQ", "IGE", commodity, "AGG", "BWX", "TIP", "BIL"] }
    else { vec!["SPY", "TLT", "IEF", "GLD", commodity] }
}

pub const BASIS: &str = "Rotation account over five ETFs: SPY, TLT, IEF and GLD from the vault's US price file, DBC or GSG from the Norgate US ETF database (to 4 September 2020); all split-adjusted, price only (dividends and interest excluded). Positions are valued at each close; the whole account is brought back to the weights at each calendar year's last close; costs are the vault's fee and slippage setting.";

pub const TWELVE_BASIS: &str = "Rotation account over twelve ETFs: SPY, EFA, VNQ and AGG from the vault's US price file, the rest from the vault's US ETF series; all split-adjusted, price only (dividends and interest excluded). Positions are valued at each close; the whole account is brought back to the weights at each calendar year's last close; costs are the vault's fee and slippage setting.";
const SMALL_SERIES: &[&str] = &["ETF_VBR.Open", "ETF_VBR.Close", "ETF_IJS.Open", "ETF_IJS.Close", "ETF_IWN.Open", "ETF_IWN.Close", "ETF_IJT.Open", "ETF_IJT.Close"];
const AGE_BASIS: &str = "Rotation account over SPY and AGG from the vault's US price file (split-adjusted, price only: dividends and coupons excluded) and a 3-month bill index built from the FRED DTB3 rate for the money market and risk-free part.";
const SMALL_BASIS: &str = "Rotation account over a small-cap value fund (VBR, IJS or IWN) and the small-cap growth fund IJT from the vault's US ETF series; split-adjusted, price only (dividends excluded).";
const AGE_NOTE: &str = "[Unverified] Bodie, Kane and Marcus, Essentials of Investments, the life-cycle box quoted from Vanguard (pdf p.610): 65-75% stocks in the 20s to 40s, about 50% in the 50s, 40% once retired, the rest in bonds and money market funds. Choices of this card: 70% in the first stage; the rest split half bonds, half bills (the page gives no split); brought back to the weights at each year end; the age stage is a setting, the run does not age. SPY and AGG stand for the stock and bond funds.";
const SAFETY_NOTE: &str = "[Unverified] Bodie, Kane and Marcus, Essentials of Investments, safety-first target (pdf p.626): if the portfolio approaches a minimum acceptable goal, shift progressively into risk-free bonds. The page gives no numbers. Choices of this card: start 60% stocks (SPY) and 40% bills; the floor is 80% of the starting value and grows with the bill rate; the full stock share holds while the account is 25% or more above the floor and falls in a straight line to none at the floor; checked at each month end; stocks are never bought back (the page says shifting out gives up the hope of recovery). Bills stand for risk-free bonds. The result depends on the start date.";
const ABROAD_BASIS: &str = "Rotation account over SPY, EFA and EEM from the vault's US price file; split-adjusted, price only (dividends excluded).";
const ABROAD_NOTE: &str = "[Unverified] Bodie, Kane and Marcus, Essentials of Investments, a money manager quoted in a press box (pdf p.743): 70% of stock money in US stocks, 20% in developed foreign markets, 10% in emerging markets. Choices of this card: SPY, EFA and EEM stand for the three; brought back to the weights at each year end (the page gives no rebalancing).";
const SMALL_NOTE: &str = "[Unverified] High-Powered Investing All-in-One For Dummies (pdf p.133): put 60 to 75 percent of the domestic small-cap allocation in small value. The card holds only that small-cap allocation. Choices of this card: 70% small value; the other 30% in small growth (IJT, one of the funds the chapter lists); brought back to the weights at each year end.";
pub fn basis(id: &str) -> &'static str { match id { AGE | SAFETY => AGE_BASIS, SMALL_VALUE => SMALL_BASIS, ABROAD => ABROAD_BASIS, TWELVE => TWELVE_BASIS, MODEL_MIX => MERRILL_BASIS, _ => BASIS } }
const MERRILL_BASIS: &str = "Rotation account over up to seven ETFs: SPY, EFA, VNQ and IEI from the vault's US price file, IJH or IJR, IWC and BIL from the vault's US ETF series; all split-adjusted, price only (dividends and interest excluded). Positions are valued at each close; the whole account is brought back to the weights at each calendar year's last close; costs are the vault's fee and slippage setting.";
const MERRILL_NOTE: &str = "[Unverified] Merrill, Outperforming the Market, the model portfolios of chapter 10: eight fixed mixes (conservative, moderate, aggressive, all stocks; each US-only or global), rebalanced at the end of each calendar year (pdf pp.138-153; global mixes p.151, US-only mixes the annual-rebalancing table of p.151, and p.262). The book prints 9.1 / 10.2 / 11.2 / 12.7% a year for the US-only mixes (1960-1997) and 10.3 / 11.5 / 12.6 / 14.1% for the global ones (1972-1997), on indexes with income. None is reproduced: all of those years are before our funds, a mix with cash starts 30 May 2007 (BIL is its last fund), the all-stock mixes 16 August 2005 (IWC); every run ends 4 September 2020. Price only: dividends and interest are not included, which understates the bond and cash part most. The book names its own funds for these mixes (Chart 14-2, p.195): Vanguard S&P 500, Extended Market (mid/small and micro together), Total International, REIT Index, Intermediate-Term Treasury and Money Market. We do not hold those; one declared adaptation replaces them with ETFs: SPY for the S&P 500; IJH plus IWC at the pie's mid/small and micro weights for Extended Market; EFA (the pie's EAFE, without the emerging markets of Total International); VNQ for the REIT fund; IEI (3-7 years) for the intermediate Treasury fund; BIL for money market. IJH holds mid caps only, while the book's mid/small class is wider (CRSP deciles 3-8, pdf pp.42-43). Four choices are ours: (1) the mix run first is the global moderate one (the other seven are options); (2) IJH for mid/small stocks (option IJR); (3) the yearly rebalance is filled at the year's last close (option: the next session's open); (4) the account starts on the first day all the funds of the mix have a price. Without interest the cash part earns about nothing and the bonds only their price change, which is a large part of why the mixes end below SPY. Costs are not deducted unless set. Own run of the default, 30 May 2007 to 4 September 2020: +54.2%, largest fall -27.7%, BELOW SPY buy and hold over the same dates (+123.2%, -56.5%). All eight mixes end below SPY over their own dates.";

const TWELVE_NOTE: &str = "[Unverified] Israelsen, 7Twelve: twelve funds with 8.33% each, rebalanced at the end of each year (pdf pp.46, 52, 77-80). The book's printed table for 2000-2009 uses actual ETFs with dividends ($10,000 became $21,212, 7.81% a year); it is not reproduced: all twelve of our funds exist only from 5 October 2007 (BWX, the international bond fund, is last), the run ends 4 September 2020, and dividends and interest are not included, which matters for the bond and cash parts. Whole years that overlap: 2008 and 2009, book -24.62% and +24.99%. Life Stage 50-60, 60-70 and 70 (TIPS and cash raised, Table 7.3) are options. The funds were identified from the book: Table 14.1 is built on actual ETFs (pp.194-195), and their 2008 and 2009 columns compared with price-only closes point to IJH, EFA, VWO, VNQ, IGE, DBC, AGG, TIP and, for small-cap value, VBR (options IJS, IWN); all are on the lists of pp.197-201. The book's cash column follows the 3-month Treasury bill (p.196); BIL earns about nothing in price. Four choices are ours: (1) BWX for international bonds (on the book's list; the book's index is a different one); (2) BIL for cash, where the book lists money market funds only; (3) the yearly rebalance is filled at the year's last close (option: the next session's open); (4) the account starts on the first day all twelve funds have a price and rebalances at calendar year ends. Costs are not deducted unless set. Own run 5 October 2007 to 4 September 2020: +17.4%, largest fall -43.4%, far BELOW SPY buy and hold over the same dates (+119.8%, -56.5%). Ours against the book: 2008 -27.22% / -24.62%, 2009 +22.30% / +24.99%.";

const NOTE: &str = "[Unverified] Robbins, MONEY Master the Game, the All Seasons portfolio: 30% stocks, 40% long-term US government bonds (20-25 years), 15% intermediate (7-10 years), 7.5% gold, 7.5% commodities, rebalanced at least annually (pdf pp.386-387). The book reports 9.72% a year, net of fees, for 1984-2013 (pdf p.389), on indexes and before our funds existed; it is not reproduced. Price only: dividends and bond interest are not included, so the bond part (55% of the account) is far too low against a total-return figure. Four choices are ours: (1) the commodity fund is DBC (option: GSG); (2) the rebalance is at each calendar year's last close; (3) SPY, TLT, IEF and GLD stand for the book's S&P 500, long and intermediate Treasuries and gold, TLT holding 20 years and longer; (4) the rebalance is filled at that same close (option: the next session's open). Costs are not deducted unless set. Own run 3 February 2006 (first day of DBC) to 4 September 2020: +115.2%, largest fall -15.8%, BELOW SPY buy and hold over the same dates (+171.3%, -56.5%). Calendar 2008: -0.28% here, -3.93% in the book, not reconciled: missing income does not explain it (adding income would widen the gap); the likely causes are the book's own index series and fees (pdf p.402), which cannot be checked here.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: SEASONS, name: "All Seasons mix: stocks, long and intermediate Treasuries, gold and commodities at fixed weights, rebalanced yearly",
        group: "Robbins MONEY Master the Game · All Seasons portfolio", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: "rbmm",
        rules: &[
            "E|\"we need 30% in stocks (for instance, the S&P 500 or other indexes for further diversification in this basket)\" ... \"Fifteen percent in intermediate term [seven- to ten-year Treasuries] and forty percent in long-term bonds [20- to 25-year Treasuries].\" ... \"7.5% in gold and 7.5% in commodities.\" (pdf p.386)",
            "X|\"when one segment does well, you must sell a portion and reallocate back to the original allocation. This should be done at least annually\" (pdf p.386)"],
        notes: NOTE, claim: None },
    StrategyDef { id: TWELVE, name: "7Twelve mix: twelve stock, real estate, resource, commodity, bond and cash funds in equal parts, rebalanced yearly",
        group: "Israelsen 7Twelve · fixed mix", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: TWELVE_SERIES, book: "cisr",
        rules: &[
            "E|\"Each of the 12 mutual funds in the 7Twelve portfolio is assigned an equal allocation of 8.33 percent.\" (pdf p.51)",
            "X|\"The performance of the 7Twelve portfolio in Table 1.9 assumes that all 12 ingredients were 'rebalanced' at the end of each year\" (pdf p.46)"],
        notes: TWELVE_NOTE, claim: None },
    StrategyDef { id: MODEL_MIX, name: "Merrill model portfolios: fixed weights of stock, REIT, Treasury and T-bill funds, rebalanced yearly",
        group: "Merrill Outperforming the Market · model portfolios", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: MERRILL_SERIES, book: "jfm",
        rules: &[
            "E|Global Moderate Balanced: 14% S&P 500, 15% mid/small cap, 2% micro cap, 11% EAFE, 5% equity REITs, 47% 5-year Treasury bonds, 6% cash (pie chart, pdf p.149)",
            "X|\"each portfolio was rebalanced at the end of every calendar year to bring it back into alignment with its fixed asset allocation policy\" (pdf p.151)"],
        notes: MERRILL_NOTE, claim: None },
    StrategyDef { id: AGE, name: "Age-based mix: 70, 50 or 40 percent stocks by stage of life, rest bonds and bills, rebalanced yearly",
        group: "Bodie Kane Marcus Essentials of Investments · age-based allocation", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: "bkmess",
        rules: &[
            "E|\"A portfolio mix of 65–75% stocks and 25–35% bonds and money market investments would seem reasonable.\" (pdf p.610, 20s to 40s; about 50% stocks in the 50s, 40% once retired)",
            "X|\"Moving assets from high-performing funds to those that may be lagging (on a relative basis) is not easy\" (pdf p.610)"],
        notes: AGE_NOTE, claim: None },
    StrategyDef { id: SAFETY, name: "Safety-first shifting: move from stocks to bills as the account nears its floor",
        group: "Bodie Kane Marcus Essentials of Investments · safety-first target", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: "bkmess",
        rules: &[
            "E|\"you can set a “safety-first target” (i.e., a minimum acceptable goal) for the retirement annuity and continuously monitor your risky portfolio\" (pdf p.626)",
            "X|\"If the portfolio does poorly and approaches the safety-first target, you progressively shift into risk-free bonds\" (pdf p.626)"],
        notes: SAFETY_NOTE, claim: None },
    StrategyDef { id: SMALL_VALUE, name: "Small value tilt: most of the small-cap money in small value, rebalanced yearly",
        group: "High-Powered Investing For Dummies · small value tilt", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SMALL_SERIES, book: "hpifd",
        rules: &[
            "E|\"Whatever your total allocation to domestic small cap stocks, I recommend that 60 to 75 percent of that amount be allocated to small value.\" (pdf p.133)",
            "X|no exit stated: the split is held (yearly rebalance is this card's choice)"],
        notes: SMALL_NOTE, claim: None },
    StrategyDef { id: ABROAD, name: "70/20/10 world stock mix: US, developed foreign and emerging markets, rebalanced yearly",
        group: "Bodie Kane Marcus Essentials of Investments · world stock mix", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "bkmess",
        rules: &[
            "E|\"we think an optimal portfolio is 70% in the U.S., 20% in developed foreign markets, and 10% in emerging markets\" (pdf p.743)",
            "X|no exit stated: the split is held (yearly rebalance is this card's choice)"],
        notes: ABROAD_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ABROAD => Some((ABROAD, "70/20/10 world stock mix", "fixed weights, yearly rebalance")), AGE => Some((AGE, "Age-based asset mix", "fixed weights, yearly rebalance")), SAFETY => Some((SAFETY, "Safety-first shifting", "floor-based shift to bills")), SMALL_VALUE => Some((SMALL_VALUE, "Small value tilt", "fixed weights, yearly rebalance")), SEASONS => Some((SEASONS, "Robbins All Seasons mix", "fixed weights, yearly rebalance")), TWELVE => Some((TWELVE, "Israelsen 7Twelve mix", "fixed weights, yearly rebalance")), MODEL_MIX => Some((MODEL_MIX, "Merrill model portfolios", "fixed weights, yearly rebalance")), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    has(id).then(|| { let mut v = vec![
        ParamDef { key: "fill", label: "Fill: 0 = the year's last close, 1 = the next session's open", def: 0., min: 0., max: 1., step: 1. }];
        if id == MODEL_MIX { v.extend([
            ParamDef { key: "mix", label: "Model: 0 = conservative, 1 = moderate, 2 = aggressive, 3 = all stocks", def: 1., min: 0., max: 3., step: 1. },
            ParamDef { key: "global", label: "Assets: 0 = US only, 1 = global (adds EAFE and REITs)", def: 1., min: 0., max: 1., step: 1. },
            ParamDef { key: "smid", label: "Mid/small-cap fund: 0 = IJH, 1 = IJR", def: 0., min: 0., max: 1., step: 1. },
            ParamDef { key: "band", label: "Restore: 0 = every year end, 1 = only when a fund is more than 5 points off target (a fifth of a target of 10 % or less)", def: 0., min: 0., max: 1., step: 1. }]); }
        else if id == SEASONS || id == TWELVE { v.push(ParamDef { key: "commodity", label: "Commodity fund: 0 = DBC, 1 = GSG", def: 0., min: 0., max: 1., step: 1. }); }
        if id == TWELVE { v.extend([
            ParamDef { key: "smallcap", label: "Small-cap value fund: 0 = VBR, 1 = IJS, 2 = IWN", def: 0., min: 0., max: 2., step: 1. },
            ParamDef { key: "stage", label: "Mix: 0 = core, 1 = Life Stage 50-60, 2 = 60-70, 3 = 70 and older", def: 0., min: 0., max: 3., step: 1. }]); }
        if id == AGE { v.extend([
            ParamDef { key: "stage", label: "Stage: 0 = 20s to 40s (70% stocks), 1 = 50s (50%), 2 = retired (40%)", def: 0., min: 0., max: 2., step: 1. },
            ParamDef { key: "bills", label: "Money market share of the non-stock part", def: 0.5, min: 0., max: 1., step: 0.25 }]); }
        if id == SAFETY { v.extend([
            ParamDef { key: "base", label: "Stock share while far above the floor", def: 0.6, min: 0.1, max: 1., step: 0.05 },
            ParamDef { key: "floor", label: "Floor as a share of the starting value", def: 0.8, min: 0.5, max: 0.95, step: 0.05 },
            ParamDef { key: "band", label: "Shifting starts when the account is within this much of the floor", def: 0.25, min: 0.05, max: 1., step: 0.05 }]); }
        if id == SMALL_VALUE { v.extend([
            ParamDef { key: "value", label: "Share in small value", def: 0.70, min: 0.60, max: 0.75, step: 0.05 },
            ParamDef { key: "smallcap", label: "Small-cap value fund: 0 = VBR, 1 = IJS, 2 = IWN", def: 0., min: 0., max: 2., step: 1. }]); }
        v })
}

/// The rotation account runs this card; there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

/// Rebalance bars: the first bar from `from` on which every fund has a price, then each calendar year's last bar with all prices.
pub fn decisions(dates: &[&str], listed: impl Fn(usize) -> bool, from: usize) -> Vec<usize> {
    let Some(s) = (from..dates.len()).find(|&k| listed(k)) else { return Vec::new() };
    let mut out = vec![s];
    out.extend((s + 1..dates.len().saturating_sub(1)).filter(|&k| dates[k][..4] != dates[k + 1][..4] && listed(k)));
    out
}

/// The band rule (lane K5, R4 #1055; Davis PDF p.295): the first decision stays; a later one only if a fund has drifted more than 5 points from its
/// target since the last trade (a fund with a target of 10 % or less: more than a fifth of its target). `c[a][k]` = close of fund a.
pub fn banded(dec: Vec<usize>, w: &[f64], c: &[Vec<f64>]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for k in dec {
        let Some(&l) = out.last() else { out.push(k); continue };
        let v: Vec<f64> = (0..w.len()).map(|a| w[a] * c[a][k] / c[a][l]).collect();
        let sum: f64 = v.iter().sum();
        if (0..w.len()).any(|a| (v[a] / sum - w[a]).abs() > if w[a] <= 0.10 + 1e-9 { 0.2 * w[a] } else { 0.05 }) { out.push(k); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starts_when_all_funds_are_listed_and_rebalances_at_year_ends() {
        let d = ["2006-12-28", "2006-12-29", "2007-01-03", "2007-12-31", "2008-01-02", "2008-12-31"];
        assert_eq!(decisions(&d, |k| k >= 2, 0), [2, 3]); // the last bar of the data is not a known year end
        assert_eq!(decisions(&d, |_| true, 0), [0, 1, 3]);
        for r in MERRILL.iter().flatten() { assert_eq!(r.iter().map(|&w| w as u32).sum::<u32>(), 100); }
        for s in 0..4 { assert!((twelve_weights(s).iter().sum::<f64>() - 1.0).abs() < 1e-12); }
        assert!((twelve_weights(3)[11] - 1. / 3.).abs() < 1e-12);
        assert!((WEIGHTS.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        // 50/50: up 20 % against flat is 4.5 points off (kept), 25 % is 5.6 (restored)
        let c = [vec![100., 120., 125.], vec![100., 100., 100.]];
        assert_eq!(banded(vec![0, 1, 2], &[0.5, 0.5], &c), [0, 2]);
        for s in 0..3 { assert!((age_weights(s, 0.5).iter().sum::<f64>() - 1.0).abs() < 1e-12); }
        // floor 0.8, flat bills: full share at the start, half way down after stocks fall 1/6 (value 0.9), never back up
        let out = safety_first(&[6., 5., 12.], &[1., 1., 1.], &[0, 1, 2], 0.6, 0.8, 0.25);
        assert!((out[0].1 - 0.6).abs() < 1e-12 && (out[1].1 - 0.6 * (0.9 / 0.8 - 1.) / 0.25).abs() < 1e-12);
        assert_eq!(out[2].1, out[1].1);
    }
}
