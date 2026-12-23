//! Harry Browne's Permanent Portfolio, from Bauman (ed.), "Forbidden Knowledge: Information They Don't Want You to Know" (Sovereign Society, 6th ed. 2010), Ch.5 Investments,
//! the Harry Browne interview, printed pp.268-271; catalogue book D016257 (audit text authors/catalog-1214/text/D016257.txt). Book id `fkpp`. Lane K5 (21 Dec 2026).
//! A rotation account (books/rotation.rs, SPY calendar): SPY, TLT, GLD and a bill index built from FRED DTB3, 25% each, checked each year end. Reference authors/conv-1214/k5/fkpp/fkpp_ref.py.
use crate::connors::{ParamDef, Params, Status, StrategyDef, Ctx, Trade};

pub const BOOK: &str = "fkpp";

const NOTE: &str = "[Declared adaptation, R4 #339/#340/#400; 4 labelled readings; unverified] Rule as printed (pp.269-271): 25% of the funds in each of stocks (an S&P 500 fund), 25-year Treasury bonds, gold bullion and T-bills; \"at least once a year\" check the values and, if any investment is 35% or more of the portfolio or 15% or less, sell the winners and buy the losers to bring all back to 25%, otherwise do nothing. Unstated choices, numbered one per item (4): (1) the yearly check is at the last close of each calendar year; (2) the 25-year Treasury is TLT (iShares 20+ year Treasury ETF, price only, no coupons; exists from 2002-07); (3) gold bullion is GLD (SPDR Gold Trust, price; exists from 2004-11); (4) the start and every rebalance are filled at the close of the check day (the start: the first bar where all four exist). Declared adaptations, labelled apart and not counted: SPY for the S&P 500 fund (price return, no dividends, as in the other rotation cards); T-bills are a bill index built from the FRED DTB3 3-month rate (100 on the first bar, each bar compounding the print known before the previous close at that rate x calendar days / 360); a rebalance closes and reopens all four holdings, so any trading cost applies to all four. US only: the India legs (a government-bond and a gold series) are not held, so there is no NIFTY run. The book prints about 10% a year since 1970 with three losing years and a worst year of -6.7% in 1981 (pp.269-270); our window (2004-11-18 to 2026-11-13, where the DTB3 series ends) is shorter and price-only, so nothing is compared as a match. A bond-market holiday without a DTB3 print does not stop the run (the bill index carries the last print of the previous eight bars, readiness GAP_FIXED_WINDOW). Faber, Global Asset Allocation (D017647) Ch.5 pp.65-68 describes the same portfolio without a printed rebalance rule or table, so nothing is added from it.";

const NOTE_YEARLY: &str = "[Variant of fkpp_permanent, R4 #567; declared adaptation; unverified] Tier, Winning Investment Habits (catalogue row D054986), pdf pp.311-313, describes Browne's Permanent Portfolio with a plain yearly rebalance. Unstated choices (4): (1) rebalance at the last close of each calendar year; (2) long bonds = TLT, a stand-in for the 30-year or zero-coupon bonds the book advises (price only); (3) gold = GLD (price, from 2004-11); (4) start and rebalances fill at that close, the start on the first day all four exist. SPY is a stand-in for the volatile stocks, funds or warrants the book advises; cash is a bill index from FRED DTB3. The book prints 9.24% a year for 1970-2002 against 10.07% for the S&P 500; this window starts 2004-11 and is price only, so nothing is compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fkpp_permanent", name: "Harry Browne Permanent Portfolio: 25% stocks, long bonds, gold and bills, rebalanced when any holding is 35% or more or 15% or less",
        group: "Browne Permanent Portfolio", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, rules: &[
            "F|\"Simply put 25% of the funds ... into each of the four investments\": stocks (an S&P 500 fund), 25-year Treasury bonds, gold bullion and T-bills (pp.269-270)",
            "E|\"At least once a year you should check the values of the investments\" (p.271)",
            "X|\"If any investment has appreciated to represent 35% or more of the value of the overall portfolio or fallen in value to 15% or less, you should adjust the portfolio by selling enough of the 'winners' and buying enough of the 'losers' to bring the respective percentages back to 25%. Otherwise, you don't need to do anything\" (p.271)"],
        notes: NOTE, claim: None },
    StrategyDef { id: "fkpp_permanent_yearly", name: "Harry Browne Permanent Portfolio: 25% stocks, long bonds, gold and bills, rebalanced every year (Tier)",
        group: "Browne Permanent Portfolio", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK, rules: &[
            "F|25 percent each in stocks, gold, long bonds and cash (Tier, Winning Investment Habits, pdf pp.311-312)",
            "E|\"The portfolio only needs to be rebalanced once a year to bring each category back to 25 percent\" (p.312), whatever the holdings have done",
            "X|No other exit: each holding is kept until the next yearly rebalance (p.312)"],
        notes: NOTE_YEARLY, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    matches!(id, "fkpp_permanent" | "fkpp_permanent_yearly").then_some(("fkpp_permanent", "Browne Permanent Portfolio", "four equal holdings, yearly check"))
}

pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    use crate::Row;
    #[test]
    #[ignore]
    fn fkpp_dump() {
        let Ok(out) = std::env::var("FKPP_DUMP") else { return };
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(f64::NAN);
        let mut data: std::collections::BTreeMap<String, Vec<Row>> = Default::default();
        for l in std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/us_data.csv").unwrap().lines().skip(1) {
            let mut q = false;
            let l: String = l.chars().filter_map(|ch| match ch { '"' => { q = !q; None } ',' if q => None, _ => Some(ch) }).collect();
            let c: Vec<&str> = l.split(',').collect();
            if !["SPY", "TLT", "GLD"].contains(&c[0]) { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            let date = if d[0].len() == 4 { c[1].to_string() } else { format!("{}-{}-{}", d[2], d[1], d[0]) };
            data.entry(c[0].into()).or_default().push(Row { ticker: c[0].into(), date, open: num(c[2]), high: num(c[3]), low: num(c[4]), close: num(c[5]), volume: None });
        }
        data.values_mut().for_each(|v| v.sort_by(|a, b| a.date.cmp(&b.date)));
        let bill: std::collections::HashMap<String, f64> = std::fs::read_to_string("/home/server/.cache/strategy-vault-webapp/data/extra_data/us/DTB3.csv").unwrap()
            .lines().skip(1).filter_map(|l| l.split_once(',').map(|(d, v)| (d.to_string(), num(v)))).collect();
        let rows = data["SPY"].clone();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DTB3".into(), rows.iter().map(|r| bill.get(&r.date).copied().unwrap_or(f64::NAN)).collect());
        let mut o = String::new();
        for id in ["fkpp_permanent", "fkpp_permanent_yearly"] {
            let Some(a) = crate::books::rotation::account(id, &x, 0, rows.len() - 1, 0., &crate::connors::Params::new(), Some(&data)) else { continue };
            for (k, v) in a.unwrap().equity.iter().enumerate() { o += &format!("{id}\t{}\t{:.8}\n", rows[k].date, v); }
        }
        std::fs::write(out, o).unwrap();
    }
}
