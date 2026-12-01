//! Equis MetaStock 5 sample system tests, the six generic "w/Optimization" records of `Insyc -= www.Equis.com =-/MS50PRFT.DTA`
//! (research drive MetaStock/@Systems & Indicators/@Misc/- Metastock Systems & Indicators/; local read-only copy authors/conv-1123/K1/q516/).
//! Q516 (lane K1, 2 Dec 2026), ledger J3:194. The file's other 59 test records (N-/O- sample systems, Bollinger, CCI crossover) are
//! byte-for-byte the same formulas as live cards in `msadd` (MS65PRFT.DTA), `msequis` and `msexp` and are NOT duplicated here
//! (authors/conv-1123/Q516-K1.tsv, one row each). Record layout as read in `msadd` (header 2178, records 14637, name @1024,
//! formulas @1065 + 1024*k). Runs on the shared MetaStock formula engine `msws`.
use crate::books::msws::{Book, Sys, EXEC_DEFAULT};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use std::sync::OnceLock;

pub const BOOK: &str = "ms50g";
pub const REVIEWED: &[&str] = &["ms50g_stochastic_20_80"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const OPT: &str = "an optimisation template: the record gives no value for its OPT variables (their ranges sit in an unconfirmed binary field, the same reason msadd's O- systems are not testable); nothing is invented";

static SYS: &[Sys] = &[
    Sys { id: "ms50g_stochastic_20_80", name: "Stochastic 20/80 w/Optimization (5%K 3%D crossing 20 / 80; levels 20 and 80 as the description's examples)", group: "Equis MetaStock 5 sample systems (Insyc pack)",
        family: ("ms50g", "Equis MS50 generic systems"), page: "MS50PRFT.DTA record 63", status: Status::Live,
        f: [Some("Cross( Stoch(5,3), 20 )"), Some("Cross( Stoch(5,3), 80 )"), Some("Cross( 80, Stoch(5,3) )"), Some("Cross( 80, Stoch(5,3) )")], exec: EXEC_DEFAULT,
        notes: "[Labelled readings] (1) The description says 'buys long when a 5%K3%D Stochastic rises above OPT1 (e.g., 20) ... sells short when it falls through OPT2 (e.g., 80) ... closes positions when it enters the opposing zones (e.g., closes long when gets above OPT2)': OPT1 = 20 and OPT2 = 80 are those printed examples. (2) The four formulas are coded exactly as stored, including Close Short = Cross(OPT2, Stoch) which equals Enter Short (as printed). (3) Stoch(5,3) = the msws MetaStock stochastic (5 periods, 3 slowing). (4) Fills: MetaStock defaults (trade price close, delay 0; the record has no fill field), as in msadd." },
    Sys { id: "ms50g_nvi_opt", name: "Negative Volume Index w/Optimization", group: "Equis MetaStock 5 sample systems (Insyc pack)", family: ("ms50g", "Equis MS50 generic systems"), page: "MS50PRFT.DTA record 60",
        status: Status::NotTestable(OPT), f: [Some("When( NVI(), >, Mov(NVI(), opt1, EXPONENTIAL))"), Some("When( NVI(), <, Mov(NVI(), opt1, EXPONENTIAL))"), Some("When( NVI(), <, Mov(NVI(), opt1, EXPONENTIAL))"), Some("When( NVI(), >, Mov(NVI(), opt1, EXPONENTIAL))")], exec: EXEC_DEFAULT,
        notes: "NVI crossing its OPT1-period exponential average." },
    Sys { id: "ms50g_dmi_opt", name: "Directional Movement w/Optimization", group: "Equis MetaStock 5 sample systems (Insyc pack)", family: ("ms50g", "Equis MS50 generic systems"), page: "MS50PRFT.DTA record 61",
        status: Status::NotTestable(OPT), f: [Some("Cross( PDI(opt1), MDI(opt1))"), Some("Cross( MDI(opt1), PDI(opt1))"), Some("Cross( MDI(opt1), PDI(opt1))"), Some("Cross( PDI(opt1), MDI(opt1))")], exec: EXEC_DEFAULT,
        notes: "+DI crossing -DI over OPT1 periods." },
    Sys { id: "ms50g_macd_opt", name: "MACD w/Optimization", group: "Equis MetaStock 5 sample systems (Insyc pack)", family: ("ms50g", "Equis MS50 generic systems"), page: "MS50PRFT.DTA record 62",
        status: Status::NotTestable(OPT), f: [Some("Cross( MACD(), Mov( MACD(), opt1, EXPONENTIAL) )"), Some("Cross( Mov( MACD(), opt1, EXPONENTIAL), MACD() )"), Some("Cross( Mov( MACD(), opt1, EXPONENTIAL), MACD() )"), Some("Cross( MACD(), Mov( MACD(), opt1, EXPONENTIAL) )")], exec: EXEC_DEFAULT,
        notes: "MACD crossing its OPT1-period trigger." },
    Sys { id: "ms50g_ma_penetration_opt", name: "Classic M.A. Penetration w/Optimization", group: "Equis MetaStock 5 sample systems (Insyc pack)", family: ("ms50g", "Equis MS50 generic systems"), page: "MS50PRFT.DTA record 64",
        status: Status::NotTestable(OPT), f: [Some("Cross( CLOSE, Mov(CLOSE,opt1,E) )"), Some("Cross( Mov(CLOSE,opt1,E), CLOSE)"), Some("Cross( Mov(CLOSE,opt1,E), CLOSE)"), Some("Cross( CLOSE, Mov(CLOSE,opt1,E) )")], exec: EXEC_DEFAULT,
        notes: "Close crossing an OPT1-period exponential average." },
    Sys { id: "ms50g_ma_crossovers_opt", name: "Moving Average Crossovers w/Optimization", group: "Equis MetaStock 5 sample systems (Insyc pack)", family: ("ms50g", "Equis MS50 generic systems"), page: "MS50PRFT.DTA record 65",
        status: Status::NotTestable(OPT), f: [Some("Cross( Mov(C,opt1,E), Mov(C,opt2,E))"), Some("Cross( Mov(C,opt2,E), Mov(C,opt1,E))"), Some("Cross( Mov(C,opt2,E), Mov(C,opt1,E))"), Some("Cross( Mov(C,opt1,E), Mov(C,opt2,E))")], exec: EXEC_DEFAULT,
        notes: "OPT1-period exponential average crossing the OPT2-period one." },
];

const CONV: &str = "One position at a time; an opposite Enter reverses (MetaStock 7.2 manual); fills at the signal bar's close (MetaStock default, delay 0). Indicators: MetaStock definitions as in module msws. India: instrument swap (NIFTY 50 instead of the US stocks the pack was written for).";
pub static MS50G: Book = Book { id: BOOK, sys: SYS, fml: &[], conv: CONV, cat: OnceLock::new(), par: OnceLock::new() };

pub fn catalogue() -> Vec<StrategyDef> { MS50G.catalogue() }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { MS50G.params(id) }
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> { MS50G.run(id, x, from, to, p) }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { MS50G.family_of(id) }

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "ms50g" && reviewed(def.id),
    label: "Equis sample system with no test shown; runs on daily indices, ETFs and stocks, US and India, are a declared application.",
    basis: "MS50PRFT.DTA (Insyc pack) record 63; independent check authors/conv-1123/K1/q516/ms50g_ref.py",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stoch_2080_runs() {
        super::super::nijat::tests::sane(run, REVIEWED);
    }
    /// Dump the card's trades on a date,open,high,low,close CSV (env MS50G_CSV, output MS50G_OUT) for the independent reference diff.
    #[test]
    #[ignore]
    fn dump_trades() {
        let (Ok(inp), Ok(outp)) = (std::env::var("MS50G_CSV"), std::env::var("MS50G_OUT")) else { return };
        let r: Vec<crate::Row> = std::fs::read_to_string(inp).unwrap().lines().skip(1).map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            crate::Row { ticker: "T".into(), date: f[0].into(), open: f[1].parse().unwrap(), high: f[2].parse().unwrap(), low: f[3].parse().unwrap(), close: f[4].parse().unwrap(), volume: None }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("ms50g_stochastic_20_80", &x, 0, r.len() - 1, &Params::new()).unwrap();
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\t{}\n", z.dir as i32, r[z.legs[0].i].date, z.legs[0].px, r[z.exit_i].date, z.exit_px, z.reason); }
        std::fs::write(outp, o).unwrap();
    }
}
