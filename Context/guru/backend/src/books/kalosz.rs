//! K.A.L.O.S.Z. Research archive of MetaStock formulas (research drive USB HDD 1/MetaStock/@Systems & Indicators/K.A.L.O.S.Z Archive of Metastock Formulas/750+/e-st-*.html),
//! system tests printed with every parameter fixed. Q515 (lane K3, 2 Dec 2026), ledger J2:1486, queue row 9005. Rule extracts: authors/conv-1123/q515-kalosz/J2_1486_RULE-NOTES.md.
//! Systems whose formulas only give optimiser OPT ranges are not here. Runs on the shared MetaStock formula engine `msws`.
use crate::books::msws::{Book, Sys, EXEC_DEFAULT, EXEC_NEXT_OPEN};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use std::sync::OnceLock;

pub const BOOK: &str = "kalosz";
pub const REVIEWED: &[&str] = &["kalosz_tether_line", "kalosz_stochastic_cross", "kalosz_roc_ma", "kalosz_onno_binary_wave", "kalosz_rsi_ema_cross", "kalosz_coppock_candle", "kalosz_dynamic_breakout", "kalosz_experimental_williams", "kalosz_historical_volatility", "kalosz_base_channel", "kalosz_tema_pv_binary_wave", "kalosz_macd_histogram", "kalosz_bb_histogram", "kalosz_threshold_rsi", "kalosz_threshold_stoch", "kalosz_wilder_volatility"];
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
    Sys { id: "kalosz_coppock_candle", name: "Coppock Curve - Signal Formulas (SectorBets, MetaStock list 1998): Coppock curve turning with a candle-colour confirmation", group: GROUP, family: FAM, page: "e-st-Coppock_Curve-Signal_Formulas.html",
        status: Status::Live,
        f: [Some(r#"Fml("Coppock Curve - CCT") > Ref(Fml("Coppock Curve - CCT"), -1) AND ((Close > Ref(Open,-1) AND Ref(Black(),-1)) OR (Close > Ref(Close,-1) AND Ref(White(),-1)))"#), Some(r#"Fml("Coppock Curve - CCT") < Ref(Fml("Coppock Curve - CCT"),-1) AND ((Close < Ref(Open,-1) AND Ref(White(),-1)) OR (Close < Ref(Close,-1) AND Ref(Black(),-1)))"#), Some(r#"Fml("Coppock Curve - CCT") < Ref(Fml("Coppock Curve - CCT"), -1) AND ((Close < Ref(Close,-1) AND Ref(Black(),-1)) OR (Close < Ref(Open,-1) AND Ref(White(),-1)))"#), Some(r#"Fml("Coppock Curve - CCT") > Ref(Fml("Coppock Curve - CCT"), -1) AND ((Close > Ref(Close,-1) AND Ref(White(),-1)) OR (Close > Ref(Open,-1) AND Ref(Black(),-1)))"#)], exec: EXEC_DEFAULT,
        notes: "Four formulas and the ten-term weighted Coppock curve exactly as printed (Black() = close below open, White() = close above open: the MetaStock candlestick functions, labelled)." },
    Sys { id: "kalosz_dynamic_breakout", name: "Dynamic Break-out System (George Pruitt, Futures Jan 1998): channel length moves with the change in 30-day volatility", group: GROUP, family: FAM, page: "e-st-Dynamic_Break-out_System.html",
        status: Status::Live,
        f: [Some(r#"H>Ref( Fml( "DBS-BuyBreak" ),-1)"#), Some(r#"L<Ref( Fml( "DBS-BuyExit" ),-1)"#), Some(r#"L<Ref( Fml( "DBS-SellBreak" ),-1)"#), Some(r#"H>Ref( Fml( "DBS-SellExit" ),-1)"#)], exec: EXEC_DEFAULT,
        notes: "[Labelled readings] The formulas are as printed. (1) LastValue(Fml(\"DBS-LookBack\") + PREV - PREV) takes the final bar of the data in MetaStock, which would use the future; here it is the look-back as of the bar being tested, so the channel length changes bar by bar as in Pruitt's own TradeStation code (Base_Channel_System page). (2) The look-back is truncated to whole bars. (3) PREV is 0 on a bar where the formula has no value yet (the Stdev needs 30 bars), so the look-back restarts from the 20-bar floor. Breakout and exit levels are the previous bar's channel; fills at the signal bar close (MetaStock default), not at the stop price the TradeStation original uses." },
    Sys { id: "kalosz_experimental_williams", name: "Experimental Williams Trading System (Bill Williams alligator lines, MetaStock list): close crossing the green balance line", group: GROUP, family: FAM, page: "e-st-Experimental_Williams_Trading_System.html",
        status: Status::Live,
        f: [Some(r#"Cross(C,Fml("Chaos Green BL")) AND Fml("Chaos Green BL") > Fml("Chaos Blue BL")"#), Some(r#"Cross(Fml("Chaos Green BL"),C) AND Fml("Chaos Blue BL") > Fml("Chaos Green BL")"#), None, None], exec: EXEC_DEFAULT,
        notes: "Long only, exactly as printed: Chaos Blue BL = Ref(Wilders(MP(),13),-8) (jaw), Chaos Green BL = Ref(Wilders(MP(),5),-3) (lip), MP() = (H+L)/2. Wilders() is the smoothing seeded with the simple mean of the first n values (labelled). The poster gives no results." },
    Sys { id: "kalosz_historical_volatility", name: "Historical Volatility Trading System (Equis example): 20-day EMA cross with a recent low 10/100-day volatility ratio", group: GROUP, family: FAM, page: "e-st-Historical_Volatility_Daily.html",
        status: Status::Live,
        f: [Some(r#"Cross(CLOSE,Mov(C,20,E)) AND Alert(Fml("Historical Volatility Indicator")<=5,10)"#), None, Some(r#"Cross(Mov(C,20,E),CLOSE) AND Alert(Fml("Historical Volatility Indicator")<=5,10)"#), None], exec: EXEC_DEFAULT,
        notes: "[Labelled reading] Formulas as printed (stop and reverse, no Close formulas). The printed threshold is `<=5`, while the page's text speaks of the indicator being .5 or lower; the printed code is used (the ratio of two volatilities is almost always below 5, so the filter is nearly always on). Alert(x,10) = x true on at least one of the last 10 bars including the current one. Std() is the population standard deviation." },
    Sys { id: "kalosz_base_channel", name: "Base Channel System (Walter Lake, MetaStock list 1998): break of the 20-day high plus a volatility-scaled base", group: GROUP, family: FAM, page: "e-st-Base_Channel_System.html",
        status: Status::Live,
        f: [Some(r#"Cross(H,Ref(HHV(H,20)+Fml("BaseC"),-1))"#), None, Some(r#"Cross(Ref(LLV(L,20)-Fml("BaseC"),-1),L)"#), None], exec: EXEC_DEFAULT,
        notes: "[Labelled reading] MetaStock's attempt at the Dynamic Break-out channel, as printed: BaseC starts at 1 for the first 31 bars and is then multiplied each bar by 1 + the one-day change in Stdev(C,30) / Stdev(C,30), a running product (PREV). Stop and reverse (no Close formulas printed). The poster says it needs the name BaseC and asks for help; no results are given." },
    Sys { id: "kalosz_tema_pv_binary_wave", name: "Tema PV Binary Wave System (Jim Greening, MetaStock list Aug 1998): long above zero, short below zero", group: GROUP, family: FAM, page: "e-st-Tema_PV_Binary_Wave.html",
        status: Status::Live,
        f: [Some(r#"Fml("Tema PV Binary Wave") > 0"#), None, Some(r#"Fml("Tema PV Binary Wave") < 0"#), None], exec: EXEC_DEFAULT,
        notes: "[Labelled reading] The thread prints the wave in two stages; the later post (24 Aug 1998, adding PVBW07 and ending 'Tema PV Binary Wave = Tema(Fml(\"PVBW Add\"),34)') is coded, with PVBW01 in its weighted form ('ended up with') and PVBW03 / PVBW04 exactly as printed (3-day and 2-day volume averages). Zero-crossing test stop and reverse. Tema(x,n) = 3 EMA - 3 EMA(EMA) + EMA(EMA(EMA)) with the module's EMA convention. Needs volume: stocks only." },
    Sys { id: "kalosz_macd_histogram", name: "MACD histogram with a fast stochastic filter (Marek Lewandowski, Polish article): MACD histogram above / below zero, bought below 80 / sold above 20", group: GROUP, family: FAM, page: "e-st-MACDhistogram_Trading_System.html",
        status: Status::Live,
        f: [Some("MACD()-Mov(MACD(),9,E) > 0 AND Stoch(5,3) < 80"), None, Some("MACD()-Mov(MACD(),9,E) < 0 AND Stoch(5,3) > 20"), None], exec: EXEC_NEXT_OPEN,
        notes: "[Labelled reading] The printed formulas are Ref(MACDhistogram,-1)>0 AND Ref(Stoch(5,3),-1)<80 (long) and the mirror with <0 and >20 (short), tested with trade price Open and trade delay 0: the signal is yesterday's, the fill is today's open. Coded as the same conditions on the signal bar with the fill at the next bar's open (identical fills, no look-ahead). Stop and reverse (the article: 'the system is always in the market'; no Close formulas). MACD() = MetaStock 12/26 (module msws); Stoch(5,3) = MetaStock slow %K (sum-ratio form). The article's later 'KAMELEON' variant (switching to a stochastic counter-trend rule when the equity curve is below its average) needs an equity-curve filter and is not coded; the 4-point exit commission of the printed options is not applied (cost-free like the other cards)." },
    Sys { id: "kalosz_bb_histogram", name: "Bollinger Band Histogram system (Steve Karnish): buy when the %b histogram falls through 0, sell when it rises through 100", group: GROUP, family: FAM, page: "e-st-Bollinger_Band_Histogram.html", status: Status::Live,
        f: [Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(0,BBHistogram)"), Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(BBHistogram,100)"),
            Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(BBHistogram,100)"), Some("BBHistogram:= (CLOSE + 2*Std(CLOSE,20) - Mov(CLOSE,20,SIMPLE)) / (4*(Std(CLOSE,20))) * 100; Cross(0,BBHistogram)")], exec: EXEC_NEXT_OPEN,
        notes: "Printed as 'EnterLong = Close Short' and 'Enter Short = Close Long': the four blocks are the two crossings. Std = population standard deviation over 20 bars (msws). The page's remark about adding to positions is not a rule. The page says to sell the opening of the day after, so the fill is the next day's open (R4 #1241); fill = 1 gives the same-day close." },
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

const FML: &[(&str, &str)] = &[
    ("Coppock Curve - CCT", r#"(ROC(CLOSE,14,%)*10 + ROC(CLOSE,11,%)*10 + ROC(Ref(CLOSE,-1),14,%)*9 + ROC(Ref(CLOSE,-1),11,%)*9 + ROC(Ref(CLOSE,-2),14,%)*8 + ROC(Ref(CLOSE,-2),11,%)*8 + ROC(Ref(CLOSE,-3),14,%)*7 + ROC(Ref(CLOSE,-3),11,%)*7 + ROC(Ref(CLOSE,-4),14,%)*6 + ROC(Ref(CLOSE,-4),11,%)*6 + ROC(Ref(CLOSE,-5),14,%)*5 + ROC(Ref(CLOSE,-5),11,%)*5 + ROC(Ref(CLOSE,-6),14,%)*4 + ROC(Ref(CLOSE,-6),11,%)*4 + ROC(Ref(CLOSE,-7),14,%)*3 + ROC(Ref(CLOSE,-7),11,%)*3 + ROC(Ref(CLOSE,-8),14,%)*2 + ROC(Ref(CLOSE,-8),11,%)*2 + ROC(Ref(CLOSE,-9),14,%) + ROC(Ref(CLOSE,-9),11,%))/2"#),
    ("DBS-LookBack", r#"X:=Stdev(C,30); Y:=Ref(X,-1); Z:=1+((X-Y)/X); If(Cum(1)=1,20,Min(Max(PREV*Z,20),60))"#),
    ("DBS-BuyBreak", r#"HHV(H,LastValue( Fml( "DBS-LookBack" ) + PREV - PREV))"#),
    ("DBS-BuyExit", r#"LLV(L,LastValue( Fml( "DBS-LookBack" ) / 2 + PREV - PREV))"#),
    ("DBS-SellBreak", r#"LLV(L,LastValue( Fml( "DBS-LookBack" ) + PREV - PREV))"#),
    ("DBS-SellExit", r#"HHV(H,LastValue( Fml( "DBS-LookBack" ) / 2 + PREV - PREV))"#),
    ("Chaos Blue BL", r#"Ref(Wilders(MP(),13),-8)"#),
    ("Chaos Green BL", r#"Ref(Wilders(MP(),5),-3)"#),
    ("Historical Volatility Indicator", r#"Std(Log(C/Ref(C,-1)),10)/Std(Log(C/Ref(C,-1)),100)"#),
    ("BaseC", r#"If(Cum(1)<=31,1,(((Stdev(C,30)-Ref(Stdev(C,30),-1))/Stdev(C,30))+1)*PREV)"#),
    ("PVBW01", r#"If(HHV(L,8) = HHV(L,21),1,0) + If(HHV(L,21) = HHV(L,55),2,0) + If(HHV(L,55) = HHV(L,233),3,0) + If(HHV(H,8) = HHV(H,21),1,0) + If(HHV(H,21) = HHV(H,55),2,0) + If(HHV(H,55) = HHV(H,233),3,0)"#),
    ("PVBW02", r#"If(LLV(H,8) = LLV(H,21),-1,0) + If(LLV(H,21) = LLV(H,55),-2,0) + If(LLV(H,55) = LLV(H,233),-3,0) + If(LLV(L,8) = LLV(L,21),-1,0) + If(LLV(L,21) = LLV(L,55),-2,0) + If(LLV(L,55) = LLV(L,233),-3,0)"#),
    ("PVBW03", r#"If(Mov(V,3,S) > 1.13*Mov(V,21,S),1,0) * If(C > Ref(H,-1),3,0)"#),
    ("PVBW04", r#"If(Mov(V,2,S) > 1.13*Mov(V,21,S),1,0) * If(C < Ref(L,-1),-3,0)"#),
    ("PVBW05", r#"((If(Mov(V,2,S) > 1.13*Mov(V,21,S),1,0)) * If((H = HHV(H,233)),7,0))"#),
    ("PVBW06", r#"((If(Mov(V,2,S) > 1.13*Mov(V,21,S),1,0)) * If((L = LLV(L,233)),-7,0))"#),
    ("PVBW07", r#"If(C>=Ref(C,-13),1,-1) + If(C>=Ref(C,-15),1,-1) + If(C>=Ref(C,-17),1,-1) + If(C>=Ref(C,-19),1,-1) + If(C>=Ref(C,-21),1,-1)"#),
    ("PVBW Add", r#"Fml("PVBW01") + Fml("PVBW02") + Fml("PVBW03") + Fml("PVBW04") + Fml("PVBW05") + Fml("PVBW06") + Fml("PVBW07")"#),
    ("Tema PV Binary Wave", r#"Tema(Fml("PVBW Add"),34)"#),
];

const CONV: &str = "One position at a time; an opposite Enter reverses (MetaStock 7.2 manual). Each card's note states its fill. Indicators: MetaStock definitions as in module msws. India: indices and stocks on NSE daily data are a declared application.";
pub static KALOSZ: Book = Book { id: BOOK, sys: SYS, fml: FML, conv: CONV, cat: OnceLock::new(), par: OnceLock::new() };

pub fn catalogue() -> Vec<StrategyDef> { KALOSZ.catalogue() }
const DBS: &str = "kalosz_dynamic_breakout";
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let mut v = KALOSZ.params(id)?;
    if id == DBS { v.push(ParamDef { key: "stop1500", label: "1 = add the $1500 stop of Hill, Pruitt & Hill (0.6% of price, US only)", def: 0., min: 0., max: 1., step: 1. }); }
    if id == DBS { v.push(ParamDef { key: "stoporder", label: "1 = next-day stop orders at the channel levels, as Pruitt's TradeStation code (p.231); 0 = MetaStock signals filled at the close", def: 0., min: 0., max: 1., step: 1. }); }
    Some(v)
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut t = KALOSZ.run(id, x, from, to, p)?;
    if id == DBS && p.get("stoporder").copied().unwrap_or(0.) >= 0.5 {
        let fml = |n: &str| FML.iter().find(|f| f.0 == n).map(|f| f.1.to_string());
        let mut eng = super::msws::Eng::new(x, &fml);
        let mut lv = vec![];
        for n in ["DBS-BuyBreak", "DBS-BuyExit", "DBS-SellBreak", "DBS-SellExit"] { lv.push(eng.eval_src(&format!("Fml(\"{n}\")")).ok()?.to_vec()); }
        t = stop_orders(x, from, to, [&lv[0], &lv[1], &lv[2], &lv[3]]);
    }
    if id == DBS && p.get("stop1500").copied().unwrap_or(0.) >= 0.5 {
        if !crate::books::putg::us_data(x) { return Some(vec![]); }
        for q in &mut t { stop_out(q, x, 1500. / 250000.); }
    }
    Some(t)
}
/// Each day's stops are yesterday's [buy, long exit, sell short, short exit] levels; a gap fills at the open.
/// shortcut: when both entry stops are touched while flat, the one nearer the open is taken (daily bars cannot tell).
fn stop_orders(x: &Ctx, from: usize, to: usize, lv: [&Vec<f64>; 4]) -> Vec<Trade> {
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(1)..=to {
        let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
        let [buy, bx, sell, sx] = lv.map(|v| v[i - 1]);
        let mut left = 0.;
        if let Some(d) = cur.as_ref().map(|t| t.dir) {
            if (d > 0. && l <= bx) || (d < 0. && h >= sx) {
                let mut t = cur.take().unwrap();
                (t.exit_i, t.signal_i, t.exit_px, t.reason) = (i, i, if d > 0. { o.min(bx) } else { o.max(sx) }, "channel stop".into());
                out.push(t);
                left = d;
            }
        }
        if cur.is_none() {
            let (long, short) = (h >= buy && left <= 0., l <= sell && left >= 0.);
            let d = if long && (!short || (buy - o).abs() <= (o - sell).abs()) { 1. } else if short { -1. } else { continue };
            let px = if d > 0. { o.max(buy) } else { o.min(sell) };
            cur = Some(Trade { dir: d, legs: vec![crate::connors::Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
        }
    }
    if let Some(mut t) = cur { (t.exit_i, t.signal_i, t.exit_px, t.reason, t.open) = (to, to, x.c[to], "open".into(), true); out.push(t); }
    out
}
/// Cut a trade at a percentage stop, checked from the bar after entry; flat then until the system's next trade.
fn stop_out(q: &mut Trade, x: &Ctx, pct: f64) {
    let Some(leg) = q.legs.first() else { return };
    let (i, d, st) = (leg.i, q.dir, leg.px * (1. - q.dir * pct));
    if let Some(j) = (i + 1..=q.exit_i).find(|&j| d * ((if d > 0. { x.l[j] } else { x.h[j] }) - st) <= 0.) {
        q.exit_px = if d * (x.o[j] - st) <= 0. { x.o[j] } else { st };
        (q.exit_i, q.signal_i, q.open, q.reason) = (j, j, false, "$1500 stop".into());
    }
}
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
    fn stop_orders_fill_at_level_or_gap_and_reverse() {
        let bar = |d: usize, o: f64, h: f64, l: f64| crate::Row { ticker: "T".into(), date: format!("2001-01-{d:02}"), open: o, high: h, low: l, close: o, volume: None };
        let r = vec![bar(1, 10., 10., 10.), bar(2, 10., 12., 10.), bar(3, 8., 9., 7.)];
        let x = Ctx::new(&r, &r, &[]);
        let lv = [vec![11.; 3], vec![9.5; 3], vec![9.; 3], vec![10.5; 3]]; // buy, long exit, sell, short exit
        let t = stop_orders(&x, 0, 2, [&lv[0], &lv[1], &lv[2], &lv[3]]);
        assert_eq!((t[0].dir, t[0].legs[0].px, t[0].exit_px), (1., 11., 8.)); // bought at the level, gapped out at the open
        assert_eq!((t[1].dir, t[1].legs[0].px, t[1].open), (-1., 8., true)); // and reversed at the open
    }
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
