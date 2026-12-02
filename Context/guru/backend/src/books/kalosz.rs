//! K.A.L.O.S.Z. Research archive of MetaStock formulas (research drive USB HDD 1/MetaStock/@Systems & Indicators/K.A.L.O.S.Z Archive of Metastock Formulas/750+/e-st-*.html),
//! system tests printed with every parameter fixed. Q515 (lane K3, 2 Dec 2026), ledger J2:1486, queue row 9005. Rule extracts: authors/conv-1123/q515-kalosz/J2_1486_RULE-NOTES.md.
//! Systems whose formulas only give optimiser OPT ranges are not here. Runs on the shared MetaStock formula engine `msws`.
use crate::books::msws::{Book, Sys, EXEC_DEFAULT};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use std::sync::OnceLock;

pub const BOOK: &str = "kalosz";
pub const REVIEWED: &[&str] = &["kalosz_tether_line", "kalosz_stochastic_cross", "kalosz_roc_ma", "kalosz_onno_binary_wave", "kalosz_rsi_ema_cross", "kalosz_bb_histogram", "kalosz_threshold_rsi", "kalosz_threshold_stoch", "kalosz_wilder_volatility"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const GROUP: &str = "K.A.L.O.S.Z. MetaStock formula archive";
const FAM: (&str, &str) = ("kalosz", "K.A.L.O.S.Z. archive systems");

const SG: &str = "setup:= Mov(Stoch(5,3),3,S) < 20 AND Cross(Stoch(5,3),Mov(Stoch(5,3),3,S)); Ref(setup,-1) AND H >= Ref(H,-1)+1";
const SS: &str = "setup:= Mov(Stoch(5,3),3,S) > 80 AND Cross(Mov(Stoch(5,3),3,S),Stoch(5,3)); Ref(setup,-1) AND L <= Ref(L,-1)-1";

static SYS: &[Sys] = &[
    Sys { id: "kalosz_tether_line", name: "Tether Line Trading System (Bryan Strain, TASC 6/2000): long above the 50-day mid-range with positive volume and trend filters", group: GROUP, family: FAM, page: "e-st-Tether_Line.html",
        status: Status::Live,
        f: [Some("C > ( HHV(H,50) + LLV(L,50) ) / 2 AND Mov(If(C>O,V,If(C<O,-V,0)),7,S) > 0 AND ( Mov(C,25,S) - Mov(C,200,S) ) > 0"), Some("C < ( HHV(H,50) + LLV(L,50) ) / 2"), None, None], exec: EXEC_DEFAULT,
        notes: "Long only, exactly as printed: Enter Long = C above the Tether Line (HHV(H,50)+LLV(L,50))/2, 7-day SMA of signed volume above 0 and 25-day SMA above the 200-day SMA; Close Long = C below the Tether Line. Needs volume, so stocks only." },
    Sys { id: "kalosz_stochastic_cross", name: "Stochastic Cross Trading System: Stoch(12,3) below 36 crossing its 6-day WMA", group: GROUP, family: FAM, page: "e-st-Stochastic_Cross_Trading_System.html",
        status: Status::Live,
        f: [Some("Stoch(12,3) < 36 AND Cross(Stoch(12,3), Mov(Stoch(12,3),6,W))"), Some("Stoch(12,3) > 52 AND Cross(Mov(Stoch(12,3),3,W), Stoch(12,3)) OR Mov(Stoch(12,3),3,W) > 55"), None, None], exec: EXEC_DEFAULT,
        notes: "Long only, formulas as printed (Enter Long: stoch(12,3)<36 and cross above its 6-day WMA; Close Long: stoch>52 and its 3-day WMA crosses above it, or the 3-day WMA above 55). Stoch(12,3) = MetaStock slow %K = 100 * sum(C - LLV(L,12), 3) / sum(HHV(H,12) - LLV(L,12), 3) (sum-ratio form, labelled)." },
    Sys { id: "kalosz_roc_ma", name: "ROC of 12- and 60-day exponential averages (Onno Goedknegt): both rising long, both falling short", group: GROUP, family: FAM, page: "e-st-ROC_Moving_Average.html",
        status: Status::Live,
        f: [Some("ROC(Mov(C,12,E),1,%)>0 AND ROC(Mov(C,60,E),1,%)>0"), Some("(ROC(Mov(C,12,E),1,%)<0 AND ROC(Mov(C,60,E),1,%)>0) OR (ROC(Mov(C,12,E),1,%)>0 AND ROC(Mov(C,60,E),1,%)<0)"), Some("ROC(Mov(C,12,E),1,%)<0 AND ROC(Mov(C,60,E),1,%)<0"), Some("(ROC(Mov(C,12,E),1,%)<0 AND ROC(Mov(C,60,E),1,%)>0) OR (ROC(Mov(C,12,E),1,%)>0 AND ROC(Mov(C,60,E),1,%)<0)")], exec: EXEC_DEFAULT,
        notes: "Four formulas exactly as printed." },
    Sys { id: "kalosz_onno_binary_wave", name: "Onno's proposed binary wave signal (mailing-list thread): long when RSI(14)<30 or Momentum(12)<90, short when RSI(14)>70 or Momentum(12)>110", group: GROUP, family: FAM, page: "e-st-Onnos_Binary_Wave_System.html",
        status: Status::Live,
        f: [Some("RSI(14)<30 OR Mo(12)<90"), None, Some("RSI(14)>70 OR Mo(12)>110"), None], exec: EXEC_DEFAULT,
        notes: "[Labelled reading] Codes Onno's own proposal as printed in the thread (Enter Long / Enter Short, the binary wave state is the position). It is NOT the one printed \"Onno's Binary Wave System Test\" on the page: that test (Martin's reply) goes long after the overbought state and short after the oversold state, the inverse of this card, and is reported there as not encouraging on the Australian SPI over 15 years; that inverse test is not coded. Always in the market after the first signal; Mo(12) is the MetaStock momentum (100 * C / C[-12]). Both conditions can be true on a bar: the long condition is tested first (labelled)." },
    Sys { id: "kalosz_rsi_ema_cross", name: "EMA(RSI14,10) x EMA(RSI14,30) cross (Frans's reply in the thread on a moving average of relative strength)", group: GROUP, family: FAM, page: "e-st-Moving_Average_of_Relative_Strength.html",
        status: Status::Live,
        f: [Some("Cross( Mov(RSI(14),10,E), Mov(RSI(14),30,E) )"), None, Some("Cross( Mov(RSI(14),30,E), Mov(RSI(14),10,E) )"), None], exec: EXEC_DEFAULT,
        notes: "[Labelled reading] The thread's own subject is a 10/30 moving average of price relative strength against an index (TC2000); the poster found no way to program it. Frans's reply substitutes RSI(14), and only that one-line formula (Enter Long / Enter Short as printed, stop and reverse) is coded; the relative-strength idea is not coded. First signal after the EMA(30) warm-up." },
    Sys { id: "kalosz_bb_histogram", name: "Bollinger Band Histogram system (Steve Karnish): buy when the %b histogram falls through 0, sell when it rises through 100", group: GROUP, family: FAM, page: "e-st-Bollinger_Band_Histogram.html", status: Status::Live,
        f: [Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(0,BBHistogram)"), Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(BBHistogram,100)"),
            Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(BBHistogram,100)"), Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(0,BBHistogram)")], exec: EXEC_DEFAULT,
        notes: "Printed as 'EnterLong = Close Short' and 'Enter Short = Close Long': the four blocks are the two crossings. Std = population standard deviation over 20 bars (msws). The page's remark about adding to positions is not a rule." },
    Sys { id: "kalosz_threshold_rsi", name: "Threshold Trading Revisited, RSI (Rudy Teseo, S&C 12/2001): RSI(14) crossing 30 / 70 confirmed next day by a one-point higher high / lower low", group: GROUP, family: FAM, page: "e-st-Threshold_Trading_Revisited-RSI.html", status: Status::Live,
        f: [Some("Ref( Cross( RSI(14), 30),-1) and H >= Ref( H, -1 )+1"), None, Some("Ref( Cross( 70, RSI(14)),-1) AND L <= Ref( L, -1 )-1"), None], exec: EXEC_DEFAULT,
        notes: "Only the two entry formulas are printed (Equis, Cheryl C. Abram); a position is held until the opposite entry reverses it. The '+1' / '-1' are one price unit as printed." },
    Sys { id: "kalosz_threshold_stoch", name: "Threshold Trading Revisited, stochastic (Rudy Teseo, S&C 12/2001): 3-day average of Stoch(5,3) below 20 / above 80 with a cross, confirmed next day", group: GROUP, family: FAM, page: "e-st-Threshold_Trading_Revisited-Stochastic.html", status: Status::Live,
        f: [Some(SG), None, Some(SS), None], exec: EXEC_DEFAULT,
        notes: "Only the two entry formulas are printed; a position is held until the opposite entry reverses it. The '+1' / '-1' are one price unit as printed." },
    Sys { id: "kalosz_wilder_volatility", name: "Wilder's Volatility Index trading system: close crossing the 7-day closing low plus 3 ATR (short: closing high minus 3 ATR)", group: GROUP, family: FAM, page: "e-st-Wilders_Volatility.html", status: Status::Live,
        f: [Some("Cross(C,Ref(LLV(C,7),-1)+(Ref(ATR(7),-1)*3))"), None, Some("Cross(Ref(HHV(C,7),-1)-(Ref(ATR(7),-1)*3),C)"), None], exec: EXEC_DEFAULT,
        notes: "Only the two entries are printed (the custom 'Volatility Index' formula on the page is not used by them); an opposite entry reverses. ATR = Wilder average of the true range, seeded with the simple mean (msws)." },
];

const CONV: &str = "One position at a time; an opposite Enter reverses (MetaStock 7.2 manual); fills at the signal bar's close (MetaStock default, delay 0). Indicators: MetaStock definitions as in module msws. India: indices and stocks on NSE daily data are a declared application.";
pub static KALOSZ: Book = Book { id: BOOK, sys: SYS, fml: &[], conv: CONV, cat: OnceLock::new(), par: OnceLock::new() };

pub fn catalogue() -> Vec<StrategyDef> { KALOSZ.catalogue() }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { KALOSZ.params(id) }
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> { KALOSZ.run(id, x, from, to, p) }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { KALOSZ.family_of(id) }

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "kalosz" && reviewed(def.id),
    label: "Mailing-list system test with no result shown; runs on daily indices, ETFs and stocks, US and India, are a declared application.",
    basis: "K.A.L.O.S.Z. archive e-st-*.html; independent check authors/conv-1123/q515-kalosz/",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kalosz_runs() {
        super::super::nijat::tests::sane(run, REVIEWED);
    }
    /// Dump a card's trades on a date,open,high,low,close,volume CSV (env KALOSZ_CSV, KALOSZ_ID, KALOSZ_OUT) for the independent pandas diff.
    #[test]
    #[ignore]
    fn dump_trades() {
        let (Ok(inp), Ok(id), Ok(outp)) = (std::env::var("KALOSZ_CSV"), std::env::var("KALOSZ_ID"), std::env::var("KALOSZ_OUT")) else { return };
        let r: Vec<crate::Row> = std::fs::read_to_string(inp).unwrap().lines().skip(1).map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            crate::Row { ticker: "T".into(), date: f[0].into(), open: f[1].parse().unwrap(), high: f[2].parse().unwrap(), low: f[3].parse().unwrap(), close: f[4].parse().unwrap(), volume: f.get(5).and_then(|v| v.parse().ok()) }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(&id, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let mut o = String::new();
        for z in &t { o += &format!("{}\t{}\t{}\t{}\t{}\t{}\n", z.dir as i32, r[z.legs[0].i].date, z.legs[0].px, r[z.exit_i].date, z.exit_px, z.reason); }
        std::fs::write(outp, o).unwrap();
    }
}
