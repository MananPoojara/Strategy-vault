//! Kevin Butler, "The Double Thrust Trading System" (Logical Trades eBook), pdf pp.19-21 (pull back 25-50 percent of the thrust), 24-27 (volume), 32-41 (reversal and entry),
//! 43-48 (stop, trail, exit), 57-58 (rule summary), worked through on Microsoft pp.48-54; catalogue book D055274, audit report authors/catalog-1214/audit-reads/reports/D055274.md.
//! Book id `dthrust`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/dthrust_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["dthrust_pb"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The thrust is found without a swing detector: for an up thrust the peak is the highest high of the last 20 bars before the reversal (the latest on a tie) and the trough is the lowest low of the 20 bars ending at the peak, so only bars up to the reversal day are used; the 20 is ours (the book gives no swing size), a parameter. (2) 'Noticeably lower' pull-back volume = the mean volume of the pull-back days below the mean volume of the thrust days (trough to peak), with no extra factor. (3) The reversal volume test is the reversal day's volume above the mean pull-back volume (the book also allows rising volume over several days, p.57; not coded). (4) The pull-back must reach 25 percent of the thrust and stay within 50 percent of it, strictly; the book's 'very close still qualifies' (p.22) is not applied; the pull back is the days after the peak up to the day before the reversal (up to two days before it for the two-day trigger). A pull-back day is a down candle for an up thrust (close below open; an up candle for a down thrust) and a reversal day an up candle (close above open), as the book's 'movement opposite the pull back' (pp.32-33); the thrust size is the peak's high minus the trough's low (p.20: 72.125 - 60.375 = 11.75). There is no minimum thrust size: any positive thrust whose pull back lands in the 25-50 percent band qualifies (the book gives none). The setup, the entry at the next open, a stop placed the 5-day average daily range (high minus low) below the signal day's close, trailed to the highest close since entry minus that same distance, measured once over the 5 days up to the signal day and fixed for the trade (p.43-44, R4 #953), and the exit by that stop alone are the book's (pp.43-48, 57-58); the stop is live from the entry bar and fills at its level or at the open if gapped through. One position at a time. Mechanical conventions, labelled and not counted (R4 #479, #404): on a tie the peak is the latest bar and the trough the first; signals start after 2 x 20 + 3 bars of history; a signal day is allowed on the exit bar's close at the earliest (the entry is the next open); no costs. The book's discretionary early exits (p.54-55) and its broad-market context (ch.5) are not coded. Shorts mirror the longs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "dthrust_pb", name: "Butler Double Thrust: a 25-50% pull back on lighter volume, a reversal day on heavier volume, next-open entry, trailing stop of the 5-day average range", group: "The Double Thrust Trading System (pp.19-58)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: true, needs_vix: false, needs_series: &[], book: "dthrust", rules: &[
            "F|\"the pull back retraces 25%-50% of the thrust distance\" on \"noticeably lower\" volume than the thrust (pp.19-21, 24, 57)",
            "E|reversal: \"Two consecutive days of movement, opposite the direction of the pull back, where the final closing price exceeds the opening price of the last pull back day... OR a single day of movement, opposite the direction of the pull back, where the distance is equal to or greater than twice the distance of the last pull back day\", on higher volume than the pull back; \"enter a position at market open the next day\" (pp.32-41, 57-58)",
            "X|stop = the average daily distance of the last 5 days below the signal day's close, moved each day to the highest close minus that same fixed distance and never against the trade; \"allow the price action to close the trade by hitting the stop loss\" (pp.43-48, 58)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "dthrust_pb").then_some(("dthrust_pb", "Butler Double Thrust", "pull back 25-50%, reversal, ADR trail"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("swing", "Bars searched for the peak and for the trough (20)", 20., 5., 100., 1.), p("adr", "Days in the average daily range for the stop (5)", 5., 2., 30., 1.),
        p("lo", "Smallest pull back, share of the thrust (0.25)", 0.25, 0.05, 0.5, 0.05), p("hi", "Largest pull back, share of the thrust (0.5)", 0.5, 0.3, 0.9, 0.05)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() || !x.has_volume { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, na, lo, hi) = (g("swing").round().max(5.) as usize, g("adr").round().max(2.) as usize, g("lo"), g("hi"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let v: Vec<f64> = x.r.iter().map(|r| r.volume.unwrap_or(f64::NAN)).collect();
    let ar = |d: usize| (d + 1 - na..=d).map(|j| h[j] - l[j]).sum::<f64>() / na as f64;
    let mean = |a: usize, b: usize| v[a..=b].iter().sum::<f64>() / (b - a + 1) as f64;
    // the setup on signal day t for direction d (1 = up thrust, then pull back down, then reversal up); mirrored for -1
    let setup = |t: usize, d: f64| -> bool {
        let up = d > 0.;
        let rev = |j: usize| if up { c[j] > o[j] } else { c[j] < o[j] };          // a day moving opposite the pull back
        let pbd = |j: usize| if up { c[j] < o[j] } else { c[j] > o[j] };           // a pull-back day
        let dist = |j: usize| (c[j] - o[j]).abs();
        let two = rev(t) && rev(t - 1) && pbd(t - 2) && (if up { c[t] > o[t - 2] } else { c[t] < o[t - 2] });
        let one = rev(t) && pbd(t - 1) && dist(t) >= 2. * dist(t - 1);
        if !two && !one { return false; }
        let pe = if two { t - 2 } else { t - 1 }; // last pull-back day
        // peak (up) = highest high of the last n bars before the reversal, latest on a tie, and it must leave at least one pull-back day
        let (pk, tr);
        if up {
            pk = (t - n..pe).fold(t - n, |b, j| if h[j] >= h[b] { j } else { b });
            if pk >= pe { return false; }
            tr = (pk + 1 - n..pk).fold(pk + 1 - n, |b, j| if l[j] < l[b] { j } else { b });
        } else {
            pk = (t - n..pe).fold(t - n, |b, j| if l[j] <= l[b] { j } else { b });
            if pk >= pe { return false; }
            tr = (pk + 1 - n..pk).fold(pk + 1 - n, |b, j| if h[j] > h[b] { j } else { b });
        }
        let thr = if up { h[pk] - l[tr] } else { h[tr] - l[pk] };
        if !(thr > 0.) { return false; }
        let (a, b) = (pk + 1, pe);
        let ok = if up {
            let m = (a..=b).map(|j| l[j]).fold(f64::MAX, f64::min);
            m <= h[pk] - lo * thr && m >= h[pk] - hi * thr
        } else {
            let m = (a..=b).map(|j| h[j]).fold(f64::MIN, f64::max);
            m >= l[pk] + lo * thr && m <= l[pk] + hi * thr
        };
        if !ok { return false; }
        let (tv, pv) = (mean(tr.min(pk), pk), mean(a, b));
        pv < tv && v[t] > pv
    };
    let mut out = vec![];
    let mut free = 0usize; // first signal day allowed (the day after an exit's bar at the earliest)
    let first = (n + na).max(2 * n + 3);
    let mut t = from.max(first);
    while t < to {
        if t < free { t += 1; continue; }
        let d = if setup(t, 1.) { 1. } else if setup(t, -1.) { -1. } else { t += 1; continue };
        let e = t + 1;
        let ep = o[e];
        let a = ar(t); // measured once, fixed for the trade (p.44, R4 #953)
        let mut stop = c[t] - d * a;
        let mut xi = None;
        let mut hc = if d > 0. { f64::MIN } else { f64::MAX };
        for k in e..=to {
            let hit = if d > 0. { l[k] <= stop || o[k] <= stop } else { h[k] >= stop || o[k] >= stop };
            if hit {
                let gap = if d > 0. { o[k] <= stop } else { o[k] >= stop };
                out.push(mk(d, e, ep, "open", k, if gap { o[k] } else { stop }, "stop", false, t));
                xi = Some(k); break;
            }
            hc = if d > 0. { hc.max(c[k]) } else { hc.min(c[k]) };
            let ns = hc - d * a;
            if (d > 0. && ns > stop) || (d < 0. && ns < stop) { stop = ns; }
        }
        match xi {
            Some(k) => { free = k; t = k.max(t + 1); }
            None => { out.push(mk(d, e, ep, "open", to, c[to], "open", true, t)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn enters_after_a_pull_back_and_trails_the_stop() {
        let mut st = 5u64;
        let r: Vec<Row> = (0..4000).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64;
            let f = i as f64; let c = 100. + 12. * (f / 9.).sin() + 3. * (u - 0.5); let w = 0.5 + 1.5 * u;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + (0.5 - u) * 2., high: c + w + 1., low: c - w - 1., close: c, volume: Some(1000. + 800. * ((f / 4.).cos() + u)) } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("dthrust_pb", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert!(z.exit_i >= z.legs[0].i && z.legs[0].i == z.signal_i + 1); }
        assert!(run("dthrust_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "dthrust" && reviewed(def.id),
    label: "Butler works the rule on US stocks (Microsoft) on daily bars and allows shorter bars; it runs on stocks, indices and ETFs with volume, US and India.",
    basis: "Kevin Butler, The Double Thrust Trading System, pp.19-58; independent check authors/catalog-1214/K2w/dthrust_ref.py",
};
