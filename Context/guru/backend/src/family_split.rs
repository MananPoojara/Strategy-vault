//! R4 #386 (Q390 family audit, lane K4, 24 Nov 2026): families that group DISTINCT printed systems are split so each system
//! is its own method (variants of ONE system stay together). Display grouping only: no id, rule or result changes.
//! Every family listed here was source-checked (authors/conv-1123/Q390-families.tsv, column 'applied'): its members are
//! separately named / separately paged systems of one book or pack.
//! `Each`: every id is its own method. `Stem`: ids whose names share a system stem (name before '(' / ' · ' / ' w/', digits
//! and punctuation removed) stay together.
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
enum Mode { Each, Stem }
const SPLIT: &[(&str, Mode)] = &[
    // R4 #387 (24 Nov 2026): re-checked after the independent audit. A family is listed only if EVERY member is a separately named /
    // separately printed system; filter, fill, stop, parameter, version and table-row variants of one system stay ONE method.
    // Reverted after the audit (grids / variants / table rows): msws_gm3, msws_gm2, msws_gm4, acbff_intraday, lwnl_commodity, lwnl_seasonal, jsats, msadd_*, r3r4, ...
    // Stem (variants of one system grouped by name stem):
    ("mstt_wow", Mode::Stem), ("kets_ma", Mode::Stem), ("kdta_breadth", Mode::Stem), ("mbsot_appel", Mode::Stem),
    // Each (every member its own system):
    ("mssta_systems", Mode::Each), ("jchr2", Mode::Each), ("msws_gm8", Mode::Each), ("mstt_equis", Mode::Each), ("khtwg", Mode::Each),
    ("apwms_other", Mode::Each), ("mbhfe_macro", Mode::Each), ("kdta_other", Mode::Each), ("capttm_other", Mode::Each), ("cktwo", Mode::Each),
    ("tdperl_other", Mode::Each), ("apsmts_other", Mode::Each), ("apoi_other", Mode::Each), ("lbi12_twelve", Mode::Each),
    ("lebcafm_daytrading", Mode::Each), ("mbsot_macro", Mode::Each), ("tkttl_setups", Mode::Each), ("jchr1_other", Mode::Each),
    ("hbqts_filters", Mode::Each), ("lebfut_futures", Mode::Each), ("jhbct_charting", Mode::Each), ("tdwb_other", Mode::Each),
    ("vsbrw_other", Mode::Each), ("mslib_misc", Mode::Each), ("mslib_hr", Mode::Each), ("cov_tfm", Mode::Each), ("lwdg2_daytrade", Mode::Each),
    ("putg_studies", Mode::Each), ("jbcdt_intraday", Mode::Each), ("hsta_stats", Mode::Each), ("tdnmtt_other", Mode::Each),
    ("maetf_alloc", Mode::Each), ("cbpst_acme", Mode::Each), ("ramtm_models", Mode::Each), ("acbff_other", Mode::Each), ("mzwws_models", Mode::Each),
    ("mpmm_interp", Mode::Each), ("cgift_nt", Mode::Each), ("dgnl_spi", Mode::Each), ("atm01_tsl", Mode::Each), ("kllien_nt", Mode::Each),
    ("pbwts_examples", Mode::Each), ("ehmd_indicators", Mode::Each), ("tdnsta_other", Mode::Each), ("mzwws_seasonal", Mode::Each),
    ("wbmdd_other", Mode::Each), ("jbcaf_nt", Mode::Each), ("dgnl_methods", Mode::Each), ("atm00_tsl", Mode::Each), ("gg_nt", Mode::Each),
    ("bstacm_nt", Mode::Each), ("mmft_boucher", Mode::Each), ("lwdg2_tools", Mode::Each),
    // Q390 re-check batch 1 (R4 #387, lane K4; authors/code-1123/Q390-recheck-1.tsv)
    ("atm04_counter", Mode::Each), ("atm10", Mode::Each), ("fotol", Mode::Each), ("jb30d_rev", Mode::Each),
    ("hsta_holiday", Mode::Each), ("lwrsr_other", Mode::Each), ("kfst_other", Mode::Each), ("mkits_fx", Mode::Each),
    ("mkits_other", Mode::Each), ("rwmts_bands", Mode::Each), ("dmst2_breakout", Mode::Each),
    // Q390 re-check batch 2 (R4 #387, lane K4; authors/code-1123/Q390-recheck-2.tsv)
    ("lwppt", Mode::Each), ("lwmil", Mode::Each), ("lwcot_cot", Mode::Each), ("rwtlc_disc", Mode::Each),
    ("mahrs_income", Mode::Each), ("lkcpt_barnes", Mode::Each), ("ndbrm_tape", Mode::Each), ("lwad", Mode::Each),
    ("dvetf_style", Mode::Each), ("jbeft_intraday", Mode::Each), ("jbeft_other", Mode::Each), ("kfgei_weekly", Mode::Each),
    ("prpr", Mode::Each), ("hkcgdt_nt", Mode::Each), ("atm03_counter", Mode::Each), ("atm04_trend", Mode::Each),
    ("ftm_km", Mode::Each), ("atmrc", Mode::Each), ("lwnl_patterns", Mode::Each),
    // Q390 re-check batch 3 (R4 #387, lane K4; authors/code-1123/Q390-recheck-3.tsv)
    ("lwnl_od", Mode::Each), ("wmny_timing", Mode::Each), ("ftm2_nd", Mode::Each), ("ftm2_nt", Mode::Each),
    ("mbbb2_bigblue2", Mode::Each), ("mslib_carayo", Mode::Each), ("csmlt_nt", Mode::Each), ("djhta_nt", Mode::Each),
    ("pvelez_nt", Mode::Each), ("epfpp_nt", Mode::Each), ("jfeot_tests", Mode::Each), ("otvt_hv", Mode::Each),
    ("cov_turtle", Mode::Each), ("hpetf_mdd", Mode::Each), ("tharp_common", Mode::Each), ("lwlts_tdw", Mode::Each),
    ("tcdt_other", Mode::Each),
    // Q390 re-check batch 4 (R4 #387, lane K4; authors/code-1123/Q390-recheck-4.tsv)
    ("jt_bollinger", Mode::Each), ("lebcafm_adx", Mode::Each), ("ehrs_indicators", Mode::Each), ("ehmtc", Mode::Each),
    ("hsta_forecast", Mode::Each), ("rgs_toolbox", Mode::Each), ("kfbpm_2sys", Mode::Each), ("dlost_pullbacks", Mode::Each),
    ("mbhfe_breadth", Mode::Each), ("mbhfe_stocks", Mode::Each), ("mbsot_timing_nt", Mode::Each), ("mkits_dax", Mode::Each),
    ("rwmts_ma", Mode::Each), ("hbqts_osc", Mode::Each),
    // Q390 re-check batch 5 (R4 #387, lane K4; authors/code-1123/Q390-recheck-5.tsv)
    ("hbiab_misc", Mode::Each), ("dmast_poly", Mode::Each), ("eltfl_tools", Mode::Each), ("lwsss", Mode::Each),
    ("gb10_or", Mode::Each), ("rwtlc_rsix", Mode::Each), ("lkcpt_bernstein", Mode::Each), ("lkcpt_jensen", Mode::Each),
    ("jsdow_composite", Mode::Each), ("mzwws_thrust", Mode::Each), ("rjmil_systems", Mode::Each), ("dvetf_sector", Mode::Each),
    ("dl10b_resumption", Mode::Each), ("kfgei_alloc", Mode::Each), ("dgdwb_darvas", Mode::Each), ("sglr_cal", Mode::Each),
    // Q390 re-check batch 6 (R4 #387, lane K4; authors/code-1123/Q390-recheck-6.tsv)
    ("cgtdd_judgement", Mode::Each), ("palets_dv", Mode::Each), ("zsms", Mode::Each), ("sbcft_filters", Mode::Each),
    ("ckbtm_lists", Mode::Each), ("phbt_surveys", Mode::Each), ("mpasi_nt", Mode::Each), ("mjzz", Mode::Each),
    ("mlhpt_bo", Mode::Each), ("cpgap_gap_fill", Mode::Each), ("atm03_trend", Mode::Each), ("atmmisc", Mode::Each),
    ("lwicw_holidays", Mode::Each), ("ltsfut", Mode::Each), ("ccl08_options", Mode::Each), ("bfmm_mm1", Mode::Each),
    ("rinadz_osc", Mode::Each), ("mslib_ma", Mode::Each), ("rrlft", Mode::Each), ("mptae_ma", Mode::Each),
    // Q390 re-check batch 7 (R4 #387, lane K4; authors/code-1123/Q390-recheck-7.tsv)
    ("fzhci_nt", Mode::Each), ("mm_nt", Mode::Each), ("onc_nt", Mode::Each), ("jjm_nt", Mode::Each),
    ("rwarms_nt", Mode::Each), ("jkennedy_nt", Mode::Each), ("gmaclean_nt", Mode::Each), ("dmpub", Mode::Each),
    ("scevkc", Mode::Each), ("mscvl_systems", Mode::Each), ("msadd_candle", Mode::Each), ("acbff_eitheror", Mode::Each),
    // Q390 re-check batch 8 (R4 #387, lane K4; authors/code-1123/Q390-recheck-8.tsv)
    ("mkits_gold", Mode::Each), ("acbff_calendar", Mode::Each), ("msadd_misc", Mode::Each), ("atm02_tsl", Mode::Each),
    ("msadd_stoch", Mode::Each), ("acbff_extremes", Mode::Each), ("masmt_cal", Mode::Each), ("jscgf", Mode::Each),
    ("atmcsa", Mode::Each), ("lwlts_oops", Mode::Each), ("msadd_trix", Mode::Each), ("mbsot_patterns_nt", Mode::Each),
    ("cwin_windows", Mode::Each), ("wdgig_other", Mode::Each), ("rwmts_intraday", Mode::Each), ("hbqts_entries", Mode::Each),
    ("acbff_potpourri", Mode::Each),
    // Q390 re-check batch 9 (R4 #387, lane K4; authors/code-1123/Q390-recheck-9.tsv)
    ("svtv2_rules", Mode::Each), ("jswct_campaign", Mode::Each), ("mslib_combined", Mode::Each), ("msadd_rsi", Mode::Each),
    ("ws5_momentum_windows", Mode::Each), ("jsgsta", Mode::Each), ("ch_ntt_ideas", Mode::Each), ("wdnbp_other", Mode::Each),
    ("ecqt", Mode::Each), ("lkcpt_krut", Mode::Each), ("lebws", Mode::Each), ("masmt_ma", Mode::Each),
    ("wmny_breadth", Mode::Each), ("cov_wott", Mode::Each), ("lwlts_vb", Mode::Each), ("mhp_other", Mode::Each),
    // Q390 re-check batch 10 (R4 #387, lane K4; authors/code-1123/Q390-recheck-10.tsv)
    ("lkcpt_chande", Mode::Each), ("lkcpt_demark", Mode::Each), ("acbff_patterns", Mode::Each), ("fejmma_mma", Mode::Each),
    ("sbma_single", Mode::Each), ("mapsl", Mode::Each), ("msws_gm1", Mode::Each), ("jcurt_other", Mode::Each),
    ("strmm_rs", Mode::Each), ("lebtc_exits", Mode::Each),
    // Q526 batch 1 (R4 #375/#387, lane K4; authors/code-1123/Q526-batch-1.tsv)
    ("rgc_calendar", Mode::Each), ("gadm", Mode::Each), ("kpss_month", Mode::Each), ("rgc_breakout", Mode::Each),
    ("lkqts_cb", Mode::Each), ("masmt_pres", Mode::Each), ("lwlts_month", Mode::Each), ("kpss_elec", Mode::Each),
    ("tdperl_short_term", Mode::Each), ("ptjmt_cvr", Mode::Each), ("ats_cvr", Mode::Each), ("mpmm_cm", Mode::Each),
    ("kpss_may", Mode::Each), ("kpss_hol", Mode::Each), ("kpss_cycles", Mode::Each), ("kpss_decade", Mode::Each),
    ("hbiab_ma", Mode::Each), ("prap3", Mode::Each), ("pfpd", Mode::Each), ("lwicw_tdom", Mode::Each),
    ("acbff_six", Mode::Each), ("rwmts_dmi", Mode::Each), ("masmt_pct", Mode::Each), ("kpss_jan", Mode::Each),
    ("ccl08_crdt", Mode::Each), ("atm03_outside", Mode::Each), ("svtvc_dti", Mode::Each), ("nf_results", Mode::Each),
    ("rf_nt", Mode::Each), ("jcarter_nt", Mode::Each), ("kmoneil_nt", Mode::Each), ("snison_nt", Mode::Each),
    ("rmerriman_nt", Mode::Each), ("jtduffy_nt", Mode::Each), ("jp_nt", Mode::Each), ("gangell_nt", Mode::Each),
    ("fg_nt", Mode::Each), ("swirrick_nt", Mode::Each), ("swb_nt", Mode::Each), ("mda_nt", Mode::Each),
    ("lp_nt", Mode::Each), ("jlb_nt", Mode::Each), ("jlangham_nt", Mode::Each), ("gby_nt", Mode::Each),
    // Q526 batch 2 (R4 #375/#387, lane K4; authors/code-1123/Q526-batch-2.tsv)
    ("sprfs", Mode::Each), ("lwicw_tdw", Mode::Each), ("stkch_gap", Mode::Each), ("rcmm", Mode::Each),
    ("jb624_mac", Mode::Each), ("wmny_candles", Mode::Each), ("swsp_fund", Mode::Each), ("smc_nt", Mode::Each),
    ("rjspr_reloaded", Mode::Each), ("rgc_gap", Mode::Each), ("phbt_vix", Mode::Each), ("bwntd_system", Mode::Each),
    ("tharp_breakout", Mode::Each), ("tcsp", Mode::Each), ("tcdt_oc", Mode::Each), ("tbsyn", Mode::Each),
    ("tbpk_setups", Mode::Each), ("swsp_stage", Mode::Each), ("swsp_market", Mode::Each), ("svmws_trend_change", Mode::Each),
    ("strtw_other", Mode::Each), ("strmm_other", Mode::Each), ("stad_stats", Mode::Each), ("ss_ch14", Mode::Each),
    ("spmt_options", Mode::Each), ("skdab_nt", Mode::Each), ("scevmr", Mode::Each), ("scaanrsi", Mode::Each),
    ("sbcig_calendar", Mode::Each), ("rwmts_osc", Mode::Each), ("rgc_other", Mode::Each), ("rgc_intermarket", Mode::Each),
    ("rdwyck_nt", Mode::Each), ("rborowski_nt", Mode::Each), ("pstc_portfolio", Mode::Each), ("pstc08_other", Mode::Each),
    ("prap2", Mode::Each), ("phbttk_other", Mode::Each), ("pbwts_research", Mode::Each), ("pbwts_channels", Mode::Each),
    ("ndbrm_other", Mode::Each), ("ndbrm_model", Mode::Each), ("ndbrm_external", Mode::Each), ("mzwws_other", Mode::Each),
    ("msftp_plans", Mode::Each), ("msadd_fw", Mode::Each), ("vv_nt", Mode::Each),
    // Q526 batch 3 (R4 #375/#387, lane K4; authors/code-1123/Q526-batch-3.tsv)
    ("mpmm_dev", Mode::Each), ("kftsm_breakout", Mode::Each), ("kfcd_volume", Mode::Each), ("jb30d_seasonal", Mode::Each),
    ("ftm2_rg_seas", Mode::Each), ("cpsit", Mode::Each), ("clfs_ddf", Mode::Each), ("ch_intermarket", Mode::Each),
    ("bergsth_sys", Mode::Each), ("mpts_ma", Mode::Each), ("lwmdc_fdom", Mode::Each), ("lwicw_oops", Mode::Each),
    ("mpts_inter", Mode::Each), ("mptae_nt", Mode::Each), ("mpmm_kst", Mode::Each), ("mpcse_nt", Mode::Each),
    ("mhs_other", Mode::Each), ("mccic_nt", Mode::Each), ("lwnl_not_testable", Mode::Each), ("lwmds", Mode::Each),
    ("lwlts_patterns", Mode::Each), ("lwlts_other", Mode::Each), ("lwicw_setups", Mode::Each), ("lwfc10", Mode::Each),
    ("lkqts_vix", Mode::Each), ("lebtcb_ideas", Mode::Each), ("lebtc_adx", Mode::Each), ("lebsp_index", Mode::Each),
    ("lebcafm_other", Mode::Each), ("kwcci", Mode::Each), ("kpss_kti", Mode::Each), ("kets_ai", Mode::Each),
    ("kdittmann_nt", Mode::Each), ("jgasn_sun", Mode::Each), ("jbtifm_other", Mode::Each), ("jbhsms_other", Mode::Each),
    ("jbcdt2_other", Mode::Each), ("jbcdt2_intraday", Mode::Each), ("jbcdt2_calendar", Mode::Each), ("jaugen_nt", Mode::Each),
    ("hsta_cycle", Mode::Each), ("hbqts_season", Mode::Each), ("habell_nt", Mode::Each), ("elcim_tools", Mode::Each),
    ("ebdtf_nt", Mode::Each), ("dlost_timing", Mode::Each), ("dl10b_transition", Mode::Each), ("darvas_nt", Mode::Each),
    ("cjlmom_earn", Mode::Each), ("ch_vidya", Mode::Each), ("ch_adx", Mode::Each), ("cgtdd_money", Mode::Each),
    ("capttm_ma", Mode::Each), ("bwtc1_fractal", Mode::Each), ("mpsel_ma", Mode::Each),
    // Q526 batch 4 (R4 #375/#387, lane K4; authors/code-1123/Q526-batch-4.tsv)
    ("tcdt_idpat", Mode::Each), ("apmacd_rules", Mode::Each), ("rp_examples", Mode::Each), ("wdgig_swing", Mode::Each),
    ("vsbrw_calendar", Mode::Each), ("tchnl", Mode::Each), ("swsp_other", Mode::Each), ("svtvc_trend_change", Mode::Each),
    ("ststw_overnight", Mode::Each), ("stkch_hill_ma", Mode::Each), ("stfun", Mode::Each), ("stad_bb", Mode::Each),
    ("stad9_iic", Mode::Each), ("ss_tick", Mode::Each), ("sfo_other", Mode::Each), ("scvks", Mode::Each),
    ("scjlme_equity", Mode::Each), ("scchvid", Mode::Each), ("sbma_price_ma", Mode::Each), ("rwtlc_vol", Mode::Each),
    ("rjtg_simple", Mode::Each), ("rhlss", Mode::Each), ("rgc_fundamental", Mode::Each), ("atm03_other", Mode::Each),
    ("apta_vol", Mode::Each), ("apta_mood", Mode::Each), ("apta_cycles", Mode::Each), ("apsmts_two_ma", Mode::Each),
    ("apsmts_ma", Mode::Each), ("aatt_vstop", Mode::Each), ("nf_quadram", Mode::Each), ("aqrtf_tsmom", Mode::Each),
    // Q526 batch 5 (R4 #375/#387, lane K4; authors/code-1123/Q526-batch-5.tsv)
    ("putg_vendor", Mode::Each), ("phbt_pc", Mode::Each), ("pbwts_donchian", Mode::Each), ("pbwts_daytrade", Mode::Each),
    ("mtpos_nt", Mode::Each), ("mslib_mo", Mode::Each), ("mpmm_wilder", Mode::Each), ("mmcrae_nt", Mode::Each),
    ("mlhpt_ma", Mode::Each), ("mha_patterns", Mode::Each), ("metwo_nt", Mode::Each), ("lydpes_nt", Mode::Each),
    ("lwmdc_other", Mode::Each), ("lwmdc_intraday", Mode::Each), ("lwmdc_bonds", Mode::Each), ("lwicw_sp_other", Mode::Each),
    ("lwicw_bonds", Mode::Each), ("lwcot_random", Mode::Each), ("lwcmc_setups", Mode::Each), ("lkcpt_wilder", Mode::Each),
    ("lkcpt_control", Mode::Each), ("kftsm_seasonal", Mode::Each), ("kfsc_momentum", Mode::Each), ("kfsc_bands", Mode::Each),
    ("kfgei_other", Mode::Each), ("kfcd_risk", Mode::Each), ("kdta_short_term", Mode::Each), ("jsdow_other", Mode::Each),
    ("jsdow_dow", Mode::Each), ("jt_bom", Mode::Each), ("jtdpls_pulsar", Mode::Each), ("jkofc_ma", Mode::Each),
    ("jbcaf_timing", Mode::Each), ("hsta_month", Mode::Each), ("gfstsb_misc", Mode::Each), ("ftm_zg", Mode::Each),
    ("ftm2_rg_game", Mode::Each), ("ehmd_lms", Mode::Each), ("dvetf_chart", Mode::Each), ("dmst2_momentum", Mode::Each),
    ("dlstfl_timing", Mode::Each), ("dlstfl_patterns", Mode::Each), ("dlost_micro", Mode::Each), ("dl10b_gaps", Mode::Each),
    ("csmlt_conq", Mode::Each), ("cov_tf", Mode::Each), ("cov_tc", Mode::Each), ("cjlmom_price", Mode::Each),
    ("cbsiws_nt", Mode::Each), ("bwtc2_wise", Mode::Each), ("bwtc1_rhythm", Mode::Each), ("bwntd_ao", Mode::Each),
    ("bergsth_ind", Mode::Each), ("bab80_mom", Mode::Each), ("ats_hv", Mode::Each), ("atm04_other", Mode::Each),
    ("atm04_altucher", Mode::Each), ("atm03_seasonal", Mode::Each), ("atm03_patterns", Mode::Each), ("atm03_osc", Mode::Each),
    ("apta_roc", Mode::Each), ("apta_charts", Mode::Each), ("apta_breadth", Mode::Each), ("apsmts_channel", Mode::Each),
    ("apitc_nt", Mode::Each), ("jbsmsw_dca", Mode::Each), ("lwnl_proj", Mode::Each), ("prap1", Mode::Each),
    // Q526c (R4 #449: strict entry/exit criterion on the families kept ONE in batches 1-5; authors/code-1123/Q526c-families.tsv)
    ("hbqts_ma", Mode::Each), ("ch_reversal", Mode::Each), ("ch_cbo", Mode::Each), ("ch_cbpb", Mode::Each),
    ("strtw_meander", Mode::Each), ("scevst", Mode::Each), ("lwstc", Mode::Each), ("hsta_best6", Mode::Each),
    ("ch_bottom", Mode::Each), ("lwnl_seasonal", Mode::Each), ("lwnl_holiday", Mode::Each), ("rwtlc_rsitrend", Mode::Each),
    ("rgt_breakout", Mode::Each), ("mbsot_rgp", Mode::Each), ("ts247_24_7", Mode::Each), ("t2w_ste", Mode::Each),
    ("ststw_rule1", Mode::Each), ("strtw_bj", Mode::Each), ("spmt_mts", Mode::Each), ("rwmts_stoch", Mode::Each),
    ("radge_oc", Mode::Each), ("mslib_bns", Mode::Each), ("lwnl_needs_data", Mode::Each), ("lwic6_other", Mode::Each),
    ("kfst_exp", Mode::Each), ("jk_buy_monday", Mode::Each), ("jhs35_spike", Mode::Each), ("jhbct_weekly", Mode::Each),
    ("jgasn_retro", Mode::Each), ("jbudt_mac", Mode::Each), ("jbcdt2_dbo", Mode::Each), ("hbqts_pattern", Mode::Each),
    ("gfstsb_inside", Mode::Each), ("ftm_mt", Mode::Each), ("bcsts_swing", Mode::Each), ("mbsot_outside", Mode::Each),
    ("mbsot_cgc", Mode::Each), ("baboops_oops", Mode::Each), ("apta_macd", Mode::Each), ("sbma_cross", Mode::Each),
    ("lwmdc_od", Mode::Each), ("strtw_gd", Mode::Each), ("otvt_cvr1", Mode::Each), ("lwpro_close_open", Mode::Each),
    ("strmm_harris", Mode::Each), ("ss_moore_oops", Mode::Each), ("rwmts_macd", Mode::Each), ("rwmts_cross", Mode::Each),
    ("mpts_triple", Mode::Each), ("lwlts_outside", Mode::Each), ("jr_123", Mode::Each), ("wwnc_dmi", Mode::Each),
    ("vsbrw_december", Mode::Each), ("upg18_parrot", Mode::Each), ("tdperl_tdline", Mode::Each),
    ("tdperl_setup", Mode::Each), ("t2w_r90", Mode::Each), ("t2w_pr1", Mode::Each), ("strtw_sdb", Mode::Each),
    ("strtw_dirslope", Mode::Each), ("stkch_k39", Mode::Each), ("stad_spread4", Mode::Each), ("stad_pivot", Mode::Each),
    ("stad5_curbond", Mode::Each), ("ss_turtle", Mode::Each), ("ss_news", Mode::Each), ("ss_moore_gapf", Mode::Each),
    ("ss_adx_gapper", Mode::Each), ("spmt_eom_down", Mode::Each), ("scbulrsi", Mode::Each), ("rwtlc_ichi", Mode::Each),
    ("rwmts_psar", Mode::Each), ("rwmts_cb", Mode::Each), ("rp_range", Mode::Each), ("rp_ma", Mode::Each),
    ("rinadz_rsi9", Mode::Each), ("rdhcb_channel", Mode::Each), ("rchsc_ema", Mode::Each), ("ravcs_emv", Mode::Each),
    ("palets_av", Mode::Each), ("nf_r2", Mode::Each), ("nf_heine", Mode::Each), ("nf_cqiii", Mode::Each),
    ("nf_channel25", Mode::Each), ("kdta_apple", Mode::Each), ("gfstsb_ma", Mode::Each), ("ftm2_zg", Mode::Each),
    ("ftm2_mm", Mode::Each), ("ftm_kf", Mode::Each), ("elmts4_ts4", Mode::Each), ("el_force_index", Mode::Each),
    ("dgmf_tezel", Mode::Each), ("apta_season", Mode::Each), ("jbcdt_gap", Mode::Each), ("jb624_stoch", Mode::Each),
    ("jb30d_oc8", Mode::Each), ("hwdti_ma", Mode::Each), ("jbudt_tb", Mode::Each), ("jbudt_dow", Mode::Each),
    ("jtwl_momentum", Mode::Each), ("jt_luxor", Mode::Each), ("jr_sne", Mode::Each), ("jmls_ls", Mode::Each),
    ("hkmmts_bb", Mode::Each), ("hcta_doji", Mode::Each), ("ha6mk_wedge", Mode::Each), ("ha6mk_smart", Mode::Each),
    ("ha6mk_revival", Mode::Each), ("fcfail_fs", Mode::Each), ("ch_pullback", Mode::Each), ("atbig", Mode::Each),
    ("arebta_trend_br_nse", Mode::Each), ("arebta_trend_br", Mode::Each), ("arebta_trend", Mode::Each), ("apwms_ad", Mode::Each),
    ("alfrd_onyx", Mode::Each), ("acbff_rx", Mode::Each), ("lwnl_krut", Mode::Each), ("lwnl_keyrev", Mode::Each),
    ("lwnl_gap_fail", Mode::Each), ("lwmdc_open", Mode::Each), ("lwlts_3up", Mode::Each), ("lwcmc_turtle", Mode::Each),
    ("lkqts_nvb", Mode::Each), ("lebsp_piranha", Mode::Each), ("kfaber", Mode::Each), ("mbsot_inside", Mode::Each),
    ("mpts_rs", Mode::Each), ("msnib_ma40w", Mode::Each), ("pbwts_dow", Mode::Each), ("pbwts_dbs", Mode::Each),
    ("rarsys_ste", Mode::Each),
];

/// R4 #387 variant check on the 'Each' families: ids that differ only by a number, parameter or version suffix are ONE method.
/// (ids, shown name); the method key is the first id.
const MERGE: &[(&[&str], &str)] = &[
    (&["mssta_regress_slope_1", "mssta_regress_slope_2", "mssta_regress_slope_3", "mssta_regress_slope_4"], "Regress Slope"),
    (&["mssta_ma_100", "mssta_ma_50"], "Moving average (100% / 50%)"),
    (&["mstt_tezel_maavpb", "mstt_tezel_regavpb"], "Asymmetric Volatility Price Bands (Tezel)"),
    (&["tdperl_tdma1", "tdperl_tdma2"], "TD Moving Average"),
    (&["tdperl_demarker1", "tdperl_demarker2"], "TD DeMarker"),
    // Q390 re-check batch 1
    (&["atm04_vomund", "atm04_fut_vomund"], "Volume-spike screen"),
    (&["atm10_one_pct", "atm10_fut_one_pct"], "1-percent strategy"),
    (&["jb30d_rev_buy_fpo", "jb30d_rev_sell_fpo", "jb30d_rev_buy_stop", "jb30d_rev_buy_3pc"], "Reversal-up with trigger"),
    (&["mkits_euro_ma", "mkits_euro_ma_im"], "Euro classic MA system"),
    (&["mkits_yen_vol", "mkits_yen_fut_vol"], "Yen"),
    (&["rwmts_bb_fade", "rwmts_bb200", "rwmts_bb_adx"], "Bollinger band fade with 20-day MA exit"),
    (&["dmst2_noisechannel", "dmst2_noisechannel2"], "Noise Channel Breakout"),
    // Q390 re-check batch 2
    (&["mahrs_hy_stops", "mahrs_muni_stop"], "High-yield bond fund 3% monthly buy and sell stops"),
    (&["lkcpt_box10", "lkcpt_box40"], "Box size breakout contra method"),
    (&["lkcpt_osc", "lkcpt_osc_adx"], "Oscillator method"),
    (&["ndbrm_trin40", "ndbrm_trin40_nse"], "40-day TRIN"),
    (&["ndbrm_nasdaq_ad", "ndbrm_ad_line_nse"], "NASDAQ A/D line vs its 25-day moving average"),
    (&["dvetf_style_index", "dvetf_style_weekly", "dvetf_style_bond", "dvetf_style_intl"], "Style Index rotation"),
    (&["jbeft_mom_ma", "jbeft_mom_rise_fall"], "MOM/MA system"),
    (&["kfgei_sys_a", "kfgei_sys_b", "kfgei_world_b"], "System A"),
    (&["hkcgdt_exits", "hkcgdt_300_200"], "Stop-loss, profit-target, trailing and time-stop menu"),
    (&["atm03_pullback6", "atm03_pullback_fut"], "Basic pullback buyer"),
    (&["atm04_monthly_bo", "atm04_55_trail", "atm04_55_simple"], "Monthly breakout"),
    (&["ftm_km_co_open", "ftm_km_co_limit", "ftm_km_hh_open", "ftm_km_hh_limit"], "Close-only breakout"),
    (&["atmrc_swing_stop", "atmrc_swing_trail"], "Stridsman swing pattern"),
    // Q390 re-check batch 3
    (&["lwnl_od_buy", "lwnl_od_buy3", "lwnl_od_sell"], "Down-close outside day: buy at the high of the day before, exit next day"),
    (&["lwnl_od_fade_buy", "lwnl_od_fade_sell"], "Open below a down-close outside day: buy at its low, exit on the close"),
    (&["mslib_manda_carayo", "mslib_carayooo"], "Estrategia manda carayo"),
    (&["otvt_hv_ratio_under_50", "otvt_hv_ratio_combined", "otvt_hv_ratio_combined_40min"], "HV 6/100 or 10/100 under 50%"),
    (&["cov_turtle_s2", "cov_turtle_whipsaw"], "Turtle System 2"),
    (&["hpetf_mdd_long", "hpetf_mdd_long_aggr"], "Multiple Days Down"),
    (&["hpetf_mdu_short", "hpetf_mdu_short_aggr"], "Multiple Days Up"),
    (&["lwlts_mon_oc", "lwlts_mon_3day"], "Monday open-to-close"),
    (&["lwlts_mon_vb", "lwlts_tdw_bonds"], "Monday open + 5% of Friday's range, exit close"),
    (&["tcdt_orb_stretch", "tcdt_orbp"], "ORB I"),
    // Q390 re-check batch 4
    (&["jt_bb_futures", "jt_bb_stocks", "jt_bb_stocks_portfolio"], "Bollinger Band breakout, 60 days / 2 SD, MA stop exit"),
    (&["kfbpm_2sys", "kfbpm_2sys_overview"], "2-Systems combined trend"),
    (&["mbhfe_upvol77", "mbhfe_upvol77_nse"], "Up volume > 77% of total volume"),
    (&["mbhfe_ad11", "mbhfe_ad11_nse"], "11-day advance/decline ratio > 1.9"),
    (&["mkits_dax_ma", "mkits_dax_ma_im"], "DAX MA Crossover System"),
    (&["mkits_dax_disparity", "mkits_dax_stocks"], "DAX Daily Disparity System"),
    (&["rwmts_sma200_sar", "rwmts_sma26_sar", "rwmts_sma26_wait3"], "200-day moving average stop-and-reverse"),
    // Q390 re-check batch 5
    (&["dmast_fixmempoly", "dmast_fixmempoly2_ibm5m"], "Fixed Memory Polynomial"),
    (&["rwtlc_rsix", "rwtlc_rsix_vol", "rwtlc_rsix_fx"], "RSI Extremes with 200-day MA, $7,500 stop"),
    (&["lkcpt_spop", "lkcpt_spop_rev"], "Stochastic pop"),
    (&["lkcpt_kurt03", "lkcpt_kurt10"], "Kurtosis"),
    (&["mzwws_ad_2to1", "mzwws_ad_2to1_nse"], "Ten-day Advance/Decline ratio >= 2-to-1"),
    (&["mzwws_double_91", "mzwws_double_91_nse"], "Double 9-to-1 up-volume days"),
    (&["dvetf_fidelity_sectors", "dvetf_ishares_sectors_rs"], "Style Index model on 41 Fidelity sector funds"),
    (&["dvetf_lookback_research", "dvetf_sector_1y"], "Look-back study: rotate to best 2 every 22 days"),
    (&["dgdwb_classic", "dgdwb_modern", "dgdwb_entry_tactics"], "Classic Darvas box"),
    // Q390 re-check batch 6
    (&["palets_dvpullback", "palets_dvpullback_full", "palets_dvpullback_5x20"], "DVpullback"),
    (&["zsms_zzf_zoomers", "zsms_zzf_risers"], "ZZF Zoomers"),
    (&["sbcft_tt2a", "sbcft_tt2b"], "Trading Technique 2 Plan A: z% filter with the market, trailing z% stop"),
    (&["phbt_ii_bb", "phbt_consensus_bb", "phbt_surveys_other"], "Investors Intelligence bulls, 21-week Bollinger"),
    (&["mpasi_six_stages_ma12", "mpasi_conservative_aggressive"], "Six-stage allocation from 12-month MA crossovers of bonds, stocks, commodities"),
    (&["cpgap_gap_fill_1", "cpgap_gap_fill_rank"], "Gap Fill I"),
    (&["bfmm_s_es", "bfmm_s_nq"], "MiniMax S short"),
    // Q390 re-check batch 7
    (&["dmpub_epfft5", "dmpub_epfft1"], "End Point FFT System"),
    (&["scevkc_a", "scevkc_c"], "Keltner method A: long on a close above the upper channel, short on a close below the lower"),
    (&["scevkc_b", "scevkc_d"], "Keltner method B: long on a close below the lower channel, short on a close above the upper"),
    (&["mscvl_gap1", "mscvl_gap2", "mscvl_gap3", "mscvl_gapup_5d"], "Gap1 System"),
    (&["mscvl_fosc", "mscvl_fosc_alt"], "Forecast Oscillator System"),
    (&["mscvl_tezel_ma", "mscvl_tezel_reg"], "MovAvg Asymmetric Volatility Price Bands"),
    (&["mscvl_greening_r2_1", "mscvl_greening_r2_2", "mscvl_greening_r2_3", "mscvl_greening_r2_4"], "01_R2/Regress Slope/MFI/TSF"),
    (&["msadd_n_can_9p", "msadd_o_can_9p"], "N-CAN-9P  CANDLE PATTERNS"),
    (&["msadd_n_can_bh", "msadd_o_can_bh"], "N-CAN-BH  CANDLE BELT HOLD PATTERN"),
    (&["msadd_n_can_ca", "msadd_o_can_ca"], "N-CAN-CA  CANDLE COUNTER-ATTACK PATTERN"),
    (&["msadd_n_can_ds", "msadd_o_can_ds"], "N-CAN-DS  CANDLE DOJI STAR PATTERN"),
    (&["msadd_n_can_el", "msadd_o_can_el"], "N-CAN-EL  CANDLE ENGULFING PATTERN"),
    (&["msadd_n_can_ha", "msadd_o_can_ha"], "N-CAN-HA  CANDLE HAMMER PATTERN"),
    (&["msadd_n_can_hi", "msadd_o_can_hi"], "N-CAN-HI  CANDLE HARAMI PATTERN"),
    (&["msadd_n_can_pl", "msadd_o_can_pl"], "N-CAN-PL  CANDLE PIERCING LINE PATTERN"),
    (&["msadd_n_can_ss", "msadd_o_can_ss"], "N-CAN-SS  CANDLE SHOOTING STAR PATTERN"),
    (&["msadd_n_can_st", "msadd_o_can_st"], "N-CAN-ST  CANDLE MORN/EVEN STAR PATTERN"),
    (&["acbff_three", "acbff_five", "acbff_five_4of5", "acbff_c3_124", "acbff_c3_125", "acbff_c3_134", "acbff_c3_135", "acbff_c3_145", "acbff_c3_234", "acbff_c3_235", "acbff_c3_245", "acbff_c3_345"], "First three either-or indicators combined"),
    // Q390 re-check batch 8
    (&["mkits_gold_rsdiv", "mkits_gold_rs_dxy"], "Gold: Relative Strength divergence"),
    (&["mkits_gold_dis_xau", "mkits_gold_dis_dxy"], "Gold: Disparity"),
    (&["mkits_gold_lrs_xau", "mkits_gold_lrs_dxy"], "Gold: LRS divergence"),
    (&["mkits_gold_z_xau", "mkits_gold_z_dxy"], "Gold: Z-Score divergence"),
    (&["mkits_gold_lrs2_slv", "mkits_gold_lrs2_xau"], "Gold: Double LRS divergence"),
    (&["acbff_monday", "acbff_tuesday", "acbff_wed_fri", "acbff_dow"], "Monday rule"),
    (&["acbff_short_dom", "acbff_dom", "acbff_dom_day", "acbff_dom_day_cc"], "Perennially short S&P"),
    (&["acbff_moy", "acbff_moy_dom", "acbff_moy_dom_day", "acbff_cal3", "acbff_cal2_day", "acbff_cal_eight"], "Index month of year"),
    (&["msadd_my_system", "msadd_my_system1", "msadd_n_sar_c", "msadd_o_sar_c"], "My System"),
    (&["msadd_n_bnd_cs", "msadd_o_bnd_cs"], "N-BND-CS  TRADING BAND XOVER W/ STOPS"),
    (&["msadd_n_bol_c", "msadd_o_bol_c"], "N-BOL-C   BOLLINGER BAND SWING TRADER"),
    (&["msadd_n_cha_ps", "msadd_o_cha_ps"], "N-CHA-PS  CHAIKIN +1000/-1000 PEAKS W/ST"),
    (&["msadd_n_dmi_c", "msadd_o_dmi_c"], "N-DMI-C   DMI +DI/-DI XOVER"),
    (&["atm02_pair_rank", "atm02_pair_ema", "atm02_pair_trend"], "Pair-trade system: long weakest / short strongest of 10 semis"),
    (&["atm02_vol_bench_stock", "atm02_vol_bench_fut"], "Volatility benchmark system, stocks"),
    (&["msadd_n_sto_c", "msadd_n_sto_cs", "msadd_o_sto_c", "msadd_o_sto_cs"], "N-STO-C   STOCH +80/+20 XOVER"),
    (&["msadd_n_sto_5t", "msadd_n_sto_8t", "msadd_o_sto_5t", "msadd_o_sto_8t"], "N-STO-5T  STOCH +80/+20 W/ 5% TREND"),
    (&["msadd_n_sto_ps", "msadd_o_sto_ps"], "N-STO-PS  STOCH +80/+20 PEAKS W/ STOPS"),
    (&["msadd_n_sto_fps", "msadd_o_sto_fps"], "N-STO-FPS STOCH FIB COMP PEAKS W/ STOPS"),
    (&["acbff_fut_rx_filter", "acbff_rx_filter"], "Range expansion with two-same-way filter on NIFTY futures daily bars"),
    (&["acbff_5c_day", "acbff_5c_perp", "acbff_fut_5c_perp", "acbff_5c1_perp", "acbff_fut_5c1_perp", "acbff_5c1_day"], "First contrary close after five same-way closes"),
    (&["masmt_bsm", "masmt_ndr_oct1_may3", "masmt_harding_bsm", "masmt_vakkur_may_oct"], "Hirsch Best Six Months"),
    (&["masmt_sept_avoid", "masmt_colby_sept_short"], "Avoid September entirely"),
    (&["masmt_vakkur_switch", "masmt_vakkur_lev_seasonal", "masmt_vakkur_lev_all"], "Vakkur switching strategy"),
    (&["jscgf_ma", "jscgf_ma_x"], "Simple moving-average system"),
    (&["jscgf_ma_turn", "jscgf_ma6"], "Moving-average turn system"),
    (&["jscgf_bo", "jscgf_wk4", "jscgf_generic"], "Breakout system"),
    (&["atmcsa_bo20", "atmcsa_bo20_mod"], "Basic currency trend system"),
    (&["atmcsa_tct_trend", "atmcsa_tct_counter"], "Trend/countertrend system"),
    (&["lwlts_oops_buy", "lwlts_oops_sell_thu", "lwlts_oops_buy_ma9", "lwlts_oops_sell_ma9", "lwlts_oops_buy_bonds", "lwlts_oops_sell_bonds_wed", "lwlts_oops_buy_bonds_ma9", "lwlts_oops_sell_bonds_ma9", "lwlts_oops_tdm18"], "Oops! buy"),
    (&["msadd_n_trx_m", "msadd_o_trx_m"], "N-TRX-M   TRIX MOVING AVERAGE"),
    (&["msadd_n_txm_5t", "msadd_n_txm_8t", "msadd_o_txm_5t", "msadd_o_txm_8t"], "N-TXM-5T  TRIX MOMENTUM W/ 5% TREND"),
    (&["msadd_n_txm_p", "msadd_o_txm_p"], "N-TXM-P   TRIX MOMENTUM PEAKS"),
    (&["msadd_n_txm_fp", "msadd_o_txm_fp"], "N-TXM-FP  TRIX MOMENTUM FIB COMP PEAKS"),
    (&["cwin_single_window", "cwin_aggressive_window", "cwin_first_window", "cwin_weekly_window", "cwin_window_two_rule_exit_test"], "SingleWindows"),
    (&["cwin_gap_window_intraday", "cwin_gap_window_close"], "GapWindows"),
    (&["wdgig_double", "wdgig_db_rise", "wdgig_plan8"], "Double Top/Bottom by-products"),
    (&["wdgig_thrust", "wdgig_plan9", "wdgig_sr", "wdgig_cotton"], "The Thrust Method"),
    (&["rwmts_2h_rsi400", "rwmts_60m_rsi200h", "rwmts_30m_rsi100h", "rwmts_15m_5m_rsi"], "RSI extremes with 400-hour MA filter, 2-hour bars"),
    (&["rwmts_60m_rsi_cross", "rwmts_30m_rsi_cross"], "RSI(14) 25/75 crossover, 3% target / 1% stop, 60-minute bars"),
    (&["hbqts_chandelier", "hbqts_chandelier_1line"], "Chandelier stop 3 x ATR(10) below the highest high"),
    (&["acbff_5v15", "acbff_3v30"], "5 vs 15-day closing averages"),
    (&["acbff_bean_march", "acbff_bean_july"], "Soybean seasonal"),
    // Q390 re-check batch 9
    (&["mslib_combi", "mslib_combi_opt"], "Estrategia COMBI"),
    (&["msadd_n_rsi_c", "msadd_n_rsi_cs", "msadd_o_rsi_c", "msadd_o_rsi_cs"], "N-RSI-C   RSI +70/+30 XOVER"),
    (&["msadd_n_rsi_ps", "msadd_o_rsi_ps"], "N-RSI-PS  RSI +70/+30 PEAKS W/ STOPS"),
    (&["msadd_n_rsi_fps", "msadd_o_rsi_fps"], "N-RSI-FPS RSI FIB COMP PEAKS W/ STOPS"),
    (&["ws5_gap_window_eod", "ws5_gap_window_intraday"], "End-of-day Gap Window"),
    (&["wdnbp_table31", "wdnbp_quick_profits", "wdnbp_fast_movers"], "Table 3.1 experiment"),
    (&["ecqt_kl_mr_close", "ecqt_kl_mr_open"], "Khandani-Lo daily mean reversion, close to close"),
    (&["lkcpt_tts3", "lkcpt_tts10"], "Joe's Texas Two Step"),
    (&["lebws_atr_abc", "lebws_atr_breakouts"], "Simple ATR system"),
    (&["lebws_adx15", "lebws_wilder_adx25"], "ADX crosses above 15 entry"),
    (&["masmt_ma20_sar", "masmt_ma25w_sar", "masmt_colby_ma", "masmt_merriman_100", "masmt_murphy_50", "masmt_mcdonald"], "Nasdaq Composite 20-dma strategy"),
    (&["wmny_nhnl_ratio", "wmny_nhnl_ratio_nse"], "Nasdaq new-high/new-low ratio MACD system"),
    (&["wmny_nhnl_cci", "wmny_nhnl_cci_nse"], "NH/NL ratio + CCI(6) system"),
    (&["wmny_pct_nh", "wmny_pct_nh_nse"], "% new highs: 10-day SMA of NH/(NH+NL) crosses 30 up / 70 down"),
    (&["cov_wott_donchian_trend", "cov_wott_donchian_time"], "Donchian Trend"),
    (&["lwlts_vb_sp_tdw", "lwlts_vb_sp_40_200", "lwlts_vb_bonds", "lwlts_vb_bonds_tdw"], "S&P volatility breakout"),
    (&["lwlts_talon_sp", "lwlts_talon_bondfilter"], "S&P swing-value breakout"),
    (&["mhp_qqq_2002", "mhp_qqqq_2007", "mhp_msft_system", "mhp_spy_trend_system"], "QQQ patterns found in 2002"),
    // Q390 re-check batch 10
    (&["lkcpt_pctf", "lkcpt_pctf20"], "%F with 3-day moving average"),
    (&["lkcpt_qstick8", "lkcpt_qstick20"], "QStick 8 with 8-day average"),
    (&["lkcpt_tdline1", "lkcpt_tdline3"], "TD Line penetration, strength 1"),
    (&["acbff_fade_oc", "acbff_fade2oc"], "Fade yesterday's open-to-close"),
    (&["acbff_cup_day", "acbff_cup_overnight", "acbff_cup_3day"], "Cups and caps"),
    (&["fejmma_sma7", "fejmma_barnes_5pct"], "7-month unweighted moving average, +-2%"),
    (&["fejmma_es10_ls", "fejmma_es10_long", "fejmma_es30_long", "fejmma_es40_long"], "Exponential smoothing a=.1, +-5%, long and short"),
    (&["sbma_ema10_trend", "sbma_ema10_sma50"], "10-day EMA with the 200-day SMA filter"),
    (&["msws_generic_oscillator_w_ma_gm1", "msws_generic_oscillator_w_threshold_and_ma_gm1"], "Generic Oscillator"),
    (&["strmm_rsbands", "strmm_rsbands_orig"], "Relative Strength Bands"),
    (&["strmm_rotation", "strmm_rotation_orig"], "Rotation"),
    (&["lebtc_chandelier", "lebtc_random_chandelier"], "Chandelier Exit"),
    // Q526b: only merges whose members share the same entry AND exit logic (K2 REV-1202-K4-q526)
    (&["rgc_dowm_thu_jul_long", "rgc_dowm_mon_dec_long", "rgc_dowm_thu_dec_short"], "Day of week in month: S&P long Thursdays in July"),
    (&["rgc_cdow_mon_long", "rgc_cdow_fri_short"], "Conditional day of week: Monday after two down days"),
    (&["rgc_tdom17_long", "rgc_tdom2_short"], "Trading day of month 17, long 5 days"),
    (&["gadm_abs_sp500", "gadm_abs_acwi", "gadm_abs_r1000", "gadm_appb_abs"], "S&P 500 absolute momentum"),
    (&["kpss_td2", "kpss_td1_5", "kpss_tdays", "kpss_mid4"], "Hold the Dow only on chosen trading days of the month"),
    (&["masmt_pres_best2", "masmt_pres_worst2"], "Pre-election and election years only"),
    (&["kpss_yr_post", "kpss_yr_mid", "kpss_yr_pre", "kpss_yr_elec", "kpss_yr_post_mid", "kpss_yr_pre_elec"], "Hold the Dow only in chosen presidential-cycle years"),
    (&["tdperl_diff_up", "tdperl_diff_down"], "TD Differential up arrow"),
    (&["tdperl_clop_long", "tdperl_clop_short"], "TD Clop buy"),
    (&["tdperl_clopwin_long", "tdperl_clopwin_short"], "TD Clopwin buy"),
    (&["ats_cvr1", "ats_cvr_equities"], "Connors VIX Reversal I"),
    (&["mpmm_cm_wma69w", "mpmm_cm_ema42w", "mpmm_cm_sma45w"], "Weekly close vs 69-week weighted MA"),
    (&["kpss_nov_may", "kpss_ndx_nov_jun"], "Hold from the October close to a spring close (Dow / Nasdaq)"),
    (&["kpss_hol_d1", "kpss_hol_d2", "kpss_hol_3x3"], "Trading day before each major holiday"),
    (&["kpss_ctcm1", "kpss_ctcm2"], "Comprehensive time cycles model > 0"),
    (&["kpss_dec_b", "kpss_dec_c"], "Decennial strategy B"),
    (&["hbiab_ma5_20", "hbiab_ma7_4", "hbiab_walk_forward", "hbiab_sector_portfolio"], "Moving average crossover (AmiBroker examples)"),
    (&["hbqts_ma3_20", "hbqts_ma5_25", "hbqts_ma6_35", "hbqts_ma45_26", "hbqts_ma1_36", "hbqts_ma8_7", "hbqts_ma11_50"], "Example trading system: 3/20 MA crossover"),
    (&["strtw_meander1_long", "strtw_meander1_short"], "Meander I"),
    (&["hsta_best6_macd", "hsta_best8_macd"], "Best Six Months + MACD timing"),
    (&["rwmts_dmi_adx_fig", "rwmts_dmi_adx"], "DMI crossover with ADX filter"),
    (&["masmt_six_pct_weekly", "masmt_six_pct_daily"], "Nasdaq 6% strategy"),
    (&["ccl08_crdt1_long", "ccl08_crdt1_short"], "CR Equity Day Trader"),
    (&["ccl08_crdt2_long", "ccl08_crdt2_short"], "CR Equity Day Trading II"),
    (&["ccl08_crdt4_long", "ccl08_crdt4_short"], "CRDT IV"),
    (&["ccl08_crdt5_long", "ccl08_crdt5_short"], "CRDT V"),
    (&["atm03_or_rev", "atm03_fut_or_rev"], "Outside reversal days"),
    (&["lwnl_jan_rally", "lwnl_mar_short", "lwnl_jan97_td16_buy", "lwnl_jan97_td2_sell", "lwnl_jul97_td4_buy", "lwnl_jul97_td17_buy", "lwnl_jul97_td16_buy_30d", "lwnl_aug97_td18_buy_7d", "lwnl_aug97_td2_sell_7d", "lwnl_nov97_td17_buy_7d", "lwnl_nov97_td18_buy_7d", "lwnl_nov97_td6_buy_30d", "lwnl_nov97_td15_buy_30d", "lwnl_dec97_td2_buy_1d"], "S&P January rally: TD19 open + 10% range, exit 6 days"),
    (&["lwnl_oct_td9_buy", "lwnl_oct_td17_sell", "lwnl_dec97_td14_buy_1d", "lwnl_dec97_td9_sell_1d"], "S&P October TD9 buy, exit 2 days, $1,500 stop"),
    (&["lwnl_aug97_td12_buy_bail", "lwnl_aug97_td18_buy_bail", "lwnl_aug97_td7_sell_bail"], "S&P August TD12 buy, bailout, $1,500 stop"),
    (&["lwnl_bond_sep_td9_sell", "lwnl_bond_sep_td19_buy"], "T-Bonds: sell September trading day 9"),
    (&["lwnl_bond_jul_td12_sell", "lwnl_bond_dec_td14_buy", "lwnl_bond_dec_td22_buy", "lwnl_bond_dec_td7_sell", "lwnl_bond_dec_td8_sell", "lwnl_bond_sep_td4_sell", "lwnl_bond_sep_td20_buy"], "T-Bonds: sell July trading day 12"),
    (&["lwnl_xmas_bail", "lwnl_memorial_bail"], "Christmas: buy the close 5 days before, first profitable opening"),
    (&["lwnl_xmas_bail9", "lwnl_memorial_bail6"], "Christmas: buy the close 5 days before, wait 9 days then bailout"),
    (&["rwtlc_rsi_trend3", "rwtlc_rsi_trend1", "rwtlc_rsi_trend10"], "RSI Trend, 3-day trailing stop"),
    (&["rgt_vol_cbo", "rgt_cbo5", "rgt_cbo12"], "Volatility-adjusted channel breakout"),
    (&["mbsot_rgp_sd_up", "mbsot_rgp_sd_dn"], "Reversal gap up when prior day's SD:5 < 30"),
    (&["mbsot_rgp_sd_gti_up", "mbsot_rgp_sd_gti_dn"], "RGP up with SD:5 < 30 and GTI trend up"),
    (&["ts247_long", "ts247_short"], "24-7 long"),
    (&["ststw_10d_high_short", "ststw_10d_low_buy"], "Short 10-day highs, cover below 10-day MA"),
    (&["spmt_multi5", "spmt_multi9"], "Five or more signals in one day"),
    (&["radge_oc_long_stop", "radge_oc_short_stop"], "Buy every open, sell the close, N-point stop"),
    (&["sprfs_nr4ib", "sprfs_fut_nr4ib"], "NR4/IB breakout, 3-day MOC exit"),
    (&["sprfs_hvr_nr4ib", "sprfs_fut_hvr_nr4ib"], "HVR-NR4/IB breakout"),
    (&["sprfs_hvr_nr4", "sprfs_fut_hvr_nr4"], "HVR/NR4"),
    (&["lwicw_sp_tdw_mon", "lwicw_sp_tdw_tue", "lwicw_sp_tdw_wed", "lwicw_sp_tdw_thu", "lwicw_sp_tdw_fri"], "S&P buy the open on a given weekday, first profitable close"),
    (&["jkbwts_buymon1400", "jk36k_jk1_buy_monday"], "Buy Monday-1400 XMOC"),
    (&["jgasn_mercury", "jgasn_saturn_retro", "jgasn_jupiter_retro"], "Mercury retrograde: long DJIA from the retrograde date to the direct date"),
    (&["jbcdt2_dbo_mon", "jbcdt2_dbo_thu", "jbcdt2_dbo_wed"], "DBO Monday"),
    (&["hbqts_pattern33", "hbqts_pattern15"], "Three-day close pattern, 33% cutoff: buy 9 strongest, short 9 weakest"),
    (&["mbsot_outside_sd_gti_up", "mbsot_outside_sd_gti_dn"], "Outside day up with stochastic divergence and GTI trend up"),
    (&["mbsot_cgc_sd_gti_up", "mbsot_cgc_sd_gti_dn"], "CGC up, SD:5 < 30 on swing low day, GTI trend up"),
    (&["mpmm_dev26_40w", "mpmm_dev26_40w_adv10"], "Weekly 26/40-week deviation crossing its 10-week MA"),
    (&["mpts_ma10m_ls", "mpts_ma10m_long"], "10-month MA crossover, long and short"),
    (&["lwicw_oops_tdom_buy", "lwicw_oops_tdom_sell"], "S&P Oops! buy on trade day of month N"),
    (&["sbma_x_5s20s", "sbma_x_5e50s", "sbma_x_10e20e", "sbma_x_10e50e", "sbma_x_15e30e", "sbma_x_15e150e", "sbma_x_10s200s", "sbma_x_50s200s"], "5-day SMA / 20-day SMA crossover"),
    (&["lwmdc_od_up_oc", "lwmdc_od_down_oc"], "After an up-close outside day buy the open, exit the close"),
    (&["lwmdc_nonod_up_oc", "lwmdc_nonod_down_oc"], "After an up day"),
    (&["lwmdc_od_oops_buy", "lwmdc_od_oops_sell"], "Oops! buy at the low of a down-close outside day"),
    (&["lwmdc_od_high_buy", "lwmdc_od_prior_high_buy"], "Down-close outside day, buy at its high"),
    (&["otvt_cvr1", "otvt_cvr1_long", "otvt_cvr1_short"], "CVR I"),
    (&["otvt_cvr1_sell_puts", "otvt_cvr1_buy_puts"], "CVR I buy signal"),
    (&["lwpro_after_up", "lwpro_after_down"], "Buy the open after an up close"),
    (&["lwpro_open_up", "lwpro_open_down"], "Buy the open when it is above the prior close"),
    (&["ss_study_oops_buy", "ss_study_oops_sell"], "Oops buy"),
    (&["ss_study_oops_adx_gapper_buy", "ss_study_oops_adx_gapper_sell"], "Oops"),
    (&["rwmts_macd_sar", "rwmts_macd"], "MACD line vs signal line stop-and-reverse"),
    (&["lwlts_outside_down", "lwlts_outside_down_bonds"], "Outside day down close, lower open"),
    (&["lwlts_outside_down_xthu", "lwlts_outside_down_bonds_xthu"], "Outside day down close"),
    (&["jr_123_l", "jr_123_s"], "1-2-3 reversal"),
    (&["jr_123_std_l", "jr_123_std_s"], "1-2-3 low breakout with standard exits"),
    (&["vsbrw_dec5", "vsbrw_decmonth"], "December effect: seventh-last to second-last trading day of December"),
    (&["tdperl_tdline_long", "tdperl_tdline_short"], "TD Supply Line qualified upside breakout"),
    (&["tdperl_setup_long", "tdperl_setup_short"], "Perfected TD Buy Setup"),
    (&["t2w_r90", "t2w_r90_stock"], "R90 Standard"),
    (&["stad4_spread_up", "stad4_spread_dn"], "Spread System Beta Up"),
    (&["ss_study_gap_failure_buy", "ss_study_gap_failure_sell"], "Gap failure buy"),
    (&["rpdt_range_bo", "rpeo_range_bo"], "125% of yesterday's range breakout"),
    (&["rpdt_ma_xover", "rpeo_eots_ma"], "Two moving-average crossover"),
    (&["nfhp_quadram_ct", "nfhp_quadram_ct_nse"], "Quadram countertrend mode"),
    (&["nfhp_quadram_tf", "nfhp_quadram_tf_nse"], "Quadram trend-following mode"),
    (&["aqrtf_tsmom_1m", "aqrtf_tsmom_3m", "aqrtf_tsmom_12m"], "Time series momentum"),
    (&["palets_avbottom", "palets_avtop"], "AVBottom"),
    (&["nfhp_r2_metals", "nfgu_r2_metals"], "R-Squared Precious Metals System"),
    (&["nftm_heine_bond", "nfgu_heine"], "Heine Bond Market Timing Model"),
    (&["nfhp_channel25", "nfgu_channel25"], "Channel 25 Currency Trading System"),
    (&["gfstsb_ema_cross", "gfstsb_daily_ema_example"], "EMA 9/45 crossover, stop and reverse"),
    (&["apta_six_best", "apta_six_worst"], "Best six months"),
    (&["jbudt_dow", "jbudt_dow_stocks"], "Day of week pattern"),
    (&["jtwl_jk", "jtwl_jk_skip"], "J-month / K-month winners minus losers"),
    (&["jr_sne_l", "jr_sne_s"], "Simple count: three higher highs"),
    (&["hkmmts_bb_fade", "hkmmts_bb_fade_2day"], "Bollinger Band fade, exit same-day close"),
    (&["hcta_hcd", "hcta_lcd"], "High Close Doji"),
    (&["ha6mk_wedge_buy", "ha6mk_wedge_sell"], "Wedge Buy: two inside days, close above the 20-day average, buy 1/8 over the last high"),
    (&["ha6mk_smart_buy", "ha6mk_smart_sell"], "Smart Buy: three lower highs and lows on black bars, higher than average volume, buy 1/8 over the last high"),
    (&["ha6mk_revival_buy", "ha6mk_revival_sell"], "Revival Buy: down day closing in its bottom 25%, then up day in its top 25% above the 20-day average"),
    (&["fcfail_long", "fcfail_short"], "TL-Failure Swing long: 20-bar low retest with MACD < 0 above its 20-bar low"),
    (&["apwms_ad10", "apwms_ad10_nse"], "A-D overbought-oversold indicator: 10-day total of advances minus declines, zero crossings"),
    (&["lwnl_krut_buy", "lwnl_krut_sell"], "Krutsinger gap buy: high below the prior low, buy the open"),
    (&["lwnl_keyrev_buy", "lwnl_keyrev_sell"], "Key reversal buy"),
    (&["lwnl_gap_fail_300", "lwnl_gap_fail_525"], "S&P gap failure: 2.00-pt gap, enter 3.00 pts back through the open, exit on the close"),
    (&["lwmdc_open_up_oc", "lwmdc_open_down_oc"], "S&P opens above the prior close: buy the open, exit the close"),
    (&["lwlts_3up_tue_sell", "lwlts_3up_thu_sell_bonds"], "Third up close above yesterday's high on Tuesday"),
    (&["lwcmc_turtle_20_10", "lwcmc_turtle_commodities"], "Turtle short-term system as stated: 20-day breakout, 10-day exit"),
    (&["kfaber_ts34", "kfaber_ms"], "Aberration, ABBERATION.TXT copy: Bollinger(34,2) close breakout, exit at the 34-day SMA, next open"),
    (&["mbsot_inside_sd_up", "mbsot_inside_sd_dn"], "Inside day low upward breakout with SD:5 divergence"),
    (&["mpts_rs_10_26", "mpts_rs_3_10"], "RS system: 10/26-week MA crossover of price and RS line"),
];
fn merged(id: &str) -> Option<(&'static str, &'static str)> {
    MERGE.iter().find(|(ids, _)| ids.contains(&id)).map(|(ids, name)| (ids[0], *name))
}

/// System stem of a strategy name (same normalisation as the audit: authors/conv-1123/Q390-families.tsv).
pub fn stem(name: &str) -> String {
    let n = name.to_lowercase();
    let n = n.split('(').next().unwrap_or("").split('·').next().unwrap_or("").split(" w/").next().unwrap_or("").to_string();
    let n: String = n.chars().map(|c| if c.is_ascii_digit() || ".%,$/-".contains(c) { ' ' } else { c }).collect();
    n.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn names() -> &'static HashMap<String, &'static str> {
    static M: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    M.get_or_init(|| crate::books::catalogue().into_iter().map(|d| (d.id.to_string(), d.name)).collect())
}
/// Group name of a stem group = its shortest member name (ties: alphabetical), so every member shows the same title.
fn groups() -> &'static HashMap<String, &'static str> {
    static G: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    G.get_or_init(|| {
        let mut g: HashMap<String, &'static str> = HashMap::new();
        for d in crate::books::catalogue() {
            let Some(f) = crate::books::family_of(d.id) else { continue };
            if !SPLIT.iter().any(|(fam, m)| *fam == f.0 && *m == Mode::Stem) { continue; }
            let key = format!("{}~{}", f.0, stem(d.name));
            let better = |cur: &str| (d.name.len(), d.name) < (cur.len(), cur);
            if g.get(&key).map_or(true, |cur| better(cur)) { g.insert(key, d.name); }
        }
        g
    })
}
fn leak(s: String) -> &'static str { Box::leak(s.into_boxed_str()) }

/// Apply the split to a module's (family id, family name, variant) answer for `id`.
pub fn apply(id: &str, f: (&'static str, &'static str, &'static str)) -> (&'static str, &'static str, &'static str) {
    let Some((_, mode)) = SPLIT.iter().find(|(fam, _)| *fam == f.0) else { return f };
    let Some(name) = names().get(id).copied() else { return f };
    static MEMO: std::sync::Mutex<Option<HashMap<String, (&'static str, &'static str, &'static str)>>> = std::sync::Mutex::new(None);
    if let Some(hit) = MEMO.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id)) { return *hit; }
    let out = match mode {
        Mode::Each => match merged(id) { Some((key, shown)) => (key, shown, name), None => (leak(id.to_string()), name, "") },
        Mode::Stem => {
            let s = stem(name);
            let k = format!("{}~{}", f.0, if s.is_empty() { id.to_string() } else { s });
            let shown = groups().get(&k).copied().unwrap_or(name);
            (leak(k), shown, if f.2.is_empty() { name } else { f.2 })
        }
    };
    MEMO.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(id.to_string(), out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    /// (family, ids in the family, methods after the split) at 24 Nov 2026: update when ids are added to these families.
    const PINS: &[(&str, usize, usize)] = &[("mssta_systems", 38, 34), ("jchr2", 15, 15), ("msws_gm8", 15, 15), ("mstt_equis", 17, 16), ("khtwg", 18, 18), ("apwms_other", 24, 24), ("mbhfe_macro", 20, 20), ("kdta_other", 18, 18), ("capttm_other", 17, 17), ("cktwo", 13, 13), ("tdperl_other", 12, 10), ("apsmts_other", 11, 11), ("apoi_other", 12, 12), ("lbi12_twelve", 12, 12), ("lebcafm_daytrading", 11, 11), ("mbsot_macro", 11, 11), ("tkttl_setups", 11, 11), ("jchr1_other", 10, 10), ("hbqts_filters", 10, 10), ("lebfut_futures", 10, 10), ("jhbct_charting", 9, 9), ("tdwb_other", 9, 9), ("vsbrw_other", 9, 9), ("mslib_misc", 9, 9), ("mslib_hr", 9, 9), ("cov_tfm", 8, 8), ("lwdg2_daytrade", 8, 8), ("putg_studies", 8, 8), ("jbcdt_intraday", 8, 8), ("hsta_stats", 8, 8), ("tdnmtt_other", 8, 8), ("maetf_alloc", 8, 8), ("cbpst_acme", 8, 8), ("ramtm_models", 8, 8), ("acbff_other", 7, 7), ("mzwws_models", 7, 7), ("mpmm_interp", 7, 7), ("cgift_nt", 7, 7), ("dgnl_spi", 7, 7), ("atm01_tsl", 7, 7), ("kllien_nt", 12, 12), ("pbwts_examples", 6, 6), ("ehmd_indicators", 6, 6), ("tdnsta_other", 6, 6), ("mzwws_seasonal", 6, 6), ("wbmdd_other", 6, 6), ("jbcaf_nt", 6, 6), ("dgnl_methods", 6, 6), ("atm00_tsl", 6, 6), ("gg_nt", 9, 9), ("bstacm_nt", 6, 6), ("mmft_boucher", 5, 5), ("lwdg2_tools", 5, 5), ("mstt_wow", 147, 107), ("kets_ma", 52, 20), ("kdta_breadth", 16, 8), ("mbsot_appel", 8, 4), ("atm04_counter", 6, 5), ("atm10", 6, 5), ("fotol", 6, 6), ("jb30d_rev", 5, 2), ("hsta_holiday", 5, 5), ("lwrsr_other", 5, 5), ("kfst_other", 5, 5), ("mkits_fx", 5, 3), ("mkits_other", 5, 5), ("rwmts_bands", 5, 3), ("dmst2_breakout", 5, 4), ("lwppt", 5, 5), ("lwmil", 5, 5), ("lwcot_cot", 5, 5), ("rwtlc_disc", 5, 5), ("mahrs_income", 5, 4), ("lkcpt_barnes", 5, 3), ("ndbrm_tape", 5, 3), ("lwad", 5, 5), ("dvetf_style", 5, 2), ("jbeft_intraday", 5, 4), ("jbeft_other", 5, 5), ("kfgei_weekly", 5, 3), ("prpr", 5, 5), ("hkcgdt_nt", 5, 4), ("atm03_counter", 5, 4), ("atm04_trend", 5, 3), ("ftm_km", 5, 2), ("atmrc", 5, 4), ("lwnl_patterns", 5, 5), ("lwnl_od", 5, 2), ("wmny_timing", 5, 5), ("ftm2_nd", 5, 5), ("ftm2_nt", 5, 5), ("mbbb2_bigblue2", 5, 5), ("mslib_carayo", 5, 4), ("csmlt_nt", 7, 7), ("djhta_nt", 5, 5), ("pvelez_nt", 5, 5), ("epfpp_nt", 5, 5), ("jfeot_tests", 5, 5), ("otvt_hv", 4, 2), ("cov_turtle", 4, 3), ("hpetf_mdd", 4, 2), ("tharp_common", 5, 5), ("lwlts_tdw", 4, 2), ("tcdt_other", 4, 3), ("jt_bollinger", 4, 2), ("lebcafm_adx", 4, 4), ("ehrs_indicators", 4, 4), ("ehmtc", 4, 4), ("hsta_forecast", 4, 4), ("rgs_toolbox", 4, 4), ("kfbpm_2sys", 4, 3), ("dlost_pullbacks", 4, 4), ("mbhfe_breadth", 4, 2), ("mbhfe_stocks", 4, 4), ("mbsot_timing_nt", 4, 4), ("mkits_dax", 4, 2), ("rwmts_ma", 4, 2), ("hbqts_osc", 4, 4), ("hbiab_misc", 4, 4), ("dmast_poly", 4, 3), ("eltfl_tools", 4, 4), ("lwsss", 4, 4), ("gb10_or", 4, 4), ("rwtlc_rsix", 4, 2), ("lkcpt_bernstein", 4, 3), ("lkcpt_jensen", 4, 3), ("jsdow_composite", 4, 4), ("mzwws_thrust", 4, 2), ("rjmil_systems", 4, 4), ("dvetf_sector", 4, 2), ("dl10b_resumption", 4, 4), ("kfgei_alloc", 4, 4), ("dgdwb_darvas", 4, 2), ("sglr_cal", 4, 4), ("cgtdd_judgement", 4, 4), ("palets_dv", 4, 2), ("zsms", 4, 3), ("sbcft_filters", 4, 3), ("ckbtm_lists", 4, 4), ("phbt_surveys", 4, 2), ("mpasi_nt", 4, 3), ("mjzz", 4, 4), ("mlhpt_bo", 4, 4), ("cpgap_gap_fill", 4, 3), ("atm03_trend", 4, 4), ("atmmisc", 4, 4), ("lwicw_holidays", 7, 7), ("ltsfut", 4, 4), ("ccl08_options", 4, 4), ("bfmm_mm1", 4, 3), ("rinadz_osc", 4, 4), ("mslib_ma", 4, 4), ("rrlft", 4, 4), ("mptae_ma", 4, 4), ("fzhci_nt", 4, 4), ("mm_nt", 6, 6), ("onc_nt", 4, 4), ("jjm_nt", 6, 6), ("rwarms_nt", 7, 7), ("jkennedy_nt", 6, 6), ("gmaclean_nt", 4, 4), ("dmpub", 4, 3), ("scevkc", 4, 2), ("mscvl_systems", 29, 21), ("msadd_candle", 20, 10), ("acbff_eitheror", 18, 7), ("mkits_gold", 15, 10), ("acbff_calendar", 14, 3), ("msadd_misc", 13, 6), ("atm02_tsl", 12, 9), ("msadd_stoch", 12, 4), ("acbff_extremes", 12, 6), ("masmt_cal", 11, 5), ("jscgf", 11, 7), ("atmcsa", 11, 9), ("lwlts_oops", 10, 2), ("msadd_trix", 10, 4), ("mbsot_patterns_nt", 9, 9), ("cwin_windows", 9, 4), ("wdgig_other", 9, 4), ("rwmts_intraday", 9, 5), ("hbqts_entries", 9, 8), ("acbff_potpourri", 8, 6), ("svtv2_rules", 8, 8), ("jswct_campaign", 8, 8), ("mslib_combined", 8, 7), ("msadd_rsi", 8, 3), ("ws5_momentum_windows", 7, 6), ("jsgsta", 7, 7), ("ch_ntt_ideas", 7, 7), ("wdnbp_other", 7, 5), ("ecqt", 7, 6), ("lkcpt_krut", 7, 6), ("lebws", 7, 5), ("masmt_ma", 7, 2), ("wmny_breadth", 7, 4), ("cov_wott", 6, 5), ("lwlts_vb", 6, 2), ("mhp_other", 6, 3), ("lkcpt_chande", 6, 4), ("lkcpt_demark", 6, 5), ("acbff_patterns", 6, 3), ("fejmma_mma", 6, 2), ("sbma_single", 6, 5), ("mapsl", 6, 6), ("msws_gm1", 6, 5), ("jcurt_other", 6, 6), ("strmm_rs", 5, 3), ("lebtc_exits", 5, 4), ("rgc_calendar", 11, 7), ("gadm", 10, 7), ("kpss_month", 12, 9), ("rgc_breakout", 8, 8), ("lkqts_cb", 10, 10), ("masmt_pres", 7, 6), ("lwlts_month", 9, 9), ("kpss_elec", 12, 7), ("tdperl_short_term", 6, 3), ("ptjmt_cvr", 6, 6), ("ats_cvr", 6, 5), ("mpmm_cm", 6, 4), ("kpss_may", 6, 5), ("kpss_hol", 6, 4), ("kpss_cycles", 6, 5), ("kpss_decade", 7, 6), ("hbiab_ma", 6, 3), ("hbqts_ma", 10, 4), ("ch_reversal", 6, 6), ("ch_cbo", 6, 6), ("ch_cbpb", 5, 5), ("strtw_meander", 6, 5), ("scevst", 4, 4), ("lwstc", 5, 5), ("hsta_best6", 4, 3), ("ch_bottom", 4, 4), ("prap3", 5, 5), ("pfpd", 5, 5), ("lwicw_tdom", 5, 5), ("acbff_six", 7, 7), ("rwmts_dmi", 4, 3), ("masmt_pct", 4, 3), ("kpss_jan", 6, 6), ("ccl08_crdt", 10, 6), ("atm03_outside", 4, 3), ("svtvc_dti", 4, 4), ("nf_results", 4, 4), ("rf_nt", 7, 7), ("jcarter_nt", 7, 7), ("kmoneil_nt", 6, 6), ("snison_nt", 5, 5), ("rmerriman_nt", 5, 5), ("jtduffy_nt", 5, 5), ("jp_nt", 5, 5), ("gangell_nt", 5, 5), ("fg_nt", 5, 5), ("swirrick_nt", 4, 4), ("swb_nt", 4, 4), ("mda_nt", 4, 4), ("lp_nt", 4, 4), ("jlb_nt", 4, 4), ("jlangham_nt", 4, 4), ("gby_nt", 4, 4), ("lwnl_seasonal", 32, 7), ("lwnl_holiday", 10, 8), ("rwtlc_rsitrend", 5, 3), ("rgt_breakout", 5, 3), ("mbsot_rgp", 5, 3), ("ts247_24_7", 3, 2), ("t2w_ste", 3, 3), ("ststw_rule1", 3, 2), ("strtw_bj", 3, 3), ("spmt_mts", 3, 2), ("rwmts_stoch", 3, 3), ("radge_oc", 3, 2), ("mslib_bns", 3, 3), ("sprfs", 8, 5), ("lwicw_tdw", 8, 4), ("stkch_gap", 6, 6), ("rcmm", 5, 5), ("jb624_mac", 5, 5), ("wmny_candles", 3, 3), ("swsp_fund", 3, 3), ("smc_nt", 3, 3), ("rjspr_reloaded", 3, 3), ("rgc_gap", 3, 3), ("phbt_vix", 3, 3), ("bwntd_system", 5, 5), ("tharp_breakout", 3, 3), ("tcsp", 3, 3), ("tcdt_oc", 3, 3), ("tbsyn", 3, 3), ("tbpk_setups", 3, 3), ("swsp_stage", 3, 3), ("swsp_market", 3, 3), ("svmws_trend_change", 3, 3), ("strtw_other", 3, 3), ("strmm_other", 3, 3), ("stad_stats", 3, 3), ("ss_ch14", 3, 3), ("spmt_options", 3, 3), ("skdab_nt", 3, 3), ("scevmr", 3, 3), ("scaanrsi", 3, 3), ("sbcig_calendar", 3, 3), ("rwmts_osc", 3, 3), ("rgc_other", 3, 3), ("rgc_intermarket", 3, 3), ("rdwyck_nt", 3, 3), ("rborowski_nt", 3, 3), ("pstc_portfolio", 3, 3), ("pstc08_other", 3, 3), ("prap2", 3, 3), ("phbttk_other", 3, 3), ("pbwts_research", 3, 3), ("pbwts_channels", 3, 3), ("ndbrm_other", 3, 3), ("ndbrm_model", 3, 3), ("ndbrm_external", 3, 3), ("mzwws_other", 3, 3), ("msftp_plans", 3, 3), ("msadd_fw", 3, 3), ("vv_nt", 3, 3), ("lwnl_needs_data", 3, 3), ("lwic6_other", 3, 3), ("kfst_exp", 3, 3), ("jk_buy_monday", 3, 2), ("jhs35_spike", 3, 3), ("jhbct_weekly", 3, 3), ("jgasn_retro", 3, 1), ("jbudt_mac", 3, 3), ("jbcdt2_dbo", 3, 1), ("hbqts_pattern", 3, 2), ("gfstsb_inside", 3, 3), ("ftm_mt", 3, 3), ("bcsts_swing", 3, 3), ("mbsot_outside", 3, 2), ("mbsot_cgc", 3, 2), ("mpmm_dev", 3, 2), ("kftsm_breakout", 3, 3), ("kfcd_volume", 3, 3), ("jb30d_seasonal", 3, 3), ("ftm2_rg_seas", 3, 3), ("cpsit", 3, 3), ("clfs_ddf", 3, 3), ("ch_intermarket", 3, 3), ("bergsth_sys", 3, 3), ("mpts_ma", 3, 2), ("lwmdc_fdom", 3, 3), ("lwicw_oops", 3, 2), ("mpts_inter", 3, 3), ("mptae_nt", 3, 3), ("mpmm_kst", 3, 3), ("mpcse_nt", 3, 3), ("mhs_other", 3, 3), ("mccic_nt", 3, 3), ("lwnl_not_testable", 3, 3), ("lwmds", 3, 3), ("lwlts_patterns", 3, 3), ("lwlts_other", 3, 3), ("lwicw_setups", 3, 3), ("lwfc10", 3, 3), ("lkqts_vix", 3, 3), ("lebtcb_ideas", 3, 3), ("lebtc_adx", 3, 3), ("lebsp_index", 3, 3), ("lebcafm_other", 3, 3), ("kwcci", 3, 3), ("kpss_kti", 3, 3), ("kets_ai", 3, 3), ("kdittmann_nt", 3, 3), ("jgasn_sun", 3, 3), ("jbtifm_other", 3, 3), ("jbhsms_other", 3, 3), ("jbcdt2_other", 3, 3), ("jbcdt2_intraday", 3, 3), ("jbcdt2_calendar", 3, 3), ("jaugen_nt", 3, 3), ("hsta_cycle", 3, 3), ("hbqts_season", 3, 3), ("habell_nt", 3, 3), ("elcim_tools", 3, 3), ("ebdtf_nt", 3, 3), ("dlost_timing", 3, 3), ("dl10b_transition", 3, 3), ("darvas_nt", 3, 3), ("cjlmom_earn", 3, 3), ("ch_vidya", 3, 3), ("ch_adx", 3, 3), ("cgtdd_money", 3, 3), ("capttm_ma", 3, 3), ("bwtc1_fractal", 3, 3), ("mpsel_ma", 3, 3), ("baboops_oops", 3, 3), ("apta_macd", 3, 3), ("sbma_cross", 10, 3), ("lwmdc_od", 8, 4), ("strtw_gd", 7, 7), ("otvt_cvr1", 5, 2), ("lwpro_close_open", 5, 3), ("strmm_harris", 4, 4), ("ss_moore_oops", 4, 2), ("rwmts_macd", 4, 3), ("rwmts_cross", 4, 4), ("mpts_triple", 4, 4), ("lwlts_outside", 4, 2), ("jr_123", 4, 2), ("wwnc_dmi", 2, 2), ("vsbrw_december", 2, 1), ("upg18_parrot", 2, 2), ("tdperl_tdline", 2, 1), ("tdperl_setup", 2, 1), ("t2w_r90", 2, 1), ("t2w_pr1", 2, 2), ("strtw_sdb", 2, 2), ("strtw_dirslope", 2, 2), ("stkch_k39", 2, 2), ("stad_spread4", 2, 1), ("stad_pivot", 2, 2), ("stad5_curbond", 2, 2), ("ss_turtle", 2, 2), ("ss_news", 2, 2), ("ss_moore_gapf", 2, 1), ("ss_adx_gapper", 2, 2), ("spmt_eom_down", 2, 2), ("scbulrsi", 2, 2), ("rwtlc_ichi", 2, 2), ("rwmts_psar", 2, 2), ("rwmts_cb", 2, 2), ("rp_range", 2, 1), ("rp_ma", 2, 1), ("rinadz_rsi9", 2, 2), ("rdhcb_channel", 2, 2), ("rchsc_ema", 2, 2), ("ravcs_emv", 2, 2), ("tcdt_idpat", 5, 5), ("apmacd_rules", 5, 5), ("rp_examples", 4, 4), ("wdgig_swing", 2, 2), ("vsbrw_calendar", 2, 2), ("tchnl", 2, 2), ("swsp_other", 2, 2), ("svtvc_trend_change", 2, 2), ("ststw_overnight", 2, 2), ("stkch_hill_ma", 2, 2), ("stfun", 2, 2), ("stad_bb", 2, 2), ("stad9_iic", 2, 2), ("ss_tick", 2, 2), ("sfo_other", 2, 2), ("scvks", 2, 2), ("scjlme_equity", 2, 2), ("scchvid", 2, 2), ("sbma_price_ma", 2, 2), ("rwtlc_vol", 2, 2), ("rjtg_simple", 2, 2), ("rhlss", 2, 2), ("rgc_fundamental", 2, 2), ("atm03_other", 3, 3), ("apta_vol", 3, 3), ("apta_mood", 3, 3), ("apta_cycles", 3, 3), ("apsmts_two_ma", 3, 3), ("apsmts_ma", 3, 3), ("aatt_vstop", 3, 3), ("nf_quadram", 6, 4), ("aqrtf_tsmom", 5, 3), ("palets_av", 2, 1), ("nf_r2", 2, 1), ("nf_heine", 2, 1), ("nf_cqiii", 2, 2), ("nf_channel25", 2, 1), ("kdta_apple", 2, 2), ("gfstsb_ma", 2, 1), ("ftm2_zg", 2, 2), ("ftm2_mm", 2, 2), ("ftm_kf", 2, 2), ("elmts4_ts4", 2, 2), ("el_force_index", 2, 2), ("dgmf_tezel", 2, 2), ("apta_season", 2, 1), ("jbcdt_gap", 2, 2), ("jb624_stoch", 2, 2), ("jb30d_oc8", 2, 2), ("hwdti_ma", 2, 2), ("jbudt_tb", 2, 2), ("jbudt_dow", 2, 1), ("jtwl_momentum", 2, 1), ("jt_luxor", 2, 2), ("jr_sne", 2, 1), ("jmls_ls", 2, 2), ("hkmmts_bb", 2, 1), ("hcta_doji", 2, 1), ("ha6mk_wedge", 2, 1), ("ha6mk_smart", 2, 1), ("ha6mk_revival", 2, 1), ("fcfail_fs", 2, 1), ("ch_pullback", 2, 2), ("atbig", 2, 2), ("arebta_trend_br_nse", 2, 2), ("arebta_trend_br", 2, 2), ("arebta_trend", 2, 2), ("apwms_ad", 2, 1), ("alfrd_onyx", 2, 2), ("acbff_rx", 2, 2), ("lwnl_krut", 2, 1), ("lwnl_keyrev", 2, 1), ("lwnl_gap_fail", 2, 1), ("lwmdc_open", 2, 1), ("lwlts_3up", 2, 1), ("lwcmc_turtle", 2, 1), ("lkqts_nvb", 2, 2), ("lebsp_piranha", 2, 2), ("kfaber", 2, 1), ("mbsot_inside", 2, 1), ("mpts_rs", 2, 1), ("msnib_ma40w", 2, 2), ("pbwts_dow", 2, 2), ("pbwts_dbs", 2, 2), ("rarsys_ste", 2, 2), ("putg_vendor", 2, 2), ("phbt_pc", 2, 2), ("pbwts_donchian", 2, 2), ("pbwts_daytrade", 2, 2), ("mtpos_nt", 2, 2), ("mslib_mo", 2, 2), ("mpmm_wilder", 2, 2), ("mmcrae_nt", 2, 2), ("mlhpt_ma", 2, 2), ("mha_patterns", 2, 2), ("metwo_nt", 2, 2), ("lydpes_nt", 2, 2), ("lwmdc_other", 2, 2), ("lwmdc_intraday", 2, 2), ("lwmdc_bonds", 2, 2), ("lwicw_sp_other", 2, 2), ("lwicw_bonds", 2, 2), ("lwcot_random", 2, 2), ("lwcmc_setups", 2, 2), ("lkcpt_wilder", 2, 2), ("lkcpt_control", 2, 2), ("kftsm_seasonal", 2, 2), ("kfsc_momentum", 2, 2), ("kfsc_bands", 2, 2), ("kfgei_other", 2, 2), ("kfcd_risk", 2, 2), ("kdta_short_term", 2, 2), ("jsdow_other", 2, 2), ("jsdow_dow", 2, 2), ("jt_bom", 2, 2), ("jtdpls_pulsar", 2, 2), ("jkofc_ma", 2, 2), ("jbcaf_timing", 2, 2), ("hsta_month", 2, 2), ("gfstsb_misc", 2, 2), ("ftm_zg", 2, 2), ("ftm2_rg_game", 2, 2), ("ehmd_lms", 2, 2), ("dvetf_chart", 2, 2), ("dmst2_momentum", 2, 2), ("dlstfl_timing", 2, 2), ("dlstfl_patterns", 2, 2), ("dlost_micro", 2, 2), ("dl10b_gaps", 2, 2), ("csmlt_conq", 2, 2), ("cov_tf", 2, 2), ("cov_tc", 2, 2), ("cjlmom_price", 2, 2), ("cbsiws_nt", 2, 2), ("bwtc2_wise", 2, 2), ("bwtc1_rhythm", 2, 2), ("bwntd_ao", 2, 2), ("bergsth_ind", 2, 2), ("bab80_mom", 2, 2), ("ats_hv", 2, 2), ("atm04_other", 2, 2), ("atm04_altucher", 2, 2), ("atm03_seasonal", 2, 2), ("atm03_patterns", 2, 2), ("atm03_osc", 2, 2), ("apta_roc", 2, 2), ("apta_charts", 2, 2), ("apta_breadth", 2, 2), ("apsmts_channel", 2, 2), ("apitc_nt", 2, 2), ("jbsmsw_dca", 2, 2), ("lwnl_proj", 2, 2), ("prap1", 2, 2)];
    #[test]
    fn stems_group_variants() {
        assert_eq!(stem("200 dma violated by 100%"), stem("200 dma violated by 50%"));
        assert_eq!(stem("Dual SMA crossover · next open (Test 1)"), stem("Dual SMA crossover · limit entry (Test 2)"));
        assert_ne!(stem("Gap1 System (Ton Maas)"), stem("Hammer CCI"));
    }
    /// The split is display grouping only: it never touches an id, a rule or a result. Every catalogue id still resolves a family,
    /// ids outside the split families keep exactly their module's family, ids inside get a key derived from the original family.
    #[test]
    fn split_is_grouping_only() {
        let cat = crate::books::catalogue();
        let mut seen = std::collections::HashSet::new();
        for d in &cat { assert!(seen.insert(d.id), "duplicate id {}", d.id); }
        for d in &cat {
            let Some(orig) = crate::books::family_of(d.id) else { continue };
            let now = crate::connors::family_of(d.id);
            assert_ne!(now.0, "other", "{} lost its family", d.id);
            match SPLIT.iter().find(|(f, _)| *f == orig.0) {
                None => assert_eq!(now.0, orig.0, "{} must keep its family", d.id),
                Some((f, Mode::Each)) => assert_eq!(now.0, merged(d.id).map_or(d.id, |m| m.0), "{} (family {f}) must be its own method (or its merged variant group)", d.id),
                Some((f, Mode::Stem)) => assert!(now.0.starts_with(&format!("{f}~")), "{} key {}", d.id, now.0),
            }
        }
    }
    /// R4 #387(b): the grouping never changes an id or a rule. The catalogue (ids in order, each id's name, rule text and notes) is identical
    /// before and after every id has been put through `family_split::apply`, and every id is still a catalogue id exactly once.
    #[test]
    fn grouping_never_changes_ids_or_rules() {
        let snap = || crate::connors::catalogue().iter().map(|d| (d.id, d.name, d.rules.to_vec(), d.notes)).collect::<Vec<_>>();
        let before = snap();
        let ids: std::collections::HashSet<&str> = before.iter().map(|b| b.0).collect();
        for d in crate::books::catalogue() { assert!(ids.contains(d.id), "book card {} missing from the catalogue", d.id); }
        for (id, ..) in &before {
            let orig = crate::books::family_of(id).unwrap_or(("other", "Other", ""));
            let now = apply(id, orig);
            assert!(!now.0.is_empty() && !now.1.is_empty(), "{id} lost its method key or name");
        }
        assert!(before == snap(), "ids, names, rules and notes must be identical after the grouping");
        let mut seen = std::collections::HashSet::new();
        assert!(before.iter().all(|b| seen.insert(b.0)), "duplicate id");
    }
    /// Per-family method counts, so a split cannot drift silently (R4 #387).
    #[test]
    fn per_family_method_counts() {
        let cat = crate::books::catalogue();
        let mut bad = vec![];
        for (fam, ids, methods) in PINS {
            let keys: std::collections::HashSet<&str> = cat.iter().filter(|d| crate::books::family_of(d.id).map_or(false, |f| f.0 == *fam)).map(|d| crate::connors::family_of(d.id).0).collect();
            let n = cat.iter().filter(|d| crate::books::family_of(d.id).map_or(false, |f| f.0 == *fam)).count();
            if (n, keys.len()) != (*ids, *methods) { bad.push(format!("{fam}: pinned ({ids}, {methods}), found ({n}, {})", keys.len())); }
        }
        assert!(bad.is_empty(), "family counts drifted: {bad:?}");
    }
    /// Variants that differ only by a number / parameter / version suffix are ONE method (R4 #387 audit: Regress Slope 1-4 etc.).
    #[test]
    fn numbered_variants_are_one_method() {
        for (ids, _) in MERGE {
            let keys: std::collections::HashSet<&str> = ids.iter().map(|id| crate::connors::family_of(id).0).collect();
            assert_eq!(keys.len(), 1, "{ids:?} must share one method key");
            assert_eq!(*keys.iter().next().unwrap(), ids[0]);
        }
        assert_ne!(crate::connors::family_of("mssta_ma_asimetric").0, crate::connors::family_of("mssta_ma_100").0);
    }
    /// Reverted families stay ONE method (R4 #387: pattern x filter grids, fill / stop variants, table rows).
    #[test]
    fn grids_and_variants_stay_one_method() {
        let cat = crate::books::catalogue();
        for fam in ["msws_gm3", "msws_gm2", "msws_gm4", "acbff_intraday", "lwnl_commodity", "jsats", "msadd_cci", "r3r4"] {
            let keys: std::collections::HashSet<&str> = cat.iter().filter(|d| crate::books::family_of(d.id).map_or(false, |f| f.0 == fam)).map(|d| crate::connors::family_of(d.id).0).collect();
            assert!(keys.len() <= 1, "family {fam} must stay one method, found {}", keys.len());
        }
    }
    /// Q526 audit helper (not run by default): VAULT_FAMILY_DUMP=<file> cargo test dump_families -- --ignored
    /// writes one TSV row per catalogue id: id, book, orig family key, current method key, family name, name, rules, notes.
    #[test]
    #[ignore]
    fn dump_families() {
        let Ok(path) = std::env::var("VAULT_FAMILY_DUMP") else { return };
        let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::from("id\tbook\torig_family\tmethod_key\tfamily_name\tname\trules\tnotes\n");
        for d in crate::connors::catalogue() {
            let orig = crate::books::family_of(d.id).map(|f| f.0).unwrap_or("-");
            let now = crate::connors::family_of(d.id);
            out.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", d.id, d.book, orig, now.0, clean(now.1), clean(d.name), clean(&d.rules.join(" | ")), clean(d.notes)));
        }
        std::fs::write(path, out).unwrap();
    }
}
