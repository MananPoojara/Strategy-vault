//! R4 #929 (lane K6): a window ending on a bar where an order / exit is already known keeps that trade.
//! Property, one card per loop shape, on a fixed random walk: cut the window at every bar and compare with the long run.
use crate::books::*;
use crate::connors::{Ctx, Params, Trade};
use crate::Row;

fn civil(z: i64) -> (i64, i64, i64) { // days since 1970-01-01 -> (y, m, d)
    let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

fn walk_rows(seed: u64, n: usize) -> Vec<Row> {
    let mut s = seed;
    let mut rnd = move || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as f64 / (1u64 << 31) as f64 };
    let (mut c, mut day, mut out) = (100.0f64, 0i64, vec![]);
    while out.len() < n {
        day += 1;
        if day % 7 == 2 || day % 7 == 3 { continue; } // 1970-01-03/04 are a weekend
        let (y, m, d) = civil(day);
        let o = c * (1.0 + 0.02 * (rnd() - 0.5));
        c = o * (1.0 + 0.04 * (rnd() - 0.5));
        out.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: o, high: o.max(c) * (1.0 + 0.012 * rnd()), low: o.min(c) * (1.0 - 0.012 * rnd()), close: c, volume: Some(1000.0) });
    }
    out
}

#[test]
fn a_window_ending_on_a_known_fill_or_exit_keeps_the_trade() {
    type Run = fn(&str, &Ctx, usize, usize, &Params) -> Option<Vec<Trade>>;
    let cards: &[(Run, &str)] = &[
        (jbudt::run, "jbudt_gap_split"), (jbudt::run, "jbudt_tb16_mom"), (tdperl::run, "tdperl_tdline_long"), 
        (rgtsec::run, "rgt_ma3"), (svmws::run, "svmws_200d_gordon"), (acbff::run, "acbff_cup_3day"), (kfgei::run, "kfgei_sys_e"), (kfgei::run, "kfgei_uc"),
        (atm03::run, "atm03_tpe_ls"), (ftm::run, "ftm_mt_macd"), (fsi23::run, "fsi23_rsi23"), (epfpp::run, "epfpp_fxed_trend"), (jfeot::run, "jfeot_sar"),
        (dbnotp::run, "dbnotp_abc_index"), (agmev::run, "agmev_sksd"), (balmm::run, "balmm_dual_ma"), (scnbps::run, "scnbps_cross"),
        (kftsm::run, "kftsm_parabolic"), (wdgig::run, "wdgig_swing25"), (wdgig::run, "wdgig_pct3"), (jbtifm::run, "jbtifm_2000st"),
        (kbttm::run, "kbttm_ath_breakout"), (slct::run, "slct_ct_formula"), (jbid::run, "jbid_inside_day"), (fpjis::run, "fpjis_key_ma1"),
        (slmma::run, "slmma_delphic"), (djcs::run, "djcs_pct_reversal"), (cspr::run, "cspr_t2n_filter"), (dgtmp::run, "dgtmp_spring"),
        (gtpsm::run, "gtpsm_seventh_day"), (gtpsm::run, "gtpsm_moment_line"), (gtpsm::run, "gtpsm_weekly_three_ma"), (gtpsm::run, "gtpsm_floss"),
        (gtpsm::run, "gtpsm_gap_retest"), (gtpsm::run, "gtpsm_dynamite"), (gtpsm::run, "gtpsm_island"),
        (sasma::run, "sasma_sma_sar"), (tlhf::run, "tlhf_month_outside"), (tpl301::run, "tpl301_three_closes"), (mstt::run, "mstt_konstenius"), (eltfl::run, "eltfl_adx_wake"),
        (kftsm5::run, "kftsm5_force13"), (kftsm5::run, "kftsm5_kurt_fade"), (kftsm5::run, "kftsm5_vwmacd"), (kftsm5::run, "kftsm5_fade_fast"), (kftsm5::run, "kftsm5_stokes_rsi2d"), (kftsm5::run, "kftsm5_ma40_stoch5"),
        (kftsm5::run, "kftsm5_key_reversal"), (kftsm5::run, "kftsm5_inside3"), (kftsm5::run, "kftsm5_star"),
        (kftsm5::run, "kftsm5_kst"), (kftsm5::run, "kftsm5_williams_r"), (kftsm5::run, "kftsm5_williams_mon"),
    ];
    let data: Vec<Vec<Row>> = (1..=4).map(|k| walk_rows(k, 900)).collect();
    let (mut bad, mut empty) = (vec![], vec![]);
    for &(run, id) in cards {
        let mut checked = 0;
        for r in &data {
            let x = Ctx::new(r, r, &[]);
            let (from, last, p) = (300, r.len() - 1, Params::new());
            let full = run(id, &x, from, last, &p).unwrap_or_default();
            for to in from + 100..last {
                let want: Vec<_> = full.iter().filter(|f| {
                    let e = f.legs[0].i;
                    (!f.open && f.exit_i == to && e <= to) || (e == to && f.entry_kind != "close" && id != "agmev_sksd") // sksd fills on the close but is labelled "stop"
                }).collect();
                if want.is_empty() { continue; }
                let cut = run(id, &x, from, to, &p).unwrap_or_default();
                for f in want {
                    checked += 1;
                    let closed = !f.open && f.exit_i == to;
                    if !cut.iter().any(|t| t.dir == f.dir && t.legs[0].i == f.legs[0].i && (!closed || (!t.open && t.exit_i == to))) {
                        bad.push(format!("{id} to={to} entry={} exit={} {} {}", f.legs[0].i, f.exit_i, f.entry_kind, f.reason));
                        break;
                    }
                }
                if bad.iter().filter(|b| b.starts_with(id)).count() >= 2 { break; }
            }
        }
        if checked == 0 { empty.push(id); }
    }
    assert!(bad.is_empty() && empty.is_empty(), "{bad:#?}\nuntested: {empty:?}");
}
