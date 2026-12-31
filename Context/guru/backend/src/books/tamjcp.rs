//! Fred Tam, "Investing in KLSE Stocks and Futures with Japanese Candlestick Charting Techniques": the named patterns,
//! one card per pattern, on the engine of tamjc_engulf_ma24 (R4 #1047, lane K1). Page numbers are pdf pages.
use crate::connors::{rsi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::apta::ema;
use super::atm03::cci_of;
use super::msws::sma;
use super::tselhs::Book;

const NOTE: &str = "[Declared readings, shared by all Tam pattern cards; each card lists its own counted choices] (a) Trend: the recognition rule 'a downtrend (uptrend) must be in progress' (p.90 and each pattern page) is replaced by the close above / below the moving average (p.193, p.198-200): buy only above it, sell only below it. (b) Exit: the printed stop, or the close back across the average, which the book prints (p.198; p.200 'Closing Price < M.A. = Trend Bearish = Sell') and is not counted. One position at a time and options that are off are not counted. Each card enters where its rule says (on the pattern's last candle or the close that confirms it); a later confirmation is not taken. Filters of chapter 7 are one option, off by default: CCI length 20 (not printed); volume spike = over twice the 20-day average within 5 candles, price up or down over 5; Bollinger = a close outside within 5 candles and back inside; the oversold/overbought filters (3, 5, 7, 8, 9) drop the average rule at entry; MACD is two options: 1 as p.202 prints it (buy when the signal line is above the MACD line), 10 the usual reading (book prints the reverse). The book shows charts only and trades the KLSE (not held).";

/// (id, name, family name, entry rule, stop rule)
const CARDS: &[(&str, &str, &str, &str, &str)] = &[
    ("tamjc_gravestone", "Gravestone doji, confirmed by the next close", "Gravestone doji",
        "E|\"Sell if confirmation candle #3 closes below lowest of candles 1 and 2.\" (p.51); \"Buy if confirmation candle # 3 closes above high of candles 1 and 2.\" (p.53)",
        "X|\"place buy-stop above the highest of candles 1, 2 and 3\" (p.51); \"place sell-stop below the lowest of candles 1, 2 and 3\" (p.53)"),
    ("tamjc_longleg", "Long-legged doji, confirmed by the next close", "Long-legged doji",
        "E|\"Sell if confirmation candle # 3 closes below the low of candle 2.\" (p.55); \"Buy if confirmation candle # 3 closes above high of candle 2.\" (p.56)",
        "X|\"place buy-stop above the highest of candles 1, 2 and 3\" (p.55); \"place sell-stop below the lowest of candles 1, 2 and 3\" (p.56)"),
    ("tamjc_dragonfly", "Dragonfly doji, confirmed by the next close", "Dragonfly doji",
        "E|\"Sell if confirmation candle # 3 closes below the low of candles 1 and 2.\" (p.57); \"Buy if confirmation candle # 3 closes above highest high of candles 1 and 2.\" (p.60)",
        "X|\"place buy-stop above the highest of candles 1, 2 and 3\" (p.57); \"place sell-stop below the lowest of candles 1,2 and 3\" (p.60)"),
    ("tamjc_smalldoji", "Small doji, confirmed by the next close", "Small doji",
        "E|Small doji: open and close equal in a smaller than average range, at mid-range; \"wait for confirmation\" (p.61). Confirmation as for the other doji: close beyond candles 1 and 2",
        "X|Stop beyond candles 1, 2 and 3, as for the other doji (p.51-60)"),
    ("tamjc_spinningtop", "Spinning top reversal, confirmed beyond both candles", "Spinning top",
        "E|\"Candle 3 must close below candle 2 (spinning top) and candle 1 to generate a sell signal.\" (p.73; mirror for the buy)",
        "X|Stop beyond the three candles (the stop printed for the pages' other single-candle patterns)"),
    ("tamjc_hammer", "Hammer, confirmed by the next close (buy)", "Hammer",
        "E|Lower shadow at least twice the small real body, no or very short upper shadow (p.74). \"Buy if confirmation candle #3 closes above the highest high of candles 1 and 2.\" (p.75)",
        "X|\"place sell-stop below the lowest low of candles 1,2 and 3\" (p.75)"),
    ("tamjc_hangingman", "Hanging man, confirmed by the next close (sell)", "Hanging man",
        "E|Lower shadow at least twice the small real body, no or very short upper shadow (p.76). \"Sell if confirmation candle #3 closes below the lowest low of candles 1 and 2.\" (p.76)",
        "X|\"place buy-stop above the highest high of candles 1, 2 and 3\" (p.76)"),
    ("tamjc_invhammer", "Inverted hammer and shooting star, confirmed by the next close", "Inverted hammer / shooting star",
        "E|Upper shadow at least twice the small real body, no or very short lower shadow (p.77, 79). \"Buy if confirmation candle #3 closes above the highest high of candles 1 and 2.\" (p.77); the shooting star sells below their lowest low (p.79)",
        "X|\"place sell-stop below the lowest low of candles 1, 2 and 3\" (p.77); buy-stop above their highest high (p.79)"),
    ("tamjc_doji", "Doji after a long candle (doji bottom / doji top), confirmed", "Doji bottom and top",
        "E|A long black day followed by a doji (p.81), or a long white one (p.82). \"Buy if confirmation candle #3 closes above the highest high of candles 1 and 2.\" (p.81; mirror p.82)",
        "X|\"place sell-stop below the lowest low of candles 1, 2 and 3\" (p.81; mirror p.82)"),
    ("tamjc_meeting", "Meeting lines, confirmed beyond candle 1", "Meeting lines",
        "E|Long black day, then a long white one that gaps lower and closes at the same price (mirror); candle 3 closes above the high / below the low of candle 1 (p.84-85)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.84-85)"),
    ("tamjc_belthold", "Belt-hold lines, confirmed", "Belt-hold lines",
        "E|White candle opening with a down gap at its low and closing near its high (mirror); buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.87-88)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.87-88)"),
    ("tamjc_insideout", "Fred Tam's inside out up and down, confirmed", "Inside out up / down",
        "E|Second day of the opposite colour opens within the first real body and closes beyond the first open; buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.94-96)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.94-96)"),
    ("tamjc_piercing", "Piercing line and dark cloud cover, confirmed", "Piercing line / dark cloud",
        "E|Black day, then a white one opening lower and closing at or above the mid-point of the black body (mirror); buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.98-99)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.98-99)"),
    ("tamjc_thrustline", "Thrusting line and incomplete dark cloud cover, confirmed", "Thrusting line",
        "E|Black day, then a white one opening lower and closing into the black body below its mid-point (mirror); buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.101-102)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.101-102)"),
    ("tamjc_harami", "Harami, confirmed", "Harami",
        "E|Long black day, then a short white one opening above its close and closing inside the black body (mirror); buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.104-105)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.104-105)"),
    ("tamjc_haramicross", "Harami cross, confirmed", "Harami cross",
        "E|Long candle, then a doji inside its real body; buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.107-108)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.107-108)"),
    ("tamjc_pigeon", "Homing pigeon and bearish homing pigeon, confirmed", "Homing pigeon",
        "E|Long black day, then a short black one inside its body (mirror: two white); buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.110-111)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.110-111)"),
    ("tamjc_tweezers", "Tweezers bottom and top, confirmed", "Tweezers",
        "E|Two candles with matching lows (bottom) or highs (top); buy when candle 3 closes above the high of candles 1 and 2, sell when it closes below their low (p.113-114)",
        "X|Stop: \"sell-stop below the lowest low of candles 1 and 2\" / \"buy-stop above the highest high of candles 1 and 2\" (p.113-114)"),
    ("tamjc_dojistar", "Doji-star at the bottom and at the top, confirmed by candle 3", "Doji-star",
        "E|A doji that gaps away from a black (white) day; candle 3 closes above the highest high (below the lowest low) of candles 1 and 2 (p.116-117).",
        "X|Stop beyond candles 1, 2 and 3 (p.116-117)"),
    ("tamjc_morningdojistar", "3-river morning and evening doji-star", "3-river doji-star",
        "E|Doji-star whose third candle does not leave an island; entry on candle 3 when it closes beyond candles 1-2, else on candle 4 beyond candles 1-3 (p.117-120).",
        "X|Stop beyond candles 1-3 (the evening star's fourth-candle entry: 1-4) (p.117-120)"),
    ("tamjc_abandonedbaby", "Abandoned baby bottom and top", "Abandoned baby",
        "E|Doji-star with a window between the doji and candle 3; entry as the 3-river doji-star (p.122-124).",
        "X|Stop beyond candles 1-3 (the bottom's fourth-candle entry: 1-4) (p.122-124)"),
    ("tamjc_riverstar", "3-river morning and evening star", "3-river star",
        "E|Long first day, a small spinning top gapping away; candle 3 closes beyond candles 1-2, else candle 4 (p.126).",
        "X|Stop beyond candles 1-3 (as the doji-star pages print) (p.126)"),
    ("tamjc_tristar", "Tri-star bottom and top", "Tri-star",
        "E|Three doji, the second gapping away, the third back; the next candle closes beyond the first doji's high (low) (p.128).",
        "X|Stop beyond the three doji (the book prints none) (p.128)"),
    ("tamjc_breakaway", "Breakaway three-new-price bottom and top", "Breakaway",
        "E|Long day, a window, three small candles making new lows (highs); the fifth, a long candle of the other colour, closes beyond candles 2-4 (p.130-131).",
        "X|Stop beyond candles 2-5 (p.130-131)"),
    ("tamjc_threegaps", "Black three gaps and white three gaps", "Three gaps",
        "E|Four same-coloured candles each opening beyond the previous close; the fifth, of the other colour, closes beyond the close of candle 3 (p.133-134).",
        "X|Stop beyond candles 3, 4 and 5 (p.133-134)"),
    ("tamjc_soldiers", "Three white soldiers and three black crows", "Soldiers / crows",
        "E|Three candles of one colour, each closing further and near its extreme, opening in or just beyond the previous body; enter on the third (p.136-137).",
        "X|Stop beyond the three candles (p.136-137)"),
    ("tamjc_advanceblock", "Advance block (sell)", "Advance block",
        "E|Three rising white candles, the second and third with long upper shadows; candle 4 closes below the lows of candles 2 and 3 (p.139-140).",
        "X|Stop above the highest high of candles 1-3 (p.139-140)"),
    ("tamjc_deliberation", "Deliberation / stalled pattern (sell)", "Deliberation",
        "E|Two long white candles and a small spinning top above or beside the second close; candle 4 closes below the lows of candles 2 and 3 (p.141-142).",
        "X|Stop above the highest high of candles 1-3 (p.141-142)"),
    ("tamjc_twocrows", "Upside gap two crows (sell)", "Upside gap two crows",
        "E|Long white day, a small black spinning top gapping above, a black candle opening higher and closing lower; candle 4 closes below the lows of candles 2 and 3 (p.143-144).",
        "X|Stop above the highs of candles 2 and 3 (p.143-144)"),
    ("tamjc_babyswallow", "Concealing baby swallow (buy)", "Concealing baby swallow",
        "E|Two black marubozu, a black inverted hammer gapping down, a black candle engulfing it; candle 5 closes above the high of candle 4 (p.145-146).",
        "X|Stop below the low of candle 4 (p.145-146)"),
    ("tamjc_ladder", "Ladder bottom (buy)", "Ladder bottom",
        "E|Three long falling black candles and a black inverted hammer; candle 5 closes above the highest high of candles 3 and 4 (p.147-148).",
        "X|Stop below the low of candle 4 (p.147-148)"),
    ("tamjc_tower", "Tower bottom and top", "Tower",
        "E|A long candle, one to four small ones, a long candle of the other colour; the next candle closes beyond the two before it (p.149-151).",
        "X|Stop beyond the second tower and the confirmation candle (p.149-151)"),
    ("tamjc_records", "Eight new record lows or highs", "Eight-to-ten records",
        "E|Eight consecutive lower lows (higher highs); a white (black) candle closes beyond the two candles before it (p.153-154).",
        "X|Stop beyond the last two candles (p.153-154)"),
    ("tamjc_separating", "Separating lines", "Separating lines",
        "E|Two candles of opposite colour with the same open, the second a belt-hold; it closes beyond candle 1 (continuation) (p.159-160).",
        "X|Stop beyond candle 1 (p.159-160)"),
    ("tamjc_kicking", "Kicking pattern", "Kicking",
        "E|Two candles of opposite colour, the second opening beyond the first open, closing beyond candle 1 (p.162-164).",
        "X|Stop beyond candle 1 (p.162-164)"),
    ("tamjc_onneck", "On-neck (sell)", "On-neck",
        "E|Long black day, a small white one closing at its low; candle 3 closes below the low of candle 2 (p.166-167).",
        "X|Stop above the high of candle 1 (p.166-167)"),
    ("tamjc_inneck", "In-neck (sell)", "In-neck",
        "E|Long black day, a white closing bozu opening below its low and closing at or just inside its close; candle 3 closes below the low of candle 2 (p.168-169).",
        "X|Stop above the high of candle 1 (p.168-169)"),
    ("tamjc_thrustcont", "Thrusting line as a continuation (sell)", "Thrusting continuation",
        "E|Long black day, a white one opening below its low and closing into the body below the mid-point; candle 3 closes below the low of candle 2 (p.170-171).",
        "X|Stop above the high of candle 1 (p.170-171)"),
    ("tamjc_threemethods", "Rising and falling three methods", "Three methods",
        "E|Long candle, one to five small ones inside its range, a long candle of the same colour closing beyond all of them (p.172-174).",
        "X|Stop beyond the last two candles (p.172-174)"),
    ("tamjc_mathold", "Mat hold (buy)", "Mat hold",
        "E|Long white day, a black candle leaving a window, two more falling ones staying above the mid-point, a long white fifth closing above candles 1-4 (p.176-177).",
        "X|Stop below candles 4 and 5 (p.176-177)"),
    ("tamjc_tasuki", "Tasuki upside and downside gap", "Tasuki gap",
        "E|Long candle, a small one of the same colour gapping beyond it, a small opposite one opening in the second body and closing past it without breaking the window; candle 4 closes beyond candles 2 and 3 (p.180-181).",
        "X|Stop beyond the window (p.180-181)"),
    ("tamjc_sidebyside", "Gapping side-by-side white lines", "Side-by-side white lines",
        "E|Long candle, two small white candles of like size and open beyond a window; candle 4 closes beyond candles 2 and 3 in the direction of the gap (p.183-184).",
        "X|Stop beyond the window (p.183-184)"),
    ("tamjc_gapplay", "High-price and low-price gapping play", "Gapping play",
        "E|Long candle, two to five small-bodied candles, a long candle of the same colour gapping away and closing beyond them (p.186-188).",
        "X|Stop beyond the window (p.186-188)"),
    ("tamjc_breakout", "Long candle breaking out of small candles", "Long candle breakout",
        "E|After small candles a long white candle closes above their highs (a long black one below their lows); enter on it (p.37, 46).",
        "X|Stop beyond the long candle (p.37, 46)"),
    ("tamjc_spike", "Exceptionally long white candle after a run of new highs (sell)", "Long white spike",
        "E|After 5 successive new highs an exceptionally long white candle; a black candle within three days closes below its low (p.40).",
        "X|Stop above the highs of the two candles (p.40)"),
];

const LONG: &[&str] = &["tamjc_hammer", "tamjc_babyswallow", "tamjc_ladder", "tamjc_mathold"];
const SHORT: &[&str] = &["tamjc_hangingman", "tamjc_advanceblock", "tamjc_deliberation", "tamjc_twocrows", "tamjc_onneck", "tamjc_inneck", "tamjc_thrustcont", "tamjc_spike"];

pub fn has(id: &str) -> bool { CARDS.iter().any(|c| c.0 == id) }
/// Cards with more than four counted choices stay closed (R4 #468a, #1189 (6)); the gate text alone does not close a card (#1113).
pub fn admitted(id: &str) -> bool { has(id) && !counted(id).contains("withheld") }

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|&(id, name, _, entry, stop)| StrategyDef { id, name, group: "Candlestick patterns (ch.3-5)", session: 0, dir: if LONG.contains(&id) { "Long" } else if SHORT.contains(&id) { "Short" } else { "Long/Short" },
        status: Status::Live, needs_volume: ["tamjc_threemethods", "tamjc_mathold", "tamjc_sidebyside"].contains(&id), needs_vix: false, needs_series: &[], book: "tamjc", claim: None, notes: NOTE,
        rules: Box::leak(Box::new([entry, stop, trend(id), counted(id)]) as Box<[&'static str]>) }).collect()
}
fn trend(id: &str) -> &'static str {
    if id == "tamjc_spike" { "F|Sold without the average rule: a reversal reading (p.40); the close back above the 24-day average still exits (p.198, p.200)" }
    else { "F|Trend: close above / below the 24-day average (p.193, p.198-200; 24 days p.223), in place of 'a downtrend / uptrend must be in progress' (p.90)" }
}
/// The card's own counted choices (R4 #1189 (6)); more than 4 = withheld in gate.rs.
fn counted(id: &str) -> &'static str {
    match id {
        "tamjc_gravestone" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_longleg" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_dragonfly" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_smalldoji" => "F|Counted unstated choices (6): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the confirmation level (the page says only 'wait for confirmation', p.61): a close beyond candles 1 and 2; (5) the stop (none printed): beyond candles 1, 2 and 3; (6) the fill (no price or time printed): next open by default. More than 4: withheld.",
        "tamjc_spinningtop" => "F|Counted unstated choices (5): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the stop (none printed): beyond the three candles; (5) the fill (no price or time printed): next open by default. More than 4: withheld.",
        "tamjc_hammer" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_hangingman" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_invhammer" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_doji" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_meeting" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_belthold" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) 'closing near its high / low' = within 20 percent of the range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_insideout" => "F|Counted unstated choices (2): (1) length of the trend average: 24 days (p.223); (2) the fill (no price or time printed): next open by default.",
        "tamjc_piercing" => "F|Counted unstated choices (2): (1) length of the trend average: 24 days (p.223); (2) the fill (no price or time printed): next open by default.",
        "tamjc_thrustline" => "F|Counted unstated choices (2): (1) length of the trend average: 24 days (p.223); (2) the fill (no price or time printed): next open by default.",
        "tamjc_harami" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) the fill (no price or time printed): next open by default.",
        "tamjc_haramicross" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_pigeon" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) the fill (no price or time printed): next open by default.",
        "tamjc_tweezers" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_dojistar" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_morningdojistar" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_abandonedbaby" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_riverstar" => "F|Counted unstated choices (5): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the stop (none printed, p.126): beyond candles 1-3; (5) the fill (no price or time printed): next open by default. More than 4: withheld.",
        "tamjc_tristar" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the stop (none printed, p.128): beyond the three doji; (4) the fill (no price or time printed): next open by default.",
        "tamjc_breakaway" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) the fill (no price or time printed): next open by default.",
        "tamjc_threegaps" => "F|Counted unstated choices (2): (1) length of the trend average: 24 days (p.223); (2) the fill (no price or time printed): next open by default.",
        "tamjc_soldiers" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_advanceblock" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) 'long upper shadow, small real body' = the shadow at least as long as the body; (4) the fill (no price or time printed): next open by default.",
        "tamjc_deliberation" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_twocrows" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_babyswallow" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) the fill (no price or time printed): next open by default.",
        "tamjc_ladder" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_tower" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) 'short consolidation' = two ('multiple', p.149) to four small candles; (4) the fill (no price or time printed): next open by default.",
        "tamjc_records" => "F|Counted unstated choices (2): (1) length of the trend average: 24 days (p.223); (2) the fill (no price or time printed): next open by default.",
        "tamjc_separating" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (3) 'closing near its high / low' = within 20 percent of the range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_kicking" => "F|Counted unstated choices (2): (1) length of the trend average: 24 days (p.223); (2) the fill (no price or time printed): next open by default.",
        "tamjc_onneck" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_inneck" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_thrustcont" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) the fill (no price or time printed): next open by default.",
        "tamjc_threemethods" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) 'volume rises significantly' = above the average of the rest candles, and 'falls' = that average below the first candle's volume; (4) the fill (no price or time printed): next open by default. Volume rule printed (p.172-173); no volume, no signal. The rest candles close against the trend (their lower / higher prices). Option rest = 3: exactly three rest days, the most common number (p.172); off by default, which takes one to five as printed.",
        "tamjc_mathold" => "F|Counted unstated choices (4): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) 'volume rises significantly' = above the average of the rest candles, and 'falls' = that average below the first candle's volume; (4) the fill (no price or time printed): next open by default. Volume rule printed (p.176); no volume, no signal. Entry level from the trading box (p.177); Option breakout = 2: the close need only pass the highest high of the last two candles, even below the second day's high (p.176 rule 6); off by default.",
        "tamjc_tasuki" => "F|Counted unstated choices (3): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) the fill (no price or time printed): next open by default.",
        "tamjc_sidebyside" => "F|Counted unstated choices (6): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) tolerance for 'same price', doji, 'no shadow' and 'mid-range': 10 percent of the candle's range; (4) 'stronger volume' = above the average of the two small candles; (5) 'within the next few candles' = the next one; (6) the fill (no price or time printed): next open by default. Volume rule printed (p.183-184). More than 4: withheld.",
        "tamjc_gapplay" => "F|Counted unstated choices (5): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) 'small real body' = under half the average range; (4) 'significantly higher' volume = above the consolidation's average; (5) the fill (no price or time printed): next open by default. More than 4: withheld.",
        "tamjc_breakout" => "F|Counted unstated choices (6): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) 'small candles' = three, each shorter than average; (4) the breakout level (none printed, p.37, p.46): their highest high / lowest low; (5) the stop (none printed): beyond the long candle; (6) the fill (no price or time printed): next open by default. More than 4: withheld.",
        "tamjc_spike" => "F|Counted unstated choices (6): (1) length of the trend average: 24 days (p.223); (2) size of a long or short candle: the average range of the 10 candles before it (p.29-30); (3) 'exceptionally long' = over twice the average range; (4) 'next few days' = 3; (5) 5 successive new highs, from the printed 5 to 10; (6) the fill (no price or time printed): next open by default. More than 4: withheld.",
        _ => "",
    }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { CARDS.iter().find(|c| c.0 == id).map(|c| ("tamjc", "Tam candlestick patterns", c.2)) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    has(id).then(|| vec![ParamDef { key: "n", label: "Trend average (days; 24, p.223)", def: 24., min: 5., max: 100., step: 1. },
        ParamDef { key: "filter", label: "0 none (default); 1 MACD 5/34/5 as printed (signal above MACD = buy); 2 RSI 50; 3 RSI 30/70; 4 stochastic 21; 5 %R 9; 6 CCI 0; 7 CCI 100; 8 volume spike; 9 Bollinger 20,2; 10 MACD usual reading, book prints the reverse", def: 0., min: 0., max: 10., step: 1. }, crate::connors::fill_param()]).map(|mut v| {
        if id == "tamjc_records" { v.push(ParamDef { key: "confirm", label: "0 = closes beyond two candles (p.153); 1 = a hammer or doji within 2 days, stop on the close (Person, Complete Guide p.80-81)", def: 0., min: 0., max: 1., step: 1. }); }
        if id == "tamjc_threemethods" { v.push(ParamDef { key: "rest", label: "Rest days: 0 one to five (default, p.172); 3 exactly three", def: 0., min: 0., max: 3., step: 3. }); }
        if id == "tamjc_mathold" { v.push(ParamDef { key: "breakout", label: "Close above the highest high of the last 4 candles (default, p.177) or 2 (p.176 rule 6)", def: 4., min: 2., max: 4., step: 2. }); }
        v
    })
}

/// One candle's measures against the average range of the 10 candles before it.
struct K { o: f64, h: f64, l: f64, c: f64, avg: f64 }
impl K {
    fn at(x: &Ctx, i: usize) -> K {
        let from = i.saturating_sub(10);
        let avg = if i >= 10 { (from..i).map(|j| x.h[j] - x.l[j]).sum::<f64>() / 10.0 } else { f64::NAN };
        K { o: x.o[i], h: x.h[i], l: x.l[i], c: x.c[i], avg }
    }
    fn range(&self) -> f64 { self.h - self.l }
    fn body(&self) -> f64 { (self.c - self.o).abs() }
    fn upper(&self) -> f64 { self.h - self.o.max(self.c) }
    fn lower(&self) -> f64 { self.o.min(self.c) - self.l }
    fn tol(&self) -> f64 { 0.1 * self.range() }
    fn long(&self) -> bool { self.range() > self.avg }
    fn short(&self) -> bool { self.range() < self.avg }
    fn doji(&self) -> bool { self.range() > 0.0 && self.body() <= self.tol() }
    fn mid(&self) -> bool { ((self.o + self.c) / 2.0 - (self.h + self.l) / 2.0).abs() <= self.tol() }
}

/// (close must exceed, stop) for a buy or a sell
type Side = Option<(f64, f64)>;

/// The signals of confirmation candle `i` for the pattern ending on `i - 1`: candle 1 is `i - 2`, candle 2 is `i - 1`.
fn setup(id: &str, x: &Ctx, i: usize, p: &Params) -> (Side, Side) {
    let (a, b) = (K::at(x, i - 2), K::at(x, i - 1));
    let (hi, lo) = (a.h.max(b.h), a.l.min(b.l));
    let (hi3, lo3) = (hi.max(x.h[i]), lo.min(x.l[i]));
    // single-candle patterns: stop beyond candles 1-3; two-candle patterns: beyond candles 1-2
    let one = |up: bool, dn: bool| (up.then_some((hi, lo3)), dn.then_some((lo, hi3)));
    let two = |up: bool, dn: bool| (up.then_some((hi, lo)), dn.then_some((lo, hi)));
    let hammer = b.range() > 0.0 && !b.doji() && b.lower() >= 2.0 * b.body() && b.upper() <= b.tol();
    let inverted = b.range() > 0.0 && !b.doji() && b.upper() >= 2.0 * b.body() && b.lower() <= b.tol();
    let (black, white) = (a.c < a.o, a.c > a.o); // candle 1
    let (bb, bw) = (b.c < b.o, b.c > b.o); // candle 2
    let inside = b.o.max(b.c) <= a.o.max(a.c) && b.o.min(b.c) >= a.o.min(a.c);
    let mid = (a.o + a.c) / 2.0;
    match id {
        "tamjc_gravestone" => { let y = b.doji() && b.lower() <= b.tol(); one(y, y) }
        "tamjc_longleg" => if b.doji() && b.long() && b.mid() { (Some((b.h, lo3)), Some((b.l, hi3))) } else { (None, None) },
        "tamjc_dragonfly" => { let y = b.doji() && b.upper() <= b.tol() && b.range() >= b.avg; one(y, y) }
        "tamjc_smalldoji" => { let y = b.doji() && b.short() && b.mid(); one(y, y) }
        "tamjc_spinningtop" => { let y = b.short() && !b.doji() && b.body() < b.upper() + b.lower(); one(y, y) }
        "tamjc_hammer" => one(hammer, false),
        "tamjc_hangingman" => one(false, hammer),
        "tamjc_invhammer" => one(inverted, inverted),
        "tamjc_doji" => { let y = b.doji() && a.long() && !a.doji(); one(y && black, y && white) }
        "tamjc_meeting" => {
            let y = a.long() && b.long() && (b.c - a.c).abs() <= b.tol();
            (((y && black && bw && b.o < a.c).then_some((a.h, lo))), (y && white && bb && b.o > a.c).then_some((a.l, hi)))
        }
        // candle 2 is the belt-hold line itself
        "tamjc_belthold" => two(bw && b.o < x.c[i - 2] && b.lower() <= b.tol() && b.c >= b.h - 2.0 * b.tol(),
                                bb && b.o > x.c[i - 2] && b.upper() <= b.tol() && b.c <= b.l + 2.0 * b.tol()),
        "tamjc_insideout" => two(black && bw && b.o > a.c && b.o < a.o && b.c > a.o, white && bb && b.o < a.c && b.o > a.o && b.c < a.o),
        "tamjc_piercing" => two(black && bw && b.o < a.c && b.c >= mid && b.c <= a.o, white && bb && b.o > a.c && b.c <= mid && b.c >= a.o),
        "tamjc_thrustline" => two(black && bw && b.o < a.c && b.c > a.c && b.c < mid, white && bb && b.o > a.c && b.c < a.c && b.c > mid),
        "tamjc_harami" => two(a.long() && black && bw && b.short() && inside && b.o > a.c, a.long() && white && bb && b.short() && inside && b.o < a.c),
        "tamjc_haramicross" => two(a.long() && black && b.doji() && inside, a.long() && white && b.doji() && inside),
        "tamjc_pigeon" => two(a.long() && black && bb && b.short() && inside && b.o > a.c, a.long() && white && bw && b.short() && inside && b.o < a.c),
        "tamjc_tweezers" => two((a.l - b.l).abs() <= b.tol(), (a.h - b.h).abs() <= b.tol()),
        _ => long_setup(id, x, i, p),
    }
}

/// Patterns of three or more candles; candle `i` is the one that triggers. `k(n)` is the candle `n` days before it.
fn long_setup(id: &str, x: &Ctx, i: usize, p: &Params) -> (Side, Side) {
    let k = |n: usize| K::at(x, i - n);
    // lowest low / highest high from `a` days back to `b` days back
    let lo = |a: usize, b: usize| (i - a..=i - b).map(|j| x.l[j]).fold(f64::INFINITY, f64::min);
    let hi = |a: usize, b: usize| (i - a..=i - b).map(|j| x.h[j]).fold(f64::NEG_INFINITY, f64::max);
    let white = |c: &K| c.c > c.o;
    let black = |c: &K| c.c < c.o;
    let spin = |c: &K| c.short() && !c.doji() && c.body() < c.upper() + c.lower();
    let inv = |c: &K| c.range() > 0.0 && !c.doji() && c.upper() >= 2.0 * c.body() && c.lower() <= c.tol();
    let mut out: (Side, Side) = (None, None);
    // no volume on a candle = NaN = the volume rule fails, so no signal
    let vol = |j: usize| x.r[j].volume.filter(|v| *v > 0.0).unwrap_or(f64::NAN);
    let mean = |a: usize, b: usize| (a..b).map(vol).sum::<f64>() / (b - a) as f64;
    // "volume falls during the correction but rises significantly on the fifth day" (p.172-176): rest i-m..i, first candle before it
    let breakout_volume = |m: usize| mean(i - m, i) < vol(i - m - 1) && vol(i) > mean(i - m, i);
    match id {
        "tamjc_dojistar" => {
            let (a, b) = (k(2), k(1));
            if b.doji() && black(&a) && b.o < a.c && x.c[i] > x.o[i] { out.0 = Some((hi(2, 1), lo(2, 0))); }
            if b.doji() && white(&a) && b.o > a.c && x.c[i] < x.o[i] { out.1 = Some((lo(2, 1), hi(2, 0))); }
        }
        // the star is candle 2; `late` = the entry comes on candle 4
        "tamjc_morningdojistar" | "tamjc_abandonedbaby" | "tamjc_riverstar" => {
            for late in [0usize, 1] {
                let (a, b, c) = (k(2 + late), k(1 + late), k(late));
                let star = if id == "tamjc_riverstar" { a.long() && spin(&b) } else { b.doji() };
                if !star { continue; }
                let island_up = c.l > b.h;
                let island_dn = c.h < b.l;
                let kind = |island: bool| match id { "tamjc_abandonedbaby" => island, "tamjc_morningdojistar" => !island, _ => true };
                let third_white = id == "tamjc_riverstar" || white(&c);
                let third_black = id == "tamjc_riverstar" || black(&c);
                if black(&a) && b.o < a.c && kind(island_up) {
                    let first = hi(2 + late, 1 + late);
                    if late == 0 { if third_white { out.0 = Some((first, lo(2, 0))); } }
                    else if third_white && c.c <= first && (id == "tamjc_riverstar" || x.c[i] > x.o[i]) {
                        out.0 = Some((hi(3, 1), if id == "tamjc_abandonedbaby" { lo(3, 0) } else { lo(3, 1) }));
                    }
                }
                if white(&a) && b.o > a.c && kind(island_dn) {
                    let first = lo(2 + late, 1 + late);
                    if late == 0 { if third_black { out.1 = Some((first, hi(2, 0))); } }
                    else if third_black && c.c >= first && (id == "tamjc_riverstar" || x.c[i] < x.o[i]) {
                        out.1 = Some((lo(3, 1), if id == "tamjc_morningdojistar" { hi(3, 0) } else { hi(3, 1) }));
                    }
                }
            }
        }
        "tamjc_tristar" => {
            let (a, b, c) = (k(3), k(2), k(1));
            if a.doji() && b.doji() && c.doji() {
                if b.o < a.c && c.o > b.c { out.0 = Some((a.h, lo(3, 1))); }
                if b.o > a.c && c.o < b.c { out.1 = Some((a.l, hi(3, 1))); }
            }
        }
        "tamjc_breakaway" => {
            let (a, b, c, d, e) = (k(4), k(3), k(2), k(1), k(0));
            if a.long() && black(&a) && b.short() && black(&b) && b.h < a.l && c.short() && d.short() && c.l < b.l && d.l < c.l && c.c < a.l && d.c < a.l && e.long() && white(&e) {
                out.0 = Some((hi(3, 1), lo(3, 0)));
            }
            if a.long() && white(&a) && b.short() && white(&b) && b.l > a.h && c.short() && d.short() && c.h > b.h && d.h > c.h && c.c > a.h && d.c > a.h && e.long() && black(&e) {
                out.1 = Some((lo(3, 1), hi(3, 0)));
            }
        }
        "tamjc_threegaps" => {
            if (1..=4).all(|n| black(&k(n))) && (1..=3).all(|n| k(n).o < k(n + 1).c) && white(&k(0)) { out.0 = Some((k(2).c, lo(2, 0))); }
            if (1..=4).all(|n| white(&k(n))) && (1..=3).all(|n| k(n).o > k(n + 1).c) && black(&k(0)) { out.1 = Some((k(2).c, hi(2, 0))); }
        }
        "tamjc_soldiers" => {
            let (a, b, c) = (k(2), k(1), k(0));
            let up = |p: &K, q: &K| q.c > p.c && q.o >= p.o && q.o <= p.c + q.tol();
            let down = |p: &K, q: &K| q.c < p.c && q.o <= p.o && q.o >= p.c - q.tol();
            if [&a, &b, &c].iter().all(|v| white(v) && v.upper() <= v.tol()) && up(&a, &b) && up(&b, &c) { out.0 = Some((f64::NEG_INFINITY, lo(2, 0))); }
            if [&a, &b, &c].iter().all(|v| black(v) && v.lower() <= v.tol()) && down(&a, &b) && down(&b, &c) { out.1 = Some((f64::INFINITY, hi(2, 0))); }
        }
        "tamjc_advanceblock" => {
            let (a, b, c) = (k(3), k(2), k(1));
            let up = |p: &K, q: &K| q.c > p.c && q.o >= p.o && q.o <= p.c + q.tol();
            if white(&a) && white(&b) && white(&c) && up(&a, &b) && up(&b, &c) && b.upper() >= b.body() && c.upper() >= c.body() { out.1 = Some((lo(2, 1), hi(3, 1))); }
        }
        "tamjc_deliberation" => {
            let (a, b, c) = (k(3), k(2), k(1));
            if a.long() && white(&a) && b.long() && white(&b) && b.c > a.c && white(&c) && c.c > b.c && spin(&c) && c.o >= b.c - b.tol() { out.1 = Some((lo(2, 1), hi(3, 1))); }
        }
        "tamjc_twocrows" => {
            let (a, b, c) = (k(3), k(2), k(1));
            if a.long() && white(&a) && black(&b) && spin(&b) && b.o > a.c && black(&c) && c.o > b.o && c.c < b.c { out.1 = Some((lo(2, 1), hi(2, 1))); }
        }
        "tamjc_babyswallow" => {
            let (a, b, c, d) = (k(4), k(3), k(2), k(1));
            let bozu = |v: &K| black(v) && v.upper() <= v.tol() && v.lower() <= v.tol();
            if bozu(&a) && bozu(&b) && b.c < a.c && black(&c) && inv(&c) && c.o < b.c && c.h > b.c && black(&d) && d.o >= c.h && d.c <= c.l { out.0 = Some((d.h, d.l)); }
        }
        "tamjc_ladder" => {
            let (a, b, c, d) = (k(4), k(3), k(2), k(1));
            if [&a, &b, &c].iter().all(|v| v.long() && black(v)) && b.o < a.o && b.c < a.c && c.o < b.o && c.c < b.c && black(&d) && inv(&d) && d.c < c.c && k(0).long() && white(&k(0)) { out.0 = Some((hi(2, 1), d.l)); }
        }
        // candle 1 back is the second tower, then 1 to 4 small candles, then the first tower
        "tamjc_tower" => {
            let right = k(1);
            for m in 2..=4usize {
                if !right.long() || !(2..2 + m).all(|n| k(n).short()) { continue; }
                let left = k(2 + m);
                if left.long() && black(&left) && white(&right) { out.0 = Some((hi(2, 1), lo(1, 0))); }
                if left.long() && white(&left) && black(&right) { out.1 = Some((lo(2, 1), hi(1, 0))); }
            }
        }
        "tamjc_records" => {
            if (1..=8).all(|n| x.l[i - n] < x.l[i - n - 1]) && white(&k(0)) { out.0 = Some((hi(2, 1), lo(1, 0))); }
            if (1..=8).all(|n| x.h[i - n] > x.h[i - n - 1]) && black(&k(0)) { out.1 = Some((lo(2, 1), hi(1, 0))); }
        }
        "tamjc_separating" | "tamjc_kicking" => {
            let (a, b) = (k(1), k(0));
            // a belt-hold opens at its low and closes near its high (p.159); kicking needs no shadow rule (p.162)
            let sep = id == "tamjc_separating";
            let same = (b.o - a.o).abs() <= b.tol();
            if black(&a) && white(&b) && if sep { same && b.lower() <= b.tol() && b.upper() <= 2.0 * b.tol() } else { b.o > a.o } { out.0 = Some((a.h, a.l)); }
            if white(&a) && black(&b) && if sep { same && b.upper() <= b.tol() && b.lower() <= 2.0 * b.tol() } else { b.o < a.o } { out.1 = Some((a.l, a.h)); }
        }
        "tamjc_onneck" | "tamjc_inneck" | "tamjc_thrustcont" => {
            let (a, b) = (k(2), k(1));
            let ok = a.long() && black(&a) && white(&b) && match id {
                "tamjc_onneck" => b.short() && (b.c - a.l).abs() <= b.tol(),
                "tamjc_inneck" => b.o < a.l && b.c > a.l && b.c <= a.c + b.tol() && b.upper() <= b.tol(),
                _ => b.o < a.l && b.c > a.c + b.tol() && b.c < (a.o + a.c) / 2.0,
            };
            if ok { out.1 = Some((b.l, a.h)); }
        }
        "tamjc_threemethods" => {
            let last = k(0);
            let three = p.get("rest").is_some_and(|v| *v == 3.0);
            for m in if three { 3..=3usize } else { 1..=5 } {
                let first = k(m + 1);
                if !last.long() || !first.long() || !(1..=m).all(|n| { let c = k(n); c.short() && c.h <= first.h && c.l >= first.l }) { continue; }
                // "smaller candles that go against the main trend": their closes are below (above) the first candle's (p.172-173)
                if !breakout_volume(m) { continue; }
                let against = |d: f64| (1..=m).all(|n| d * (first.c - k(n).c) > 0.0);
                if white(&first) && white(&last) && against(1.0) && x.c[i] > first.c { out.0 = Some((hi(m + 1, 1), lo(1, 0))); }
                if black(&first) && black(&last) && against(-1.0) && x.c[i] < first.c { out.1 = Some((lo(m + 1, 1), hi(1, 0))); }
            }
        }
        "tamjc_mathold" => {
            let (a, b, c, d, e) = (k(4), k(3), k(2), k(1), k(0));
            let mid = (a.o + a.c) / 2.0;
            if a.long() && white(&a) && black(&b) && b.l > a.h && c.c < a.c && d.c < c.c && d.c > mid && e.long() && white(&e) && breakout_volume(3) {
                let back = if p.get("breakout").is_some_and(|v| *v == 2.0) { 2 } else { 4 };
                out.0 = Some((hi(back, 1), lo(1, 0)));
            }
        }
        "tamjc_tasuki" => {
            let (a, b, c) = (k(3), k(2), k(1));
            if a.long() && white(&a) && b.short() && white(&b) && b.l > a.h && black(&c) && c.short() && c.o <= b.c && c.o >= b.o && c.c < b.o && c.c >= a.h { out.0 = Some((hi(2, 1), a.h)); }
            if a.long() && black(&a) && b.short() && black(&b) && b.h < a.l && white(&c) && c.short() && c.o >= b.c && c.o <= b.o && c.c > b.o && c.c <= a.l { out.1 = Some((lo(2, 1), a.l)); }
        }
        "tamjc_sidebyside" => {
            let (a, b, c) = (k(3), k(2), k(1));
            let pair = white(&b) && white(&c) && b.short() && c.short() && (c.o - b.o).abs() <= b.tol() && (c.range() - b.range()).abs() <= b.tol()
                && vol(i) > mean(i - 2, i); // "a breakout ... on stronger volume" (p.183-184)
            if pair && a.long() && white(&a) && b.l > a.h && c.l > a.h { out.0 = Some((hi(2, 1), a.h)); }
            if pair && a.long() && black(&a) && b.h < a.l && c.h < a.l { out.1 = Some((lo(2, 1), a.l)); }
        }
        "tamjc_gapplay" => {
            let (prev, last) = (k(1), k(0));
            for m in 2..=5usize {
                let first = k(m + 1);
                // "small real bodies": below half the average range
                if !last.long() || !first.long() || !(1..=m).all(|n| { let c = k(n); c.body() < 0.5 * c.avg }) { continue; }
                // volume higher than the consolidation average on the breakout day, where the series has volume
                let vol = |j: usize| x.r[j].volume.unwrap_or(0.0);
                if vol(i) > 0.0 && vol(i) <= (i - m..i).map(vol).sum::<f64>() / m as f64 { continue; }
                if white(&first) && white(&last) && last.l > prev.h { out.0 = Some((hi(m, 1), prev.h)); }
                if black(&first) && black(&last) && last.h < prev.l { out.1 = Some((lo(m, 1), prev.l)); }
            }
        }
        "tamjc_breakout" => {
            let c = k(0);
            if c.long() && (1..=3).all(|n| k(n).short()) {
                if white(&c) && x.c[i] > hi(3, 1) { out.0 = Some((hi(3, 1), c.l)); }
                if black(&c) && x.c[i] < lo(3, 1) { out.1 = Some((lo(3, 1), c.h)); }
            }
        }
        // the long candle `j` is one to three days back; candle `i` is the first close below its low
        "tamjc_spike" => {
            for d in 1..=3usize {
                let j = i - d;
                let big = K::at(x, j);
                if big.range() > 2.0 * big.avg && white(&big) && (0..5).all(|n| x.h[j - n] > x.h[j - n - 1])
                    && black(&k(0)) && (j + 1..i).all(|n| x.c[n] >= big.l) {
                    out.1 = Some((big.l, big.h.max(x.h[i])));
                }
            }
        }
        _ => {}
    }
    out
}

/// R4 #1232 (Person p.80-81): after 8 to 10 consecutive lower lows (higher highs) a hammer or doji (shooting star or doji) within two days.
/// Returns the lowest low (highest high) from the start of the run to candle `i`.
fn records_reversal(x: &Ctx, i: usize, up: bool) -> Option<f64> {
    if i < 14 { return None; }
    let turn = |j: usize| { let b = K::at(x, j); let (long, short) = if up { (b.lower(), b.upper()) } else { (b.upper(), b.lower()) };
        b.doji() || (b.range() > 0.0 && long >= 2.0 * b.body() && short <= b.tol()) };
    let further = |j: usize| if up { x.l[j] < x.l[j - 1] } else { x.h[j] > x.h[j - 1] };
    if !turn(i) { return None; }
    for d in 1..=2usize {
        if d == 2 && turn(i - 1) { return None; } // already taken the day before
        let e = i - d;
        let run = (0..e).take_while(|&n| further(e - n)).count();
        if (8..=10).contains(&run) {
            return Some((e - run..=i).map(|j| if up { x.l[j] } else { x.h[j] }).fold(if up { f64::INFINITY } else { f64::NEG_INFINITY }, |a, b| if up { a.min(b) } else { a.max(b) }));
        }
    }
    None
}

/// The book's chapter 7 filters; `false` = that side may not be entered on candle `i`.
fn filtered(x: &Ctx, f: u8) -> Box<dyn Fn(usize, bool) -> bool> {
    let c = x.c.clone();
    let n = c.len();
    // %K / %R position of the close in the range of the last `len` candles, 0 = at the low
    let pos = |len: usize| -> Vec<f64> {
        (0..n).map(|i| if i + 1 < len { f64::NAN } else {
            let lo = x.l[i + 1 - len..=i].iter().fold(f64::INFINITY, |a, &b| a.min(b));
            let hi = x.h[i + 1 - len..=i].iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
            if hi > lo { 100.0 * (c[i] - lo) / (hi - lo) } else { 50.0 }
        }).collect()
    };
    // any of the signal candle and the four before it
    let recent = |i: usize, p: &dyn Fn(usize) -> bool| (i.saturating_sub(4)..=i).any(p);
    match f {
        1 | 10 => {
            let (a, b) = (ema(&c, 5), ema(&c, 34));
            let macd: Vec<f64> = (0..n).map(|i| a[i] - b[i]).collect();
            let signal = ema(&macd, 5);
            Box::new(move |i, long| if long == (f == 10) { macd[i] > signal[i] } else { macd[i] < signal[i] })
        }
        2 | 3 => {
            let r = rsi(&c, 14);
            if f == 2 { Box::new(move |i, long| if long { r[i] > 50.0 } else { r[i] < 50.0 }) }
            else { Box::new(move |i, long| recent(i, &|j| if long { r[j] < 30.0 } else { r[j] > 70.0 })) }
        }
        4 => {
            let slow = sma(&pos(21), 3);
            let d = sma(&slow, 3);
            Box::new(move |i, long| if long { slow[i] > d[i] } else { slow[i] < d[i] })
        }
        5 => {
            let w = pos(9);
            Box::new(move |i, long| recent(i, &|j| if long { w[j] < 20.0 } else { w[j] > 80.0 }))
        }
        6 | 7 => {
            let v = cci_of(&x.h, &x.l, &c, 20);
            if f == 6 { Box::new(move |i, long| if long { v[i] > 0.0 } else { v[i] < 0.0 }) }
            else { Box::new(move |i, long| recent(i, &|j| if long { v[j] < -100.0 } else { v[j] > 100.0 })) }
        }
        8 => {
            let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(0.0)).collect();
            Box::new(move |i, long| recent(i, &|j| j >= 20 && vol[j] > 2.0 * vol[j - 20..j].iter().sum::<f64>() / 20.0 && if long { c[j] < c[j - 5] } else { c[j] > c[j - 5] }))
        }
        9 => {
            let m = sma(&c, 20);
            let band: Vec<f64> = (0..n).map(|i| if i < 19 { f64::NAN } else { 2.0 * (c[i - 19..=i].iter().map(|v| (v - m[i]).powi(2)).sum::<f64>() / 20.0).sqrt() }).collect();
            Box::new(move |i, long| {
                let s = if long { -1.0 } else { 1.0 };
                recent(i, &|j| s * (c[j] - m[j]) > band[j]) && s * (c[i] - m[i]) <= band[i]
            })
        }
        _ => Box::new(|_, _| true),
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !has(id) || from >= to || to >= x.r.len() { return None; }
    let n = p.get("n").copied().unwrap_or(24.).max(2.) as usize;
    let m = sma(&x.c, n);
    let f = p.get("filter").copied().unwrap_or(0.) as u8;
    let allow = filtered(x, f);
    // the overbought / oversold readings (and the spike sale) are reversals: no average rule at entry
    let person = id == "tamjc_records" && p.get("confirm").is_some_and(|v| *v >= 0.5);
    let reversal = matches!(f, 3 | 5 | 7 | 8 | 9) || id == "tamjc_spike" || person;
    let mut pos = Book::new();
    let mut stop = f64::NAN;
    let close_fill = crate::connors::at_close(p);
    let fill = |i: usize| if close_fill { Some((i, x.c[i], "close")) } else { crate::connors::next_real(x, i, to).map(|j| (j, x.o[j], "open")) };
    let mut held_from = 0usize;
    for i in from.max(10)..=to {
        if !m[i].is_finite() { continue; }
        let s = pos.side();
        if s != 0. && i >= held_from {
            let (o, h, l) = (x.o[i], x.h[i], x.l[i]);
            if person && s * (x.c[i] - stop) < 0. { pos.exit(i, x.c[i], "close beyond the extreme"); }
            else if person && s * (x.c[i] - m[i]) < 0. && s * (x.c[i - 1] - m[i - 1]) >= 0. { if let Some((j, px, k)) = fill(i) { if k == "open" { pos.exit_next(j, px, "trend turned"); } else { pos.exit(j, px, "trend turned"); } } }
            else if person {}
            else if s > 0. && l <= stop { pos.exit(i, o.min(stop), "stop"); }
            else if s < 0. && h >= stop { pos.exit(i, o.max(stop), "stop"); }
            else if (s > 0. && x.c[i] < m[i] && x.c[i - 1] >= m[i - 1]) || (s < 0. && x.c[i] > m[i] && x.c[i - 1] <= m[i - 1]) { if let Some((j, px, k)) = fill(i) { if k == "open" { pos.exit_next(j, px, "trend turned"); } else { pos.exit(j, px, "trend turned"); } } }
        }
        if pos.side() != 0. { continue; }
        let (up, dn) = if person {
            (records_reversal(x, i, true).map(|st| (f64::NEG_INFINITY, st)), records_reversal(x, i, false).map(|st| (f64::INFINITY, st)))
        } else { setup(id, x, i, p) };
        if let Some((_, st)) = up.filter(|v| x.c[i] > v.0 && (reversal || x.c[i] > m[i]) && allow(i, true)) {
            if let Some((j, px, k)) = fill(i) { pos.enter(1., j, px, k); stop = st; held_from = j.max(i + 1); }
        } else if let Some((_, st)) = dn.filter(|v| x.c[i] < v.0 && (reversal || x.c[i] < m[i]) && allow(i, false)) {
            if let Some((j, px, k)) = fill(i) { pos.enter(-1., j, px, k); stop = st; held_from = j.max(i + 1); }
        }
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(i: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn hammer_confirmed() {
        let mut r: Vec<Row> = (0..30).map(|i| bar(i, 100., 100.5, 99.5, 100.)).collect();
        r.push(bar(30, 101., 101.2, 100.2, 100.4)); // candle 1
        r.push(bar(31, 100.6, 101., 98., 101.));    // hammer: shadow 2.6, body 0.4, no upper shadow
        r.push(bar(32, 101., 102.5, 100.8, 102.));  // closes above 101.2 and the average
        r.push(bar(33, 102., 102.6, 101.8, 102.4));
        let x = Ctx::new(&r, &r, &[]);
        assert!(crate::connors::next_open_note("tamjc_hammer", "").contains("filled at the next open")); // R4 #1185
        let held: Vec<&str> = CARDS.iter().map(|c| c.0).filter(|id| counted(id).contains("withheld")).collect(); // R4 #1189 (6)
        assert_eq!(held, ["tamjc_smalldoji", "tamjc_spinningtop", "tamjc_riverstar", "tamjc_sidebyside", "tamjc_gapplay", "tamjc_breakout", "tamjc_spike"]);
        for c in CARDS { assert_eq!(crate::gate::get(c.0).map(|g| g.verdict == "withheld"), Some(held.contains(&c.0)), "{}", c.0); }
        for d in catalogue() { assert_eq!((super::super::tamjc::ADMISSION.reviewed)(&d), !held.contains(&d.id), "{}", d.id); }
        let t = run("tamjc_hammer", &x, 0, r.len() - 1, &Params::from([("fill".to_string(), 1.)])).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].open), (1, 1., 32, true));
        assert!(run("tamjc_hangingman", &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
        for c in CARDS { assert!(run(c.0, &x, 0, r.len() - 1, &Params::new()).is_some(), "{}", c.0); }
    }
    #[test]
    fn doji_star_confirmed_on_candle_three() {
        let mut r: Vec<Row> = (0..30).map(|i| bar(i, 100., 100.5, 99.5, 100.)).collect();
        r.push(bar(30, 101., 101.1, 100.1, 100.2)); // black
        r.push(bar(31, 100., 100.4, 99.6, 100.));   // doji below its close
        r.push(bar(32, 100.1, 101.6, 100.05, 101.5));
        r.push(bar(33, 101.5, 102., 101.2, 101.8));
        let x = Ctx::new(&r, &r, &[]);
        let go = |id| run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for id in ["tamjc_dojistar", "tamjc_morningdojistar"] { assert_eq!((go(id)[0].dir, go(id)[0].legs[0].i), (1., 33), "{id}"); }
        assert!(go("tamjc_abandonedbaby").is_empty()); // candle 3 overlaps the doji: no island
    }
    #[test]
    fn filters_default_off_and_run() {
        let r: Vec<Row> = (0..200).map(|i| { let c = 100. + 8. * (i as f64 / 7.).sin() + (i % 5) as f64; bar(i, c - 1., c + 1.5, c - 2., c) }).collect();
        let x = Ctx::new(&r, &r, &[]);
        for f in 0..=10 {
            let p = Params::from([("filter".to_string(), f as f64)]);
            for c in CARDS { assert!(run(c.0, &x, 0, r.len() - 1, &p).is_some(), "{} {f}", c.0); }
        }
        let n = |f: f64| run("tamjc_doji", &x, 0, r.len() - 1, &Params::from([("filter".to_string(), f)])).unwrap().len();
        assert_eq!(n(0.), run("tamjc_doji", &x, 0, r.len() - 1, &Params::new()).unwrap().len());
    }
}
