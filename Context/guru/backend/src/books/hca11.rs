//! Jeffrey A. Hirsch and John L. Person, "Commodity Trader's Almanac 2011" (catalogue row D013811): the 60 dated seasonal trades of the weekly calendar (pdf pp.14-120). Book id `hca11`.
//! Each weekly day block prints "Start Long|Short market (contract month) - accuracy since a year - End date - Page n"; the start dates were read from the page images by OCR (RapidOCR, authors/conv-1214/k3/ocr/D013811, weekdays checked against the 2011 calendar).
//! Every card runs only on the Norgate continuous contract of its own market (futures.rs CARDS_K3HC), like the hca13 cards. Lane K3 (17 Dec 2026, R4 #487c).
use crate::connors::{Ctx, Leg, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hca11";
const NOTE: &str = "[Printed dated seasonal trades; unverified] Each card is one trade the almanac's weekly calendar prints: a direction, a market with its contract month, a start day in the 2011 calendar, an end date and the printed accuracy since a year. 4 card-wide unstated choices (R4 #339): (1) the start and end are the 2011 calendar's month and day, used in every year, and a date is taken as the first session on or after it, at its close (a year whose first session lies more than 7 days after the date, as in the vault's first data year, is skipped); (2) the exit is the next occurrence of the printed end date after the start (the same or the next year); (3) the contract month the line names is the continuous contract of the market, a declared adaptation (R4 #340); (4) a win is a positive back-adjusted close-to-close move in the trade's direction, no costs. The weekdays of the start days were read from the page images and agree with the 2011 calendar. The book prints a year-by-year table for each trade (entry date and price per contract) that is not coded; the printed accuracy is a statement, compared in the gate row over the same years.";

/// (id, month, day, direction, exit kind, exit a, exit b): kind 0 = calendar date (month a, day b, in the same or the next year)
pub const ROWS: &[(&str, u32, u32, f64, u8, u32, u32)] = &[
    ("hca11_sp_0104_0121", 1, 4, -1.0, 0, 1, 21),
    ("hca11_6e_0105_0209", 1, 5, -1.0, 0, 2, 9),
    ("hca11_zw_0105_0509", 1, 5, -1.0, 0, 5, 9),
    ("hca11_sp_0124_0202", 1, 24, 1.0, 0, 2, 2),
    ("hca11_zb_0203_0407", 2, 3, -1.0, 0, 4, 7),
    ("hca11_6j_0208_0509", 2, 8, 1.0, 0, 5, 9),
    ("hca11_zs_0211_0527", 2, 11, 1.0, 0, 5, 27),
    ("hca11_cl_0214_0511", 2, 14, 1.0, 0, 5, 11),
    ("hca11_gc_0217_0315", 2, 17, -1.0, 0, 3, 15),
    ("hca11_si_0217_0425", 2, 17, -1.0, 0, 4, 25),
    ("hca11_sb_0218_0415", 2, 18, -1.0, 0, 4, 15),
    ("hca11_ng_0223_0421", 2, 23, 1.0, 0, 4, 21),
    ("hca11_cc_0314_0414", 3, 14, -1.0, 0, 4, 14),
    ("hca11_6j_0314_0401", 3, 14, -1.0, 0, 4, 1),
    ("hca11_6e_0315_0328", 3, 15, -1.0, 0, 3, 28),
    ("hca11_6b_0321_0420", 3, 21, 1.0, 0, 4, 20),
    ("hca11_zb_0427_0822", 4, 27, 1.0, 0, 8, 22),
    ("hca11_sp_0427_0607", 4, 27, 1.0, 0, 6, 7),
    ("hca11_le_0503_0615", 5, 3, -1.0, 0, 6, 15),
    ("hca11_hg_0511_0531", 5, 11, -1.0, 0, 5, 31),
    ("hca11_si_0513_0624", 5, 13, -1.0, 0, 6, 24),
    ("hca11_kc_0523_0809", 5, 23, -1.0, 0, 8, 9),
    ("hca11_6b_0527_0609", 5, 27, -1.0, 0, 6, 9),
    ("hca11_zb_0602_0616", 6, 2, 1.0, 0, 6, 16),
    ("hca11_cc_0602_0707", 6, 2, 1.0, 0, 7, 7),
    ("hca11_zs_0607_0728", 6, 7, -1.0, 0, 7, 28),
    ("hca11_zw_0608_1104", 6, 8, 1.0, 0, 11, 4),
    ("hca11_sb_0615_0801", 6, 15, 1.0, 0, 8, 1),
    ("hca11_le_0620_0207", 6, 20, 1.0, 0, 2, 7),
    ("hca11_zc_0624_0801", 6, 24, -1.0, 0, 8, 1),
    ("hca11_6b_0628_0721", 6, 28, 1.0, 0, 7, 21),
    ("hca11_sp_0715_0726", 7, 15, -1.0, 0, 7, 26),
    ("hca11_ng_0726_1021", 7, 26, 1.0, 0, 10, 21),
    ("hca11_cc_0727_1103", 7, 27, -1.0, 0, 11, 3),
    ("hca11_6s_0808_1014", 8, 8, 1.0, 0, 10, 14),
    ("hca11_kc_0816_0902", 8, 16, 1.0, 0, 9, 2),
    ("hca11_cc_0818_0922", 8, 18, 1.0, 0, 9, 22),
    ("hca11_gc_0824_0929", 8, 24, 1.0, 0, 9, 29),
    ("hca11_6e_0908_0930", 9, 8, 1.0, 0, 9, 30),
    ("hca11_cl_0913_1209", 9, 13, -1.0, 0, 12, 9),
    ("hca11_cc_0915_1101", 9, 15, -1.0, 0, 11, 1),
    ("hca11_6b_0919_1103", 9, 19, 1.0, 0, 11, 3),
    ("hca11_gc_1004_1108", 10, 4, -1.0, 0, 11, 8),
    ("hca11_si_1005_1031", 10, 5, -1.0, 0, 10, 31),
    ("hca11_6j_1018_0209", 10, 18, -1.0, 0, 2, 9),
    ("hca11_zs_1024_1109", 10, 24, 1.0, 0, 11, 9),
    ("hca11_6e_1026_0104", 10, 26, 1.0, 0, 1, 4),
    ("hca11_sp_1027_1227", 10, 27, 1.0, 0, 12, 27),
    ("hca11_zc_1028_0510", 10, 28, 1.0, 0, 5, 10),
    ("hca11_he_1102_1121", 11, 2, 1.0, 0, 11, 21),
    ("hca11_cc_1104_1223", 11, 4, 1.0, 0, 12, 23),
    ("hca11_gc_1117_1202", 11, 17, 1.0, 0, 12, 2),
    ("hca11_zb_1118_0425", 11, 18, -1.0, 0, 4, 25),
    ("hca11_sb_1123_0207", 11, 23, -1.0, 0, 2, 7),
    ("hca11_6s_1125_1230", 11, 25, 1.0, 0, 12, 30),
    ("hca11_zw_1207_0106", 12, 7, 1.0, 0, 1, 6),
    ("hca11_zc_1208_0111", 12, 8, 1.0, 0, 1, 11),
    ("hca11_hg_1214_0223", 12, 14, 1.0, 0, 2, 23),
    ("hca11_6b_1228_0320", 12, 28, -1.0, 0, 3, 20),
    ("hca11_6s_1228_0228", 12, 28, -1.0, 0, 2, 28),
];

/// (id, name, rule line, Norgate symbol)
pub const SYMS: &[(&str, &str, &str, &str)] = &[
    ("hca11_sp_0104_0121", "Short s&p 500 Jan 4 to Jan 21", "Start Short S&P 500 (H, March) on the calendar date of Jan 4 (Tuesday in 2011), end Jan 21 (the 2011 calendar, printed accuracy 57.1 percent since 1983, page 14)", "&SP"),
    ("hca11_6e_0105_0209", "Short euro fx Jan 5 to Feb 9", "Start Short Euro FX (H, March) on the calendar date of Jan 5 (Wednesday in 2011), end Feb 9 (the 2011 calendar, printed accuracy 91.7 percent since 1999, page 16)", "&6E"),
    ("hca11_zw_0105_0509", "Short wheat Jan 5 to May 9", "Start Short Wheat (N, July) on the calendar date of Jan 5 (Wednesday in 2011), end May 9 (the 2011 calendar, printed accuracy 68.3 percent since 1970, page 18)", "&ZW"),
    ("hca11_sp_0124_0202", "Long s&p 500 Jan 24 to Feb 2", "Start Long S&P 500 (H, March) on the calendar date of Jan 24 (Monday in 2011), end Feb 2 (the 2011 calendar, printed accuracy 71.4 percent since 1983, page 20)", "&SP"),
    ("hca11_zb_0203_0407", "Short us t-bond Feb 3 to Apr 7", "Start Short US T-Bond (M, June) on the calendar date of Feb 3 (Thursday in 2011), end Apr 7 (the 2011 calendar, printed accuracy 66.7 percent since 1978, page 126)", "&ZB"),
    ("hca11_6j_0208_0509", "Long japanese yen Feb 8 to May 9", "Start Long Japanese Yen (M, June) on the calendar date of Feb 8 (Tuesday in 2011), end May 9 (the 2011 calendar, printed accuracy 55.9 percent since 1977, page 126)", "&6J"),
    ("hca11_zs_0211_0527", "Long soybeans Feb 11 to May 27", "Start Long Soybeans (N, July) on the calendar date of Feb 11 (Friday in 2011), end May 27 (the 2011 calendar, printed accuracy 54.8 percent since 1969, page 24)", "&ZS"),
    ("hca11_cl_0214_0511", "Long crude oil Feb 14 to May 11", "Start Long Crude Oil (N, July) on the calendar date of Feb 14 (Monday in 2011), end May 11 (the 2011 calendar, printed accuracy 85.2 percent since 1984, page 26)", "&CL"),
    ("hca11_gc_0217_0315", "Short gold Feb 17 to Mar 15", "Start Short Gold (J, April) on the calendar date of Feb 17 (Thursday in 2011), end Mar 15 (the 2011 calendar, printed accuracy 63.9 percent since 1975, page 126)", "&GC"),
    ("hca11_si_0217_0425", "Short silver Feb 17 to Apr 25", "Start Short Silver (K, May) on the calendar date of Feb 17 (Thursday in 2011), end Apr 25 (the 2011 calendar, printed accuracy 76.3 percent since 1973, page 28)", "&SI"),
    ("hca11_sb_0218_0415", "Short sugar no. 11 Feb 18 to Apr 15", "Start Short Sugar No. 11 (N, July) on the calendar date of Feb 18 (Friday in 2011), end Apr 15 (the 2011 calendar, printed accuracy 55.3 percent since 1973, page 126)", "&SB"),
    ("hca11_ng_0223_0421", "Long natural gas Feb 23 to Apr 21", "Start Long Natural Gas (N, July) on the calendar date of Feb 23 (Wednesday in 2011), end Apr 21 (the 2011 calendar, printed accuracy 75.0 percent since 1991, page 32)", "&NG"),
    ("hca11_cc_0314_0414", "Short cocoa Mar 14 to Apr 14", "Start Short Cocoa (N, July) on the calendar date of Mar 14 (Monday in 2011), end Apr 14 (the 2011 calendar, printed accuracy 76.3 percent since 1973, page 34)", "&CC"),
    ("hca11_6j_0314_0401", "Short japanese yen Mar 14 to Apr 1", "Start Short Japanese Yen (M, June) on the calendar date of Mar 14 (Monday in 2011), end Apr 1 (the 2011 calendar, printed accuracy 73.5 percent since 1977, page 126)", "&6J"),
    ("hca11_6e_0315_0328", "Short euro fx Mar 15 to Mar 28", "Start Short Euro FX (M, June) on the calendar date of Mar 15 (Tuesday in 2011), end Mar 28 (the 2011 calendar, printed accuracy 66.7 percent since 1999, page 126)", "&6E"),
    ("hca11_6b_0321_0420", "Long british pound Mar 21 to Apr 20", "Start Long British Pound (M, June) on the calendar date of Mar 21 (Monday in 2011), end Apr 20 (the 2011 calendar, printed accuracy 70.6 percent since 1976, page 36)", "&6B"),
    ("hca11_zb_0427_0822", "Long us t-bond Apr 27 to Aug 22", "Start Long US T-Bond (U, September) on the calendar date of Apr 27 (Wednesday in 2011), end Aug 22 (the 2011 calendar, printed accuracy 68.8 percent since 1978, page 42)", "&ZB"),
    ("hca11_sp_0427_0607", "Long s&p 500 Apr 27 to Jun 7", "Start Long S&P 500 (U, September) on the calendar date of Apr 27 (Wednesday in 2011), end Jun 7 (the 2011 calendar, printed accuracy 71.4 percent since 1982, page 126)", "&SP"),
    ("hca11_le_0503_0615", "Short live cattle May 3 to Jun 15", "Start Short Live Cattle (V, October) on the calendar date of May 3 (Tuesday in 2011), end Jun 15 (the 2011 calendar, printed accuracy 61.8 percent since 1976, page 44)", "&LE"),
    ("hca11_hg_0511_0531", "Short copper May 11 to May 31", "Start Short Copper (N, July) on the calendar date of May 11 (Wednesday in 2011), end May 31 (the 2011 calendar, printed accuracy 62.2 percent since 1973, page 48)", "&HG"),
    ("hca11_si_0513_0624", "Short silver May 13 to Jun 24", "Start Short Silver (N, July) on the calendar date of May 13 (Friday in 2011), end Jun 24 (the 2011 calendar, printed accuracy 64.9 percent since 1973, page 50)", "&SI"),
    ("hca11_kc_0523_0809", "Short coffee May 23 to Aug 9", "Start Short Coffee (U, September) on the calendar date of May 23 (Monday in 2011), end Aug 9 (the 2011 calendar, printed accuracy 72.2 percent since 1974, page 52)", "&KC"),
    ("hca11_6b_0527_0609", "Short british pound May 27 to Jun 9", "Start Short British Pound (U, September) on the calendar date of May 27 (Friday in 2011), end Jun 9 (the 2011 calendar, printed accuracy 65.7 percent since 1975, page 126)", "&6B"),
    ("hca11_zb_0602_0616", "Long us t-bond Jun 2 to Jun 16", "Start Long US T-Bond (U, September) on the calendar date of Jun 2 (Thursday in 2011), end Jun 16 (the 2011 calendar, printed accuracy 65.6 percent since 1978, page 127)", "&ZB"),
    ("hca11_cc_0602_0707", "Long cocoa Jun 2 to Jul 7", "Start Long Cocoa (U, September) on the calendar date of Jun 2 (Thursday in 2011), end Jul 7 (the 2011 calendar, printed accuracy 64.9 percent since 1973, page 127)", "&CC"),
    ("hca11_zs_0607_0728", "Short soybeans Jun 7 to Jul 28", "Start Short Soybeans (U, September) on the calendar date of Jun 7 (Tuesday in 2011), end Jul 28 (the 2011 calendar, printed accuracy 65.0 percent since 1970, page 127)", "&ZS"),
    ("hca11_zw_0608_1104", "Long wheat Jun 8 to Nov 4", "Start Long Wheat (Z, December) on the calendar date of Jun 8 (Wednesday in 2011), end Nov 4 (the 2011 calendar, printed accuracy 55.0 percent since 1970, page 127)", "&ZW"),
    ("hca11_sb_0615_0801", "Long sugar no. 11 Jun 15 to Aug 1", "Start Long Sugar No. 11 (V, October) on the calendar date of Jun 15 (Wednesday in 2011), end Aug 1 (the 2011 calendar, printed accuracy 60.0 percent since 1975, page 58)", "&SB"),
    ("hca11_le_0620_0207", "Long live cattle Jun 20 to Feb 7", "Start Long Live Cattle (J, April) on the calendar date of Jun 20 (Monday in 2011), end Feb 7 (the 2011 calendar, printed accuracy 65.0 percent since 1970, page 60)", "&LE"),
    ("hca11_zc_0624_0801", "Short corn Jun 24 to Aug 1", "Start Short Corn (U, September) on the calendar date of Jun 24 (Friday in 2011), end Aug 1 (the 2011 calendar, printed accuracy 67.5 percent since 1970, page 62)", "&ZC"),
    ("hca11_6b_0628_0721", "Long british pound Jun 28 to Jul 21", "Start Long British Pound (U, September) on the calendar date of Jun 28 (Tuesday in 2011), end Jul 21 (the 2011 calendar, printed accuracy 68.6 percent since 1975, page 127)", "&6B"),
    ("hca11_sp_0715_0726", "Short s&p 500 Jul 15 to Jul 26", "Start Short S&P 500 (U, September) on the calendar date of Jul 15 (Friday in 2011), end Jul 26 (the 2011 calendar, printed accuracy 67.9 percent since 1982, page 66)", "&SP"),
    ("hca11_ng_0726_1021", "Long natural gas Jul 26 to Oct 21", "Start Long Natural Gas (X, November) on the calendar date of Jul 26 (Tuesday in 2011), end Oct 21 (the 2011 calendar, printed accuracy 60.0 percent since 1990, page 68)", "&NG"),
    ("hca11_cc_0727_1103", "Short cocoa Jul 27 to Nov 3", "Start Short Cocoa (Z, December) on the calendar date of Jul 27 (Wednesday in 2011), end Nov 3 (the 2011 calendar, printed accuracy 67.6 percent since 1973, page 127)", "&CC"),
    ("hca11_6s_0808_1014", "Long swiss franc Aug 8 to Oct 14", "Start Long Swiss Franc (Z, December) on the calendar date of Aug 8 (Monday in 2011), end Oct 14 (the 2011 calendar, printed accuracy 71.4 percent since 1975, page 70)", "&6S"),
    ("hca11_kc_0816_0902", "Long coffee Aug 16 to Sep 2", "Start Long Coffee (Z, December) on the calendar date of Aug 16 (Tuesday in 2011), end Sep 2 (the 2011 calendar, printed accuracy 66.7 percent since 1974, page 72)", "&KC"),
    ("hca11_cc_0818_0922", "Long cocoa Aug 18 to Sep 22", "Start Long Cocoa (Z, December) on the calendar date of Aug 18 (Thursday in 2011), end Sep 22 (the 2011 calendar, printed accuracy 67.6 percent since 1973, page 76)", "&CC"),
    ("hca11_gc_0824_0929", "Long gold Aug 24 to Sep 29", "Start Long Gold (Z, December) on the calendar date of Aug 24 (Wednesday in 2011), end Sep 29 (the 2011 calendar, printed accuracy 60.0 percent since 1975, page 78)", "&GC"),
    ("hca11_6e_0908_0930", "Long euro fx Sep 8 to Sep 30", "Start Long Euro FX (Z, December) on the calendar date of Sep 8 (Thursday in 2011), end Sep 30 (the 2011 calendar, printed accuracy 90.9 percent since 1999, page 127)", "&6E"),
    ("hca11_cl_0913_1209", "Short crude oil Sep 13 to Dec 9", "Start Short Crude Oil (G, February) on the calendar date of Sep 13 (Tuesday in 2011), end Dec 9 (the 2011 calendar, printed accuracy 66.7 percent since 1983, page 80)", "&CL"),
    ("hca11_cc_0915_1101", "Short cocoa Sep 15 to Nov 1", "Start Short Cocoa (Z, December) on the calendar date of Sep 15 (Thursday in 2011), end Nov 1 (the 2011 calendar, printed accuracy 70.3 percent since 1973, page 127)", "&CC"),
    ("hca11_6b_0919_1103", "Long british pound Sep 19 to Nov 3", "Start Long British Pound (Z, December) on the calendar date of Sep 19 (Monday in 2011), end Nov 3 (the 2011 calendar, printed accuracy 65.7 percent since 1975, page 84)", "&6B"),
    ("hca11_gc_1004_1108", "Short gold Oct 4 to Nov 8", "Start Short Gold (Z, December) on the calendar date of Oct 4 (Tuesday in 2011), end Nov 8 (the 2011 calendar, printed accuracy 62.9 percent since 1975, page 127)", "&GC"),
    ("hca11_si_1005_1031", "Short silver Oct 5 to Oct 31", "Start Short Silver (Z, December) on the calendar date of Oct 5 (Wednesday in 2011), end Oct 31 (the 2011 calendar, printed accuracy 60.5 percent since 1972, page 86)", "&SI"),
    ("hca11_6j_1018_0209", "Short japanese yen Oct 18 to Feb 9", "Start Short Japanese Yen (H, March) on the calendar date of Oct 18 (Tuesday in 2011), end Feb 9 (the 2011 calendar, printed accuracy 61.8 percent since 1976, page 88)", "&6J"),
    ("hca11_zs_1024_1109", "Long soybeans Oct 24 to Nov 9", "Start Long Soybeans (F, January) on the calendar date of Oct 24 (Monday in 2011), end Nov 9 (the 2011 calendar, printed accuracy 61.9 percent since 1968, page 92)", "&ZS"),
    ("hca11_6e_1026_0104", "Long euro fx Oct 26 to Jan 4", "Start Long Euro FX (H, March) on the calendar date of Oct 26 (Wednesday in 2011), end Jan 4 (the 2011 calendar, printed accuracy 72.7 percent since 1999, page 94)", "&6E"),
    ("hca11_sp_1027_1227", "Long s&p 500 Oct 27 to Dec 27", "Start Long S&P 500 (H, March) on the calendar date of Oct 27 (Thursday in 2011), end Dec 27 (the 2011 calendar, printed accuracy 75.0 percent since 1982, page 96)", "&SP"),
    ("hca11_zc_1028_0510", "Long corn Oct 28 to May 10", "Start Long Corn (N, July) on the calendar date of Oct 28 (Friday in 2011), end May 10 (the 2011 calendar, printed accuracy 50.0 percent since 1968, page 98)", "&ZC"),
    ("hca11_he_1102_1121", "Long lean hogs Nov 2 to Nov 21", "Start Long Lean Hogs (G, February) on the calendar date of Nov 2 (Wednesday in 2011), end Nov 21 (the 2011 calendar, printed accuracy 65.9 percent since 1969, page 102)", "&HE"),
    ("hca11_cc_1104_1223", "Long cocoa Nov 4 to Dec 23", "Start Long Cocoa (H, March) on the calendar date of Nov 4 (Friday in 2011), end Dec 23 (the 2011 calendar, printed accuracy 52.6 percent since 1972, page 127)", "&CC"),
    ("hca11_gc_1117_1202", "Long gold Nov 17 to Dec 2", "Start Long Gold (G, February) on the calendar date of Nov 17 (Thursday in 2011), end Dec 2 (the 2011 calendar, printed accuracy 54.3 percent since 1975, page 104)", "&GC"),
    ("hca11_zb_1118_0425", "Short us t-bond Nov 18 to Apr 25", "Start Short US T-Bond (M, June) on the calendar date of Nov 18 (Friday in 2011), end Apr 25 (the 2011 calendar, printed accuracy 54.5 percent since 1977, page 106)", "&ZB"),
    ("hca11_sb_1123_0207", "Short sugar no. 11 Nov 23 to Feb 7", "Start Short Sugar No. 11 (H, March) on the calendar date of Nov 23 (Wednesday in 2011), end Feb 7 (the 2011 calendar, printed accuracy 55.3 percent since 1972, page 127)", "&SB"),
    ("hca11_6s_1125_1230", "Long swiss franc Nov 25 to Dec 30", "Start Long Swiss Franc (H, March) on the calendar date of Nov 25 (Friday in 2011), end Dec 30 (the 2011 calendar, printed accuracy 54.3 percent since 1975, page 127)", "&6S"),
    ("hca11_zw_1207_0106", "Long wheat Dec 7 to Jan 6", "Start Long Wheat (K, May) on the calendar date of Dec 7 (Wednesday in 2011), end Jan 6 (the 2011 calendar, printed accuracy 60.0 percent since 1970, page 110)", "&ZW"),
    ("hca11_zc_1208_0111", "Long corn Dec 8 to Jan 11", "Start Long Corn (N, July) on the calendar date of Dec 8 (Thursday in 2011), end Jan 11 (the 2011 calendar, printed accuracy 65.0 percent since 1970, page 127)", "&ZC"),
    ("hca11_hg_1214_0223", "Long copper Dec 14 to Feb 23", "Start Long Copper (K, May) on the calendar date of Dec 14 (Wednesday in 2011), end Feb 23 (the 2011 calendar, printed accuracy 68.4 percent since 1972, page 112)", "&HG"),
    ("hca11_6b_1228_0320", "Short british pound Dec 28 to Mar 20", "Start Short British Pound (M, June) on the calendar date of Dec 28 (Wednesday in 2011), end Mar 20 (the 2011 calendar, printed accuracy 68.6 percent since 1975, page 114)", "&6B"),
    ("hca11_6s_1228_0228", "Short swiss franc Dec 28 to Feb 28", "Start Short Swiss Franc (H, March) on the calendar date of Dec 28 (Wednesday in 2011), end Feb 28 (the 2011 calendar, printed accuracy 74.3 percent since 1975, page 116)", "&6S"),
];

pub fn row(id: &str) -> Option<&'static (&'static str, u32, u32, f64, u8, u32, u32)> { ROWS.iter().find(|r| r.0 == id) }
pub fn reviewed(id: &str) -> bool { row(id).is_some() }

pub fn catalogue() -> Vec<StrategyDef> {
    static CAT: std::sync::OnceLock<Vec<StrategyDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| SYMS.iter().map(|&(id, name, rule, _)| {
        let dir = row(id).map_or(1.0, |r| r.3);
        let line: &'static str = Box::leak(format!("E|{rule}").into_boxed_str());
        let exit_line: &'static str = Box::leak(match row(id) {
            Some(&(_, _, _, _, 0, a, b)) => format!("X|the same sentence: the position is closed 'on or about' the printed exit date ({a}/{b}) = the first session on or after it, at its close"),
            Some(&(_, _, _, _, _, a, _)) => format!("X|the same sentence: the position is closed after about {a} trading sessions, at the close"),
            None => String::new() }.into_boxed_str());
        let rules: &'static [&'static str] = Box::leak(vec![line, exit_line].into_boxed_slice());
        StrategyDef { id, name, group: "Commodity Trader's Almanac 2011 · dated trades", session: 0, dir: if dir > 0.0 { "Long" } else { "Short" },
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
    }).collect()).clone()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("hca11", "Commodity Trader's Almanac 2011 · dated trades", "calendar")) }
pub fn params(_id: &str) -> Option<Vec<crate::connors::ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let &(_, em, ed, dir, kind, a, b) = row(id)?;
    if from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    // first session on or after a 'YYYY-MM-DD' date
    let first_from = |date: &str, lo: usize| -> usize { lo + x.r[lo..].partition_point(|r| r.date.as_str() < date) };
    let y0: i32 = x.r[0].date[..4].parse().ok()?;
    let y1: i32 = x.r[n - 1].date[..4].parse().ok()?;
    let mut out = Vec::new();
    for y in y0..=y1 {
        let e = first_from(&format!("{y:04}-{em:02}-{ed:02}"), 0);
        if e >= n || x.r[e].date[..4] != format!("{y:04}") || e < from || e >= to { continue; }
        // a year whose first session is more than 7 days after the printed date is a data gap (the file starts later), not the printed trade
        if crate::day_number(&x.r[e].date) - crate::day_number(&format!("{y:04}-{em:02}-{ed:02}")) > 7 { continue; }
        let xi = if kind == 0 {
            let xy = if (a, b) < (em, ed) { y + 1 } else { y };
            first_from(&format!("{xy:04}-{a:02}-{b:02}"), e)
        } else { e + a as usize };
        if xi >= n { continue; }
        let (xi, open) = if xi <= to { (xi, false) } else { (to, true) };
        out.push(Trade { dir, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open".into() } else { "calendar exit · close".into() },
            entry_kind: "close", signal_i: e, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(n: usize) -> Vec<Row> {
        let mut out = vec![]; let (mut y, mut m, mut d) = (2000, 1u32, 3u32);
        for i in 0..n { out.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: 100. + i as f64, high: 101. + i as f64, low: 99. + i as f64, close: 100. + i as f64, volume: None });
            d += 1; if d > 28 { d = 1; m += 1; if m > 12 { m = 1; y += 1; } } }
        out
    }
    #[test]
    fn every_row_runs_and_orders() {
        let r = bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(catalogue().len(), ROWS.len());
        assert_eq!(SYMS.len(), ROWS.len());
        for (id, ..) in ROWS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty() && t.iter().all(|z| z.exit_i >= z.legs[0].i));
        }
    }
}
