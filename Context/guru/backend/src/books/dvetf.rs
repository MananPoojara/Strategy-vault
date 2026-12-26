//! David Vomund, "ETF Trading Strategies Revealed" (Marketplace Books, 2007).
//! The four style rotations of chapters 4-5 (R4 #648, lane K4) run on the rotation account (books/rotation.rs); this file holds
//! their decisions. Reference: authors/code-1123/k4dvetf/. The two iShares sector models (R4 #663) run here too.
//! Source: library/dvetf/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dvetf";

const SERIES: &[&str] = &["ETF_IJS.Open", "ETF_IJS.Close", "ETF_IJT.Open", "ETF_IJT.Close"];
const STYLE_FUNDS: &[&str] = &["DIA", "QQQ", "SPY", "MDY", "IJS", "IJT", "IWM"];
/// Table 8 (p. 30), ITF and IGW under today's tickers JPXN and SOXX (R4 #663). The last five are the international funds.
const SECTOR_FUNDS: &[&str] = &["ICF", "IYM", "IYC", "IYK", "IYE", "IYF", "IYG", "IYH", "IYJ", "IYR", "IYW", "IYZ", "IDU", "IGE", "IGN", "SOXX", "IGV", "IGM", "IBB", "EZU", "IEV", "EPP", "JPXN", "ILF"];
const INTERNATIONAL: usize = 5;
macro_rules! etf { ($($t:literal)*) => { &[$(concat!("ETF_", $t, ".Open"), concat!("ETF_", $t, ".Close")),*] } }
/// EZU and EPP are in the vault's price file.
const SECTOR_SERIES: &[&str] = etf!("ICF" "IYM" "IYC" "IYK" "IYE" "IYF" "IYG" "IYH" "IYJ" "IYR" "IYW" "IYZ" "IDU" "IGE" "IGN" "SOXX" "IGV" "IGM" "IBB" "IEV" "JPXN" "ILF");
pub const SECTOR_BASIS: &str = "Rotation account over the 24 iShares sector and regional ETFs of the book's Table 8 (ITF as JPXN, IGW as SOXX): EZU and EPP from the vault's US price file, the others from separate US ETF price files that end 4 September 2020; split-adjusted, price only, as the book (dividends excluded). SPY supplies the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the fund named in its reason. Trades at the close of the day of the signal, as the book. Costs are the vault's fee and slippage setting (the book charged $17 a trade).";
const BOND_FUNDS: &[&str] = &["DIA", "QQQ", "SPY", "MDY", "IJS", "IJT", "IWM", "TLT"];
const INTL_FUNDS: &[&str] = &["DIA", "QQQ", "SPY", "MDY", "IJS", "IJT", "IWM", "EEM", "EFA"];
pub const BASIS: &str = "Rotation account over the book's style ETFs (QQQ for QQQQ): IJS and IJT from separate US ETF price files, the others from the vault's US price file; split-adjusted, price only, as the book (dividends excluded). SPY also supplies the trading calendar and the buy-and-hold benchmark; the chart's price line is SPY's, while each trade's prices are those of the fund named in its reason. Trades at the close of the day of the signal, as the book. Costs are the vault's fee and slippage setting (the book charged $17 a trade). A trade is one holding between two year ends: every year end closes and reopens both holdings in equal money.";

#[derive(Clone, Copy, PartialEq)]
enum When { Month, Week, Fortnight }
/// (names, when the report is run, a holding is kept while ranked in the top K (0 = top half), weighted score, sector model)
struct Card { id: &'static str, funds: &'static [&'static str], when: When, top: usize, weighted: bool, sector: bool }
const CARDS: &[Card] = &[
    Card { id: "dvetf_basic_rotation", funds: STYLE_FUNDS, when: When::Month, top: 3, weighted: false, sector: false },
    Card { id: "dvetf_style_weekly", funds: STYLE_FUNDS, when: When::Week, top: 3, weighted: true, sector: false },
    Card { id: "dvetf_style_index", funds: STYLE_FUNDS, when: When::Fortnight, top: 3, weighted: true, sector: false },
    Card { id: "dvetf_style_bond", funds: BOND_FUNDS, when: When::Fortnight, top: 4, weighted: true, sector: false },
    Card { id: "dvetf_style_intl", funds: INTL_FUNDS, when: When::Fortnight, top: 4, weighted: true, sector: false },
    Card { id: "dvetf_ishares_sectors_rs", funds: SECTOR_FUNDS, when: When::Fortnight, top: 0, weighted: true, sector: true },
    Card { id: "dvetf_sector_1y", funds: SECTOR_FUNDS, when: When::Month, top: 2, weighted: false, sector: true },
];
fn card(id: &str) -> Option<&'static Card> { CARDS.iter().find(|c| c.id == id) }
pub fn funds(id: &str) -> Option<&'static [&'static str]> { card(id).map(|c| c.funds) }

/// Score at bar k from the closes 0, 30, 60, 90 and 120 bars back; None until all exist.
fn score(c: &[f64], k: usize, weighted: bool) -> Option<f64> {
    if k < 120 || (0..5).any(|i| !(c[k - 30 * i].is_finite() && c[k - 30 * i] > 0.)) { return None; }
    if !weighted { return Some(c[k] / c[k - 120] - 1.); }
    let r = |i: usize| c[k - 30 * i] / c[k - 30 * i - 30] - 1.;
    Some((2. * r(0) + r(1) + r(2) + r(3)) / 5.)
}

fn decides(dates: &[&str], k: usize, when: When) -> bool {
    if when == When::Month { return k > 0 && dates[k][..7] != dates[k - 1][..7]; }
    // weeks counted from the week of Friday 6 Jan 2006, the book's report date (Figure 16; the next one, Figure 17, is 20 Jan)
    let week = |d: &str| (crate::day_number(d) - crate::day_number("2006-01-02")).div_euclid(7);
    k + 1 < dates.len() && week(dates[k]) != week(dates[k + 1]) && (when == When::Week || week(dates[k]).rem_euclid(2) == 0)
}

/// Chapter 8's one-year return: 240 trading days, the report of Figure 20.
fn year_return(c: &[f64], k: usize) -> Option<f64> {
    (k >= 240 && c[k] > 0. && c[k - 240] > 0.).then(|| c[k] / c[k - 240] - 1.)
}

/// What the account does at a bar: hold these two funds (indices into the card's list), or, with `rebalance`, sell everything first.
pub struct Step { pub k: usize, pub rebalance: bool, pub hold: Vec<usize> }

/// The holdings depend on where the run starts, so the plan is made for [from, to]. Ties in the ranking go by ticker.
pub fn plan(id: &str, dates: &[&str], closes: &[Vec<f64>], from: usize, to: usize) -> Vec<Step> {
    let Some(c) = card(id) else { return Vec::new() };
    let mut held: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for k in from..=to.min(dates.len().saturating_sub(1)) {
        if decides(dates, k, c.when) {
            // style cards rank when the whole list can be scored; the sector test starts in 2002, international funds from 2003 (p. 29)
            let s: Vec<Option<f64>> = closes.iter().enumerate().map(|(i, v)| if c.sector && i + INTERNATIONAL >= c.funds.len() && dates[k] < "2003" { None }
                else if c.sector && !c.weighted { year_return(v, k) } else { score(v, k, c.weighted) }).collect();
            let mut order: Vec<usize> = (0..s.len()).filter(|&a| s[a].is_some()).collect();
            if if c.sector { dates[k] >= "2002" && order.len() >= 2 } else { order.len() == s.len() } {
                order.sort_by(|&a, &b| s[b].unwrap().total_cmp(&s[a].unwrap()).then(c.funds[a].cmp(c.funds[b])));
                let top = if c.top == 0 { order.len() / 2 } else { c.top };
                held.retain(|a| order.iter().position(|o| o == a).is_some_and(|r| r < top));
                for a in order { if held.len() < 2 && !held.contains(&a) { held.push(a); } }
                out.push(Step { k, rebalance: false, hold: held.clone() });
            }
        }
        // equal money again at each year end (p.22, p.30; chapter 8 states none)
        if !(c.sector && c.when == When::Month) && !held.is_empty() && k + 1 < dates.len() && dates[k][..4] != dates[k + 1][..4] {
            out.push(Step { k, rebalance: true, hold: Vec::new() });
            // a window ending here keeps the sale and takes no new position at its last close (R4 #929)
            if k < to { out.push(Step { k, rebalance: false, hold: held.clone() }); }
        }
    }
    out
}


pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir: "Long", status, needs_volume: false, needs_vix: false, needs_series: &[],
        book: BOOK, rules, notes, claim: None,
    };
    let live = |mut s: StrategyDef| { s.status = Live; s.needs_series = SERIES; s };
    let sector = |mut s: StrategyDef| { s.status = Live; s.needs_series = SECTOR_SERIES; s };
    use Status::*;
    let g4 = "Ch. 4 Market Rotation Strategy";
    vec![
        live(d("dvetf_basic_rotation", "Basic Rotation (6-month price change, top 2 of 7)", g4, NeedsData(""),
          &["E|\"the two best-performing ETFs were purchased with equal dollar amounts ... held through the remainder of the month\" (p. 22)",
            "F|\"buys the best performing ETFs as measured over the previous six-month period\" - \"six-month returns (approximately 120 trading days)\" (p. 22)",
            "X|\"As long as the current holdings were among the top three performers, then there were no changes. If a holding was not one of the three best six-month performers, then it was sold and the best performer was purchased. We never doubled into a position.\" (p. 22)",
            "F|\"rebalanced at the end of every year\"; \"positions were bought and sold on the day a switch is indicated and a $17 commission was applied. Dividends were excluded\" (p. 22)"], "[Unverified] Own run from 2001 (first buy 1 Feb 2001, when all seven ETFs have 120 days; the book used indexes before the ETFs existed) against the book's Table 2: 2001 -1.85% (book -2.23%), 2002 -17.60% (-17.85%), 2003 +45.03% (+43.29%), 2004 +15.69% (+13.01%), 2005 +5.52% (+3.92%), 2006 to 31 March +8.68% (+12.64%). Four choices are ours: (1) the report calendar: the month's first trading day, the printed reports of 1 February and 1 March 2006 carried through all years; (2) 120 trading days for six months (book: 'approximately 120'); (3) the year-end rebalance at the year's last close; (4) when two holdings are sold on one report their proceeds are pooled and split equally between the two bought.")),
        live(d("dvetf_style_index", "Style Index rotation (weighted 120-day RS, every other week)", g4, NeedsData(""),
          &["F|\"break the six-month time period into four equal parts (i.e., about thirty trading days). Calculate a percentage change for each period and then average them, placing twice the weight on the most recent period\" (p. 24)",
            "E|top two of seven bought with equal dollars; evaluated \"every other week\" (p. 24)",
            "X|\"If a holding ... was no longer in the top three, then it was sold and the highest-rated ETF was purchased\" (p. 24)"], "[Unverified] Own run from 2001 (first buy 26 Jan 2001) against the book's Table 3: 2001 +1.23% (book -3.09%), 2002 -19.33% (-14.90%), 2003 +45.83% (+43.43%), 2004 +14.45% (+12.08%), 2005 +0.84% (-1.89%), 2006 to 31 May +4.56% (+10.46%). Four choices are ours: (1) the report calendar: every other Friday, the printed reports of 6 and 20 January 2006 carried through all years; (2) 30 trading days per quarter (book: 'about thirty'); (3) the year-end rebalance at the year's last close; (4) when two holdings are sold on one report their proceeds are pooled and split equally between the two bought. The book's printed relative-strength screens (Figures 16, 17) list a different order than this score and show IVE where Table 1 has DIA; the buy decisions the text describes agree.")),
        live(d("dvetf_style_weekly", "Style Index · Variation #1 weekly rotation", "Ch. 5 Types of Variations", NeedsData(""),
          &["E|\"run the Style Index relative strength report every week\" (p. 26); top two of seven in equal money, weighted score as the Style Index (p. 24)",
            "X|a holding no longer in the top three is sold and the highest-rated ETF not held is bought (Style Index, p. 24); equal money again every year end (p. 22)"], "[Unverified] Own run from 2001 (first buy 19 Jan 2001) against the book's Table 4: 2001 +3.63% (book +0.36%), 2002 -19.08% (-16.69%), 2003 +45.27% (+41.84%), 2004 +14.08% (+15.04%), 2005 +2.44% (+2.60%), 2006 to 31 March +10.77% (+10.65%). Four choices are ours: (1) the report calendar: the week's last trading day, as the printed Friday reports of 6 and 20 January 2006; (2) 30 trading days per quarter (book: 'about thirty'); (3) the year-end rebalance at the year's last close; (4) when two holdings are sold on one report their proceeds are pooled and split equally between the two bought. The book's printed relative-strength screens (Figures 16, 17) list a different order than this score and show IVE where Table 1 has DIA; the buy decisions the text describes agree.")),
        live(d("dvetf_style_bond", "Style Index · Variation #2 with a bond fund (TLT for VUSTX)", "Ch. 5 Types of Variations",
          NeedsData(""),
          &["E|the Style Index report every other week with a long-term US bond fund added; two of eight held in equal money (p. 27)",
            "X|a holding no longer in the top four (\"top half\") is sold and the highest-rated ETF not held is bought (p. 27); equal money again every year end (p. 22)",
            "F|\"as a proxy, we used the Vanguard Long Term U.S. Bond Fund (VUSTX). It is reasonable to assume that an ETF bond fund would have similar movement.\" (p. 27)"], "[Unverified] Adaptation: the book's bond fund is the mutual fund VUSTX; this card uses the ETF TLT (iShares 20+ Year Treasury), which is Treasuries only and not the same fund, so the figures are not a test of the book's. Own run starts with TLT: first buy 24 January 2003, the first report day on which all eight funds have 120 days; the book's run is from 1998. Against the book's Table 5: 2003 +44.24% (book +34.81%), 2004 +12.42% (+10.65%), 2005 -3.46% (-0.74%), 2006 to 31 March +8.98% (+8.97%). 2003 is a part year (ours from 24 January, the book's full year), 2006 runs to 31 March in both; Table 5 is on p.28. Four choices are ours: (1) the report calendar (every other Friday); (2) 30 trading days per quarter; (3) the year-end rebalance at the year's last close; (4) when two holdings are sold on one report their proceeds are pooled and split equally. A year end closes and reopens each holding, so the trade list to 21 December 2026 shows 218 closed pieces (115 winners, 52.8%); counted as real holdings there are 172, with 52.3% winners. Price only, the bond fund's monthly distributions excluded (the book excludes dividends), which leaves out most of a bond fund's return.")),
        live(d("dvetf_style_intl", "Style Index · Variation #3 with EEM and EFA", "Ch. 5 Types of Variations",
          NeedsData(""),
          &["E|the Style Index report every other week with EEM and EFA added; two of nine held in equal money (p. 27)",
            "X|a holding no longer in the top four (\"top half\") is sold and the highest-rated ETF not held is bought (p. 27); equal money again every year end (p. 22)"], "[Unverified] Own run from 3 October 2003, the first report day with all nine funds (EEM starts in April 2003; the book's years before are on indexes), against the book's Table 6: 2004 +14.54% (book +14.38%), 2005 +12.35% (+11.88%), 2006 to 31 March +11.77% (+11.70%). Four choices are ours: (1) the report calendar: every other Friday, the printed reports of 6 and 20 January 2006 carried through all years; (2) 30 trading days per quarter (book: 'about thirty'); (3) the year-end rebalance at the year's last close; (4) when two holdings are sold on one report their proceeds are pooled and split equally between the two bought. The book's printed relative-strength screens (Figures 16, 17) list a different order than this score and show IVE where Table 1 has DIA; the buy decisions the text describes agree.")),
        d("dvetf_fidelity_sectors", "Style Index model on 41 Fidelity sector funds", "Ch. 6 Sector ETF Rotation Using Style Index Model",
          NeedsData("daily NAVs of the 41 Fidelity Select sector funds from 1998"),
          &["E|top two by the weighted 120-day RS, held while in the top twenty, every two weeks; fills at the report day's close (p. 28)"],
          "Book: 1998-Mar 2006 AROI 26.30%, 3 3/4 round trips/yr (Table 7, p. 29)."),
        sector(d("dvetf_ishares_sectors_rs", "Style Index model on iShares sector/international ETFs", "Ch. 6 Sector ETF Rotation Using Style Index Model",
          NeedsData(""),
          &["E|the Style Index report every other week on the ETFs of Table 8; the two highest in equal money (p. 29, p. 30)",
            "X|\"In 2002, there were ninteen ETF choices so the portfolio holdings must remain in the top nine places\"; \"After 2002, the international funds were added, so the current holdings needed to be in the top twelve places.\" (p. 30): a holding below the top half is sold and the highest-rated ETF not held is bought",
            "F|\"the closing prices at the end of the week\"; equal positions again at the end of each year; dividends not factored in (p. 30)"], "[Unverified] Own run from 2002, against the book's Table 9: 2002 -37.63% (book -25.43%), 2003 +61.79% (+82.73%), 2004 +13.33% (+6.26%), 2005 +29.64% (+35.74%), 2006 to 31 March +10.98% (+10.94%). Two funds changed the index they follow after the book's test period (2002 to March 2006): IGW (now SOXX) on 15 October 2010, ITF (now JPXN) in September 2015; the same shares are held through. A fund is ranked from the first report day on which it has 120 days of prices; the international funds from 2003, as the book (which says four were added and lists five: EZU, IEV, EPP, ITF, ILF; all five are used); so the top half is half of whatever is ranked. Four choices are ours: (1) the report calendar: every other Friday, counted from the book's printed report of 6 January 2006; (2) 30 trading days per quarter; (3) the year-end rebalance at the year's last close; (4) when two holdings are sold on one report their proceeds are pooled and split equally. Data: Norgate US ETF prices to 4 September 2020 (EZU and EPP from the vault's price file), price only, before costs. The book says real trading would be at the next day's open (p. 30); this run fills at the report day's close.")),
        d("dvetf_lookback_research", "Look-back study: rotate to best 2 every 22 days", "Ch. 7 Sector ETF Rotation Research",
          NeedsData("Fidelity sector funds from 1995 and the Table 8 iShares ETFs from 2002"),
          &["E|\"Every twenty-two business days ... the two best performing sector funds were bought and held for twenty-two days\" (p. 31)"],
          "Book: Fidelity 1m 9.86%, 3m 15.90%, 6m 16.81%, 1y 19.79%, 1.5y 15.66% (Table 10, p. 31); iShares 7.47/8.39/13.97/23.21/15.10% (Table 11, p. 32)."),
        sector(d("dvetf_sector_1y", "Sector ETF Trading Model (1-year return, top 2, monthly)", "Ch. 8 Sector ETF Trading Model",
          NeedsData(""),
          &["E|\"At the start of every month, we calculate a one-year return ... The two best performing ETFs are purchased with equal dollar amounts\" (p. 32)",
            "X|\"If a holding is no longer one of the two best performers, then it is sold and replaced by the best performing ETF. We do not double into an existing position.\" (p. 32)"], "[Unverified] Own run from 2002, against the book's Table 12: 2002 -12.07% (book -11.09%), 2003 +39.83% (+40.57%), 2004 +6.94% (+6.31%), 2005 +34.82% (+33.22%), 2006 to 31 March +11.37% (+11.19%). Two funds changed the index they follow after the book's test period (2002 to March 2006): IGW (now SOXX) on 15 October 2010, ITF (now JPXN) in September 2015; the same shares are held through. A fund is ranked from the first month in which it has a year of prices. Chapter 8 states no year-end rebalance and none is made. Four choices are ours: (1) the close of the month's first trading day; (2) one year = 240 trading days, the report in Figure 20; (3) when two holdings are sold on one report their proceeds are pooled and split equally; (4) the international funds are not used before 2003, a rule of chapter 6's test (p. 30), not stated in chapter 8 (the book says four and lists five: EZU, IEV, EPP, ITF, ILF); with them from 2002 the 2002 figure is -14.68% against the book's -11.09%. Data: Norgate US ETF prices to 4 September 2020 (EZU and EPP from the vault's price file), price only, before costs. The book says real trading would be at the next day's open (p. 30); this run fills at the close.")),
        d("dvetf_raschke_swings", "Raschke ETF swing/pullback trading", "Ch. 2 Valuable Advice from Linda Bradford Raschke",
          NotTestable("chart patterns, swings, divergences and trend side chosen by eye; the 8-bar time stop is paired with an unspecified fixed stop"),
          &["E|\"I trade the basic chart patterns like the triangle. I trade breakouts, and I trade pullbacks after breakouts\" (p. 7)",
            "X|\"I often employ an eight bar time stop in conjunction with a fixed stop\" (p. 10)"], "Interview; not coded."),
        d("dvetf_palmquist_pullback", "Palmquist pullback / base breakout setups", "Ch. 3 Steve Palmquist & ETF Trading Techniques",
          NotTestable("'rapid price rise of at least two weeks', market mode, targets at 'recent high / upper Bollinger Band / trendline' and topping-pattern exits are judgement"),
          &["E|setup: \"a rapid price rise of at least two weeks with several above average, volume up days, followed by a pullback ... on generally below average volume\"; trigger: higher high than the previous day on above-average volume (p. 13)",
            "X|stop just under the lowest low of the setup; limit target judged per market mode (p. 13-14)"], "Not coded."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "dvetf_basic_rotation" => ("dvetf_style", "Vomund style rotation", "basic, monthly"),
        "dvetf_style_index" => ("dvetf_style", "Vomund style rotation", "every other week"),
        "dvetf_style_weekly" => ("dvetf_style", "Vomund style rotation", "weekly"),
        "dvetf_style_intl" => ("dvetf_style", "Vomund style rotation", "with EEM and EFA"),
        "dvetf_style_bond" => ("dvetf_style", "Vomund style rotation", "with a bond fund"),
        "dvetf_ishares_sectors_rs" => ("dvetf_sector", "Vomund sector rotation", "Style Index score, every other week"),
        "dvetf_sector_1y" => ("dvetf_sector", "Vomund sector rotation", "one-year return, monthly"),
        "dvetf_fidelity_sectors" | "dvetf_lookback_research" => ("dvetf_sector", "Vomund sector rotation", "needs data"),
        "dvetf_raschke_swings" | "dvetf_palmquist_pullback" => ("dvetf_chart", "ETF chart trading (interviews)", "not testable"),
        _ => return None,
    })
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_window_ending_on_the_year_end_sells_without_buying_again() { // R4 #929
        let id = "dvetf_basic_rotation";
        let n = card(id).unwrap().funds.len();
        let dates: Vec<String> = (2010..2013).flat_map(|y| (1..=12).flat_map(move |m| (1..=28).map(move |d| format!("{y}-{m:02}-{d:02}")))).collect();
        let dates: Vec<&str> = dates.iter().map(String::as_str).collect();
        let closes: Vec<Vec<f64>> = (0..n).map(|i| (0..dates.len()).map(|k| 100. + (i * k) as f64 * 0.01).collect()).collect();
        let k = dates.iter().position(|&d| d == "2011-12-28").unwrap();
        let at = |to| plan(id, &dates, &closes, 0, to).iter().filter(|s| s.k == k).map(|s| (s.rebalance, s.hold.len())).collect::<Vec<_>>();
        let long = at(dates.len() - 1);
        assert_eq!(long[long.len() - 2..], [(true, 0), (false, 2)]);
        assert_eq!(at(k), long[..long.len() - 1]);
    }
}
