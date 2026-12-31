//! R4 #910: a day that opens at or past a working target exits there, before the stop is tested. For each changed
//! strategy: take a trade on made-up bars, replace a following bar by one that opens far past the target and also runs
//! far through the stop, and require a target fill at that open.
use crate::connors::Ctx;
use crate::Row;
use crate::Params;
fn bars(seed: u64) -> Vec<Row> {
    let mut s = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut u = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % 10_000) as f64 / 10_000.0 };
    let r2 = |v: f64| (v * 10000.0).round() / 10000.0;
    let (mut c, mut out, mut n) = ([100.0_f64, 1.0, 1000.0, 20.0][(seed % 4) as usize], Vec::new(), 10959i64); // 10959 = 2000-01-03, a Monday
    while out.len() < 700 {
        if (n + 3) % 7 < 5 {
            let (g, rg) = if u() < [0.08, 0.2, 0.03, 0.35][(seed / 4 % 4) as usize] { (0.12, [0.12, 0.3][(seed / 16 % 2) as usize]) } else { (0.02, 0.015) };
            let o = r2(c * (1.0 + (u() - 0.5) * g));
            c = r2(o * (1.0 + (u() - 0.5) * 0.03));
            let h = r2(o.max(c) * (1.0 + u() * rg));
            let l = r2(o.min(c) * (1.0 - u() * rg));
            out.push(Row { ticker: "SPY".into(), date: civil(n), open: o, high: h, low: l, close: c, volume: Some(1e6 + (u() * 1e6).floor()) });
        }
        n += 1;
    }
    out
}
const IDS: &[&str] = &["atm10_one_pct", "atm10_rsi_scaleout", "bcec_eight", "bcep_island", "bfmm_mm2_es", "bfmm_mm2_nq", "carrbs_bluesky", "cpab_big_m", "cpab_big_w", "cpab_big_w_early", "cpab_broad_bottom_up", "cpab_hs_bottom_trend", "cpab_hs_top", "etfs_1234", "fgosc_adx_dmi", "fspip_easy_gainer", "ftkss_three_close", "ftm_km_co_limit", "ftm_km_co_open", "ftm_km_hh_limit", "ftm_km_hh_open", "fxmir_ha_ema14", "fxpf_triple", "gursw_atr_retrace", "itatw_macd_ma30_usd", "jbid_inside_day", "jcast_swing", "jcmtt_propulsion", "jslcm_pivot", "kdsfp_inside", "klhpt_rsi_coaster", "kmifx_bb", "lcttr_minor", "lgbat_merc_sag", "mmp1_pullback", "mmp2_bounce", "mmp3_flag", "mmp4_div", "nbabd_breakaway", "nctg_vftt_wheat", "oneils_short_50dma", "osok_ma15_fib_short", "pfpd_breakaway", "pfpd_momentum", "pfpd_rebound", "pfpd_recovery", "rfcfcp_dtdb", "sadak_sysc", "smfx_system2", "ss_holy_grail", "tdperl_setup_long", "tdperl_setup_short", "tdperl_tdline_long", "uptag_pinbar", "vgcp_asc_triangle", "vgcp_busted_down", "vgcp_desc_triangle", "vgcp_double_bottom", "vgcp_rect_prethrowback", "vgcp_rectangle", "vgcp_sym_triangle", "vgcp_triple_bottom", "vgcp_ugly_double_bottom", "vlpbs_buy_setup", "volexp_hvc_break", "wsfc_sao", "wwnc_tbp"];

fn hit(id: &str) -> bool {
    let mut p: Params = super::params(id).unwrap_or_default().iter().map(|d| (d.key.to_string(), d.def)).collect();
    if id.starts_with("itatw") { p.insert("exit".into(), 1.0); } // its fixed-target exit, not the default trail
    let run = |r: &[Row]| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::run(id, &Ctx::new(r, r, &[]), 0, r.len() - 1, &p))).ok().flatten().unwrap_or_default();
    let mut seen = 0;
    for seed in 0..96u64 {
        let base = bars(seed);
        for t in run(&base).iter().take(12) {
            let (e, px) = (t.legs[0].i, t.legs[0].px);
            for (after, k) in [(1, 0.05), (1, 0.15), (1, 0.4), (2, 0.15), (2, 0.4), (4, 0.15), (7, 0.4)] {
                let j = e + after;
                if j >= base.len() || !(px > 0.0) { continue; }
                let o = px * (1.0 + t.dir * k);
                // does bar j, opening at o and reaching `far`, take the trade's target (or its half) at o?
                let fills = |far: f64| {
                    let mut r = base.clone();
                    (r[j].open, r[j].high, r[j].low, r[j].close) = (o, far.max(o), far.min(o), o);
                    run(&r[..(j + 3).min(r.len())]).iter().filter(|u| u.legs[0].i == e && u.dir == t.dir).any(|u| {
                        let why = u.reason.to_lowercase();
                        u.exit_i == j && (u.exit_px - o).abs() < 1e-9 && ["target", "profit", "banked", "objective", "bollinger"].iter().any(|w| why.contains(w))
                            || u.exits.first().map_or(false, |x| x.0 == j && (x.1 - o).abs() < 1e-9 && x.2 < 1.0)
                    })
                };
                if !fills(o * (1.0 + t.dir * 0.001)) { continue; }
                if !fills(px * (1.0 - t.dir * 0.9)) { return false; } // the same open, range now through any stop
                seen += 1;
                if seen == 40 { return true; }
            }
        }
    }
    seen > 0
}

#[test]
fn open_past_target_fills_there_before_the_stop() {
    let missed: Vec<&str> = std::thread::scope(|sc| {
        let jobs: Vec<_> = IDS.chunks(IDS.len() / 6 + 1).map(|c| sc.spawn(move || c.iter().copied().filter(|id| { let h = hit(id); !h }).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    assert!(missed.is_empty(), "no target fill at the open: {missed:?}");
}

fn civil(z: i64) -> String {
    let z = z + 719468;
    let (era, doe) = (z / 146097, z % 146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}

// Cases the generated bars do not reach: one hand-built day each, open past the target, range through the stop.

fn row(ticker: &str, k: usize, (o, h, l, c): (f64, f64, f64, f64), v: f64) -> Row { Row { ticker: ticker.into(), date: format!("2020-{:02}-{:02}", 1 + k / 28, 1 + k % 28), open: o, high: h, low: l, close: c, volume: Some(v) } }
fn rows(ticker: &str, b: &[(f64, f64, f64, f64)]) -> Vec<Row> { b.iter().enumerate().map(|(k, &z)| row(ticker, k, z, 0.0)).collect() }
fn go(id: &str, x: &Ctx) -> Vec<crate::Trade> { super::run(id, x, 0, x.r.len() - 1, &Params::new()).unwrap() }

#[test]
fn bcgs_half_height_target_at_open() {
    // the random bars never make a 90 percent rise after a year without a decline
    let mut b = vec![(10., 10.2, 9.8, 10.); 345];
    b.extend([11., 13., 15., 17., 19.].map(|v: f64| (v - 1., v + 0.5, v - 1., v))); // pole, peak 19.5
    b.extend([(18.5, 19.0, 18.0, 18.4); 6]);
    b.extend([(19., 20., 18.9, 19.8), (20., 20.5, 19.8, 20.2), (30., 30., 5., 6.)]); // breakout, entry, gap over 24.35
    let r = rows("basket:us_sp500:XYZ", &b);
    let t = &go("bcgs_hightight", &Ctx::new(&r, &r, &[]))[0];
    assert_eq!((t.exit_i, t.exit_px, t.reason.as_str()), (b.len() - 1, 30., "target"));
}

#[test]
fn atrio_both_sides() {
    let n = 43;
    let (mut o, mut h, mut l, c) = (vec![100.; n], vec![105.; n], vec![95.; n], vec![100.; n]);
    for t in 37..=40 { h[t] = 100.5; l[t] = 99.5; }
    (h[41], l[41]) = (101., 99.3);
    for (m, open) in [(1i8, 120.), (-1, 80.)] {
        (o[42], h[42], l[42]) = (open, 120., 80.);
        let mode: Vec<i8> = (0..n).map(|t| if t >= 40 { m } else { 0 }).collect();
        let t = &super::atrio::sim(&o, &h, &l, &c, &mode, 30, n - 1)[0];
        assert_eq!((t.exit_i, t.exit_px, t.reason.as_str()), (42, open, "target"));
    }
}

#[test]
fn dwsr_half_at_open() {
    let mut r: Vec<Row> = (0..260).map(|k| row("T", k, (20., 20.5, 19.5, 20.), 1e6)).collect();
    r.push(row("T", 260, (20., 23., 19.8, 22.8), 2e7)); // signal
    r.push(row("T", 261, (22., 23.5, 21.9, 23.), 1e6)); // entry at 23.01
    r.push(row("T", 262, (30., 30., 15., 16.), 1e6));
    let t = &go("dwsr_stock_rocket", &Ctx::new(&r, &r, &[]))[0];
    assert_eq!(t.exits[0], (262, 30., 0.5));
}

#[test]
fn gartley_target_at_open() {
    let mids = [104., 102., 101., 100.1, 103., 106., 109.9, 108., 106., 105.1, 106., 107., 108., 106., 104.5, 103.1, 103.6, 104.5];
    let mut b: Vec<_> = mids.iter().map(|&m: &f64| (m, m + 0.1, m - 0.1, m)).collect();
    b.push((112., 112., 90., 95.));
    let r = rows("T", &b);
    let t = &go("tfcyu_gartley", &Ctx::new(&r, &r, &[]))[0];
    assert_eq!((t.exit_px, t.reason.as_str()), (112., "target A"));
}

#[test]
fn msgma_daily_target_at_open() {
    // USD/JPY bars quoted as the yen future (100 / price, high and low swap): bear day, short at 100, stop 101.4, target 99.3
    let q = |(o, h, l, c): (f64, f64, f64, f64)| (100. / o, 100. / l, 100. / h, 100. / c);
    let b: Vec<_> = [(101., 101.4, 99.9, 100.), (100., 100.2, 99.8, 99.9), (99., 102., 98.5, 98.8)].into_iter().map(q).collect();
    let r = rows("Japanese Yen (Norgate &6J)", &b);
    let mut x = Ctx::new(&r, &r, &[]);
    for (k, f) in [("Open", 0), ("High", 1), ("Low", 2), ("Close", 3)] { x.extra.insert(format!("RAW.{k}"), b.iter().map(|z| [z.0, z.1, z.2, z.3][f]).collect()); }
    let t = &go("msgma_good_morning_asia", &x)[0];
    assert_eq!(t.reason, "target");
    assert!((t.exit_px - 100. / 99.).abs() < 1e-9);
}

type Min = (u16, f64, f64, f64, f64); // minute of day, open, high, low, close
fn m1(t: u16, o: f64, h: f64, l: f64) -> Min { (t, o, h, l, o) }

/// A temporary minute file of `days`; `fut` = the futures layout (with volume and open interest).
fn minutes(name: &str, days: &[(&str, &[Min])], fut: bool) -> &'static crate::intraday::Minutes {
    let dir = std::env::temp_dir().join(format!("obt-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close,Volume,OI\n"), String::from("Date,offset,bytes\n"));
    for (d, bars) in days {
        let start = body.len();
        for (t, o, h, l, c) in *bars { body.push_str(&format!("{d},{:02}:{:02},{o},{h},{l},{c},1,1\n", t / 60, t % 60)); }
        idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
    }
    let file = dir.join("T.m1.csv");
    std::fs::write(&file, &body).unwrap();
    std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
    let m = if fut { crate::intraday::Minutes::scan_fut(file.to_str().unwrap()) } else { crate::intraday::Minutes::load(dir.to_str().unwrap(), "T") };
    Box::leak(Box::new(m.unwrap()))
}

#[test]
fn awsw_minute_target_at_open() {
    let r = rows("SPY", &[(100., 101., 99., 100.); 4]);
    let mut x = Ctx::new(&r, &r, &[]);
    x.extra.insert("DJ_INDUSTRIAL".into(), vec![100., 102., 102., 102.]);
    x.minutes = Some(minutes("awsw", &[(&r[2].date, &[m1(570, 99., 99.1, 98.9), m1(571, 105., 105., 90.)])], false));
    let t = &go("awsw_20pt", &x)[0];
    assert_eq!((t.exit_px, t.reason.as_str()), (105., "target"));
}

#[test]
fn bbfd_minute_target_at_open() {
    let r = rows("SPY", &[(100., 101., 99., 100.); 2]);
    let mut x = Ctx::new(&r, &r, &[]);
    x.minutes = Some(minutes("bbfd", &[(&r[0].date, &[m1(810, 100., 100.5, 99.9), m1(840, 101., 101., 101.), m1(845, 150., 150., 50.), m1(870, 100., 100., 100.)])], false));
    let t = &go("bbttw_fast_dance", &x)[0];
    assert_eq!((t.exit_px, t.reason.as_str()), (150., "target"));
}

#[test]
fn jcmtr_minute_target_at_open() {
    let mut m: Vec<Min> = (0..14).map(|k| (570 + k, 100., 101., 99., 100.)).collect();
    m.extend((14..17).map(|k| (570 + k, 95.2, 96., 95., 95.2))); // %K under 20 three times
    m.push((587, 95.2, 98., 95.2, 98.)); // back over 20: long at the next open, target 101
    m.push(m1(588, 98., 98., 98.));
    m.push(m1(589, 110., 110., 80.));
    let r = rows("SPY", &[(90., 90., 90., 90.); 2]);
    let mut x = Ctx::new(&r, &r, &[]);
    x.minutes = Some(minutes("jcmtr", &[(&r[1].date, &m)], false));
    let t = &go("jcmtr_stoch_reversal", &x)[0];
    assert_eq!((t.exit_px, t.reason.as_str()), (110., "target"));
}

#[test]
fn mbpb_minute_target_at_open() {
    let up = (0..16).map(|k| 100. + 0.01 * k as f64);
    let down = (1..12).map(|k| 100.15 - 0.02 * k as f64);
    let mut m: Vec<Min> = up.chain(down).enumerate().map(|(k, c)| (570 + 5 * k as u16, c, c, c, c)).collect();
    let r = rows("SPY", &[(100., 101., 99., 100.); 2]);
    let run = |name: &str, m: &[Min]| { let mut x = Ctx::new(&r, &r, &[]); x.minutes = Some(minutes(name, &[(&r[1].date, m)], false)); go("mbpb_balance", &x) };
    let ep = run("mbpb0", &m)[0].legs[0].px;
    let k = m.iter().rposition(|z| z.4 == ep).unwrap() + 1;
    m[k] = m1(m[k].0, ep - 2., 105., ep - 3.); // short: opens under the target, then runs through the stop
    let t = &run("mbpb1", &m)[0];
    assert_eq!(t.exit_px, ep - 2.);
    assert!(t.reason.ends_with("target"));
}

#[test]
fn pvbs_minute_target_at_open() {
    let r = rows("SPY", &[(100., 101., 99., 100.); 2]);
    let mut x = Ctx::new(&r, &r, &[]);
    x.fut = Some(minutes("pvbs", &[(&r[0].date, &[m1(570, 100., 101., 99.)]), (&r[1].date, &[(570, 100., 101.5, 100., 101.5), m1(575, 110., 110., 90.)])], true));
    let t = &go("pvbs_cam_h4", &x)[0];
    assert_eq!((t.exit_px, t.reason.as_str()), (110., "target H5/L5"));
}

#[test]
fn atm10_futures_minute_target_at_open() {
    let r = rows("NIFTY", &[(100., 101., 99., 100.); 3]);
    let mut x = Ctx::new(&r, &r, &[]);
    // day 1 closes and lows more than 1 % under day 0: bought at 98; day 2 opens past the target and then trades through the stop
    x.fut = Some(minutes("atm10", &[(&r[0].date, &[m1(570, 100., 101., 99.)]), (&r[1].date, &[m1(570, 98., 98.5, 97.5)]), (&r[2].date, &[m1(570, 110., 110., 90.)])], true));
    let t = &go("atm10_fut_one_pct", &x)[0];
    assert_eq!(t.exit_px, 110.);
    assert!(t.reason.ends_with("target"));
}
