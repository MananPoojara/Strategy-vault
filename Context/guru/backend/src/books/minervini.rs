//! Mark Minervini - SEPA growth-stock method. Book ids `wizard` (Trade Like a Stock Market Wizard, 2013; printed page =
//! pdf page - 15) and `champion` (Think & Trade Like a Champion, 2017). Reading: claude-continuation-20261020/authors/
//! minervini/agents/. Catalogue only: the Trend Template is a qualifier, not a buy signal (Wizard p.80); the buy is a
//! volatility-contraction pivot read by eye; fundamentals and the IBD relative-strength rank need data we do not hold.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

const CHEAT_NOTE: &str = "[4 counted unstated choices (#339/#400, R4 #1341); LABELLED ADAPTATION; UNVERIFIED] Printed (Champion PDF p.132-134): up 25-100%+ in the 3-36 months before; above a rising 200-day average; base 3-45 weeks; correction 15-50% (none above 60%); recovery of one third to one half of the dec‍line; pause contained in 5-10% from high to low; volume dries up; buy above the high of the pause. Counted: (1) base high = highest high of the last 225 bars (no setup when it is the oldest of them), base low = lowest low since; (2) the pause = the last 5 closed bars, its high below the base high and the base low before it; (3) volume dry-up = mean volume of the pause below the 50-day average; (4) exits as mmw_vcp: stop at the pause low, never more than 10% below the entry, breakeven at 3 x the risk, sell at the next open after a close below the 50-day average, a rule that on this card starts only after the first close above that average since entry (the buy point is often still under it; R4 #1346). Declared readings: rise = base high at least 1.25 x the lowest low of the 756 bars before it; 200-day rising over 21 bars; a gap open more than 5% above the pause high is skipped; 221 bars of history are needed; the shakeout under a prior low is called optimum, not required. US and Indian actual stocks, long only, daily bars. Same-day order (#240): trades whose entry-bar stop cannot be ordered against the buy stop are 2.30% (US, 229 of 9971) and 1.48% (India, 17 of 1151), the stop is charged.";

const POWER_HELD: &str = "daily bars cannot order enough of the trades (#240): on the entry day the low reaches the stop on 3 of 45 US and Indian trades (6.7%), over the 5% limit, and single stocks have no minute history here";
const POWER_NOTE: &str = "[HELD, #240] [4 counted unstated choices (#339/#400, R4 #1341); LABELLED ADAPTATION; UNVERIFIED] Printed (Champion PDF p.140): up 100% or more within eight weeks on huge volume; then sideways three to six weeks (some 10 or 12 days) correcting no more than 20%; no tightening needed when the correction is 10% or less. Buy above the flag high. Counted: (1) huge volume = mean volume of the thrust above the mean of the 50 bars before it; (2) tightening, needed above a 10% correction = the high-low range of the second half of the flag smaller than that of the first half; (3) the late-stage-base exclusion (and 'quiet in Stage 1') is not coded; (4) exits as mmw_vcp: stop at the flag low, never more than 10% below the entry, breakeven at 3 x the risk, sell at the next open after a close below the 50-day average. Declared readings: peak = highest high of the last 71 bars, 10 to 30 bars old; rise from the lowest low of the 40 bars ending at the peak; the 25% allowance for lower-priced stocks is not used; a gap open more than 5% above the flag high is skipped. US and Indian actual stocks, long only, daily bars.";

const VCP_NOTE: &str = "LABELLED ADAPTATION (R4 #340, loop.md 0j; user priority 1 Dec 2026): Minervini reads the Volatility Contraction Pattern by eye (Wizard Ch.10 p.189-258; Champion); here every printed number is used and every unstated choice is listed. Printed: Trend Template criteria 1-7 (p.79); 2 to 6 contractions, the first about 25%, then 15%, then 8%, each 'about half (plus or minus a reasonable amount) of the previous' (p.199); 'most constructive set-ups correct between 10 percent and 35 percent' (p.206); the pivot is the high of the last contraction and the buy is as the price trades above it, 'without chasing the stock up more than a few percentage points' (p.223-224); 'volume on the final contraction ... below the 50-day average' (p.226); initial stop 'absolute maximum ... no more than 10 percent' (p.276); stop to breakeven once the gain is a multiple of the stop (p.296: 7% stop, 20% gain). Unstated choices, all labelled and all parameters (honest count 12, over the R4 #400 cap by user decision 1 Dec): (1) criterion 8 (IBD relative-strength rank 70+) is not held: substitute = the stock's 12-month price change beats its market benchmark's (SPX / NIFTY 50); the universe percentile >= 70 cannot be computed for one symbol, so it is the weaker test; (2) swing detection = zigzag on daily highs and lows with a 3% reversal threshold (a swing low needs a later bar 3% above it, a swing high a later bar 3% below it); (3) the contractions counted = the final run of confirmed contractions (at most 6) in which each is at most 0.75 of the previous one ('about half plus or minus'), looked for from the highest high of the last 120 bars; (4) the run's first contraction is 10-35% deep (p.206) and at least 3 weeks (15 bars) before today; (5) the last contraction is at most 10% deep ('tight', the book's examples are 2-8%); (6) volume dry-up = the mean volume from the last contraction's high to today is below the 50-day average (p.226; the 'one or two extremely low days' are not required); (7) the entry is a buy stop at the pivot on the next bar (gap above the pivot fills at the open, skipped when the open is more than 5% above it); the 'rising volume' on the breakout day is not required because it is not known when the order fills (no look-ahead); (8) the initial stop is the last contraction's low (no buffer), never more than 10% below the entry, tested from the entry bar (stop or gap -> open); (9) breakeven once the bar's high reaches entry + 3 x the risk (the book's example is about 3x), effective from the next bar; (10) exit at the next open after a close below the 50-day average (the book's sell rules are discretionary: this is the one mechanical exit coded; selling into strength, violations, 20-day warnings and market-timing exits are not coded); (11) the 200-day average must be higher than 21 bars ago ('at least 1 month'); (12) 52-week high/low from daily highs and lows, criteria 1-7 on the close. VERIFIER-REQUESTED EXIT VARIANT (not a book rule; a verifier asked on the site for a '1-month hold'): parameter exit = 1 sells at the close 21 trading days after the entry bar (21 = one month, parameter hold_days) and keeps the initial stop (last contraction low, at most 10% below the entry); breakeven and the 50-day exit are off. The default (exit = 0) is the book's exits. Long only, one position per stock, daily bars, actual stocks only (US S&P 500 and NSE Nifty 50 baskets, no index substitution). The book prints no result for the rules as a whole (only chart examples: FSI +130%, WR Grace +147%, New Oriental +105%), so there is nothing to compare; the figures are simulated, UNVERIFIED. INDEX VARIANT (user request 1 Dec 2026, R4 #445; not in the book: Minervini trades individual stocks): on an index or ETF context the same card also runs, as a labelled variant and nothing else changes for stocks. Differences on an index or ETF: (a) Trend Template criterion 8 is switched OFF (the stock-vs-benchmark substitute is meaningless for an index, which is its own benchmark; the rs_on parameter is ignored there); (b) the volume dry-up condition (6) uses the instrument's own volume where it holds positive volume for the whole window, and is SKIPPED where it holds none (stated per index on the gate row); (c) criteria 1-7, the contraction chain, the buy stop, the stop, breakeven, the 50-day exit and the exit = 1 variant are exactly as on stocks. The index runs are simulated and UNVERIFIED; they are not the author's test.";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let d = |id, name, group, book, st, rules| StrategyDef { id, name, group, session: 0, dir: "Long", status: st, needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes: "Read 2026-10-24 (authors/minervini/agents).", claim: None };
    vec![
        d("mmw_trend_template", "Trend Template: stage 2 qualifier (150/200-day, 50-day, 52-week range, RS rank 70+)", "Ch.5 (p.79-80)", "wizard",
          NotTestable("a qualifier, not an entry: 'we are not buying a stock just because it happens to be in a stage 2 uptrend' (p.80). The buy is a contraction pivot read by eye and the template has no exit; criterion 8 needs the IBD relative-strength rank of all stocks"),
          &["F|Price above the 150- and 200-day averages; 150 above 200; 200-day rising at least 1 month; 50 above 150 and 200; price above the 50-day; 30%+ above the 52-week low; within 25% of the 52-week high; RS rank 70+ (p.79)"]),
        StrategyDef { needs_volume: true, notes: VCP_NOTE, ..d("mmw_vcp", "Volatility Contraction Pattern pivot breakout (labelled adaptation)", "Ch.10 (p.189-258)", "wizard",
          Live,
          &["F|Trend Template 1-7 as printed (p.79): price above the 150- and 200-day averages; 150 above 200; 200-day rising at least 1 month; 50 above 150 and 200; price above the 50-day; 30%+ above the 52-week low; within 25% of the 52-week high",
            "F|Criterion 8 (IBD RS rank 70+) [labelled substitute, the rank is not held]: the stock's 12-month price change beats its market benchmark's (SPX / NIFTY 50) 12-month change; OFF on an index or ETF (index variant, user request 1 Dec 2026)",
            "F|\"a succession of anywhere from two to six contractions ... say 25 percent ... 15 percent ... 8 percent\"; \"each successive contraction contained to about half (plus or minus a reasonable amount) of the previous\" (p.199); \"most constructive set-ups correct between 10 percent and 35 percent\" (p.206)",
            "F|\"volume on the final contraction ... below the 50-day average\" (p.226)",
            "E|\"As the stock's price trades above the high of the pivot\" (p.223): buy stop at the pivot = the high of the last contraction; \"without chasing the stock up more than a few percentage points\" (p.224)",
            "X|Initial stop at the last contraction low, never more than 10% below the entry (p.276, \"absolute maximum stop loss of no more than 10 percent\"); stop to breakeven once the gain is a multiple of the risk (p.296); sell on a close below the 50-day average"]) },
        d("mmw_sepa_fundamentals", "SEPA earnings, sales, margin and estimate filters", "Ch.7-8 (p.117-160)", "wizard",
          NeedsData("quarterly earnings, sales, margins and analyst estimates are not in the vault"), &["F|Accelerating EPS and sales, expanding margins, positive surprises and revisions"]),
        d("mmw_risk", "Maximum 10% stop, breakeven stop after a multiple of the risk", "Ch.12-13 (p.269-316)", "wizard",
          NotTestable("money management for the discretionary SEPA entry; it has no entry of its own"), &["X|Loss never more than 10%, average 6-7% (p.276); raise the stop to breakeven once the gain is a multiple of the stop (p.296)"]),
        StrategyDef { needs_volume: true, notes: CHEAT_NOTE, ..d("mmc_3c_cheat", "3-C cup completion cheat: buy above the pause (labelled adaptation)", "PDF p.132-134", "champion", Live,
          &["F|up at least 25% in the 3-36 months before; above a rising 200-day average; base 3-45 weeks, correction 15-50% (PDF p.133)",
            "F|recovery of one third to one half of the dec‍line, then a pause contained within 5 to 10 percent, volume drying up (PDF p.134)",
            "E|\"as it moves above the high of the pause\" (PDF p.134): buy stop at the pause high",
            "X|as mmw_vcp [labelled]: stop at the pause low, at most 10% below entry; breakeven at 3 x risk; sell on a close below the 50-day average, counted only after the first close above it since entry"]) },
        StrategyDef { needs_volume: true, notes: POWER_NOTE, ..d("mmc_power_play", "Power play (high tight flag): buy above the flag high (labelled adaptation)", "PDF p.140", "champion", NotTestable(POWER_HELD),
          &["F|\"100 percent or more within eight weeks\" on huge volume (PDF p.140)",
            "F|sideways three to six weeks (some after 10 or 12 days), correcting not more than 20 percent; above 10 percent the price must tighten (PDF p.140)",
            "E|buy stop at the flag high",
            "X|as mmw_vcp [labelled]: stop at the flag low, at most 10% below entry; breakeven at 3 x risk; sell on a close below the 50-day average"]) },
        d("mmc_cheat_entries", "Low-cheat entry", "Sections 6-7", "champion",
          NotTestable("the low cheat, low in the base, is read by eye; the cup completion cheat is its own card, mmc_3c_cheat"), &["E|Buy a pause low in the base, before the cheat area"]),
        d("mmc_violations", "Post-breakout violations: close below the 20-day, three lower lows, heavy close below the 50-day", "Section 1", "champion",
          NotTestable("exit warnings tied to the discretionary breakout entry; 'soon after a breakout' is not defined"), &["X|Reduce or exit on a close below the 20-day soon after a breakout"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id.starts_with("mmw_") || id.starts_with("mmc_")).then_some(("mm_nt", "Minervini SEPA (held)", "-"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "mmw_vcp").then(|| vec![
        p("zz", "Swing reversal threshold (zigzag, high-low) [labelled]", 0.03, 0.01, 0.10, 0.005),
        p("base_max", "Base look-back for the base high (bars) [labelled]", 120., 40., 325., 5.),
        p("base_min", "Minimum bars from the base high [labelled]", 15., 5., 100., 1.),
        p("n_min", "Fewest contractions (p.199: two to six)", 2., 2., 6., 1.),
        p("n_max", "Most contractions (p.199: two to six)", 6., 2., 8., 1.),
        p("d1_min", "First contraction depth at least (p.206: 10-35%)", 0.10, 0.03, 0.30, 0.01),
        p("d1_max", "First contraction depth at most (p.206: 10-35%)", 0.35, 0.15, 0.60, 0.01),
        p("ratio", "Each contraction at most this fraction of the previous [labelled: 'about half plus or minus']", 0.75, 0.3, 1.0, 0.05),
        p("d_last", "Last contraction at most [labelled: 'tight', examples 2-8%]", 0.10, 0.02, 0.20, 0.01),
        p("chase", "Skip a gap open more than this above the pivot [labelled: 'a few percentage points']", 0.05, 0.0, 0.2, 0.01),
        p("stop_cap", "Maximum initial stop (p.276)", 0.10, 0.03, 0.20, 0.01),
        p("be_mult", "Breakeven once the high reaches entry + this multiple of the risk [labelled: p.296 'a multiple']", 3.0, 1.0, 6.0, 0.5),
        p("ma_exit", "Sell on a close below this moving average (days) [labelled]", 50., 20., 100., 1.),
        p("rs_on", "Criterion 8 substitute on (1) / off (0); always off on an index or ETF (index variant)", 1., 0., 1., 1.),
        p("exit", "Exit: 0 = the book's exits (stop, breakeven, 50-day close); 1 = 1-month hold, VERIFIER-REQUESTED variant, not a book rule", 0., 0., 1., 1.),
        p("hold_days", "1-month hold (exit = 1): close this many trading days after the entry bar [labelled: 21 = one month]", 21., 5., 63., 1.),
        p("rise_days", "200-day average rising over this many bars (p.79: at least 1 month)", 21., 10., 120., 1.),
    ])
}

/// Q506 (R4 #445): the readiness volume gate (needs_volume) applies to stock contexts as before; the index variant of mmw_vcp (a context without a native market) is exempt
/// and the card itself skips the volume condition where the index holds no volume.
pub fn volume_gate_exempt(id: &str, native_stock: bool) -> bool { id == "mmw_vcp" && !native_stock }

fn sma_v(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    let mut s = 0.0; let mut bad = 0usize;
    for i in 0..v.len() {
        if v[i].is_finite() { s += v[i]; } else { bad += 1; }
        if i >= n { if v[i - n].is_finite() { s -= v[i - n]; } else { bad -= 1; } }
        if i + 1 >= n && bad == 0 { out[i] = s / n as f64; }
    }
    out
}

/// One confirmed contraction: swing high index/price and the swing low index/price that followed.
struct Pair { hi: usize, hp: f64, lp: f64 }

/// Zigzag (high/low, reversal threshold zz) from the base high `ib` through bar `t`: confirmed contractions plus the state after the last one
/// (`up` = price is recovering from the last confirmed low; `cand_high` = highest high since that low).
fn contractions(h: &[f64], l: &[f64], ib: usize, t: usize, zz: f64) -> (Vec<Pair>, bool, f64) {
    let mut pairs: Vec<Pair> = Vec::new();
    let (mut hi, mut hp) = (ib, h[ib]);
    let mut up = false;
    let (mut cl, mut cl_i) = (f64::INFINITY, ib); // candidate swing low and its bar (down state)
    let (mut ch, mut ch_i) = (f64::NEG_INFINITY, ib); // candidate swing high and its bar (up state)
    for j in ib + 1..=t {
        if !up {
            if l[j] < cl { cl = l[j]; cl_i = j; }
            // the low is confirmed by a rally of zz from it; the bar that set the low cannot confirm it
            if j > cl_i && (hp - cl) / hp >= zz && h[j] >= cl * (1.0 + zz) {
                pairs.push(Pair { hi, hp, lp: cl });
                up = true; ch = h[j]; ch_i = j;
            }
        } else {
            if h[j] > ch { ch = h[j]; ch_i = j; }
            // a new swing high is confirmed by a fall of zz from it; the bar that set the high cannot confirm it
            if j > ch_i && l[j] <= ch * (1.0 - zz) {
                hi = ch_i; hp = ch; up = false; cl = l[j]; cl_i = j;
            }
        }
    }
    (pairs, up, if up { ch } else { f64::NAN })
}

pub fn vcp(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    use crate::connors::Leg;
    let schema = params("mmw_vcp").unwrap();
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    let (zz, bmax, bmin) = (g("zz"), g("base_max").round() as usize, g("base_min").round() as usize);
    let (nmin, nmax) = (g("n_min").round() as usize, g("n_max").round() as usize);
    let (d1min, d1max, ratio, dlast) = (g("d1_min"), g("d1_max"), g("ratio"), g("d_last"));
    let (chase, scap, bem) = (g("chase"), g("stop_cap"), g("be_mult"));
    // Q506 (R4 #445): a stock basket context has native_market; an index or ETF context does not. Index variant: criterion 8 off, volume test only where the index holds volume.
    let stock = x.native_market.is_some();
    let (mxn, rs_on, rise) = (g("ma_exit").round() as usize, g("rs_on") > 0.5 && stock, g("rise_days").round() as usize);
    let (hold_mode, hold) = (g("exit") > 0.5, g("hold_days").round() as usize);
    let n = x.r.len();
    if (stock && !x.has_volume) || to >= n || from >= to { return vec![]; }
    let vol: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let (s50, s150, s200, sx, v50) = (sma_v(c, 50), sma_v(c, 150), sma_v(c, 200), sma_v(c, mxn), sma_v(&vol, 50));
    let bc = &x.bench_c;
    let setup = |t: usize| -> Option<(f64, f64)> { // (pivot, last contraction low) from the data up to the close of bar t
        if t < 260 || !(s200[t].is_finite() && s200[t - rise].is_finite() && (!stock || v50[t].is_finite())) { return None; }
        // Trend Template 1-7 (p.79), on the close
        let lo52 = l[t - 251..=t].iter().cloned().fold(f64::INFINITY, f64::min);
        let hi52 = h[t - 251..=t].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        if !(c[t] > s150[t] && c[t] > s200[t] && s150[t] > s200[t] && s200[t] > s200[t - rise] && s50[t] > s150[t] && s50[t] > s200[t] && c[t] > s50[t] && c[t] >= 1.3 * lo52 && c[t] >= 0.75 * hi52) { return None; }
        if rs_on { let (b1, b0) = (bc[t], bc[t - 252]); if !(b1.is_finite() && b0.is_finite() && c[t] / c[t - 252] > b1 / b0) { return None; } }
        // base high = the highest high of the last bmax bars (the latest on ties), at least bmin bars back
        let a = t.saturating_sub(bmax);
        let mut ib = a;
        for j in a..=t { if h[j] >= h[ib] { ib = j; } }
        let (pairs, up, cand) = contractions(h, l, ib, t, zz);
        if !up || pairs.is_empty() { return None; }
        // the final run of contractions: from the last one back while each is at most `ratio` of the one after it... i.e. every contraction at most `ratio` of the previous one
        let d_all: Vec<f64> = pairs.iter().map(|q| (q.hp - q.lp) / q.hp).collect();
        let mut k0 = pairs.len() - 1;
        while k0 > 0 && pairs.len() - k0 < nmax && d_all[k0] <= ratio * d_all[k0 - 1] { k0 -= 1; }
        while k0 < pairs.len() && d_all[k0] > d1max { k0 += 1; } // the first contraction of the run is at most d1_max deep
        if k0 >= pairs.len() { return None; }
        let pairs = &pairs[k0..];
        let d: Vec<f64> = pairs.iter().map(|q| (q.hp - q.lp) / q.hp).collect();
        if pairs.len() < nmin || d[0] < d1min || *d.last().unwrap() > dlast || t - pairs[0].hi < bmin { return None; }
        let last = pairs.last().unwrap();
        if cand > last.hp { return None; } // already above the pivot
        // volume dry-up: the mean volume from the last contraction's high to today is below the 50-day average (p.226)
        let vs = &vol[last.hi..=t];
        if stock {
            if vs.iter().any(|v| !v.is_finite()) || vs.iter().sum::<f64>() / (vs.len() as f64) >= v50[t] { return None; }
        } else if vs.iter().all(|v| v.is_finite() && *v > 0.0) && v50[t].is_finite() && v50[t] > 0.0 {
            // index variant: the volume condition is applied only where the index holds volume for the whole window; otherwise it is skipped (stated on the card)
            if vs.iter().sum::<f64>() / (vs.len() as f64) >= v50[t] { return None; }
        }
        Some((last.hp, last.lp))
    };
    pivot_trades(x, from, to, setup, chase, scap, bem, mxn, &sx, hold_mode, hold, false, false)
}

/// Buy stop at the setup's pivot on the next bar; stop, breakeven and moving-average exit (shared by the three breakout cards).
#[allow(clippy::too_many_arguments)]
fn pivot_trades(x: &Ctx, from: usize, to: usize, setup: impl Fn(usize) -> Option<(f64, f64)>, chase: f64, scap: f64, bem: f64, mxn: usize, sx: &[f64], hold_mode: bool, hold: usize, fill_after_open: bool, arm: bool) -> Vec<Trade> {
    use crate::connors::Leg;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut t = from.max(1);
    while t + 1 <= to {
        // order for bar t+1 from the setup at the close of t
        let Some((pivot, low)) = setup(t) else { t += 1; continue };
        let j = t + 1;
        let fill = if o[j] > pivot { if o[j] <= pivot * (1.0 + chase) { Some((o[j], "open")) } else { None } } else if h[j] >= pivot { Some((pivot, "stop")) } else { None };
        let Some((px, kind)) = fill else { t += 1; continue };
        let stop0 = low.max(px * (1.0 - scap));
        if stop0 >= px { t += 1; continue; }
        let risk = px - stop0;
        let (mut stop, mut be) = (stop0, false);
        let mut armed = !arm; // arm: the moving-average exit starts only after a close above the average since entry
        let mut k = j;
        let mut done: Option<(usize, f64, String, usize, bool)> = None; // exit bar, price, reason, signal bar, open
        loop {
            if l[k] <= stop { // stop first (gap -> open)
                // fill_after_open: on an intraday entry bar the open came before the fill, so the stop cannot fill there
                let xp = if o[k] < stop && !(fill_after_open && k == j && kind == "stop") { o[k] } else { stop };
                done = Some((k, xp, if be { "breakeven stop".into() } else { "initial stop".into() }, k, false)); break;
            }
            if hold_mode {
                // verifier-requested variant: the initial stop stays, no breakeven and no 50-day exit; sell at the close `hold` bars after the entry bar
                if k >= j + hold { done = Some((k, c[k], format!("1-month hold: close {} trading days after entry (verifier-requested)", hold), k, false)); break; }
                if k >= to { done = Some((k, c[k], "open".into(), k, true)); break; }
                k += 1; continue;
            }
            if !be && h[k] >= px + bem * risk { be = true; stop = stop.max(px); }
            // the tolerance keeps float noise in the running sum from arming on a tie
            if c[k] > sx[k] * (1.0 + 2e-9) { armed = true; }
            if armed && sx[k].is_finite() && c[k] < sx[k] && k + 1 <= to { done = Some((k + 1, o[k + 1], format!("close below the {}-day average, next open", mxn), k, false)); break; }
            if k >= to { done = Some((k, c[k], "open".into(), k, true)); break; }
            k += 1;
        }
        let (xi, xp, why, sig, open) = done.unwrap();
        out.push(Trade { dir: 1.0, legs: vec![Leg { i: j, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why, entry_kind: if kind == "open" { "close" } else { "limit" }, signal_i: sig, open, exits: vec![] });
        t = xi.max(t + 1);
    }
    out
}

/// 3-C: (pause high, pause low) from the data up to the close of bar t (PDF p.133-134).
fn cheat_setup(h: &[f64], l: &[f64], c: &[f64], v: &[f64], s200: &[f64], v50: &[f64], t: usize) -> Option<(f64, f64)> {
    const PAUSE: usize = 5;
    if t < 221 || !(c[t] > s200[t] && s200[t] > s200[t - 21] && v50[t].is_finite()) { return None; }
    let ib = (t.saturating_sub(225)..=t).fold(t.saturating_sub(225), |b, j| if h[j] >= h[b] { j } else { b });
    let il = (ib..=t).fold(ib, |b, j| if l[j] < l[b] { j } else { b });
    let p = t + 1 - PAUSE;
    if ib + 225 <= t || t - ib < 15 || il >= p || ib >= il { return None; }
    let (top, low) = (h[ib], l[il]);
    let depth = (top - low) / top;
    let before = l[ib.saturating_sub(756)..=ib].iter().cloned().fold(f64::INFINITY, f64::min);
    let ph = h[p..=t].iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let pl = l[p..=t].iter().cloned().fold(f64::INFINITY, f64::min);
    let rec = (ph - low) / (top - low);
    let dry = v[p..=t].iter().sum::<f64>() / PAUSE as f64;
    (top >= 1.25 * before && (0.15..=0.50).contains(&depth) && (1.0 / 3.0..=0.5).contains(&rec) && (ph - pl) / ph <= 0.10 && dry < v50[t]).then_some((ph, pl))
}

/// Power play: (flag high, flag low) from the data up to the close of bar t (PDF p.140).
fn power_setup(h: &[f64], l: &[f64], v: &[f64], t: usize) -> Option<(f64, f64)> {
    if t < 160 { return None; }
    let p = (t - 70..=t).fold(t - 70, |b, j| if h[j] >= h[b] { j } else { b });
    if !(10..=30).contains(&(t - p)) { return None; }
    let il = (p - 39..=p).fold(p - 39, |b, j| if l[j] < l[b] { j } else { b });
    let range = |a: usize, b: usize| h[a..=b].iter().cloned().fold(f64::NEG_INFINITY, f64::max) - l[a..=b].iter().cloned().fold(f64::INFINITY, f64::min);
    let low = l[p + 1..=t].iter().cloned().fold(f64::INFINITY, f64::min);
    let (top, depth, mid) = (h[p], (h[p] - low) / h[p], p + (t - p) / 2);
    let mean = |w: &[f64]| w.iter().sum::<f64>() / w.len() as f64;
    (l[il] > 0.0 && top >= 2.0 * l[il] && mean(&v[il..=p]) > mean(&v[il - 50..il]) && depth <= 0.20 && (depth <= 0.10 || range(mid + 1, t) < range(p + 1, mid))).then_some((top, low))
}

/// The two Champion cards (R4 #1341). Stocks only; a missing volume figure fails the volume test.
fn champion(x: &Ctx, from: usize, to: usize, power: bool) -> Vec<Trade> {
    if x.native_market.is_none() || !x.has_volume || to >= x.r.len() || from >= to { return vec![]; }
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let (s50, s200, v50) = (sma_v(&x.c, 50), sma_v(&x.c, 200), sma_v(&v, 50));
    let setup = |t: usize| if power { power_setup(&x.h, &x.l, &v, t) } else { cheat_setup(&x.h, &x.l, &x.c, &v, &s200, &v50, t) };
    // a close equal to the average is not "below" it: keep float noise in the running sum from deciding a tie
    let exit_ma: Vec<f64> = s50.iter().map(|m| m * (1.0 - 1e-9)).collect();
    pivot_trades(x, from, to, setup, 0.05, 0.10, 3.0, 50, &exit_ma, false, 0, true, !power)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    match id { "mmw_vcp" => Some(vcp(x, from, to, p)), "mmc_3c_cheat" => Some(champion(x, from, to, false)), "mmc_power_play" => Some(champion(x, from, to, true)), _ => None }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Q495: the zigzag on a hand-made path (high = low = price): base high 100, a 20% decline to 80, a rally to 92, a 9.1% decline to 83.6,
    /// then a rally: two confirmed contractions (100 -> 80, 92 -> 83.6), recovering from the last low.
    #[test]
    fn zigzag_finds_the_two_contractions_of_a_hand_made_base() {
        let p = [100.0, 95.0, 90.0, 85.0, 80.0, 84.0, 88.0, 92.0, 88.0, 86.0, 83.6, 86.5];
        let (pairs, up, cand) = contractions(&p, &p, 0, p.len() - 1, 0.03);
        assert!(up);
        assert_eq!(pairs.len(), 2);
        assert_eq!((pairs[0].hi, pairs[0].hp, pairs[0].lp), (0, 100.0, 80.0));
        assert_eq!((pairs[1].hi, pairs[1].hp, pairs[1].lp), (7, 92.0, 83.6));
        assert_eq!(cand, 86.5);
        let d: Vec<f64> = pairs.iter().map(|q| (q.hp - q.lp) / q.hp).collect();
        assert!((d[0] - 0.20).abs() < 1e-12 && (d[1] - 8.4 / 92.0).abs() < 1e-12 && d[1] <= 0.75 * d[0]);
    }
    /// Flat 50 for 100 bars, rise to 100, fall to 60 (40%), recover to 76, five quiet bars 72-76: pause high = 0.4 of the dec‍line.
    #[test]
    fn a_quiet_pause_two_fifths_up_a_cup_is_a_3c_and_loud_volume_is_not() {
        let mut c: Vec<f64> = vec![50.0; 100];
        c.extend((1..=150).map(|i| 50.0 + 50.0 * i as f64 / 150.0)); // peak 100 at bar 249
        c.extend((1..=30).map(|i| 100.0 - 40.0 * i as f64 / 30.0)); // low 60 at bar 279
        c.extend((1..=10).map(|i| 60.0 + 1.4 * i as f64));
        c.extend([74.0, 73.0, 72.0, 74.0, 76.0]);
        let t = c.len() - 1;
        let s200 = sma_v(&c, 200);
        let mut v = vec![1000.0; c.len()];
        v[t - 4..].iter_mut().for_each(|x| *x = 400.0);
        // 200-day average is below the close and rising on this path
        assert_eq!(cheat_setup(&c, &c, &c, &v, &s200, &sma_v(&v, 50), t), Some((76.0, 72.0)));
        let loud = vec![1000.0; c.len()];
        assert_eq!(cheat_setup(&c, &c, &c, &loud, &s200, &sma_v(&loud, 50), t), None);
    }
    #[test]
    fn a_doubling_on_volume_then_a_shallow_flag_is_a_power_play() {
        let mut c: Vec<f64> = vec![10.0; 150];
        c.extend((1..=20).map(|i| 10.0 + 0.6 * i as f64)); // 22 at bar 169
        c.extend([20.5; 11]);
        c.push(21.0);
        let t = c.len() - 1;
        let mut v = vec![100.0; c.len()];
        v[150..170].iter_mut().for_each(|x| *x = 500.0);
        assert_eq!(power_setup(&c, &c, &v, t), Some((22.0, 20.5)));
        let flat = vec![100.0; c.len()];
        assert_eq!(power_setup(&c, &c, &flat, t), None);
    }
    #[test]
    fn the_champion_cheat_is_live_and_the_power_play_is_held() {
        let st = |id| catalogue().into_iter().find(|d| d.id == id).unwrap().status;
        assert!(matches!(st("mmc_3c_cheat"), Status::Live) && matches!(st("mmc_power_play"), Status::NotTestable(_)));
    }
    #[test]
    fn the_card_is_live_needs_volume_on_stocks_and_exempts_the_index_variant() { // Q506: volume stays required for stocks (readiness gate unchanged); an index or ETF context is exempt
        let d = catalogue().into_iter().find(|d| d.id == "mmw_vcp").unwrap();
        assert!(matches!(d.status, Status::Live) && d.needs_volume);
        assert!(volume_gate_exempt("mmw_vcp", false) && !volume_gate_exempt("mmw_vcp", true) && !volume_gate_exempt("mmw_trend_template", false));
        assert_eq!(params("mmw_vcp").unwrap().len(), 17);
    }
}

// Instrument admission (user request 1 Dec 2026, R4 #445, loop.md 0j): the VCP also runs on an actual index or ETF, as a labelled variant.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="wizard" && def.id=="mmw_vcp",
    label: "Minervini applies the Volatility Contraction Pattern to individual stocks; the run on an index or ETF (US and India) is a labelled variant requested by the user (1 Dec 2026), not the author's test: criterion 8 is off, the volume condition is skipped where the index holds no volume.",
    basis: "Minervini, Trade Like a Stock Market Wizard, Ch.10 (p.189-258), Ch.5 Trend Template (p.79), Ch.12-13 stops (p.269-316): the rule runs on actual stocks (US S&P 500 and NSE Nifty 50 baskets; benchmark SPX or NIFTY 50) and, as a labelled variant by user request (R4 #445), on an actual index or ETF with criterion 8 off and the volume condition used only where the instrument holds volume; long only, daily bars; a LABELLED ADAPTATION of an eye-read pattern (R4 #340, loop.md 0j); UNVERIFIED",
};
