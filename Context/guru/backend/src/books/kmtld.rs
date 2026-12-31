//! Gil Morales and Chris Kacher, "Trade Like an O'Neil Disciple" (Wiley, 2010). Book id `kmtld`. Source (research share, read in place, read-only):
//! "Harshit sir/HARSHIT SIR_old share/study/Trade Like an O'Neil Disciple_ How We Made 18,000% in the Stock Market (Wiley Trading) ( PDFDrive ).pdf" (text layer, catalogue row D013513).
//! Pocket pivot (ch.5, printed p.131-133): "On the pocket pivot you want to see up-volume equal to or greater than the largest down-volume day over the prior 10 days",
//! bought only above the 50-day average. Exit by the Seven-Week Rule (printed p.173-174): a stock that holds its 10-day average for at least seven weeks is sold when it
//! "violates" the 10-day line, otherwise the 50-day line; violation = the first close below the average, then a trade below that day's intraday low.
//! The held catalogue entries kmtld_pocket_pivot / kmitc_seven_week (kmoneil.rs) stay: they describe the judgement-based full method; this card codes the printed volume signature and the printed Seven-Week Rule exit. Lane K3 (14 Dec 2026). Independent reference authors/conv-1123/K3/kmtld_ref.py.
use crate::connors::{at_close, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::Row;

pub const BOOK: &str = "kmtld";
const ID: &str = "kmtldpp_sevenweek";
// not "kmtld_": kmoneil.rs claims that prefix for its held entries
const BASE: &str = "kmtldpp_base_breakout";

/// SPY closes on the stock's dates, read by the pocket-pivot option `tight`.
pub const SPYC: &str = "KMTLD_SPYC";
const MDM: &str = "kmtldpp_mdm";
/// Series of the market card (on SPY, default settings): 1 on a buy signal, -1 on a sell signal, 0 between them.
pub const MDM_STATE: &str = "KMTLD_MDM";

const NOTE_MDM: &str = "[3 counted unstated choices (R4 #1059); UNVERIFIED] Built from the PRINTED parts of Dr. K's Market Direction Model (pp.248-256, 276). It is NOT the authors' full model, which they do not disclose, and their +33.1 % a year is not reproduced (p.244, p.253). Distribution day: volume above the day before and either a fall of 0.1 % or more, or a change under +0.1 % with the close in the lowest 25 % of the range. Five within 20 sessions = sell-signal standby; a later trade under the standby day's low is the sell signal (short, or cash with long_only = 1); a trade over the standby day's high first cancels the standby, and over it after the sale ends the short. Buy: a follow-through day, day 4 or later of a rally attempt, up 1.5 % or more (the level the authors give for early 2010; it has been 1 to 2.1 %) on volume above the day before. A buy is cancelled under the buy day's low (after a gap up: the lower of that and the close before); after 5 sessions with a new high since the buy, under the buy day's close. The first distribution day after a buy starts no standby unless it trades under the buy day's low. Choices: (1) a new low, from which a rally attempt starts, is the lowest low of 20 sessions (the attempt starts that day if it closes mid-range or higher, else at the first up close after it); (2) the attempt is dropped when the close falls 6 % from its highest close (the printed 'correction of 6 % or more'); (3) a follow-through day is bought at the next open (no fill is printed; option fill = 1: at the close, not tradable). Not applied: the third-day follow-through ('very rare'), the authors' judgement on base quality, and their discretionary override. Distribution is counted on the chosen symbol (the authors use the NASDAQ Composite). No costs.";

const NOTE_BASE: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed: the base count starts with the first down week (p.97); a base is at least 6 weeks long, read on the weekly chart (pp.97-98; 5 weeks is allowed for a second-stage base, but the stage is not judged here, so 6 for all); 4 to 5 down weeks on the left side (p.309); a new-high breakout wants volume 50 percent above average or more (pp.154-155); a 7 to 8 percent automatic stop (p.25), 8 percent on p.298. Read as: the base high is the high of a week that no later week has passed, the base runs from the first week after it that closes below the week before, the left side runs from there to the week of the lowest low, and the breakout is the first daily close above that high. Choices: (1) a base may be at most 35 percent deep (option `depth`); (2) average volume = the 50 sessions before (option `avg`); (3) no fill is printed for this rule, so the signal at the close is bought at the next open (option fill = 1: at the close, not tradable); (4) the exit above the stop is the authors' Seven-Week Rule as read by the card kmtldpp_sevenweek (10-day line after 35 sessions above it, else 50-day; a violation is a later trade below the low of the first close under the line). Chart judgement (tight closes, quiet volume, market direction) is not applied. Long only, one position per stock.";

const ASC: &str = "kmtldpp_ascending_base";

const NOTE_ASC: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed (pdf pp.313-314): an ascending base is 9 to 18 weeks long with three sharp pullbacks, each pullback ending just above the low of the previous one; buy the breakout. Stop 7 to 8 percent (p.25), 8 used. Read on weekly bars, the breakout being the first daily close above the highest high of the completed weeks of the formation. Choices: (1) a pullback = a run of weeks closing below the week before, and there are exactly three; (2) no least depth is asked for 'sharp' (option `sharp`); (3) no fill is printed, so the close signal is bought at the next open (option fill = 1: at the close, not tradable); (4) the exit above the stop is the authors' Seven-Week Rule as on the card kmtldpp_sevenweek. No volume test (the passage states none). Long only, one position per stock.";

const PULL: &str = "kmtldpp_50day_pullback";
const TIGHT4: &str = "kmtldpp_handle_tight";
const WEEK6: &str = "kmtldpp_sixth_week";

const NOTE_PULL: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed: in an uptrend the stock that touches its 50-day average can be bought there (pdf p.203), best after volume has dried up (p.338). Used: the day's low reaches the average and the close holds it, bought at the next open. Choices: (1) a touch = low at or under the average, close at or over it, no tolerance; (2) uptrend = every low of the 35 sessions before was above the average, so this is the first pullback in seven weeks; (3) no fill is printed (option fill = 1: at the close, not tradable); (4) the exit. Options: dry = 1 asks volume 35 percent under the 50-day average; lift = 1 also buys a new 20-day high on above-average volume within 15 sessions of a touch. The exit above the stop is the card kmtldpp_base_breakout's (8 percent stop, guide-average violation). Long only, no costs.";
const NOTE_TIGHT4: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed: closes tight for four weeks in a row, more volume in the up weeks than in the down weeks, support at the 10-week average, bought right in the handle (pdf p.295). Used: judged at the week's last close, bought at the next open; each of the four weeks closes above the 50-day average. Choices: (1) tight = highest and lowest of the four weekly closes within 1.5 percent (option `tight`); (2) the handle's prior base = close within 15 percent of the 52-week high (option `near`); (3) no fill is printed (option fill = 1); (4) the exit. The exit above the stop is the card kmtldpp_base_breakout's (8 percent stop, guide-average violation). Long only, no costs.";
const NOTE_WEEK6: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed: after a base of at least five weeks buy, from the sixth week on, on pullbacks near to or under the prior low of the base (pdf p.308); a base starts with its first down week (p.97). Used: the base high is the highest high of the last 52 completed weeks, the prior low the lowest of the base's first five weeks; a resting limit order, filled at the level or at the open when the bar opens under it; one buy for each base high; a low 8 percent under the fill on the entry day is a stop that day (the limit fills on the way down). Choices: (1) near = within 2 percent above the prior low (option `near`); (2) a base is at most 35 percent deep (option `depth`); (3) the base high as the 52-week high; (4) the exit, where a break of the guide average counts only after a close above it. The exit above the stop is the card kmtldpp_base_breakout's (8 percent stop, guide-average violation). Long only, no costs.";

const POD: &str = "kmtldpp_punchbowl_short";

const NOTE_POD: &str = "[4 counted unstated choices (R4 #1059); UNVERIFIED] Printed: after a big run a fall of more than 50 percent, a rapid return to the old highs (pdf pp.228-229), the whole pattern some 28 to 40 weeks, examples from 8 weeks to a year, the right side rising in 4 to 8 weeks (pp.231, 233, 236, 238); short the first high-volume reversal off the right peak (p.235); cover around the 200-day average (p.230); stop 3 to 5 percent, 3 when the stock rallies on above-average volume (p.209). Used: left peak = highest high 40 to 260 sessions back; right side at most 40 sessions up from the low; cover by a resting order at the prior day's 200-day average; stop 5 percent. One short per left peak. Choices: (1) 'huge prior run' = the left peak at least 2 times the lowest low of the year before it (option `run`); (2) back at the old highs = no more than 10 percent under the left peak (option `near`; no upper bound, the book prints none, p.209 \"rapidly back up to its prior highs\", so a right peak above the left also counts); (3) 'high-volume reversal' = a close under the prior close on above-average volume, the right-side high made in the last 3 bars; (4) no fill is printed, so the close signal is sold at the next open (option fill = 1: at the close, not tradable). Option rally = 1 (pp.230, 232): after that short is closed, short again for 60 sessions whenever the high reaches the 50-day average, the close stays under it and volume is 35 percent under average. Borrowing is not modelled. Short only, no costs.";

const SO3: &str = "kmtldpp_shakeout_three";

const NOTE_SO3: &str = "[3 counted unstated choices (R4 #1059); UNVERIFIED] Printed: the stock undercuts a prior low within its base, quickly turns back, and is bought when it comes through that low plus three points (pdf p.94, 18 gives 21; pp.339-340, 47.67 gives 50.67); the turn should be swift; a base is at least five weeks long (p.308); stop 7 to 8 percent; sell on a violation of the 50-day average, of the 10-day average after seven weeks above it. Used: a resting buy stop, filled at the level or at the open when the bar opens above it, from the bar after the undercut for 5 sessions (option `wait`). Choices: (1) three points are scaled to the price as in the Amazon example, 3/47.67 = 6.3 percent (option `rise`; 16.7 is the Lumisys example; points = 1 adds 3 literally); (2) the prior low is the lowest low since the highest high of the last 40 sessions (option `look`), at least 5 sessions old, that high at least 25 sessions before the undercut; (3) the exit above the stop is the card kmtldpp_base_breakout's: 8 percent stop and the guide-average violation; a low 8 percent under the fill on the entry bar counts as stopped (the order within the day is unknown: cautious reading). Long only, no costs.";

const STAIR: &str = "kmtldpp_stair_step";

const NOTE_STAIR: &str = "[3 counted unstated choices (R4 #1067 add. 2); UNVERIFIED] Printed: three little bases on top of each other, each three to four weeks long, none pulling back down into the prior range (pdf pp.315-316); a base starts with its first down week (p.97); stop 7 to 8 percent; sell on a violation of the 50-day average, of the 10-day average after seven weeks above it. Used: a breakout is a daily close above the base high from completed weeks; a base counts when its low is at or above the high of the base before it, and the third such base is bought (later ones too); a longer base restarts the count. Choices: (1) a base may be at most 35 percent deep (option `depth`) and no breakout volume is asked; (2) no fill is printed, so the close signal is bought at the next open (option fill = 1: at the close, not tradable); (3) the exit above the stop is the card kmtldpp_base_breakout's: 8 percent stop and the guide-average violation. Long only, no costs.";

const LSFB: &str = "kmtldpp_failed_base_short";

const NOTE_LSFB: &str = "[4 counted unstated choices (R4 #1059, #1066); UNVERIFIED] Printed: short a late-stage base, usually the third or later formed on the way up (pdf p.221), on the immediate breach of the 50-day average on very heavy volume (p.222); stop 3 to 5 percent, the tighter 3 percent when the stock rallies on above-average volume (p.209); target 20 to 30 percent (p.210), 25 to 30 for this set-up (p.222). Used: stop 5 percent, 3 percent from the day after a rise on above-average volume; cover 25 percent under the entry. A breakout = the base of the card kmtldpp_base_breakout (6 weeks, 4 down weeks, volume 1.5 times the 50-day average); it has failed when the 50-day line breaks before the stock gained 20 percent. Choices: (1) bases are counted when each breakout level is above the last one, and a base deeper than the limit restarts the count; (2) a base may be at most 35 percent deep (option `depth`); (3) 'very heavy' = 1.5 times the 50-day average (option `heavy`); (4) no fill is printed, so the close signal is sold at the next open (option fill = 1: at the close, not tradable). Option add = 1 (p.222): while short, a rise on volume 35 percent under average adds a second short at the next open (listed as its own trade), stopped at that day's high and covered 25 percent lower. Not applied: a stock falling out of a late base without a breakout, and the bear-market timing the authors advise. Borrowing is not modelled. Short only, no costs.";

const ROCKET: &str = "kmtldpp_rocket_short";

const NOTE_ROCKET: &str = "[3 counted unstated choices (R4 #1059); UNVERIFIED] Printed (pdf pp.241-244): a stock that rises 4.5 times or more from its launch point, usually in four weeks or less, where the launch is a breakout from a consolidation on more than twice average volume and a later consolidation of more than two weeks resets it; short when it trades below the low of the first down day off the peak; stop at the peak; cover 50 percent below the peak; an entry day whose high is above the peak counts as stopped at the peak (cautious reading). Choices: (1) a consolidation = the highest high of the last 50 sessions (option `look`) is at least 11 sessions old, and that high is the launch point; (2) the breakout is a close above it (volume against the 50 sessions before, the average the book prints for gap-ups, p.187); (3) a down day = a close under the previous close. Four weeks = 20 sessions. Borrowing the shares is not modelled; the authors could borrow only half of these stocks. Short only, one position per stock, no costs.";

const NOTE: &str = "[Counted unstated choices, 4 (R4 #339/#373/#400)] (1) The pocket pivot is judged at the close (the intraday volume is not known when it happens) and bought at the next open; an up day = close above the previous close, a down-volume day = close below the previous close, 'prior 10 days' = the 10 sessions before the signal day (the choppy-volume 11-15 day variant is not used). \
(2) The Seven-Week Rule is read as: the guide is the 50-day average until the close has stayed above the 10-day average for 35 sessions in a row since the entry, from then on the 10-day average (the book says 'tendency' without a count; 35 = seven weeks; the 10-week average the text names is not the one its own examples test). \
(3) Violation, as printed: the first close below the guide average sets the trigger at that day's intraday low; a later trade through that low sells at the low (at the open when gapped below); a close back above the guide average cancels the trigger. \
(4) The base-quality conditions (tight weekly closes, quiet volume before the pivot, constructive base, market direction, p.131-132) are chart judgements and are not applied; only the volume signature and the 50-day filter are coded. Long only, one position per stock, stocks only (needs volume).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pocket pivot buy above the 50-day average, Seven-Week Rule sell guide (10-day or 50-day violation)", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[SPYC], book: BOOK,
        rules: &[
            "E|\"On the pocket pivot you want to see up-volume equal to or greater than the largest down-volume day over the prior 10 days. We call this the proper 'volume signature.'\" and \"pocket pivots should only be bought when they occur above the 50-day moving average\" (printed p.131-132)",
            "X|\"any stock that shows a tendency to hold above its [10-day] moving average for intervals of at least seven weeks should always be sold when it violates the 10-day moving average. Conversely, stocks that do not show this tendency should be sold when they violate their 50-day moving average\" (Seven-Week Rule, printed p.173)",
            "X|\"after the first day the price closed below the 10-day moving average, the stock must move below the intraday low of that first day to meet the definition of a moving average 'violation'\" (printed p.174)"],
        notes: NOTE, claim: None },
    StrategyDef { id: BASE, name: "Weekly base breakout: 6 weeks or more, 4 down weeks on the left, volume 50 % above average, 8 % stop", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[MDM_STATE], book: BOOK,
        rules: &[
            "F|\"it is only on the first week down that we begin counting weeks in a base\" (p.97)",
            "F|\"make sure I was buying a stock that has built a proper base of at least six weeks in length\" (p.98)",
            "F|\"You need to see four to five down weeks on the left side\" (p.309)",
            "E|\"when you would normally want to see volume come in at 50 percent above average or more\" (p.154)",
            "X|\"a 7 to 8 percent automatic stop-loss policy on all stock purchases\" (p.25)"],
        notes: NOTE_BASE, claim: None },
    StrategyDef { id: MDM, name: "Market direction from the printed parts: follow-through day buys, 5 distribution days in 20 sessions sell", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"the NASDAQ Composite or S&P 500 indexes must be up at least 1.5 percent on increased volume from the prior day, often on the fourth through seventh days of a rally attempt off the bottom\" (p.253)",
            "E|\"Once a number of distribution days are reached within a brief period, usually five in a rolling 20-day period, the model goes to 'sell signal standby.' Once the low of the sell signal standby day is exceeded to the downside, the model issues a sell signal\" (p.254)",
            "X|\"Sell signals are neutralized during the trading day once the high of the sell signal standby day is exceeded on the upside\" (p.254)"],
        notes: NOTE_MDM, claim: None },
    StrategyDef { id: ROCKET, name: "Rocket-stock short: 4.5 times in four weeks, short under the first down day off the peak, cover at half", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"'hot' stocks that move at least 4.5 times from their high-volume launch point\" \"in four weeks or less\"; the breakout volume \"is greater than twice the normal average daily volume\" (pdf p.241)",
            "E|\"the first day down off the peak is your reference day, using the low of that day's trading range as your trigger for the short sale\" (p.243)",
            "X|\"sell stops, which we place at the absolute high of the pattern\"; \"cover your position once the stock has fallen 50 percent from its peak\" (p.242)"],
        notes: NOTE_ROCKET, claim: None },
    StrategyDef { id: ASC, name: "Ascending base: three rising pullbacks in 9-18 weeks, buy the breakout, 8 % stop", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"three sharp pull-backs in an overall ascending formation of 9 to 18 weeks long with each pullback ending just above the low of the previous pullback\" (pdf p.313); buy the breakout (p.314)",
            "X|\"Use an automatic 7-8% stop-loss on every purchase\" (p.25); the Seven-Week Rule"],
        notes: NOTE_ASC, claim: None },
    StrategyDef { id: LSFB, name: "Late-stage failed-base short: third base or later breaks the 50-day average on heavy volume", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"usually the third or later base formed on the way up\" (pdf p.221); \"shorting the immediate breach of the 50-day moving average would have been the proper entry point\", on very heavy volume (p.222)",
            "X|\"Set stop-losses at an average of 3-5 percent, using the tighter 3 percent stop if the stock begins to rally against you on strong, above-average volume\" (p.209)",
            "X|\"set a downside profit target objective of 20-30 percent\" (p.212)"],
        notes: NOTE_LSFB, claim: None },
    StrategyDef { id: STAIR, name: "Stair-step bases: buy the breakout of the third small base that stays above the one before", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"three little 'stair-step' style bases, each three to four weeks in length\" (pdf p.315)",
            "E|the little bases \"do not pull back down into the prior range\" (p.316)",
            "X|7-8 percent stop, or a violation of the guide average"],
        notes: NOTE_STAIR, claim: None },
    StrategyDef { id: SO3, name: "Shakeout plus three: buy the recovery three points above an undercut low in the base", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"adding three points to the support low at 18 gives you a buy point at 21\" (pdf p.94)",
            "E|\"a quick and sharp shakeout that immediately turns and begins rallying\" (p.339)",
            "X|7-8 percent stop, or a violation of the guide average"],
        notes: NOTE_SO3, claim: None },
    StrategyDef { id: POD, name: "Punchbowl of death: short the heavy-volume reversal after a fast return to the old high", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|a price run-up \"followed by an equally rapid price decline of more than 50 percent\", then \"a rapid run-up to old highs\" (pdf pp.228-229)",
            "E|\"shortable on the first high-volume reversal off the peak\" (p.235)",
            "X|\"covering around the 200-day moving average\" (p.230)",
            "X|3-5 percent stop, the tighter 3 percent on a rally on above-average volume (p.209)"],
        notes: NOTE_POD, claim: None },
    StrategyDef { id: PULL, name: "Pullback to the 50-day average: buy the first touch that holds in an uptrend", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[MDM_STATE], book: BOOK,
        rules: &[
            "E|\"could be bought here for those who prefer to buy on weakness around the 50-day moving average\" (pdf p.203)",
            "X|7-8 percent stop, or a violation of the guide average"],
        notes: NOTE_PULL, claim: None },
    StrategyDef { id: TIGHT4, name: "Four tight weeks on the 10-week average: buy inside the handle", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"closing tight for four weeks in a row\", up weeks on more volume, support off the 10-week average (pdf p.295)",
            "X|7-8 percent stop, or a violation of the guide average"],
        notes: NOTE_TIGHT4, claim: None },
    StrategyDef { id: WEEK6, name: "Sixth week of a base or later: buy the pullback to its prior low", group: "Morales & Kacher · Trade like an O'Neil disciple", session: 0,
        dir: "Long", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"bought on pullbacks that are near to or undercut the prior low of the base in the sixth week or later\" (pdf p.308)",
            "X|7-8 percent stop, or a violation of the guide average"],
        notes: NOTE_WEEK6, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == BASE { return Some(("kmtld_base", "O'Neil disciple base breakout", "weekly base, volume breakout")); }
    if id == PULL { return Some(("kmtld_pull", "O'Neil disciple 50-day pullback", "first touch of the 50-day")); }
    if id == TIGHT4 { return Some(("kmtld_tight4", "O'Neil disciple tight handle", "four tight weeks")); }
    if id == WEEK6 { return Some(("kmtld_week6", "O'Neil disciple sixth-week buy", "pullback to the base low")); }
    if id == POD { return Some(("kmtld_pod", "O'Neil disciple punchbowl of death", "punchbowl reversal short")); }
    if id == SO3 { return Some(("kmtld_so3", "O'Neil disciple shakeout plus three", "undercut and rally")); }
    if id == STAIR { return Some(("kmtld_stair", "O'Neil disciple stair-step bases", "three small bases, breakout")); }
    if id == LSFB { return Some(("kmtld_lsfb", "O'Neil disciple failed-base short", "late-stage base, 50-day break")); }
    if id == ASC { return Some(("kmtld_ascending", "O'Neil disciple ascending base", "three rising pullbacks, breakout")); }
    if id == ROCKET { return Some(("kmtld_rocket", "O'Neil disciple rocket-stock short", "4.5-fold run, first down day")); }
    if id == MDM { return Some(("kmtld_mdm", "O'Neil disciple market direction", "follow-through buys, distribution-day sells")); }
    (id == ID).then_some(("kmtld", "Trade Like an O'Neil Disciple", "pocket pivot, Seven-Week Rule")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let opt = |key, label| ParamDef { key, label, def: 0., min: 0., max: 1., step: 1. };
    let stop = || ParamDef { key: "stop", label: "Stop under the entry, percent (printed 7-8)", def: 8., min: 7., max: 8., step: 1. };
    if id == PULL { return Some(vec![
        ParamDef { key: "dry", label: "1 = only on dried-up volume", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "lift", label: "1 = also buy the new high off the average", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "ftd", label: "1 = only while the market card on SPY stands on a buy signal (row 1562; US stocks)", def: 0., min: 0., max: 1., step: 1. },
        stop(), crate::connors::fill_param(),
    ]); }
    if id == TIGHT4 { return Some(vec![
        ParamDef { key: "tight", label: "Four weekly closes within, percent (not stated)", def: 1.5, min: 0.5, max: 5., step: 0.5 },
        ParamDef { key: "near", label: "Close within this percent of the 52-week high (not stated)", def: 15., min: 5., max: 35., step: 5. },
        stop(), crate::connors::fill_param(),
    ]); }
    if id == WEEK6 { return Some(vec![
        ParamDef { key: "near", label: "Buy level above the prior low, percent (not stated)", def: 2., min: 0., max: 8., step: 0.5 },
        ParamDef { key: "depth", label: "Deepest base, percent (not stated)", def: 35., min: 15., max: 60., step: 5. },
        stop(),
    ]); }
    if id == POD { return Some(vec![
        ParamDef { key: "run", label: "Prior run, left peak over the year's low (not stated)", def: 2., min: 1., max: 5., step: 0.25 },
        ParamDef { key: "near", label: "Right peak within this percent of the left (not stated)", def: 10., min: 0., max: 25., step: 1. },
        ParamDef { key: "stop", label: "Stop above the entry, percent (printed 3-5)", def: 5., min: 3., max: 8., step: 1. },
        ParamDef { key: "rally", label: "1 = short later weak rallies into the 50-day average", def: 0., min: 0., max: 1., step: 1. },
        crate::connors::fill_param(),
    ]); }
    if id == SO3 { return Some(vec![
        ParamDef { key: "rise", label: "Rise above the undercut low, percent (3 points scaled, not stated)", def: 6.3, min: 2., max: 20., step: 0.1 },
        ParamDef { key: "points", label: "1 = add 3 points literally", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "look", label: "Sessions searched for the base high (not stated)", def: 40., min: 30., max: 250., step: 5. },
        ParamDef { key: "wait", label: "Sessions the buy stop stays after the undercut", def: 5., min: 1., max: 15., step: 1. },
        ParamDef { key: "stop", label: "Stop under the entry, percent (printed 7-8)", def: 8., min: 7., max: 8., step: 1. },
    ]); }
    if id == STAIR { return Some(vec![
        ParamDef { key: "depth", label: "Deepest little base, percent (not stated)", def: 35., min: 10., max: 60., step: 5. },
        ParamDef { key: "stop", label: "Stop under the entry, percent (printed 7-8)", def: 8., min: 7., max: 8., step: 1. },
        crate::connors::fill_param(),
    ]); }
    if id == LSFB { return Some(vec![
        ParamDef { key: "stage", label: "Least base number (printed: third or later)", def: 3., min: 2., max: 5., step: 1. },
        ParamDef { key: "heavy", label: "'Very heavy' volume, multiple of the 50-day average (not stated)", def: 1.5, min: 1., max: 3., step: 0.25 },
        ParamDef { key: "depth", label: "Deepest base that keeps the count, percent (not stated)", def: 35., min: 15., max: 60., step: 5. },
        ParamDef { key: "stop", label: "Stop above the entry, percent (printed 3-5)", def: 5., min: 3., max: 8., step: 1. },
        ParamDef { key: "cover", label: "Profit target, percent (printed 20-30)", def: 25., min: 15., max: 35., step: 5. },
        ParamDef { key: "add", label: "1 = add a short on a dry rally day (p.222)", def: 0., min: 0., max: 1., step: 1. },
        crate::connors::fill_param(),
    ]); }
    if id == ASC { return Some(vec![
        ParamDef { key: "sharp", label: "Least depth of each pullback, percent (not stated)", def: 0., min: 0., max: 20., step: 1. },
        ParamDef { key: "stop", label: "Automatic stop, percent below the entry (printed 7-8)", def: 8., min: 4., max: 12., step: 1. },
        ParamDef { key: "weeks", label: "Sessions the 10-day line must hold to be the guide (printed seven weeks = 35)", def: 35., min: 10., max: 60., step: 5. },
        crate::connors::fill_param(),
    ]); }
    if id == ROCKET { return Some(vec![
        ParamDef { key: "gain", label: "Peak as a multiple of the launch point (printed 4.5)", def: 4.5, min: 3., max: 8., step: 0.5 },
        ParamDef { key: "within", label: "Sessions from the breakout to reach it (printed four weeks = 20)", def: 20., min: 10., max: 40., step: 5. },
        ParamDef { key: "vol_mult", label: "Breakout volume, multiple of the 50-day average (printed 2)", def: 2., min: 1., max: 5., step: 0.5 },
        ParamDef { key: "cover", label: "Cover this far under the peak, percent (printed 50)", def: 50., min: 30., max: 70., step: 5. },
        ParamDef { key: "look", label: "Sessions whose highest high is the launch point (not stated)", def: 50., min: 20., max: 120., step: 10. },
    ]); }
    if id == BASE { return Some(vec![
        ParamDef { key: "depth", label: "Deepest base allowed, percent (not stated)", def: 35., min: 15., max: 60., step: 5. },
        ParamDef { key: "avg", label: "Sessions of the average volume (not stated)", def: 50., min: 20., max: 100., step: 10. },
        ParamDef { key: "vol", label: "Breakout volume, multiple of the average (printed 1.5)", def: 1.5, min: 1., max: 3., step: 0.1 },
        ParamDef { key: "min_weeks", label: "Weeks in the base (printed 6; 5 for a second-stage base)", def: 6., min: 4., max: 30., step: 1. },
        ParamDef { key: "down", label: "Down weeks needed on the left side (printed 4-5)", def: 4., min: 0., max: 5., step: 1. },
        ParamDef { key: "stop", label: "Stop below the entry, percent (printed 7-8)", def: 8., min: 7., max: 8., step: 0.5 },
        ParamDef { key: "weeks", label: "Sessions the 10-day line must hold to be the guide (seven weeks = 35)", def: 35., min: 10., max: 60., step: 5. },
        opt("hold8", "1 = a rise of 20 % over the base high within 3 weeks: hold 8 weeks unless back through the buy point (p.79)"),
        ParamDef { key: "min_vol", label: "Least average daily volume, shares; 0 = no floor (printed 350,000-500,000; 300,000 in 1996, p.98)", def: 0., min: 0., max: 500000., step: 50000. },
        opt("pocket", "1 = a pocket-pivot volume (at least the largest down day of the prior 10) also qualifies (pp.154-155)"),
        opt("fail_exit", "1 = sell when price falls back through the base high (p.201)"),
        opt("hold6", "1 = only the stop for the first six weeks (p.298)"),
        opt("third", "1 = only the third breakout after two that failed (p.304-306); failed = a close back under its base high before a 20 % rise"),
        opt("wedge", "1 = no breakout after three rising weeks on less than average volume (p.309; 10-week average, not stated)"),
        opt("ftd", "1 = only while the market card on SPY stands on a buy signal (pp.70-78; US stocks)"),
        opt("target", "1 = sell at the previous base-to-base rise repeated, unless reached within 5 weeks (p.310-311)"),
        crate::connors::fill_param()]); }
    if id == MDM { return Some(vec![
        ParamDef { key: "thr", label: "Follow-through day: least rise, percent (printed 1.5 for 2010; 1 to 2.1 before)", def: 1.5, min: 1., max: 2.1, step: 0.1 },
        ParamDef { key: "churn", label: "Churning day: close within this share of the range from the low (printed 0.25)", def: 0.25, min: 0.1, max: 0.5, step: 0.05 },
        ParamDef { key: "reset", label: "Fall that drops the rally attempt, percent (printed 6)", def: 6., min: 3., max: 10., step: 0.5 },
        ParamDef { key: "highs", label: "Sessions with a new high after which the buy day's close cancels the buy (printed 5)", def: 5., min: 3., max: 10., step: 1. },
        ParamDef { key: "first_dd", label: "1 = the first distribution day after a buy starts no standby unless under the buy day's low (printed)", def: 1., min: 0., max: 1., step: 1. },
        opt("expiry", "1 = leave out the quarterly expiry Friday (p.249: viewed with skepticism)"),
        opt("add", "1 = while short, add one unit under the low of the sell-signal day (p.276; unit size not stated)"),
        opt("long_only", "1 = cash instead of short on a sell signal"),
        crate::connors::fill_param()]); }
    if id != ID { return None; }
    Some(vec![
        ParamDef { key: "vol_days", label: "Prior days for the largest down-volume day (printed 10)", def: 10., min: 5., max: 15., step: 1. },
        ParamDef { key: "weeks", label: "Sessions the 10-day line must hold to be the guide (printed seven weeks = 35)", def: 35., min: 10., max: 60., step: 5. },
        ParamDef { key: "stop", label: "Stop under the cost, percent (0 = off; printed 7-8, 10 for volatile stocks; rows 1491, 1524)", def: 0., min: 0., max: 10., step: 1. },
        ParamDef { key: "half", label: "1 = sell half on the 10-day violation, the rest on the 50-day (row 1521)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "heavy", label: "1 = sell at once on a heavy-volume break of the 50-day (row 1522)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "restart", label: "1 = restart the seven weeks after a touch of the 50-day (row 1523)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "ma20", label: "1 = use the 20-day line (row 1500)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "longest", label: "1 = sell when a pullback lasts longer than any before (row 1561)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "twoupdown", label: "1 = sell after a new high, two weeks down, two straight up (row 1564)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "pull_add", label: "1 = add on a pullback to the 50-day (row 1497)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "up12", label: "1 = add after 12 up days of 15, on clearing the pause (row 1498)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "star", label: "1 = add on a morning star above the 20-day (row 1499)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "pivot_add", label: "1 = add on a second, higher pocket pivot (row 1508)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "upper", label: "1 = only on a close in the top half of the day's range (row 6531)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "gap15", label: "1 = sell at the open on a gap down of more than 15 percent (row 6537)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "far200", label: "1 = no buy 80 percent or more above the 200-day average (the authors say it might be riskier; row 6538)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "tight", label: "1 = only after three tight weeks and beating SPY over 63 days (row 1503)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "two_loss", label: "1 = no more buys after two losses in a row (row 1504)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "deep", label: "Only bases at least this deep, percent (0 = off; printed 30; row 1509)", def: 0., min: 0., max: 60., step: 5. },
        ParamDef { key: "bounce10", label: "1 = only a bounce off the 10-day line (row 1510)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "ipo", label: "1 = also new listings in their first 50 rows (row 1511)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "ext", label: "1 = not extended: low at or just above the 10-day (rows 1512, 1526)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "wedge", label: "1 = not after a wedge up on falling volume (row 1513)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "vee", label: "1 = not out of a V that never touched the 50-day (row 1514)", def: 0., min: 0., max: 1., step: 1. },
        ParamDef { key: "cup", label: "1 = no downtrend and not in the lower third of the year's range (row 1515)", def: 0., min: 0., max: 1., step: 1. },
    ])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    for i in n.saturating_sub(1)..v.len() { out[i] = v[i + 1 - n..=i].iter().sum::<f64>() / n as f64; }
    out
}

/// The market card: its trades and, per bar, its state at that close (1 buy, -1 sell, 0 neither).
fn market(o: &[f64], h: &[f64], l: &[f64], c: &[f64], v: &[f64], date: &[&str], from: usize, to: usize, p: &Params) -> (Vec<Trade>, Vec<f64>) {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (thr, churn, reset, highs) = (g("thr", 1.5) / 100., g("churn", 0.25), g("reset", 6.) / 100., g("highs", 5.) as usize);
    let (first_dd, add, long_only, expiry, close_fill) = (g("first_dd", 1.) >= 0.5, g("add", 0.) >= 0.5, g("long_only", 0.) >= 0.5, g("expiry", 0.) >= 0.5, at_close(p));
    let (mut out, mut state): (Vec<Trade>, Vec<f64>) = (Vec::new(), vec![0.; c.len()]);
    let mut sold = false;
    let mut pos: Option<(f64, Vec<Leg>)> = None; // direction and legs
    let mut dds: Vec<usize> = Vec::new();
    let mut standby: Option<(f64, f64)> = None; // low, high of the standby day
    let mut short: (usize, f64, f64) = (0, 0., 0.); // sale bar, standby high, low of the sale day
    let (mut count, mut armed, mut top) = (0usize, false, 0.0f64); // days of the rally attempt (0 = none), a new low waits for an up close, highest close
    // the buy in force: bar, low of the day, cancel level, close of the day, highest high since, sessions with a new high
    let mut buy: Option<(usize, f64, f64, f64, f64, usize)> = None;
    let mut pend = false;
    let close = |out: &mut Vec<Trade>, pos: &mut Option<(f64, Vec<Leg>)>, t: usize, px: f64, why: &str, open: bool| {
        if let Some((dir, legs)) = pos.take() { out.push(Trade { dir, legs, exit_i: t, exit_px: px, reason: why.into(), entry_kind: if close_fill { "close" } else { "open" }, signal_i: t, open, exits: vec![] }); }
    };
    for t in 1..=to {
        if pend {
            close(&mut out, &mut pos, t, o[t], "follow-through day", false);
            pos = Some((1., vec![Leg { i: t, px: o[t], w: 1. }]));
            pend = false;
        }
        if let Some((lo, hi)) = standby {
            if l[t] < lo {
                let px = o[t].min(lo);
                close(&mut out, &mut pos, t, px, "sell signal", false);
                buy = None;
                if !long_only && t >= from { pos = Some((-1., vec![Leg { i: t, px, w: 1. }])); }
                (standby, short, sold) = (None, (t, hi, l[t]), true);
            } else if h[t] > hi { standby = None; }
        }
        if sold && t > short.0 && h[t] > short.1 { sold = false; }
        if let (Some(b), Some((d, _))) = (buy, pos.as_ref()) {
            // a buy filled at its own close is watched from the next bar
            if *d > 0. && t > b.0 && l[t] < b.2 { close(&mut out, &mut pos, t, o[t].min(b.2), "buy signal cancelled", false); buy = None; }
        }
        if let Some((d, legs)) = pos.as_mut() {
            if *d < 0. && t > short.0 {
                if h[t] > short.1 { let px = o[t].max(short.1); close(&mut out, &mut pos, t, px, "standby high passed", false); }
                else if add && legs.len() == 1 && l[t] < short.2 { legs.push(Leg { i: t, px: o[t].min(short.2), w: 1. }); }
            }
        }
        let dd = v[t] > v[t - 1] && (c[t] <= c[t - 1] * 0.999 || (c[t] < c[t - 1] * 1.001 && c[t] - l[t] <= churn * (h[t] - l[t])))
            && !(expiry && third_friday(date[t]));
        if dd { dds.push(t); }
        dds.retain(|&k| t - k < 20);
        if let Some(b) = buy.as_mut() {
            if t > b.0 && h[t] > b.4 { (b.4, b.5) = (h[t], b.5 + 1); if b.5 >= highs { b.2 = b.2.max(b.3); } }
        }
        let new_low = t >= 19 && l[t] <= l[t - 19..t].iter().fold(f64::MAX, |m, &x| m.min(x));
        if count > 0 {
            count += 1;
            top = top.max(c[t]);
            if c[t] <= top * (1. - reset) { (count, armed) = (0, new_low); }
        } else if (new_low && c[t] - l[t] >= 0.5 * (h[t] - l[t])) || (armed && c[t] > c[t - 1]) {
            (count, armed, top) = (1, false, c[t]);
        } else if new_low { armed = true; }
        let long = buy.is_some();
        if !long && count >= 4 && c[t] >= c[t - 1] * (1. + thr) && v[t] > v[t - 1] {
            let gap = o[t] > c[t - 1];
            buy = Some((t, l[t], if gap { l[t].min(c[t - 1]) } else { l[t] }, c[t], h[t], 0));
            (standby, sold) = (None, false);
            if t >= from {
                if close_fill { close(&mut out, &mut pos, t, c[t], "follow-through day", false); pos = Some((1., vec![Leg { i: t, px: c[t], w: 1. }])); }
                else if t < to { pend = true; }
            }
        } else if dd && dds.len() >= 5 && standby.is_none() && !pos.as_ref().is_some_and(|x| x.0 < 0.) {
            // the first distribution day after a buy does not count unless it undercuts the buy day
            let first = first_dd && buy.is_some_and(|b| dds.iter().filter(|&&k| k > b.0).count() == 1 && l[t] >= b.1);
            if !first { standby = Some((l[t], h[t])); }
        }
        state[t] = if buy.is_some() { 1. } else if sold { -1. } else { 0. };
    }
    close(&mut out, &mut pos, to, c[to], "open", true);
    (out, state)
}

fn third_friday(d: &str) -> bool {
    let (m, day): (u32, u32) = (d.get(5..7).and_then(|x| x.parse().ok()).unwrap_or(0), d.get(8..10).and_then(|x| x.parse().ok()).unwrap_or(0));
    // ponytail: the date alone; 15th-21st of a quarter month on a Friday (days since 1970 mod 7 = 1)
    m % 3 == 0 && (15..=21).contains(&day) && (super::btp::days(d) + 3).rem_euclid(7) == 4
}

/// MDM_STATE series of a market index, default settings.
pub fn state_series(r: &[Row]) -> Vec<f64> {
    if r.len() < 2 { return vec![0.; r.len()]; }
    let col = |f: fn(&Row) -> f64| r.iter().map(f).collect::<Vec<_>>();
    let date: Vec<&str> = r.iter().map(|x| x.date.as_str()).collect();
    let (_, s) = market(&col(|x| x.open), &col(|x| x.high), &col(|x| x.low), &col(|x| x.close), &col(|x| x.volume.unwrap_or(f64::NAN)), &date, 0, r.len() - 1, &Params::new());
    s
}

/// The highest base high that a close at `close` (previous close `prev`) breaks, with completed weeks `w`: (high, down weeks on the left, depth).
pub(crate) fn base(w: &[Row], prev: f64, close: f64, min_weeks: usize) -> Option<(f64, usize, f64, usize)> {
    let n = w.len();
    let (mut after, mut found) = (f64::MIN, None);
    for p in (0..n).rev() {
        let h = w[p].high;
        if h > after && h >= prev && h < close {
            if let Some(s) = (p + 1..n).find(|&k| w[k].close < w[k - 1].close).filter(|&s| n - s >= min_weeks) {
                let q = (s..n).min_by(|&a, &b| w[a].low.total_cmp(&w[b].low)).unwrap_or(s);
                found = Some((h, (s..=q).filter(|&k| w[k].close < w[k - 1].close).count(), 1. - w[q].low / h, s));
            }
        }
        after = after.max(h);
        if after >= close { break; }
    }
    found
}

/// Highest high of an ascending base of 9-18 completed weeks ending `w` that a close `close` (previous `prev`) breaks:
/// exactly three runs of lower weekly closes, each at least `sharp` deep, each low above the one before.
fn ascending(w: &[Row], prev: f64, close: f64, sharp: f64) -> Option<f64> {
    let n = w.len();
    for len in 9..=18 {
        if len >= n { break; }
        let start = n - len;
        let top = w[start..].iter().fold(f64::MIN, |m, b| m.max(b.high));
        if !(prev <= top && close > top) { continue; }
        let (mut lows, mut run, mut peak, mut ok) = (Vec::new(), None::<(f64, f64)>, w[start].high, true);
        for k in start..n {
            peak = peak.max(w[k].high);
            if w[k].close < w[k - 1].close {
                let (low, from) = run.unwrap_or((f64::MAX, peak));
                run = Some((low.min(w[k].low), from));
            } else if let Some((low, from)) = run.take() { ok &= 1. - low / from >= sharp; lows.push(low); }
        }
        if let Some((low, from)) = run { ok &= 1. - low / from >= sharp; lows.push(low); }
        if ok && lows.len() == 3 && lows.windows(2).all(|p| p[1] > p[0]) { return Some(top); }
    }
    None
}

struct Held { e: usize, px: f64, pivot: f64, trig: f64, run: usize, target: f64, eight: bool }

fn base_breakout(x: &Ctx, from: usize, to: usize, p: &Params, asc: bool) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let on = |k: &str| g(k, 0.) >= 0.5;
    let (depth, avg, mult) = (g("depth", 35.) / 100., g("avg", 50.).max(10.) as usize, g("vol", if on("stair") { 0. } else { 1.5 }));
    let (min_weeks, down, stop_pct, hold) = (g("min_weeks", if on("stair") { 3. } else { 6. }) as usize, g("down", if on("stair") { 0. } else { 4. }) as usize, g("stop", 8.) / 100., g("weeks", 35.).max(1.) as usize);
    let (min_vol, close_fill) = (g("min_vol", 0.), at_close(p));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (a10, a50) = (sma(c, 10), sma(c, 50));
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (w, last) = super::btp::weekly(x.r);
    let wv: Vec<f64> = (0..w.len()).map(|k| vol[if k == 0 { 0 } else { last[k - 1] + 1 }..=last[k]].iter().sum()).collect();
    let mut out = Vec::new();
    let mut pos: Option<Held> = None;
    let mut steps = 0; // little stair-step bases in a row
    let mut used = None; // base high already bought (week6)
    let (look, wait, rise) = (g("look", 40.) as usize, g("wait", 5.) as usize, g("rise", 6.3) / 100.);
    let mut pend: Option<(f64, f64)> = None; // base high, target
    let (mut open_bo, mut fails, mut prior) = (None::<f64>, 0, None::<f64>); // the last breakout not yet failed or succeeded; failures in a row; the last base high
    let sell = |out: &mut Vec<Trade>, q: &Held, t: usize, px: f64, why: &str, open: bool| {
        out.push(Trade { dir: 1., legs: vec![Leg { i: q.e, px: q.px, w: 1.0 }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: if on("week6") { "limit" } else if on("shake") { "stop" } else if close_fill { "close" } else { "open" }, signal_i: t, open, exits: vec![] });
    };
    for t in 1..=to {
        if let (None, Some((pivot, target))) = (&pos, pend.take()) { pos = Some(Held { e: t, px: o[t], pivot, trig: f64::NAN, run: 0, target, eight: false }); }
        if let Some(q) = pos.as_mut() {
            let held = t - q.e;
            if on("hold8") && held < 15 && h[t] >= 1.2 * q.pivot { q.eight = true; }
            let eight = q.eight && held < 40;
            let quiet = eight || (on("hold6") && held < 30);
            // a close fill holds from the next bar
            if !(close_fill && held == 0) {
                let mut stop = q.px * (1. - stop_pct);
                if on("fail_exit") || eight { stop = stop.max(q.pivot); }
                let level = if !quiet && q.trig.is_finite() { stop.max(q.trig) } else { stop };
                if l[t] <= level {
                    sell(&mut out, q, t, o[t].min(level), if level == stop { "stop" } else { "violation of the guide average" }, false);
                    pos = None;
                } else if h[t] >= q.target {
                    if held < 25 { q.target = f64::NAN; } else { sell(&mut out, q, t, o[t].max(q.target), "previous run repeated", false); pos = None; }
                }
            }
        }
        if let Some(q) = pos.as_mut() {
            let guide = if q.run >= hold { a10[t] } else { a50[t] };
            q.run = if a10[t].is_finite() && c[t] > a10[t] { q.run + 1 } else { 0 };
            let below = (on("shake") || on("week6")) && !(q.e..t).any(|k| c[k] > a50[k] * (1. + 1e-12)); // never above it yet (a tie is not above): nothing to violate
            if below || (q.eight && t - q.e < 40) || (on("hold6") && t - q.e < 30) || !(c[t] < guide) { q.trig = f64::NAN; } else if q.trig.is_nan() { q.trig = l[t]; }
        }
        if let Some(b) = open_bo {
            if h[t] >= 1.2 * b { (open_bo, fails) = (None, 0); } else if c[t] < b { (open_bo, fails) = (None, fails + 1); }
        }
        // the intraday order is unknown, so no resting order fills on the bar the last position left on
        let left_today = out.last().is_some_and(|x| x.exit_i == t);
        if on("shake") {
            if pos.is_none() && !left_today && t >= from && t > look {
                let m = (t - look..t).rev().max_by(|&a, &b| h[a].total_cmp(&h[b])).unwrap_or(t - 1);
                for u in (t.saturating_sub(wait).max(m + 1)..t).filter(|&u| u >= m + 25) {
                    let j = (m + 1..u).min_by(|&a, &b| l[a].total_cmp(&l[b])).unwrap_or(u);
                    if j + 5 > u || l[u] >= l[j] { continue; }
                    let level = if on("points") { l[j] + 3. } else { l[j] * (1. + rise) };
                    if h[t] >= level && (u + 1..t).all(|k| h[k] < level) {
                        let px = o[t].max(level);
                        pos = Some(Held { e: t, px, pivot: l[j], trig: f64::NAN, run: 0, target: f64::NAN, eight: false });
                        if l[t] <= px * (1. - stop_pct) { if let Some(q) = pos.take() { sell(&mut out, &q, t, px * (1. - stop_pct), "stop", false); } }
                        break;
                    }
                }
            }
            continue;
        }
        if on("pull") || on("tight4") {
            if pos.is_some() || t < from || t < 250 || t >= to { continue; }
            let n = last.partition_point(|&k| k < t);
            let mean = vol[t - 50..t].iter().sum::<f64>() / 50.;
            let signal = if on("pull") {
                let first = l[t] <= a50[t] && c[t] >= a50[t] && (t - 35..t).all(|k| l[k] > a50[k]);
                let lift = on("lift") && (t - 15..t).any(|k| l[k] <= a50[k]) && vol[t] > mean && c[t] > h[t - 20..t].iter().copied().fold(f64::MIN, f64::max);
                (first && (!on("dry") || vol[t] <= 0.65 * mean)) || lift
            } else {
                last.get(n) == Some(&t) && n >= 52 && {
                    let four = n - 3..=n;
                    let (lo, hi) = four.clone().fold((f64::MAX, f64::MIN), |a, k| (a.0.min(w[k].close), a.1.max(w[k].close)));
                    let mean_of = |up: bool| { let v: Vec<f64> = four.clone().filter(|&k| if up { w[k].close > w[k - 1].close } else { w[k].close < w[k - 1].close }).map(|k| vol[last[k - 1] + 1..=last[k]].iter().sum()).collect(); (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64) };
                    hi <= lo * (1. + g("tight", 1.5) / 100.) && four.clone().all(|k| c[last[k]] > a50[last[k]])
                        && c[t] >= (1. - g("near", 15.) / 100.) * w[n - 51..=n].iter().map(|x| x.high).fold(f64::MIN, f64::max)
                        && mean_of(true).zip(mean_of(false)).is_some_and(|(u, d)| u > d)
                }
            };
            if signal && (!on("ftd") || x.series(MDM_STATE).and_then(|v| v.get(t)).is_some_and(|&v| v > 0.5)) {
                if close_fill { pos = Some(Held { e: t, px: c[t], pivot: c[t], trig: f64::NAN, run: 0, target: f64::NAN, eight: false }); } else { pend = Some((c[t], f64::NAN)); }
            }
            continue;
        }
        if on("week6") {
            let n = last.partition_point(|&k| k < t);
            if pos.is_some() || left_today || n < 53 { continue; }
            let m = (n - 52..n).max_by(|&a, &b| w[a].high.total_cmp(&w[b].high)).unwrap_or(n - 1);
            let Some(start) = (m + 1..n).find(|&k| w[k].close < w[k - 1].close) else { continue };
            if n - start < 5 || used == Some(m) { continue; }
            let low = w[start..start + 5].iter().map(|x| x.low).fold(f64::MAX, f64::min);
            let level = low * (1. + g("near", 2.) / 100.);
            if 1. - low / w[m].high <= depth && l[t] <= level && l[t - 1] > level {
                used = Some(m);
                if t < from { continue; } // bought before the window: that base is used up
                let px = o[t].min(level);
                pos = Some(Held { e: t, px, pivot: low, trig: f64::NAN, run: 0, target: f64::NAN, eight: false });
                if l[t] <= px * (1. - stop_pct) { if let Some(q) = pos.take() { sell(&mut out, &q, t, px * (1. - stop_pct), "stop", false); } }
            }
            continue;
        }
        if asc {
            let n = last.partition_point(|&k| k < t);
            if pos.is_none() && t >= from {
                if let Some(pivot) = ascending(&w[..n], c[t - 1], c[t], g("sharp", 0.) / 100.) {
                    if close_fill { pos = Some(Held { e: t, px: c[t], pivot, trig: f64::NAN, run: 0, target: f64::NAN, eight: false }); } else if t < to { pend = Some((pivot, f64::NAN)); }
                }
            }
            continue;
        }
        if t < avg || (mult > 0. && !vol[t].is_finite()) { continue; }
        let n = last.partition_point(|&k| k < t); // completed weeks before the week of bar t
        let Some((pivot, downs, deep, start)) = base(&w[..n], c[t - 1], c[t], min_weeks) else { continue };
        let mean = vol[t - avg..t].iter().sum::<f64>() / avg as f64;
        let pocket = on("pocket") && t >= 11 && vol[t] >= (t - 10..t).filter(|&k| c[k] < c[k - 1]).fold(0., |m, k| vol[k].max(m));
        if downs < down || deep > depth || !(mult <= 0. || vol[t] >= mult * mean || pocket) || mean < min_vol { continue; }
        if on("wedge") && n >= 13 && (n - 3..n).all(|k| w[k].close > w[k - 1].close && wv[k] < wv[n - 13..n - 3].iter().sum::<f64>() / 10.) { continue; }
        if on("stair") {
            if n - start > 4 { (steps, prior) = (0, None); continue; }
            if prior == Some(pivot) { continue; }
            steps = if prior.is_some_and(|b| pivot * (1. - deep) >= b * (1. - 1e-9)) { steps + 1 } else { 1 };
            if steps < 3 { prior = Some(pivot); continue; }
        }
        let third = fails == 2;
        let target = match prior { Some(b) if on("target") && pivot > b => pivot * pivot / b, _ => f64::NAN };
        (open_bo, prior) = (Some(pivot), Some(pivot));
        if on("ftd") && !x.series(MDM_STATE).and_then(|v| v.get(t)).is_some_and(|&v| v > 0.5) { continue; }
        if pos.is_some() || t < from || (on("third") && !third) { continue; }
        if close_fill { pos = Some(Held { e: t, px: c[t], pivot, trig: f64::NAN, run: 0, target, eight: false }); } else if t < to { pend = Some((pivot, target)); }
    }
    if let Some(q) = pos { sell(&mut out, &q, to, c[to], "open", true); }
    out
}

/// Rocket-stock short (pp.241-244). Entry, stop and cover are resting orders, filled at the level or at a worse open.
fn rocket(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (gain, fall, mult) = (g("gain", 4.5), g("cover", 50.) / 100., g("vol_mult", 2.));
    let (within, look) = (g("within", 20.).max(1.) as usize, g("look", 50.).max(12.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let trade = |e: usize, px: f64, t: usize, fill: f64, why: &str, open: bool| Trade { dir: -1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: "limit", signal_i: t, open, exits: vec![] };
    let mut out: Vec<Trade> = Vec::new();
    let mut launch: Option<(f64, usize)> = None; // launch point, breakout bar
    let mut armed: Option<(f64, Option<f64>)> = None; // peak of a qualified run, low of the first down day off it
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, entry price, peak
    for t in 1..=to {
        if let Some((e, px, peak)) = pos {
            if h[t] > peak { out.push(trade(e, px, t, o[t].max(peak), "stop at the peak", false)); pos = None; }
            else if l[t] <= peak * (1. - fall) { out.push(trade(e, px, t, o[t].min(peak * (1. - fall)), "covered below the peak", false)); pos = None; }
        }
        if let Some((peak, down)) = armed {
            match down {
                Some(low) if l[t] < low => {
                    let fill = o[t].min(low);
                    if pos.is_none() && t >= from && t < to && fill > peak * (1. - fall) {
                        // a high above the peak on the entry bar may have come after the fill: counted as stopped
                        if h[t] > peak { out.push(trade(t, fill, t, peak, "stop at the peak", false)); } else { pos = Some((t, fill, peak)); }
                    }
                    armed = None;
                }
                _ if h[t] > peak => armed = Some((h[t], None)),
                None if c[t] < c[t - 1] => armed = Some((peak, Some(l[t]))),
                _ => {}
            }
        }
        if t >= look.max(50) {
            let (mut top, mut at) = (f64::MIN, 0);
            for k in t - look..t { if h[k] > top { (top, at) = (h[k], k); } }
            if t - at > 10 && c[t] > top {
                let mean = vol[t - 50..t].iter().sum::<f64>() / 50.;
                launch = (vol[t] > mult * mean).then_some((top, t));
                armed = None;
            }
        }
        if let Some((point, b)) = launch {
            if t - b > within { launch = None; }
            else if h[t] >= gain * point && pos.is_none() { (launch, armed) = (None, Some((h[t], None))); }
        }
    }
    if let Some((e, px, _)) = pos { out.push(trade(e, px, to, c[to], "open", true)); }
    out
}

/// Late-stage failed-base short (pp.209-222). `add` units are separate trades with their own stop.
fn failed_base(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (depth, heavy, third) = (g("depth", 35.) / 100., g("heavy", 1.5), g("stage", 3.) as usize);
    let (stop_pct, cover, close_fill, add) = (g("stop", 5.) / 100., g("cover", 25.) / 100., at_close(p), g("add", 0.) >= 0.5);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let a50 = sma(c, 50);
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (w, last) = super::btp::weekly(x.r);
    let kind = if close_fill { "close" } else { "open" };
    let trade = |e: usize, px: f64, t: usize, fill: f64, why: &str, open: bool| Trade { dir: -1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: kind, signal_i: t, open, exits: vec![] };
    let mut out: Vec<Trade> = Vec::new();
    let (mut stage, mut top, mut armed) = (0usize, 0.0f64, None::<f64>);
    // main short: (entry bar, price, stop percent); added unit: (entry bar, price, stop price)
    let (mut pos, mut extra): (Option<(usize, f64, f64)>, Option<(usize, f64, f64)>) = (None, None);
    let (mut pend, mut pend_add) = (false, None::<f64>);
    for t in 1..=to {
        if pend { pos = Some((t, o[t], stop_pct)); pend = false; }
        if let Some(stop) = pend_add.take() { if pos.is_some() { extra = Some((t, o[t], stop)); } }
        // resting stop first, then the target; a close fill holds from the next bar
        if let Some((e, px, pct)) = pos {
            if !(close_fill && e == t) {
                let (stop, target) = (px * (1. + pct), px * (1. - cover));
                if h[t] >= stop { out.push(trade(e, px, t, o[t].max(stop), "stop above the entry", false)); pos = None; }
                else if l[t] <= target { out.push(trade(e, px, t, o[t].min(target), "profit target", false)); pos = None; }
            }
        }
        if let Some((e, px, stop)) = extra {
            if !(close_fill && e == t) {
                if h[t] > stop { out.push(trade(e, px, t, o[t].max(stop), "added unit: over the dry day's high", false)); extra = None; }
                else if l[t] <= px * (1. - cover) { out.push(trade(e, px, t, o[t].min(px * (1. - cover)), "added unit: profit target", false)); extra = None; }
            }
        }
        if t < 50 || !vol[t].is_finite() { continue; }
        let mean = vol[t - 50..t].iter().sum::<f64>() / 50.;
        if let Some((e, px, _)) = pos {
            if t > e && c[t] > c[t - 1] {
                if vol[t] > mean { pos = Some((e, px, stop_pct.min(0.03))); }
                if add && extra.is_none() && vol[t] <= 0.65 * mean && t < to {
                    if close_fill { extra = Some((t, c[t], h[t])); } else { pend_add = Some(h[t]); }
                }
            }
        }
        let n = last.partition_point(|&k| k < t);
        if let Some((pivot, downs, deep, _)) = base(&w[..n], c[t - 1], c[t], 6) {
            if deep > depth { (stage, top, armed) = (0, 0., None); }
            else if downs >= 4 && vol[t] >= 1.5 * mean && pivot > top {
                (stage, top) = (stage + 1, pivot);
                armed = (stage >= third).then_some(pivot);
            }
        }
        if armed.is_some_and(|b| h[t] >= 1.2 * b) { armed = None; }
        if armed.is_some() && c[t] < a50[t] && c[t - 1] >= a50[t - 1] && vol[t] >= heavy * mean {
            armed = None;
            if pos.is_none() && t >= from && t < to {
                if close_fill { pos = Some((t, c[t], stop_pct)); } else { pend = true; }
            }
        }
    }
    if let Some((e, px, _)) = pos { out.push(trade(e, px, to, c[to], "open", true)); }
    if let Some((e, px, _)) = extra { out.push(trade(e, px, to, c[to], "open", true)); }
    out.sort_by_key(|t| t.legs[0].i);
    out
}

/// Punchbowl of death (pp.228-241).
fn punchbowl(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (run_up, near, stop_pct) = (g("run", 2.), g("near", 10.) / 100., g("stop", 5.) / 100.);
    let (rally, close_fill) = (g("rally", 0.) >= 0.5, at_close(p));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (a50, a200) = (sma(c, 50), sma(c, 200));
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let kind = if close_fill { "close" } else { "open" };
    let trade = |e: usize, px: f64, t: usize, fill: f64, why: &str, open: bool| Trade { dir: -1., legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: kind, signal_i: t, open, exits: vec![] };
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // entry bar, price, stop percent
    let (mut pend, mut used, mut since) = (false, None::<usize>, None::<usize>);
    for t in 261..=to {
        if pend { pos = Some((t, o[t], stop_pct)); pend = false; }
        if let Some((e, px, pct)) = pos {
            if !(close_fill && e == t) {
                let (stop, target) = (px * (1. + pct), a200[t - 1]);
                if h[t] >= stop { out.push(trade(e, px, t, o[t].max(stop), "stop above the entry", false)); pos = None; }
                else if l[t] <= target { out.push(trade(e, px, t, o[t].min(target), "200-day average", false)); pos = None; }
            }
        }
        if !vol[t].is_finite() { continue; }
        let mean = vol[t - 50..t].iter().sum::<f64>() / 50.;
        if let Some((e, px, _)) = pos {
            if t > e && c[t] > c[t - 1] && vol[t] > mean { pos = Some((e, px, stop_pct.min(0.03))); }
            continue;
        }
        let m = (t - 260..=t - 40).max_by(|&a, &b| h[a].total_cmp(&h[b])).unwrap_or(t - 40);
        let mut signal = false;
        if used != Some(m) && h[t] >= h[m] * (1. - near) && c[t] < c[t - 1] && vol[t] > mean {
            let b = (m + 1..t).rev().min_by(|&a, &b| l[a].total_cmp(&l[b])).unwrap_or(t);
            let top = (b..=t).rev().max_by(|&a, &b| h[a].total_cmp(&h[b])).unwrap_or(t);
            let base = l[m.saturating_sub(260)..=m].iter().copied().fold(f64::MAX, f64::min);
            if l[b] < 0.5 * h[m] && t - b <= 40 && top + 2 >= t && h[m] >= run_up * base && c[t] > a200[t] {
                (used, since, signal) = (Some(m), Some(t), true);
            }
        }
        if rally && !signal && since.is_some_and(|s| t > s && t - s <= 60) && h[t] >= a50[t] && c[t] < a50[t] && vol[t] <= 0.65 * mean && c[t] > a200[t] { signal = true; }
        if signal && t >= from && t < to {
            if close_fill { pos = Some((t, c[t], stop_pct)); } else { pend = true; }
        }
    }
    if let Some((e, px, _)) = pos { out.push(trade(e, px, to, c[to], "open", true)); }
    out
}

/// The pocket pivot card. Every option is off by default and is one catalogue VARIANT row.
fn sevenweek(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let on = |k: &str| g(k, 0.) >= 0.5;
    let (nv, hold) = (g("vol_days", 10.).max(1.) as usize, g("weeks", 35.).max(1.) as usize);
    let (stop, deep) = (g("stop", 0.) / 100., g("deep", 0.) / 100.);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (a10, a20, a50, a200) = (sma(c, 10), sma(c, 20), sma(c, 50), sma(c, 200));
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (w, last) = super::btp::weekly(x.r);
    let adds = on("pull_add") || on("up12") || on("star") || on("pivot_add");
    struct Pos { e: usize, legs: Vec<Leg>, trig: f64, run: usize, exits: Vec<(usize, f64, f64)>, left: f64, added: bool, armed: bool, consol: bool, peak: f64, top: f64, broke10: bool, since: usize, longest: usize }
    let close = |q: Pos, t: usize, px: f64, why: &str, open: bool| {
        let mut exits = q.exits;
        let (px, exits) = if exits.is_empty() { (px, exits) } else {
            exits.push((t, px, q.left));
            (exits.iter().map(|e| e.1 * e.2).sum(), exits)
        };
        Trade { dir: 1., legs: q.legs, exit_i: t, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: if open { q.e } else { t }, open, exits }
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<Pos> = None;
    let (mut pend, mut pend_add, mut pend_exit, mut losses) = (false, false, None::<&str>, 0);
    for t in 1..=to {
        let done = |out: &mut Vec<Trade>, losses: &mut i32, q: Pos, px: f64, why: &str| {
            let z = close(q, t, px, why, false);
            *losses = if z.ret(0.) < 0. { *losses + 1 } else { 0 };
            out.push(z);
        };
        if let Some(why) = pend_exit.take() { if let Some(q) = pos.take() { done(&mut out, &mut losses, q, o[t], why); } }
        if pend_add { if let Some(q) = pos.as_mut() { q.legs.push(Leg { i: t, px: o[t], w: 0.5 }); q.added = true; } }
        pend_add = false;
        if let Some(mut q) = pos.take() {
            let floor = if stop > 0. { q.legs[0].px * (1. - stop) } else { f64::NAN };
            if on("gap15") && t > q.e && o[t] < 0.85 * c[t - 1] {
                done(&mut out, &mut losses, q, o[t], "gap down of more than 15 percent");
            } else if t > q.e && l[t] <= floor && !(q.trig > floor) {
                done(&mut out, &mut losses, q, o[t].min(floor), "stop under the cost");
            } else if t > q.e && q.trig.is_finite() && l[t] <= q.trig {
                let fill = if o[t] <= q.trig { o[t] } else { q.trig };
                if on("half") && q.run >= hold && q.left == 1.0 {
                    q.exits.push((t, fill, 0.5));
                    (q.left, q.trig) = (0.5, f64::NAN);
                    pos = Some(q);
                } else {
                    done(&mut out, &mut losses, q, fill, "violation of the guide average");
                }
            } else {
                pos = Some(q);
            }
        }
        if pos.is_none() && pend && t > from {
            let w0 = if adds { 0.5 } else { 1.0 };
            pos = Some(Pos { e: t, legs: vec![Leg { i: t, px: o[t], w: w0 }], trig: f64::NAN, run: 0, exits: vec![], left: 1.0, added: false, armed: false, consol: false, peak: o[t], top: o[t], broke10: false, since: 0, longest: 0 });
        }
        pend = false;
        // pocket pivot on bar t
        let pivot = |t: usize| -> bool {
            if t < 2 || !vol[t].is_finite() || c[t] <= c[t - 1] { return false; }
            let ipo = on("ipo") && t < 50; // shortcut: the first row of the data is taken as the listing day
            if !ipo && !(t >= 50 && c[t] > a50[t]) { return false; }
            let mut mx = f64::NEG_INFINITY;
            for k in t.saturating_sub(nv).max(1)..t {
                if !vol[k].is_finite() { return false; }
                if c[k] < c[k - 1] { mx = mx.max(vol[k]); }
            }
            vol[t] >= mx
        };
        if let Some(mut q) = pos.take() {
            let guide = if on("ma20") { a20[t] } else if q.run >= hold && q.left == 1.0 { a10[t] } else { a50[t] };
            q.run = if a10[t].is_finite() && c[t] > a10[t] { q.run + 1 } else { 0 };
            if on("restart") && l[t] <= a50[t] { q.run = 0; }
            if guide.is_finite() {
                if c[t] < guide { if q.trig.is_nan() { q.trig = l[t]; } } else { q.trig = f64::NAN; }
            }
            if adds && !q.added && t > q.e {
                let up12 = t >= 15 && t - 15 >= q.e && (t - 14..=t).filter(|&k| c[k] > c[k - 1]).count() >= 12;
                if up12 { (q.armed, q.consol) = (true, false); q.peak = q.peak.max(c[t]); }
                if q.armed && !up12 && c[t] < c[t - 1] { q.consol = true; }
                if a10[t] > c[t] && c[t] > a20[t] { q.broke10 = true; }
                let star = t >= 2 && c[t - 2] < o[t - 2] && (c[t - 1] - o[t - 1]).abs() < 0.5 * (o[t - 2] - c[t - 2]) && c[t] > o[t] && c[t] > (o[t - 2] + c[t - 2]) / 2. && l[t - 1] > a20[t - 1];
                if (on("pull_add") && l[t] <= a50[t] && c[t] >= a50[t])
                    || (on("up12") && !up12 && q.consol && c[t] > q.peak)
                    || (on("star") && q.broke10 && star)
                    || (on("pivot_add") && c[t] > q.legs[0].px && t > q.e + 1 && pivot(t))
                {
                    pend_add = true;
                }
            }
            if on("heavy") && t >= 50 && c[t] < a50[t] && c[t - 1] >= a50[t - 1] && vol[t] > 1.5 * vol[t - 50..t].iter().sum::<f64>() / 50. {
                pend_exit = Some("heavy-volume break of the 50-day average");
            }
            if on("longest") && t > q.e {
                if c[t] > q.top { q.longest = q.longest.max(q.since); (q.top, q.since) = (c[t], 0); }
                else { q.since += 1; if q.longest > 0 && q.since > q.longest { pend_exit = Some("pullback longer than any before"); } }
            }
            if on("twoupdown") {
                if let Ok(k) = last.binary_search(&t) {
                    if k >= 5 && last[k - 4] > q.e {
                        let down = |j: usize| w[j].close < w[j - 1].close;
                        let high = (0..k - 4).filter(|&j| last[j] >= q.e).all(|j| w[j].close < w[k - 4].close);
                        if high && down(k - 3) && down(k - 2) && !down(k - 1) && !down(k) { pend_exit = Some("two weeks down, two straight back up"); }
                    }
                }
            }
            pos = Some(q);
        } else if t >= from && pivot(t) && !(on("two_loss") && losses >= 2) {
            let ipo = t < 50;
            let span = t.saturating_sub(249)..=t;
            let hi = span.clone().map(|k| h[k]).fold(f64::MIN, f64::max);
            let lo = span.clone().map(|k| l[k]).fold(f64::MAX, f64::min);
            let mut ok = true;
            if on("upper") { ok &= c[t] >= (h[t] + l[t]) / 2.; }
            if on("far200") && t >= 199 { ok &= c[t] < 1.8 * a200[t]; }
            if on("ext") { ok &= t < 10 || l[t] <= a10[t] * 1.01; }
            if on("bounce10") { ok &= t >= 10 && l[t] <= a10[t] && c[t] > a10[t]; }
            if on("wedge") && t >= 11 { ok &= !(c[t - 1] > c[t - 11] && vol[t - 5..t].iter().sum::<f64>() < vol[t - 10..t - 5].iter().sum::<f64>()); }
            if on("vee") && !ipo {
                let m = (t - 20..t).rev().max_by(|&a, &b| h[a].total_cmp(&h[b])).unwrap_or(t - 1);
                let low = (m..t).map(|k| l[k]).fold(f64::MAX, f64::min);
                ok &= !(low <= 0.9 * h[m] && (m..t).all(|k| !(l[k] <= a50[k])));
            }
            if on("cup") { ok &= t >= 220 && c[t] >= a200[t] && a50[t] >= a50[t - 20] && c[t] >= lo + (hi - lo) / 3.; }
            if deep > 0. { ok &= t >= 250 && c[t - 1] <= a50[t - 1] * 1.02 && (t - 60..t).any(|k| l[k] <= (1. - deep) * hi); }
            if on("tight") {
                let n = last.partition_point(|&k| k < t);
                let three = || w[n - 3..n].iter().map(|x| x.close);
                ok &= n >= 3 && three().fold(f64::MIN, f64::max) <= three().fold(f64::MAX, f64::min) * 1.02;
                ok &= t >= 63 && x.series(SPYC).is_some_and(|s| c[t] / c[t - 63] > s[t] / s[t - 63]);
            }
            pend = ok;
        }
    }
    if let Some(q) = pos { out.push(close(q, to, c[to], "open", true)); }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == BASE { return (from < to && to < x.r.len()).then(|| base_breakout(x, from, to, p, false)); }
    let mode = match id { PULL => Some("pull"), TIGHT4 => Some("tight4"), WEEK6 => Some("week6"), _ => None };
    if let Some(m) = mode { let mut q = p.clone(); q.insert(m.into(), 1.); if id == WEEK6 { q.remove("fill"); } return (from < to && to < x.r.len()).then(|| base_breakout(x, from, to, &q, false)); }
    if id == POD { return (from < to && to < x.r.len()).then(|| punchbowl(x, from, to, p)); }
    if id == SO3 { let mut q = p.clone(); q.insert("shake".into(), 1.); q.remove("fill"); return (from < to && to < x.r.len()).then(|| base_breakout(x, from, to, &q, false)); }
    if id == STAIR { let mut q = p.clone(); q.insert("stair".into(), 1.); return (from < to && to < x.r.len()).then(|| base_breakout(x, from, to, &q, false)); }
    if id == LSFB { return (from < to && to < x.r.len()).then(|| failed_base(x, from, to, p)); }
    if id == ASC { return (from < to && to < x.r.len()).then(|| base_breakout(x, from, to, p, true)); }
    if id == ROCKET { return (from < to && to < x.r.len()).then(|| rocket(x, from, to, p)); }
    if id == MDM && from < to && to < x.r.len() {
        let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
        let date: Vec<&str> = x.r.iter().map(|r| r.date.as_str()).collect();
        return Some(market(&x.o, &x.h, &x.l, &x.c, &vol, &date, from, to, p).0);
    }
    (id == ID && from < to && to < x.r.len()).then(|| sevenweek(x, from, to, p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_rising_pullbacks_make_an_ascending_base() {
        let w: Vec<crate::Row> = [50., 55., 52., 57., 59., 56., 61., 63., 60., 64., 65.].iter().map(|&c| crate::Row { ticker: "T".into(), date: "2001-01-01".into(), open: c, high: c + 1., low: c - 1., close: c, volume: None }).collect();
        assert_eq!(ascending(&w, 64., 67., 0.), Some(66.));
        assert_eq!(ascending(&w, 64., 67., 0.2), None);
    }
    /// Invented bars: a flat base, a breakout on five times the volume, a five-fold run, the first down day, the short under its low, the cover at half the peak.
    #[test]
    fn a_rocket_stock_is_shorted_under_the_first_down_day() {
        let mut b = vec![(10., 10.5, 9.5, 10., 1000.); 60];
        b.extend([(10., 12., 10., 12., 5000.), (12., 40., 12., 39., 5000.), (39., 60., 39., 58., 5000.), (58., 59., 50., 52., 1000.), (51., 52., 40., 41., 1000.), (40., 41., 25., 26., 1000.), (26., 27., 25., 26., 1000.)]);
        let rows: Vec<crate::Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| crate::Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", i / 28 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(v) }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ROCKET, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 64, 50., 65, 30.));
    }
    /// Invented bars, five a week from Monday 1 Jan 2001: six rising weeks, the peak week (high 100), four down weeks, three up weeks,
    /// then a close of 102 on twice the volume, bought at the next open and stopped 8 % lower.
    #[test]
    fn a_base_breakout_is_bought_and_stopped() {
        let closes = [70., 75., 80., 85., 90., 95., 99., 95., 92., 89., 86., 88., 90., 93.];
        let mut b: Vec<(f64, f64, f64, f64, f64)> = closes.iter().enumerate().flat_map(|(k, &c)| vec![(c, if k == 6 { 100. } else { c + 0.5 }, c - 0.5, c, 1000.); 5]).collect();
        b.extend([(95., 102.5, 94., 102., 2000.), (102., 103., 101., 102., 1000.), (101., 101., 90., 91., 1000.)]);
        let month = [31, 28, 31, 30, 31, 30];
        let rows: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| {
            let (mut d, mut m) = (i / 5 * 7 + i % 5, 0);
            while d >= month[m] { d -= month[m]; m += 1; }
            Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", m + 1, d + 1), open: o, high: h, low: l, close: c, volume: Some(v) }
        }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(BASE, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 71, 72));
        assert!((t[0].exit_px - 102. * 0.92).abs() < 1e-9);
    }
    fn daily(b: &[(f64, f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c, v))| { let d = i / 5 * 7 + i % 5; Row { ticker: "T".into(), date: day(d), open: o, high: h, low: l, close: c, volume: Some(v) } }).collect()
    }
    /// Day d counted from Monday 1 Jan 2001.
    fn day(mut d: usize) -> String {
        let mut y = 2001;
        loop { let leap = y % 4 == 0; let n = if leap { 366 } else { 365 }; if d < n { break; } d -= n; y += 1; }
        let month = [31, if y % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let mut m = 0;
        while d >= month[m] { d -= month[m]; m += 1; }
        format!("{y}-{:02}-{:02}", m + 1, d + 1)
    }
    fn bars(c: &[f64]) -> Vec<(f64, f64, f64, f64, f64)> { c.iter().map(|&c| (c, c + 0.5, c - 0.5, c, 1000.)).collect() }
    fn first(id: &str, b: &[(f64, f64, f64, f64, f64)]) -> Trade {
        let rows = daily(b);
        let x = Ctx::new(&rows, &rows, &[]);
        run(id, &x, 0, rows.len() - 1, &Params::new()).unwrap().swap_remove(0)
    }
    /// A steady rise, then one day down to the 50-day average that closes above it: bought at the next open.
    #[test]
    fn the_first_touch_of_the_50_day_is_bought() {
        let mut b = bars(&(0..300).map(|k| 50. + 0.2 * k as f64).collect::<Vec<_>>());
        b.extend([(109., 110., 100., 108., 1000.), (108., 109., 107., 108., 1000.)]);
        let t = first(PULL, &b);
        assert_eq!((t.legs[0].i, t.legs[0].px), (301, 108.));
    }
    /// A rise, then four weeks closing 120, 119.5, 120.5, 120 with more volume on the up weeks.
    #[test]
    fn four_tight_weeks_are_bought() {
        let mut b = bars(&(0..300).map(|k| 60. + 0.1 * k as f64).collect::<Vec<_>>());
        for (c, v) in [(120., 2000.), (119.5, 500.), (120.5, 2000.), (120., 500.)] { b.extend(vec![(c, c + 0.5, c - 0.5, c, v); 5]); }
        b.push((121., 122., 120., 121., 1000.));
        b.push((121., 122., 120., 121., 1000.));
        let t = first(TIGHT4, &b);
        assert_eq!((t.legs[0].i, t.legs[0].px), (320, 121.));
    }
    /// A 120 high after a year's rise, five base weeks with a low of 104.5, then in week six a dip to the level.
    #[test]
    fn the_sixth_week_pullback_is_bought_at_the_level() {
        let mut b = bars(&(0..300).map(|k| 60. + 0.2 * k as f64).collect::<Vec<_>>());
        for c in [110., 105., 108., 109., 110.] { b.extend(bars(&[c; 5])); }
        b.extend([(108., 108., 105., 107., 1000.), (107., 108., 106., 107., 1000.)]);
        let t = first(WEEK6, &b);
        assert_eq!(t.legs[0].i, 325);
        assert!((t.legs[0].px - 104.5 * 1.02).abs() < 1e-9);
        b.extend([(108., 108., 105., 107., 1000.)]); // a second dip after the window opens: that base is already used
        let rows = daily(&b);
        assert!(run(WEEK6, &Ctx::new(&rows, &rows, &[]), 326, rows.len() - 1, &Params::new()).unwrap().is_empty());
    }
    /// A pocket pivot bought at 101, then a fall: the default waits for the 50-day violation, `stop` = 8 sells at 92.92.
    #[test]
    fn the_pocket_pivot_stop_option_sells_earlier() {
        let mut b = bars(&[100.; 60]);
        b.extend([(100., 101., 99.5, 101., 2000.), (101., 102., 100.5, 101., 1000.), (99., 99., 92., 93., 1000.), (92., 93., 90., 91., 1000.)]);
        let rows = daily(&b);
        let x = Ctx::new(&rows, &rows, &[]);
        let go = |p: &Params| run(ID, &x, 0, rows.len() - 1, p).unwrap()[0].exit_px;
        assert_eq!(go(&Params::new()), 92.);
        assert_eq!(go(&Params::from([("stop".to_string(), 8.)])), 101. * 0.92);
    }
    /// A pocket pivot closing low in its range, then a 20 % gap down: `upper` skips the buy, `gap15` sells at the open.
    #[test]
    fn the_close_half_and_gap_options_act() {
        let mut b = bars(&[100.; 60]);
        b.extend([(100., 104., 99.5, 101., 2000.), (101., 102., 100.5, 101., 1000.), (80., 82., 79., 81., 1000.)]);
        let rows = daily(&b);
        let x = Ctx::new(&rows, &rows, &[]);
        let go = |k: &str| run(ID, &x, 0, rows.len() - 1, &Params::from([(k.to_string(), 1.)])).unwrap();
        assert_eq!((go("gap15")[0].exit_px, go("gap15")[0].reason.as_str()), (80., "gap down of more than 15 percent"));
        assert!(go("upper").is_empty());
    }
    /// Rise 40 to 100, fall to 45, 60 flat bars, 30 bars back to 95, a heavy down bar, sold at the next open, covered at the 200-day average.
    #[test]
    fn a_punchbowl_reversal_is_shorted() {
        let mut c: Vec<f64> = (0..150).map(|k| 40. + 0.4 * k as f64).chain([100.]).collect();
        c.extend((1..=55).map(|k| 100. - k as f64));
        c.extend(vec![45.; 60]);
        c.extend((1..=30).map(|k| 50. + 1.5 * k as f64));
        let mut b: Vec<(f64, f64, f64, f64, f64)> = c.iter().map(|&c| (c, c + 0.5, c - 0.5, c, 1000.)).collect();
        let buy = b.len() + 1;
        b.extend([(95., 96., 89., 90., 2000.), (89., 89.5, 88., 89., 1000.), (80., 80., 40., 41., 1000.)]);
        let rows: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 2001 + i / 336, i / 28 % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: Some(v) }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(POD, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].reason.as_str()), (1, buy, 89., "200-day average"));
    }
    /// Flat at 100, a 110 peak, 24 bars lower with a low of 90, a rally, an undercut to 89, then up through 90 * 1.063 = 95.67.
    #[test]
    fn a_shakeout_plus_three_is_bought_at_the_level() {
        let mut b: Vec<(f64, f64, f64, f64, f64)> = vec![(100., 101., 99., 100., 1000.); 50];
        b.push((100., 110., 100., 108., 1000.));
        b.extend(vec![(100., 101., 99., 100., 1000.); 10]);
        b.push((95., 96., 90., 92., 1000.));
        b.extend(vec![(93., 94., 92., 93., 1000.); 15]);
        b.push((92., 92., 89., 90., 1000.));
        let buy = b.len() + 1;
        b.extend([(91., 94., 91., 93., 1000.), (94., 97., 94., 96., 1000.), (96., 96., 80., 81., 1000.)]);
        let month = [31, 28, 31, 30, 31, 30];
        let rows: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| {
            let (mut d, mut m) = (i / 5 * 7 + i % 5, 0);
            while d >= month[m] { d -= month[m]; m += 1; }
            Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", m + 1, d + 1), open: o, high: h, low: l, close: c, volume: Some(v) }
        }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(SO3, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i), (1, buy));
        assert!((t[0].legs[0].px - 90. * 1.063).abs() < 1e-9);
    }
    /// Twelve rising weeks, then three 3-week bases, each above the one before; the third breakout is bought at the next open.
    #[test]
    fn the_third_stair_step_base_is_bought() {
        let mut weeks: Vec<f64> = (0..12).map(|k| 60. + 3. * k as f64).collect();
        for top in [100., 110., 120.] { weeks.extend([top, top - 1., top - 0.5, top - 0.2]); }
        let mut b: Vec<(f64, f64, f64, f64, f64)> = weeks.iter().flat_map(|&c| vec![(c, c + 0.5, c - 0.5, c, 1000.); 5]).collect();
        let buy = b.len() + 1;
        b.extend([(120., 122., 120., 122., 1000.), (122., 123., 121., 122., 1000.), (122., 122., 100., 101., 1000.)]);
        let month = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31];
        let rows: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| {
            let (mut d, mut m) = (i / 5 * 7 + i % 5, 0);
            while d >= month[m] { d -= month[m]; m += 1; }
            Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", m + 1, d + 1), open: o, high: h, low: l, close: c, volume: Some(v) }
        }).collect();
        let mut rows = rows;
        rows[buy - 20].volume = None; // the card asks no volume
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(STAIR, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px), (1, buy, 122.));
    }
    /// The base-breakout bars above, then a break of the 50-day line on three times the volume: sold at the next open, covered 25 % lower.
    #[test]
    fn a_failed_base_is_shorted_on_the_50_day_break() {
        let closes = [70., 75., 80., 85., 90., 95., 99., 95., 92., 89., 86., 88., 90., 93.];
        let mut b: Vec<(f64, f64, f64, f64, f64)> = closes.iter().enumerate().flat_map(|(k, &c)| vec![(c, if k == 6 { 100. } else { c + 0.5 }, c - 0.5, c, 1000.); 5]).collect();
        b.extend([(95., 102.5, 94., 102., 2000.), (101., 101., 80., 81., 3000.), (80., 80.5, 79., 80., 1000.), (80., 80., 58., 59., 1000.)]);
        let month = [31, 28, 31, 30, 31, 30];
        let rows: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| {
            let (mut d, mut m) = (i / 5 * 7 + i % 5, 0);
            while d >= month[m] { d -= month[m]; m += 1; }
            Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", m + 1, d + 1), open: o, high: h, low: l, close: c, volume: Some(v) }
        }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let p = Params::from([("stage".to_string(), 1.)]);
        let t = run(LSFB, &x, 0, rows.len() - 1, &p).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 72, 80., 73, 60.));
    }
    /// Invented bars: 20 falling bars, a low closing at its high, three quiet days, a 2 % day on more volume (day 5), bought next open and cancelled under that day's low.
    #[test]
    fn a_follow_through_day_buys_and_its_low_cancels() {
        let mut b: Vec<(f64, f64, f64, f64, f64)> = (0..20).map(|i| { let c = 120. - i as f64; (c, c + 0.5, c - 0.5, c, 1000.) }).collect();
        b.extend([(100., 101., 98., 101., 900.), (101., 101.5, 100.5, 101., 900.), (101., 101.5, 100.5, 101., 900.), (101., 101.5, 100.5, 101., 900.),
            (101.5, 103.5, 101., 103.1, 1200.), (103., 104., 102., 103.5, 1000.), (102., 102., 99., 100., 1000.)]);
        let rows: Vec<Row> = b.iter().enumerate().map(|(i, &(o, h, l, c, v))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: Some(v) }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(MDM, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 1., 25, 26, 101.));
    }
    #[test]
    fn kmtld_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
