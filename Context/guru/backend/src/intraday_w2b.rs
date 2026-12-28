//! Intraday wave 2b (claude/intraday-w2b, 2026-10-29): more same-day rules on real 1-minute bars.
//! Shared by the book modules converted in this wave; reuses src/intraday.rs (first_touch, stop_entry_day) unchanged.
use crate::connors::Ctx;
use crate::intraday::{fill_px, touched, Bar1, Level};

/// NIFTY 50 minutes from this date have bad closing minutes in the source (frozen 15:15-15:19 bars, then a spike outside
/// NSE's official day range; data-verification-20261027): such days are not used, so they make no minute-path trade.
pub const NIFTY_BAD_FROM: &str = "2026-08-11";

/// The day's 1-minute bars for bar i, or None (no minutes loaded, day excluded by the cleaner, or a rejected NIFTY 50 day).
pub fn day(x: &Ctx, i: usize) -> Option<Vec<Bar1>> {
    let m = full_day(x, i)?;
    // R4 #1096: on an excluded-minute day orders are walked from the late minute only
    Some(if crate::intraday::forced(i) { crate::intraday::from_entry(&m, crate::intraday::late_bar(i)).to_vec() } else { m })
}

/// Every minute of the day, for levels, ranges, bars and indicators (R4 #1111 (1)); a walk over these skips the minutes before `late_bar`.
pub fn full_day(x: &Ctx, i: usize) -> Option<Vec<Bar1>> {
    let r = x.r.get(i)?;
    if r.ticker == "NIFTY 50" && r.date.as_str() >= NIFTY_BAD_FROM && !crate::fut1::active() { return None; } // Q536: the rejection is of the cash-index minutes, not of the futures
    x.minutes?.day(&r.date)
}

/// Rules converted to the minute path in this wave that run on all four minute tickers (SPY, SPX, NIFTY 50, NIFTYBANK).
pub const IDS: &[&str] = &["hfm_news", "hfm_news_long", "hfm_news_short", "lgvp_volpat", "mhp_ftse_12_20041015",
    "mhp_ftse_3_20040804", "putg_inside_day", "utz_zones", "jross40_bars", "outsider_ema9", "fcarrot_scalper", "ifp_es30", "trong_120_60", "stafn_orb6", "sbank_hl", "ftrut_atr_open", "mcsem_pdr", "ptsys_macd_stoch", "hgrail_bracket"];
/// Rules whose levels are the book's fixed S&P points: SPX only (the same SPX-literal reading as wave 1).
pub const SPX: &[&str] = &["bab80_daytrade", "jbcdt_gap_go", "jkbwts_saidenberg30", "upg18_traders_dream"];
/// Rules that exist only on the minute path (no daily-bar fallback), so they carry no `path` parameter.
pub const MINUTE_ONLY: &[&str] = &["utz_zones", "jross40_bars", "outsider_ema9", "fcarrot_scalper", "ifp_es30", "trong_120_60", "stafn_orb6", "sbank_hl", "ftrut_atr_open", "mcsem_pdr", "ptsys_macd_stoch", "hgrail_bracket"];
/// Q424 cards whose constants are NSE-clock / NIFTY-scaled (session 09:15-15:30, percentages of the price): NIFTY 50 and NIFTYBANK only (REV-1127g M1).
pub const INDIA_ONLY: &[&str] = &["fcarrot_scalper", "ifp_es30", "trong_120_60", "stafn_orb6", "sbank_hl", "ftrut_atr_open", "mcsem_pdr", "ptsys_macd_stoch"];
pub fn india_only(id: &str) -> bool { INDIA_ONLY.contains(&id) }
pub fn id(id: &str) -> bool { IDS.contains(&id) || SPX.contains(&id) }
pub fn spx_id(id: &str) -> bool { SPX.contains(&id) }
pub fn book(b: &str) -> bool { matches!(b, "hfm" | "lgvp" | "mhpst" | "putg" | "bab80" | "jbcdt" | "jkbwts" | "upg18" | "utz" | "jross40" | "outsider" | "fcarrot" | "ifp" | "trong" | "stafn" | "sbank" | "ftrut" | "mcsem" | "ptsys" | "hgrail") }

/// Position exits on the minutes from `from`: the first of `levels` touched (stop or limit), at the level or the minute's
/// open when it opened through it. Two levels in one minute without opening through exactly one [convention]: the level
/// nearer the minute's open came first (the TradeStation bar path, applied to the minute). Returns (level k, bar, fill, ambiguous).
pub fn first_exit(b: &[Bar1], from: usize, levels: &[Level]) -> Option<(usize, usize, f64, bool)> {
    use crate::intraday::{first_touch, Touch};
    match first_touch(b, from, levels) {
        Touch::Hit { k, bar, px } => Some((k, bar, px, false)),
        Touch::Ambiguous { bar } => {
            let z = &b[bar];
            let k = (0..levels.len()).filter(|&k| touched(z, levels[k]))
                .min_by(|&a, &c| (levels[a].px - z.o).abs().total_cmp(&(levels[c].px - z.o).abs()))?;
            Some((k, bar, fill_px(z, levels[k]), true))
        }
        Touch::None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connors::Ctx;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    #[test]
    fn first_exit_nearer_level_in_one_minute() {
        let lv = [Level { up: true, px: 102.0 }, Level { up: false, px: 99.0 }];
        let v = [b(0, 100.0, 101.0, 99.5, 100.5), b(1, 100.5, 102.5, 98.0, 100.0)];
        assert_eq!(first_exit(&v, 0, &lv), Some((0, 1, 102.0, true))); // 102 is 1.5 from the open, 99 is 1.5 too -> first listed
        let w = [b(0, 101.5, 102.5, 98.0, 100.0)];
        assert_eq!(first_exit(&w, 0, &lv), Some((0, 0, 102.0, true)));
        let z = [b(0, 99.2, 102.5, 98.0, 100.0)];
        assert_eq!(first_exit(&z, 0, &lv), Some((1, 0, 99.0, true)));
        assert_eq!(first_exit(&z, 1, &lv), None);
    }
    fn minutes(name: &str, days: &[(&str, &[&str])]) -> &'static crate::intraday::Minutes {
        let dir = std::env::temp_dir().join(format!("w2b{name}{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in days {
            let start = body.len();
            for l in *lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap()))
    }
    fn row(d: &str, o: f64, h: f64, l: f64, c: f64) -> crate::Row { crate::Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn sbank_last_entry_is_the_clock_1445() { // R4 #662: a 2009 (09:55), a 2010 (09:00) and a late-start (09:19) day
        for (date, open, touch, trades) in [("2009-03-02", "09:55", "14:44", 1), ("2009-03-02", "09:55", "14:45", 0),
                                            ("2010-03-02", "09:00", "14:44", 1), ("2011-03-02", "09:19", "14:45", 0)] {
            let r = vec![row("2009-03-01", 100., 100., 100., 100.), row(date, 101., 103., 100., 102.)];
            let mut x = Ctx::new(&r, &r, &[]);
            let (a, t) = (format!("{open},101,102,101,101"), format!("{touch},101,103,101,102"));
            x.minutes = Some(minutes(&format!("sb{}{}", &open[..2], &touch[3..]), &[("2009-03-01", &["09:55,100,100,100,100"]), (date, &[&a, &t])]));
            let got = crate::books::sbank::run("sbank_hl", &x, 0, 1, &crate::connors::Params::new()).unwrap();
            assert_eq!(got.len(), trades, "{date} {open} {touch}");
        }
    }
    fn nifty(d: &str, o: f64, h: f64, l: f64, c: f64) -> crate::Row { crate::Row { ticker: "NIFTY 50".into(), ..row(d, o, h, l, c) } } // Indian session clock
    #[test]
    fn sbank_first_bar_is_counted_from_the_session_open() { // R4 #662 (2): 2009, 2010 and a late-start day (no first bar, no trade)
        for (date, first, touch, trades) in [("2009-03-02", "09:55", "10:30", 1), ("2010-03-02", "09:00", "09:40", 1), ("2011-03-02", "11:00", "11:40", 0)] {
            let r = vec![nifty("2009-03-01", 100., 100., 100., 100.), nifty(date, 101., 103., 100., 102.)];
            let mut x = Ctx::new(&r, &r, &[]);
            let (a, t) = (format!("{first},101,102,101,101"), format!("{touch},101,103,101,102"));
            x.minutes = Some(minutes(&format!("sbg{}", &first[..2]), &[("2009-03-01", &["09:55,100,100,100,100"]), (date, &[&a, &t])]));
            let got = crate::books::sbank::run("sbank_hl", &x, 0, 1, &crate::connors::Params::new()).unwrap();
            assert_eq!(got.len(), trades, "{date}");
        }
    }
    #[test]
    fn late_start_ftrut() { // R4 #683 (4): the three late_start tests fail when the grid starts at the first held minute
        let p = crate::connors::Params::new();
        // 09:17 and 09:20 are different 5-minute candles from 09:15, so the order placed after the first one fills
        let days: Vec<String> = (1..=12).map(|d| format!("2011-03-{d:02}")).collect();
        let r: Vec<_> = days.iter().map(|d| nifty(d, 100., 110., 90., 100.)).collect();
        let (wide, narrow) = (["09:15,100,110,90,100"], ["09:15,100,101,99,100"]);
        let late = ["09:17,100,100,100,100", "09:20,100,105,100,104"];
        let mut m: Vec<(&str, &[&str])> = days[..10].iter().map(|d| (d.as_str(), &wide[..])).collect();
        m.push((&days[10], &narrow));
        m.push((&days[11], &late));
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("ftlate", &m));
        assert_eq!(crate::books::ftrut::run("ftrut_atr_open", &x, 11, 11, &p).unwrap().len(), 1);
    }
    #[test]
    fn late_start_ifp() {
        let p = crate::connors::Params::new();
        // the day starts 11:00, so its 12:00 candle is past the five entry candles counted from 09:15
        let flat: Vec<String> = (0..12).map(|q| { let m = 555 + 30 * q; format!("{:02}:{:02},100,101,99,100", m / 60, m % 60) }).collect();
        let flat: Vec<&str> = flat.iter().map(String::as_str).collect();
        let late = ["11:00,100,100,100,100", "12:00,100,102,100,102", "14:00,102,102,102,102"];
        let d = ["2011-03-01", "2011-03-02", "2011-03-03", "2011-03-04"];
        let r: Vec<_> = d.iter().map(|d| nifty(d, 100., 110., 99., 100.)).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("ifplate", &[(d[0], &flat), (d[1], &flat), (d[2], &flat), (d[3], &late)]));
        assert_eq!(crate::books::ifp::run("ifp_es30", &x, 0, 3, &p).unwrap().len(), 0);
    }
    #[test]
    fn utz_flat_zone_gives_no_trade_and_the_next_zone_trades() { // R4 #935
        let p = crate::connors::Params::new();
        let r = vec![nifty("2011-03-01", 100., 106., 97., 101.)];
        let mut x = Ctx::new(&r, &r, &[]);
        // zone 1 (09:15) is flat at 100; zone 2 (09:45) moves 97-106; zone 3 (10:15) reaches the short entry 103
        x.minutes = Some(minutes("utzflat", &[("2011-03-01", &["09:20,100,100,100,100", "09:50,100,106,97,100", "10:14,100,100,100,100", "10:20,100,104,100,101", "10:44,101,101,101,101"])]));
        let t = crate::books::utz::run("utz_zones", &x, 0, 0, &p).unwrap();
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 103.0).abs() < 0.06 && t[0].dir == -1.0);
    }
    #[test]
    fn late_start_utz() {
        let p = crate::connors::Params::new();
        // the day starts 09:40; zone 1 is 09:45-10:15, so 09:50 trades the 09:15-09:45 levels
        let r = vec![nifty("2011-03-01", 101., 110., 90., 101.)];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("utzlate", &[("2011-03-01", &["09:40,101,102,100,101", "09:50,101,103,101,102", "10:14,102,102,102,102"])]));
        assert_eq!(crate::books::utz::run("utz_zones", &x, 0, 0, &p).unwrap().len(), 1);
    }
    #[test]
    fn ftrut_gap_day_cut_off_is_the_clock_not_the_candle_count() { // R4 #662 / #672: 2nd held candle, but late on the clock
        let days: Vec<String> = (1..=12).map(|d| format!("2011-03-{d:02}")).collect();
        for (quiet, trades) in [("14:00", 1), ("14:46", 0)] {
            let r: Vec<_> = days.iter().map(|d| nifty(d, 100., 110., 90., 100.)).collect();
            let (mid, wide) = (format!("{quiet},100,100,100,100"), ["09:15,100,110,90,100"]);
            let mut m: Vec<(&str, &[&str])> = days[..10].iter().map(|d| (d.as_str(), &wide[..])).collect();
            let narrow = ["09:15,100,101,99,100"];
            let today = ["09:15,100,100,100,100", mid.as_str(), "15:00,100,105,100,104"];
            m.push((&days[10], &narrow));
            m.push((&days[11], &today));
            let mut x = Ctx::new(&r, &r, &[]);
            x.minutes = Some(minutes(&format!("ft{}", &quiet[3..]), &m));
            let got = crate::books::ftrut::run("ftrut_atr_open", &x, 11, 11, &crate::connors::Params::new()).unwrap();
            assert_eq!(got.len(), trades, "{quiet}");
        }
    }
    #[test]
    fn ifp_gap_day_exits_by_the_clock() { // R4 #662 / #672: the partial 15:15 candle is left out although only 3 candles are held
        let flat: Vec<String> = (0..12).map(|q| { let m = 555 + 30 * q; format!("{:02}:{:02},100,101,99,100", m / 60, m % 60) }).collect();
        let flat: Vec<&str> = flat.iter().map(String::as_str).collect();
        let gap = ["09:15,100,102,100,102", "14:45,103,103,103,103", "15:15,110,110,110,110"];
        let days = ["2011-03-01", "2011-03-02", "2011-03-03", "2011-03-04"];
        let r: Vec<_> = days.iter().map(|d| nifty(d, 100., 110., 99., 100.)).collect();
        let m: Vec<(&str, &[&str])> = vec![(days[0], &flat), (days[1], &flat), (days[2], &flat), (days[3], &gap)];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("ifpgap", &m));
        let got = crate::books::ifp::run("ifp_es30", &x, 0, 3, &crate::connors::Params::new()).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].legs[0].px, got[0].exit_px), (102., 103.));
    }
    #[test]
    fn news_reversal_minute_order_decides_the_stop() {
        // gap below yesterday's low 100: buy stop 100.01; stop at the open 99. Daily bar reaches both; the minutes say the
        // low (98.5) came before the fill, so the trade is not stopped and exits at the close.
        let r = vec![row("2020-01-01", 102., 104., 100., 101.), row("2020-01-02", 99., 103., 98.5, 102.)];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("news", &[("2020-01-02", &["09:30,99,99.2,98.5,98.8", "09:31,98.8,100.5,98.8,100.4", "09:32,100.4,103,100.2,102"])]));
        let t = crate::books::hfm::run("hfm_news_long", &x, 0, 1, &crate::connors::Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 100.01).abs() < 1e-9 && t[0].exit_px == 102.0, "{:?}", t[0]);
        // no minutes for the day: no trade (no daily substitute)
        x.minutes = Some(minutes("news2", &[("2020-01-03", &["09:30,1,1,1,1"])]));
        assert!(crate::books::hfm::run("hfm_news_long", &x, 0, 1, &crate::connors::Params::new()).unwrap().is_empty());
    }
    #[test]
    fn collins_5c_day_buys_the_up_close_after_five_down_closes() { // Table 36.1 printed code (code-vs-book fix)
        let c = [10., 9., 8., 7., 6., 5., 6., 6.5];
        let r: Vec<crate::Row> = c.iter().enumerate().map(|(k, &v)| row(&format!("2020-01-{:02}", k + 1), v, v + 0.5, v - 0.5, v)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = crate::books::acbff::run("acbff_5c_day", &x, 0, 7, &crate::connors::Params::new()).unwrap();
        assert_eq!((t.len(), t[0].dir, t[0].legs[0].i), (1, 1.0, 7));
        let t = crate::books::acbff::run("acbff_5c_day", &x, 0, 7, &crate::connors::Params::from([("swap".to_string(), 1.0)])).unwrap();
        assert!(t.is_empty() || t[0].dir < 0.0);
    }
    #[test]
    fn nifty_bad_closing_minutes_are_not_used() {
        let r = vec![crate::Row { ticker: "NIFTY 50".into(), ..row("2026-08-11", 1., 1., 1., 1.) }];
        let mut x = Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("nifty", &[("2026-08-11", &["09:15,1,1,1,1"])]));
        assert!(day(&x, 0).is_none());
    }
    #[test]
    fn q424_cards_are_india_index_only() {
        use crate::instrument_policy as ip;
        let cat = crate::connors::catalogue();
        for id in INDIA_ONLY {
            let d = cat.iter().find(|d| d.id == *id).unwrap();
            assert_eq!(ip::intraday_tickers(id), &["NIFTY 50", "NIFTYBANK"], "{id}");
            for t in ["SPY", "SPX", "QQQ", "AAPL"] { assert!(ip::check(d, t, t == "AAPL").is_some(), "{id} {t} must be refused"); }
            if *id != "fcarrot_scalper" { for t in ["NIFTY 50", "NIFTYBANK"] { assert!(ip::check(d, t, false).is_none(), "{id} {t}"); } } // fcarrot_scalper is NotTestable (R4 #403): refused everywhere
        }
    }
    #[test]
    fn wave_2b_admission_and_gate() {
        use crate::instrument_policy as ip;
        let cat = crate::connors::catalogue();
        for id in IDS.iter().chain(SPX) {
            let d = cat.iter().find(|d| d.id == *id).unwrap_or_else(|| panic!("{id}"));
            assert!(ip::intraday_p1(d) && ip::reviewed_cash_rule(d) && ip::held_reason(id).is_none(), "{id}");
            assert_eq!(ip::policy(d).requirement, "declared_index_timing", "{id}");
            for t in ip::INTRADAY_P1_TICKERS { assert_eq!(ip::check(d, t, false).is_none(), ((!spx_id(id) || *t == "SPX") && ip::intraday_tickers(id).contains(t)) || crate::fut1::applies(id, t), "{id} {t}"); } // #177 (INDIA_ONLY ids: intraday_tickers = NIFTY 50 / NIFTYBANK only)
            assert!(ip::check(d, "QQQ", false).is_some() && ip::check(d, "AAPL", true).is_some(), "{id}");
            assert_eq!(crate::gate::get(id).unwrap().verdict, if crate::intraday_w3::spx_held(id) { "withheld" } else { "unverified" }, "{id}"); // #177b
            assert!(MINUTE_ONLY.contains(id) || crate::books::params(id).unwrap().iter().any(|p| p.key == "path" && p.def == 1.0), "{id}");
        }
        for id in ["acbff_c40", "acbff_six_q66_v2", "rgc_dow_oc", "ftm2_dm_skew", "tdperl_clop_short", "dgmf_vbo_taylor", "jk36k_jk1_buy_monday"] {
            let d = cat.iter().find(|d| d.id == id).unwrap();
            assert!(ip::reviewed_cash_rule(d) && !ip::intraday_p1(d), "{id}");
            assert_eq!(crate::gate::get(id).unwrap().verdict, "unverified", "{id}");
        }
        assert_eq!(crate::gate::get("jkbwts_buymon1400").unwrap().allowed, Some(&["SPX", "S&P 500 (Norgate &SP)"][..]));
        for id in ["radge_oc_long_stop" /* tdperl_tdline_short: intraday wave 3; jchr1_lizard_short: lane K53 */] { assert_eq!(crate::gate::get(id).unwrap().verdict, "withheld", "{id}"); }
        assert_eq!(crate::gate::get("atm04_qqq_crash").unwrap().verdict, "unverified"); // R4 #260 (1) passed it; R4 #368 (19 Nov): 58 vs 48 trades and win 100% vs 91.7% are outside max(4,10%) / max(8,100/n)
    }

}
