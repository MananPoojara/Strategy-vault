//! Lane K4 (catalogue 22 Dec 2026, D044811, lead audit): Elton, Gruber, Brown, Goetzmann, "Modern Portfolio Theory and Investment Analysis" (6th ed.), ch.17 "Predicting Return from Past Return",
//! pdf p.216: Levy's 27-week relative strength rule (X = 5 percent, K = 70 percent). Book id `elgr`. Runs on the EP5 basket ranking account (books::rotation, elgr_levy_rs27 is in BASKET_IDS), US only (#239).
//! The chapter's filter rule (Fama and Blume, Table 17.5) is the same rule as the acatr_filter cards (text-only link in the ledger); the Branch and De Bondt-Thaler rules are other books' cards.
//! Independent reference: authors/code-1123/k4levy/levy_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const NOTE: &str = "Elton, Gruber, Brown, Goetzmann, Modern Portfolio Theory and Investment Analysis (6th ed.), ch.17 pdf p.216 (Levy\'s rule): \'the relative strength of the stock is its current price relative to its average price\' over the last 27 weeks; \'the securities to select are the X% with the highest ratio and they should be purchased in equal dollar amounts. In subsequent periods if the relative strength of a security drops below the relative strength of K% of securities, sell and invest the proceeds in the top X% of the securities\'; the most profitable values were X = 5% and K = 70%. EP5 basket ranking account (decisions #20, #295 (3)): at each week\'s last close rank the stocks on close / the mean of the last 27 week-end closes, buy the top 5% in equal parts, then each week sell any held stock whose rank falls out of the top 30% and spend the proceeds, in equal parts, on the best-ranked stocks not held. Unstated details, one choice each (R4 #339): (1) weekly bars, fills at the week-end close, no delay, no costs; (2) the average is of the 27 week-end closes including the current one; (3) top 5% = floor(5% of the ranked stocks), at least 1, and a held stock stays while its rank is inside the top ceil(30%) (the book\'s \'below the relative strength of K% of securities\' read as the 70th percentile); (4) proceeds go to the best-ranked stocks not held, up to the 5% count. Implementation guards, not rule details: a stock needs 27 week-end closes, ties by ticker, a stock whose file ends is sold at its last bar. Labelled universe: every stock the vault holds that was ever in the S&P 500 (undated members, survivorship stated), price only, USD; members = 1 uses today\'s list. Book results: Levy tested several X and K; Jensen and Bennington found the return after transaction costs no better than the full population and, risk-adjusted, inferior (p.216): book-reported, not reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        StrategyDef { id: "elgr_levy_rs27", name: "Levy relative strength: top 5 percent by price / 27-week average, sold below the 70th percentile", group: "Ch.17 · Relative strength",
            session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "elgr",
            rules: &[
                "E|\"Define Pjt as the average price over the last 27 weeks ... the relative strength of the stock is its current price relative to its average price. According to Levy the securities to select are the X% with the highest ratio and they should be purchased in equal dollar amounts\" (pdf p.216); X = 5%",
                "X|\"if the relative strength of a security drops below the relative strength of K% of securities, sell and invest the proceeds in the top X% of the securities\" (pdf p.216); K = 70%"],
            notes: NOTE, claim: None },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let d = catalogue().into_iter().find(|d| d.id == id)?;
    Some((d.id, d.name, "Elton, Gruber et al., Modern Portfolio Theory and Investment Analysis"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == "elgr_levy_rs27").then(|| vec![
        ParamDef { key: "top", label: "X: buy the top X percent by relative strength", def: 5., min: 1., max: 20., step: 1. },
        ParamDef { key: "k", label: "K: sell a held stock whose rank is below the K-th percentile", def: 70., min: 50., max: 95., step: 5. },
        ParamDef { key: "weeks", label: "Weekly closes in the average: 27 = Elton et al., 26 = Levy's 131 days (Kirkpatrick p.539, labelled option)", def: 27., min: 26., max: 27., step: 1. },
        ParamDef { key: "market", label: "1 = no new buys unless SPY is above its own average of the same length (Kirkpatrick p.539: bull markets only; the filter is our choice, labelled option)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "members", label: "Universe: 0 = every stock ever in the S&P 500 (default, undated), 1 = today's members only (survivorship bias)", def: 0., min: 0., max: 1., step: 1. }])
}

/// The basket account runs elgr_levy_rs27 (books::rotation::basket_account); there is no single-instrument run.
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
