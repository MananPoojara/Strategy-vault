//! Jake Bernstein, "Jake Bernstein's Seasonal Trader's Bible: The Best of the Best in Seasonal Trades" (1996), the Keydate trade pages (pdf pp.36-178 "high accuracy keydate trades", pp.272-351 and 488-500 later chapters):
//! each page prints a trade header ("DEC SWISS FRANC  BUY  Enter: 08/13  Exit: 08/22  Stop: 1.0"), a year-by-year table of the contract's dates and prices and the record.
//! Book id `jbstb`. Lane K2 (catalogue 14 Dec 2026, D015923): the 104 setups on markets held as Norgate continuous contracts whose printed year tables the card reproduces
//! (entry and exit dates equal in at least 85 percent of the overlapping years). A contract month only names the future held over the calendar window (R4 #277 (5)), Norgate
//! continuous contracts are held (R4 #293) and the % stop is taken on the entry contract's raw price (R4 #423). Independent check authors/catalog-1214/K2/jbstb_ref.py.
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbstb";
/// (id, name, direction, entry month/day, exit month/day, stop %, rule text, family label, market symbol)
type Kd = (&'static str, &'static str, f64, (u32, u32), (u32, u32), f64, &'static str, &'static str, &'static str);
pub const KD: &[Kd] = &[
    ("jbstb_6b_0807_0812_s10", "British pound key date · long Aug 7 to Aug 12, 1% close-only stop", 1.0, (8, 7), (8, 12), 1.0, "F|\"Dec British Pound Buy Enter: 08/07 Exit: 08/12 Stop: 1\" (pdf p.117, the printed header and year table)", "British pound Aug 7-Aug 12", "&6B"),
    ("jbstb_6b_1228_1231_s70", "British pound key date · long Dec 28 to Dec 31, 7% close-only stop", 1.0, (12, 28), (12, 31), 7.0, "F|\"Mar British Pound Buy Enter: 12/28 Exit: 12/31 Stop: 7\" (pdf p.350, the printed header and year table)", "British pound Dec 28-Dec 31", "&6B"),
    ("jbstb_6c_0208_0212_s10", "Canadian dollar key date · short Feb 8 to Feb 12, 1% close-only stop", -1.0, (2, 8), (2, 12), 1.0, "F|\"Mar Canadian Dollar Sell Enter: 02/08 Exit: 02/12 Stop: 1\" (pdf p.279, the printed header and year table)", "Canadian dollar Feb 8-Feb 12", "&6C"),
    ("jbstb_6c_0717_0725_s10", "Canadian dollar key date · short Jul 17 to Jul 25, 1% close-only stop", -1.0, (7, 17), (7, 25), 1.0, "F|\"Sep Canadian Dollar Sell Enter: 07/17 Exit: 07/25 Stop: 1\" (pdf p.106, the printed header and year table)", "Canadian dollar Jul 17-Jul 25", "&6C"),
    ("jbstb_6c_0806_0824_s20", "Canadian dollar key date · long Aug 6 to Aug 24, 2% close-only stop", 1.0, (8, 6), (8, 24), 2.0, "F|\"Dec Canadian Dollar Buy Enter: 08/06 Exit: 08/24 Stop: 2\" (pdf p.116, the printed header and year table)", "Canadian dollar Aug 6-Aug 24", "&6C"),
    ("jbstb_6c_0910_0914_s10", "Canadian dollar key date · long Sep 10 to Sep 14, 1% close-only stop", 1.0, (9, 10), (9, 14), 1.0, "F|\"Dec Canadian Dollar Buy Enter: 09/10 Exit: 09/14 Stop: 1\" (pdf p.326, the printed header and year table)", "Canadian dollar Sep 10-Sep 14", "&6C"),
    ("jbstb_6j_0506_0520_s70", "Japanese yen key date · short May 6 to May 20, 7% close-only stop", -1.0, (5, 6), (5, 20), 7.0, "F|\"Jun Japanese Yen Sell Enter: 05/06 Exit: 05/20 Stop: 7\" (pdf p.84, the printed header and year table)", "Japanese yen May 6-May 20", "&6J"),
    ("jbstb_6j_0729_0802_s60", "Japanese yen key date · long Jul 29 to Aug 2, 6% close-only stop", 1.0, (7, 29), (8, 2), 6.0, "F|\"Sep Japanese Yen Buy Enter: 07/29 Exit: 08/02 Stop: 6\" (pdf p.311, the printed header and year table)", "Japanese yen Jul 29-Aug 2", "&6J"),
    ("jbstb_6j_0822_0826_s40", "Japanese yen key date · short Aug 22 to Aug 26, 4% close-only stop", -1.0, (8, 22), (8, 26), 4.0, "F|\"Sep Japanese Yen Sell Enter: 08/22 Exit: 08/26 Stop: 4\" (pdf p.320, the printed header and year table)", "Japanese yen Aug 22-Aug 26", "&6J"),
    ("jbstb_6j_1105_1109_s50", "Japanese yen key date · long Nov 5 to Nov 9, 5% close-only stop", 1.0, (11, 5), (11, 9), 5.0, "F|\"Dec Japanese Yen Buy Enter: 11/05 Exit: 11/09 Stop: 5\" (pdf p.339, the printed header and year table)", "Japanese yen Nov 5-Nov 9", "&6J"),
    ("jbstb_6s_0715_0718_s70", "Swiss franc key date · long Jul 15 to Jul 18, 7% close-only stop", 1.0, (7, 15), (7, 18), 7.0, "F|\"Sep Swiss Franc Buy Enter: 07/15 Exit: 07/18 Stop: 7\" (pdf p.307, the printed header and year table)", "Swiss franc Jul 15-Jul 18", "&6S"),
    ("jbstb_6s_0813_0822_s10", "Swiss franc key date · long Aug 13 to Aug 22, 1% close-only stop", 1.0, (8, 13), (8, 22), 1.0, "F|\"Dec Swiss Franc Buy Enter: 08/13 Exit: 08/22 Stop: 1\" (pdf p.122, the printed header and year table)", "Swiss franc Aug 13-Aug 22", "&6S"),
    ("jbstb_cc_0528_0601_s80", "Cocoa key date · short May 28 to Jun 1, 8% close-only stop", -1.0, (5, 28), (6, 1), 8.0, "F|\"Jul Cocoa Sell Enter: 05/28 Exit: 06/01 Stop: 8\" (pdf p.297, the printed header and year table)", "Cocoa May 28-Jun 1", "&CC"),
    ("jbstb_cc_0708_0712_s40", "Cocoa key date · long Jul 8 to Jul 12, 4% close-only stop", 1.0, (7, 8), (7, 12), 4.0, "F|\"Sep Cocoa Buy Enter: 07/08 Exit: 07/12 Stop: 4\" (pdf p.306, the printed header and year table)", "Cocoa Jul 8-Jul 12", "&CC"),
    ("jbstb_cc_1104_1109_s20", "Cocoa key date · long Nov 4 to Nov 9, 2% close-only stop", 1.0, (11, 4), (11, 9), 2.0, "F|\"Dec Cocoa Buy Enter: 11/04 Exit: 11/09 Stop: 2\" (pdf p.165, the printed header and year table)", "Cocoa Nov 4-Nov 9", "&CC"),
    ("jbstb_cl_0115_0121_s70", "Crude oil key date · short Jan 15 to Jan 21, 7% close-only stop", -1.0, (1, 15), (1, 21), 7.0, "F|\"May Crude Light Sell Enter: 01/15 Exit: 01/21 Stop: 7\" (pdf p.488, the printed header and year table)", "Crude oil Jan 15-Jan 21", "&CL"),
    ("jbstb_ct_0210_0226_s30", "Cotton key date · long Feb 10 to Feb 26, 3% close-only stop", 1.0, (2, 10), (2, 26), 3.0, "F|\"May Cotton Buy Enter: 02/10 Exit: 02/26 Stop: 3\" (pdf p.53, the printed header and year table)", "Cotton Feb 10-Feb 26", "&CT"),
    ("jbstb_ct_0726_0925_s60", "Cotton key date · short Jul 26 to Sep 25, 6% close-only stop", -1.0, (7, 26), (9, 25), 6.0, "F|\"Oct Cotton Sell Enter: 07/26 Exit: 09/25 Stop: 6\" (pdf p.109, the printed header and year table)", "Cotton Jul 26-Sep 25", "&CT"),
    ("jbstb_ct_0823_0827_s50", "Cotton key date · long Aug 23 to Aug 27, 5% close-only stop", 1.0, (8, 23), (8, 27), 5.0, "F|\"Oct Cotton Buy Enter: 08/23 Exit: 08/27 Stop: 5\" (pdf p.321, the printed header and year table)", "Cotton Aug 23-Aug 27", "&CT"),
    ("jbstb_ct_1228_1231_s40", "Cotton key date · short Dec 28 to Dec 31, 4% close-only stop", -1.0, (12, 28), (12, 31), 4.0, "F|\"Mar Cotton Sell Enter: 12/28 Exit: 12/31 Stop: 4\" (pdf p.351, the printed header and year table)", "Cotton Dec 28-Dec 31", "&CT"),
    ("jbstb_gc_0212_0215_s50", "Gold key date · short Feb 12 to Feb 15, 5% close-only stop", -1.0, (2, 12), (2, 15), 5.0, "F|\"Apr Gold Sell Enter: 02/12 Exit: 02/15 Stop: 5\" (pdf p.280, the printed header and year table)", "Gold Feb 12-Feb 15", "&GC"),
    ("jbstb_gc_0316_0319_s90", "Gold key date · long Mar 16 to Mar 19, 9% close-only stop", 1.0, (3, 16), (3, 19), 9.0, "F|\"Jun Gold Buy Enter: 03/16 Exit: 03/19 Stop: 9\" (pdf p.286, the printed header and year table)", "Gold Mar 16-Mar 19", "&GC"),
    ("jbstb_gc_0505_0514_s30", "Gold key date · long May 5 to May 14, 3% close-only stop", 1.0, (5, 5), (5, 14), 3.0, "F|\"Jun Gold Buy Enter: 05/05 Exit: 05/14 Stop: 3\" (pdf p.84, the printed header and year table)", "Gold May 5-May 14", "&GC"),
    ("jbstb_gc_0831_0924_s50", "Gold key date · long Aug 31 to Sep 24, 5% close-only stop", 1.0, (8, 31), (9, 24), 5.0, "F|\"Dec Gold Buy Enter: 08/31 Exit: 09/24 Stop: 5\" (pdf p.128, the printed header and year table)", "Gold Aug 31-Sep 24", "&GC"),
    ("jbstb_gc_0914_0918_s90", "Gold key date · long Sep 14 to Sep 18, 9% close-only stop", 1.0, (9, 14), (9, 18), 9.0, "F|\"Oct Gold Buy Enter: 09/14 Exit: 09/18 Stop: 9\" (pdf p.328, the printed header and year table)", "Gold Sep 14-Sep 18", "&GC"),
    ("jbstb_gc_1002_1007_s90", "Gold key date · long Oct 2 to Oct 7, 9% close-only stop", 1.0, (10, 2), (10, 7), 9.0, "F|\"Dec Gold Buy Enter: 10/02 Exit: 10/07 Stop: 9\" (pdf p.148, the printed header and year table)", "Gold Oct 2-Oct 7", "&GC"),
    ("jbstb_ge_0822_1030_s80", "Eurodollar key date · long Aug 22 to Oct 30, 8% close-only stop", 1.0, (8, 22), (10, 30), 8.0, "F|\"Dec Euro Dollar Buy Enter: 08/22 Exit: 10/30 Stop: 8\" (pdf p.319, the printed header and year table)", "Eurodollar Aug 22-Oct 30", "&GE"),
    ("jbstb_ge_1123_1127_s40", "Eurodollar key date · short Nov 23 to Nov 27, 4% close-only stop", -1.0, (11, 23), (11, 27), 4.0, "F|\"Dec Euro Dollar Sell Enter: 11/23 Exit: 11/27 Stop: 4\" (pdf p.497, the printed header and year table)", "Eurodollar Nov 23-Nov 27", "&GE"),
    ("jbstb_ge_1123_1127_s80", "Eurodollar key date · short Nov 23 to Nov 27, 8% close-only stop", -1.0, (11, 23), (11, 27), 8.0, "F|\"Dec Euro Dollar Sell Enter: 11/23 Exit: 11/27 Stop: 8\" (pdf p.343, the printed header and year table)", "Eurodollar Nov 23-Nov 27", "&GE"),
    ("jbstb_he_0228_0310_s90", "Lean hogs key date · long Feb 28 to Mar 10, 9% close-only stop", 1.0, (2, 28), (3, 10), 9.0, "F|\"Apr Live Hogs Buy Enter: 02/28 Exit: 03/10 Stop: 9\" (pdf p.57, the printed header and year table)", "Lean hogs Feb 28-Mar 10", "&HE"),
    ("jbstb_he_0318_0330_s70", "Lean hogs key date · short Mar 18 to Mar 30, 7% close-only stop", -1.0, (3, 18), (3, 30), 7.0, "F|\"Apr Live Hogs Sell Enter: 03/18 Exit: 03/30 Stop: 7\" (pdf p.68, the printed header and year table)", "Lean hogs Mar 18-Mar 30", "&HE"),
    ("jbstb_he_0401_0409_s40", "Lean hogs key date · long Apr 1 to Apr 9, 4% close-only stop", 1.0, (4, 1), (4, 9), 4.0, "F|\"Jul Live Hogs Buy Enter: 04/01 Exit: 04/09 Stop: 4\" (pdf p.74, the printed header and year table)", "Lean hogs Apr 1-Apr 9", "&HE"),
    ("jbstb_he_0404_0408_s30", "Lean hogs key date · long Apr 4 to Apr 8, 3% close-only stop", 1.0, (4, 4), (4, 8), 3.0, "F|\"Jun Live Hogs Buy Enter: 04/04 Exit: 04/08 Stop: 3\" (pdf p.292, the printed header and year table)", "Lean hogs Apr 4-Apr 8", "&HE"),
    ("jbstb_he_0714_0719_s30", "Lean hogs key date · short Jul 14 to Jul 19, 3% close-only stop", -1.0, (7, 14), (7, 19), 3.0, "F|\"Oct Live Hogs Sell Enter: 07/14 Exit: 07/19 Stop: 3\" (pdf p.104, the printed header and year table)", "Lean hogs Jul 14-Jul 19", "&HE"),
    ("jbstb_he_0901_0905_s30", "Lean hogs key date · long Sep 1 to Sep 5, 3% close-only stop", 1.0, (9, 1), (9, 5), 3.0, "F|\"Dec Live Hogs Buy Enter: 09/01 Exit: 09/05 Stop: 3\" (pdf p.324, the printed header and year table)", "Lean hogs Sep 1-Sep 5", "&HE"),
    ("jbstb_he_1104_1108_s20", "Lean hogs key date · long Nov 4 to Nov 8, 2% close-only stop", 1.0, (11, 4), (11, 8), 2.0, "F|\"Feb Live Hogs Buy Enter: 11/04 Exit: 11/08 Stop: 2\" (pdf p.339, the printed header and year table)", "Lean hogs Nov 4-Nov 8", "&HE"),
    ("jbstb_he_1227_1231_s30", "Lean hogs key date · short Dec 27 to Dec 31, 3% close-only stop", -1.0, (12, 27), (12, 31), 3.0, "F|\"Feb Live Hogs Sell Enter: 12/27 Exit: 12/31 Stop: 3\" (pdf p.350, the printed header and year table)", "Lean hogs Dec 27-Dec 31", "&HE"),
    ("jbstb_hg_0404_0430_s60", "Copper key date · short Apr 4 to Apr 30, 6% close-only stop", -1.0, (4, 4), (4, 30), 6.0, "F|\"May Copper Sell Enter: 04/04 Exit: 04/30 Stop: 6\" (pdf p.76, the printed header and year table)", "Copper Apr 4-Apr 30", "&HG"),
    ("jbstb_hg_0727_0730_s50", "Copper key date · short Jul 27 to Jul 30, 5% close-only stop", -1.0, (7, 27), (7, 30), 5.0, "F|\"Sep Copper Sell Enter: 07/27 Exit: 07/30 Stop: 5\" (pdf p.310, the printed header and year table)", "Copper Jul 27-Jul 30", "&HG"),
    ("jbstb_hg_1026_1031_s80", "Copper key date · long Oct 26 to Oct 31, 8% close-only stop", 1.0, (10, 26), (10, 31), 8.0, "F|\"Dec Copper Buy Enter: 10/26 Exit: 10/31 Stop: 8\" (pdf p.156, the printed header and year table)", "Copper Oct 26-Oct 31", "&HG"),
    ("jbstb_hg_1222_1224_s50", "Copper key date · long Dec 22 to Dec 24, 5% close-only stop", 1.0, (12, 22), (12, 24), 5.0, "F|\"Mar Copper Buy Enter: 12/22 Exit: 12/24 Stop: 5\" (pdf p.349, the printed header and year table)", "Copper Dec 22-Dec 24", "&HG"),
    ("jbstb_ho_0211_0212_s70", "Heating oil key date · short Feb 11 to Feb 12, 7% close-only stop", -1.0, (2, 11), (2, 12), 7.0, "F|\"Jul Heating Oil Sell Enter: 02/11 Exit: 02/12 Stop: 7\" (pdf p.279, the printed header and year table)", "Heating oil Feb 11-Feb 12", "&HO"),
    ("jbstb_ho_0307_0408_s50", "Heating oil key date · long Mar 7 to Apr 8, 5% close-only stop", 1.0, (3, 7), (4, 8), 5.0, "F|\"Jun Heating Oil Buy Enter: 03/07 Exit: 04/08 Stop: 5\" (pdf p.63, the printed header and year table)", "Heating oil Mar 7-Apr 8", "&HO"),
    ("jbstb_ho_0401_0410_s30", "Heating oil key date · long Apr 1 to Apr 10, 3% close-only stop", 1.0, (4, 1), (4, 10), 3.0, "F|\"Sep Heating Oil Buy Enter: 04/01 Exit: 04/10 Stop: 3\" (pdf p.74, the printed header and year table)", "Heating oil Apr 1-Apr 10", "&HO"),
    ("jbstb_ho_0706_0720_s80", "Heating oil key date · long Jul 6 to Jul 20, 8% close-only stop", 1.0, (7, 6), (7, 20), 8.0, "F|\"Oct Heating Oil Buy Enter: 07/06 Exit: 07/20 Stop: 8\" (pdf p.102, the printed header and year table)", "Heating oil Jul 6-Jul 20", "&HO"),
    ("jbstb_ho_0708_0711_s30", "Heating oil key date · long Jul 8 to Jul 11, 3% close-only stop", 1.0, (7, 8), (7, 11), 3.0, "F|\"Nov Heating Oil Buy Enter: 07/08 Exit: 07/11 Stop: 3\" (pdf p.306, the printed header and year table)", "Heating oil Jul 8-Jul 11", "&HO"),
    ("jbstb_ho_0914_1009_s20", "Heating oil key date · long Sep 14 to Oct 9, 2% close-only stop", 1.0, (9, 14), (10, 9), 2.0, "F|\"Dec Heating Oil Buy Enter: 09/14 Exit: 10/09 Stop: 2\" (pdf p.328, the printed header and year table)", "Heating oil Sep 14-Oct 9", "&HO"),
    ("jbstb_ho_1016_1023_s30", "Heating oil key date · short Oct 16 to Oct 23, 3% close-only stop", -1.0, (10, 16), (10, 23), 3.0, "F|\"Dec Heating Oil Sell Enter: 10/16 Exit: 10/23 Stop: 3\" (pdf p.150, the printed header and year table)", "Heating oil Oct 16-Oct 23", "&HO"),
    ("jbstb_ho_1129_1208_s40", "Heating oil key date · short Nov 29 to Dec 8, 4% close-only stop", -1.0, (11, 29), (12, 8), 4.0, "F|\"Mar Heating Oil Sell Enter: 11/29 Exit: 12/08 Stop: 4\" (pdf p.498, the printed header and year table)", "Heating oil Nov 29-Dec 8", "&HO"),
    ("jbstb_kc_0120_0124_s70", "Coffee key date · short Jan 20 to Jan 24, 7% close-only stop", -1.0, (1, 20), (1, 24), 7.0, "F|\"May Coffee Sell Enter: 01/20 Exit: 01/24 Stop: 7\" (pdf p.274, the printed header and year table)", "Coffee Jan 20-Jan 24", "&KC"),
    ("jbstb_kc_0129_0213_s70", "Coffee key date · long Jan 29 to Feb 13, 7% close-only stop", 1.0, (1, 29), (2, 13), 7.0, "F|\"Mar Coffee Buy Enter: 01/29 Exit: 02/13 Stop: 7\" (pdf p.44, the printed header and year table)", "Coffee Jan 29-Feb 13", "&KC"),
    ("jbstb_kc_0317_0322_s50", "Coffee key date · long Mar 17 to Mar 22, 5% close-only stop", 1.0, (3, 17), (3, 22), 5.0, "F|\"May Coffee Buy Enter: 03/17 Exit: 03/22 Stop: 5\" (pdf p.67, the printed header and year table)", "Coffee Mar 17-Mar 22", "&KC"),
    ("jbstb_kc_0317_0323_s60", "Coffee key date · long Mar 17 to Mar 23, 6% close-only stop", 1.0, (3, 17), (3, 23), 6.0, "F|\"Jul Coffee Buy Enter: 03/17 Exit: 03/23 Stop: 6\" (pdf p.67, the printed header and year table)", "Coffee Mar 17-Mar 23", "&KC"),
    ("jbstb_kc_0323_0406_s60", "Coffee key date · short Mar 23 to Apr 6, 6% close-only stop", -1.0, (3, 23), (4, 6), 6.0, "F|\"May Coffee Sell Enter: 03/23 Exit: 04/06 Stop: 6\" (pdf p.69, the printed header and year table)", "Coffee Mar 23-Apr 6", "&KC"),
    ("jbstb_kc_0519_0624_s60", "Coffee key date · short May 19 to Jun 24, 6% close-only stop", -1.0, (5, 19), (6, 24), 6.0, "F|\"Jul Coffee Sell Enter: 05/19 Exit: 06/24 Stop: 6\" (pdf p.87, the printed header and year table)", "Coffee May 19-Jun 24", "&KC"),
    ("jbstb_kc_0806_0829_s90", "Coffee key date · long Aug 6 to Aug 29, 9% close-only stop", 1.0, (8, 6), (8, 29), 9.0, "F|\"Dec Coffee Buy Enter: 08/06 Exit: 08/29 Stop: 9\" (pdf p.116, the printed header and year table)", "Coffee Aug 6-Aug 29", "&KC"),
    ("jbstb_kc_0812_0816_s30", "Coffee key date · long Aug 12 to Aug 16, 3% close-only stop", 1.0, (8, 12), (8, 16), 3.0, "F|\"Dec Coffee Buy Enter: 08/12 Exit: 08/16 Stop: 3\" (pdf p.315, the printed header and year table)", "Coffee Aug 12-Aug 16", "&KC"),
    ("jbstb_kc_0915_0920_s30", "Coffee key date · long Sep 15 to Sep 20, 3% close-only stop", 1.0, (9, 15), (9, 20), 3.0, "F|\"Dec Coffee Buy Enter: 09/15 Exit: 09/20 Stop: 3\" (pdf p.141, the printed header and year table)", "Coffee Sep 15-Sep 20", "&KC"),
    ("jbstb_le_0229_0310_s50", "Live cattle key date · long Feb 29 to Mar 10, 5% close-only stop", 1.0, (2, 29), (3, 10), 5.0, "F|\"Apr Live Cattle Buy Enter: 02/29 Exit: 03/10 Stop: 5\" (pdf p.490, the printed header and year table)", "Live cattle Feb 29-Mar 10", "&LE"),
    ("jbstb_le_1118_1122_s10", "Live cattle key date · long Nov 18 to Nov 22, 1% close-only stop", 1.0, (11, 18), (11, 22), 1.0, "F|\"Feb Live Cattle Buy Enter: 11/18 Exit: 11/22 Stop: 1\" (pdf p.343, the printed header and year table)", "Live cattle Nov 18-Nov 22", "&LE"),
    ("jbstb_oj_0220_0223_s20", "Orange juice key date · short Feb 20 to Feb 23, 2% close-only stop", -1.0, (2, 20), (2, 23), 2.0, "F|\"Mar Orange Juice Sell Enter: 02/20 Exit: 02/23 Stop: 2\" (pdf p.281, the printed header and year table)", "Orange juice Feb 20-Feb 23", "&OJ"),
    ("jbstb_oj_0703_0719_s40", "Orange juice key date · long Jul 3 to Jul 19, 4% close-only stop", 1.0, (7, 3), (7, 19), 4.0, "F|\"Nov Orange Juice Buy Enter: 07/03 Exit: 07/19 Stop: 4\" (pdf p.101, the printed header and year table)", "Orange juice Jul 3-Jul 19", "&OJ"),
    ("jbstb_sb_0424_0427_s20", "Sugar key date · short Apr 24 to Apr 27, 2% close-only stop", -1.0, (4, 24), (4, 27), 2.0, "F|\"Jul Sugar Sell Enter: 04/24 Exit: 04/27 Stop: 2\" (pdf p.294, the printed header and year table)", "Sugar Apr 24-Apr 27", "&SB"),
    ("jbstb_si_0501_0512_s70", "Silver key date · long May 1 to May 12, 7% close-only stop", 1.0, (5, 1), (5, 12), 7.0, "F|\"Sep Silver Buy Enter: 05/01 Exit: 05/12 Stop: 7\" (pdf p.83, the printed header and year table)", "Silver May 1-May 12", "&SI"),
    ("jbstb_si_1101_1104_s40", "Silver key date · long Nov 1 to Nov 4, 4% close-only stop", 1.0, (11, 1), (11, 4), 4.0, "F|\"Mar Silver Buy Enter: 11/01 Exit: 11/04 Stop: 4\" (pdf p.338, the printed header and year table)", "Silver Nov 1-Nov 4", "&SI"),
    ("jbstb_zb_0223_0228_s60", "Treasury bonds key date · long Feb 23 to Feb 28, 6% close-only stop", 1.0, (2, 23), (2, 28), 6.0, "F|\"Mar Treasury Bonds Buy Enter: 02/23 Exit: 02/28 Stop: 6\" (pdf p.55, the printed header and year table)", "Treasury bonds Feb 23-Feb 28", "&ZB"),
    ("jbstb_zb_0329_0402_s30", "Treasury bonds key date · short Mar 29 to Apr 2, 3% close-only stop", -1.0, (3, 29), (4, 2), 3.0, "F|\"Jun Treasury Bonds Sell Enter: 03/29 Exit: 04/02 Stop: 3\" (pdf p.290, the printed header and year table)", "Treasury bonds Mar 29-Apr 2", "&ZB"),
    ("jbstb_zb_0412_0503_s20", "Treasury bonds key date · short Apr 12 to May 3, 2% close-only stop", -1.0, (4, 12), (5, 3), 2.0, "F|\"Jun Treasury Bonds Sell Enter: 04/12 Exit: 05/03 Stop: 2\" (pdf p.78, the printed header and year table)", "Treasury bonds Apr 12-May 3", "&ZB"),
    ("jbstb_zb_0727_0731_s50", "US T-bond key date · long Jul 27 to Jul 31, 5% close-only stop", 1.0, (7, 27), (7, 31), 5.0, "F|\"Sep Treasury Bonds Buy Enter: 07/27 Exit: 07/31 Stop: 5\" (pdf p.310, the printed header and year table)", "US T-bond Jul 27-Jul 31", "&ZB"),
    ("jbstb_zb_0902_0924_s90", "Treasury bonds key date · short Sep 2 to Sep 24, 9% close-only stop", -1.0, (9, 2), (9, 24), 9.0, "F|\"Dec Treasury Bonds Sell Enter: 09/02 Exit: 09/24 Stop: 9\" (pdf p.134, the printed header and year table)", "Treasury bonds Sep 2-Sep 24", "&ZB"),
    ("jbstb_zb_0913_0923_s30", "Treasury bonds key date · short Sep 13 to Sep 23, 3% close-only stop", -1.0, (9, 13), (9, 23), 3.0, "F|\"Dec Treasury Bonds Sell Enter: 09/13 Exit: 09/23 Stop: 3\" (pdf p.140, the printed header and year table)", "Treasury bonds Sep 13-Sep 23", "&ZB"),
    ("jbstb_zb_1019_1027_s70", "Treasury bonds key date · short Oct 19 to Oct 27, 7% close-only stop", -1.0, (10, 19), (10, 27), 7.0, "F|\"Dec Treasury Bonds Sell Enter: 10/19 Exit: 10/27 Stop: 7\" (pdf p.152, the printed header and year table)", "Treasury bonds Oct 19-Oct 27", "&ZB"),
    ("jbstb_zb_1022_1126_s50", "Treasury bonds key date · long Oct 22 to Nov 26, 5% close-only stop", 1.0, (10, 22), (11, 26), 5.0, "F|\"Dec Treasury Bonds Buy Enter: 10/22 Exit: 11/26 Stop: 5\" (pdf p.154, the printed header and year table)", "Treasury bonds Oct 22-Nov 26", "&ZB"),
    ("jbstb_zb_1104_1116_s20", "Treasury bonds key date · long Nov 4 to Nov 16, 2% close-only stop", 1.0, (11, 4), (11, 16), 2.0, "F|\"Mar Treasury Bonds Buy Enter: 11/04 Exit: 11/16 Stop: 2\" (pdf p.165, the printed header and year table)", "Treasury bonds Nov 4-Nov 16", "&ZB"),
    ("jbstb_zb_1107_1112_s20", "US T-bond key date · long Nov 7 to Nov 12, 2% close-only stop", 1.0, (11, 7), (11, 12), 2.0, "F|\"Dec Treasury Bonds Buy Enter: 11/07 Exit: 11/12 Stop: 2\" (pdf p.497, the printed header and year table)", "US T-bond Nov 7-Nov 12", "&ZB"),
    ("jbstb_zb_1108_1112_s10", "US T-bond key date · long Nov 8 to Nov 12, 1% close-only stop", 1.0, (11, 8), (11, 12), 1.0, "F|\"Dec Treasury Bonds Buy Enter: 11/08 Exit: 11/12 Stop: 1\" (pdf p.341, the printed header and year table)", "US T-bond Nov 8-Nov 12", "&ZB"),
    ("jbstb_zb_1206_1213_s30", "Treasury bonds key date · short Dec 6 to Dec 13, 3% close-only stop", -1.0, (12, 6), (12, 13), 3.0, "F|\"Mar Treasury Bonds Sell Enter: 12/06 Exit: 12/13 Stop: 3\" (pdf p.172, the printed header and year table)", "Treasury bonds Dec 6-Dec 13", "&ZB"),
    ("jbstb_zc_0103_0107_s30", "Corn key date · long Jan 3 to Jan 7, 3% close-only stop", 1.0, (1, 3), (1, 7), 3.0, "F|\"May Corn Buy Enter: 01/03 Exit: 01/07 Stop: 3\" (pdf p.272, the printed header and year table)", "Corn Jan 3-Jan 7", "&ZC"),
    ("jbstb_zc_0117_0213_s60", "Corn key date · short Jan 17 to Feb 13, 6% close-only stop", -1.0, (1, 17), (2, 13), 6.0, "F|\"May Corn Sell Enter: 01/17 Exit: 02/13 Stop: 6\" (pdf p.41, the printed header and year table)", "Corn Jan 17-Feb 13", "&ZC"),
    ("jbstb_zc_0129_0202_s30", "Corn key date · long Jan 29 to Feb 2, 3% close-only stop", 1.0, (1, 29), (2, 2), 3.0, "F|\"May Corn Buy Enter: 01/29 Exit: 02/02 Stop: 3\" (pdf p.276, the printed header and year table)", "Corn Jan 29-Feb 2", "&ZC"),
    ("jbstb_zc_0620_0629_s90", "Corn key date · short Jun 20 to Jun 29, 9% close-only stop", -1.0, (6, 20), (6, 29), 9.0, "F|\"Sep Corn Sell Enter: 06/20 Exit: 06/29 Stop: 9\" (pdf p.95, the printed header and year table)", "Corn Jun 20-Jun 29", "&ZC"),
    ("jbstb_zc_0623_0627_s70", "Corn key date · short Jun 23 to Jun 27, 7% close-only stop", -1.0, (6, 23), (6, 27), 7.0, "F|\"Jul Corn Sell Enter: 06/23 Exit: 06/27 Stop: 7\" (pdf p.302, the printed header and year table)", "Corn Jun 23-Jun 27", "&ZC"),
    ("jbstb_zc_0703_0807_s50", "Corn key date · short Jul 3 to Aug 7, 5% close-only stop", -1.0, (7, 3), (8, 7), 5.0, "F|\"Sep Corn Sell Enter: 07/03 Exit: 08/07 Stop: 5\" (pdf p.100, the printed header and year table)", "Corn Jul 3-Aug 7", "&ZC"),
    ("jbstb_zm_0122_0126_s80", "Soybean meal key date · short Jan 22 to Jan 26, 8% close-only stop", -1.0, (1, 22), (1, 26), 8.0, "F|\"Mar Soybean Meal Sell Enter: 01/22 Exit: 01/26 Stop: 8\" (pdf p.274, the printed header and year table)", "Soybean meal Jan 22-Jan 26", "&ZM"),
    ("jbstb_zm_0310_0320_s90", "Soybean meal key date · long Mar 10 to Mar 20, 9% close-only stop", 1.0, (3, 10), (3, 20), 9.0, "F|\"Jul Soybean Meal Buy Enter: 03/10 Exit: 03/20 Stop: 9\" (pdf p.64, the printed header and year table)", "Soybean meal Mar 10-Mar 20", "&ZM"),
    ("jbstb_zm_0824_0827_s80", "Soybean meal key date · short Aug 24 to Aug 27, 8% close-only stop", -1.0, (8, 24), (8, 27), 8.0, "F|\"Oct Soybean Meal Sell Enter: 08/24 Exit: 08/27 Stop: 8\" (pdf p.321, the printed header and year table)", "Soybean meal Aug 24-Aug 27", "&ZM"),
    ("jbstb_zo_0319_0322_s30", "Oats key date · short Mar 19 to Mar 22, 3% close-only stop", -1.0, (3, 19), (3, 22), 3.0, "F|\"Jul Oats Sell Enter: 03/19 Exit: 03/22 Stop: 3\" (pdf p.287, the printed header and year table)", "Oats Mar 19-Mar 22", "&ZO"),
    ("jbstb_zo_0422_0429_s30", "Oats key date · short Apr 22 to Apr 29, 3% close-only stop", -1.0, (4, 22), (4, 29), 3.0, "F|\"May Oats Sell Enter: 04/22 Exit: 04/29 Stop: 3\" (pdf p.79, the printed header and year table)", "Oats Apr 22-Apr 29", "&ZO"),
    ("jbstb_zo_0523_0531_s20", "Oats key date · short May 23 to May 31, 2% close-only stop", -1.0, (5, 23), (5, 31), 2.0, "F|\"Jul Oats Sell Enter: 05/23 Exit: 05/31 Stop: 2\" (pdf p.87, the printed header and year table)", "Oats May 23-May 31", "&ZO"),
    ("jbstb_zo_0810_0814_s30", "Oats key date · long Aug 10 to Aug 14, 3% close-only stop", 1.0, (8, 10), (8, 14), 3.0, "F|\"Sep Oats Buy Enter: 08/10 Exit: 08/14 Stop: 3\" (pdf p.314, the printed header and year table)", "Oats Aug 10-Aug 14", "&ZO"),
    ("jbstb_zo_0828_0919_s70", "Oats key date · long Aug 28 to Sep 19, 7% close-only stop", 1.0, (8, 28), (9, 19), 7.0, "F|\"Dec Oats Buy Enter: 08/28 Exit: 09/19 Stop: 7\" (pdf p.127, the printed header and year table)", "Oats Aug 28-Sep 19", "&ZO"),
    ("jbstb_zo_1001_1011_s80", "Oats key date · long Oct 1 to Oct 11, 8% close-only stop", 1.0, (10, 1), (10, 11), 8.0, "F|\"Dec Oats Buy Enter: 10/01 Exit: 10/11 Stop: 8\" (pdf p.148, the printed header and year table)", "Oats Oct 1-Oct 11", "&ZO"),
    ("jbstb_zs_0213_0217_s50", "Soybeans key date · long Feb 13 to Feb 17, 5% close-only stop", 1.0, (2, 13), (2, 17), 5.0, "F|\"May Soybeans Buy Enter: 02/13 Exit: 02/17 Stop: 5\" (pdf p.280, the printed header and year table)", "Soybeans Feb 13-Feb 17", "&ZS"),
    ("jbstb_zs_0315_0319_s60", "Soybeans key date · long Mar 15 to Mar 19, 6% close-only stop", 1.0, (3, 15), (3, 19), 6.0, "F|\"May Soybeans Buy Enter: 03/15 Exit: 03/19 Stop: 6\" (pdf p.286, the printed header and year table)", "Soybeans Mar 15-Mar 19", "&ZS"),
    ("jbstb_zs_0415_0419_s40", "Soybeans key date · long Apr 15 to Apr 19, 4% close-only stop", 1.0, (4, 15), (4, 19), 4.0, "F|\"May Soybeans Buy Enter: 04/15 Exit: 04/19 Stop: 4\" (pdf p.293, the printed header and year table)", "Soybeans Apr 15-Apr 19", "&ZS"),
    ("jbstb_zs_0901_0905_s40", "Soybeans key date · long Sep 1 to Sep 5, 4% close-only stop", 1.0, (9, 1), (9, 5), 4.0, "F|\"Nov Soybeans Buy Enter: 09/01 Exit: 09/05 Stop: 4\" (pdf p.325, the printed header and year table)", "Soybeans Sep 1-Sep 5", "&ZS"),
    ("jbstb_zs_0903_1012_s70", "Soybeans key date · short Sep 3 to Oct 12, 7% close-only stop", -1.0, (9, 3), (10, 12), 7.0, "F|\"Jan Soybeans Sell Enter: 09/03 Exit: 10/12 Stop: 7\" (pdf p.136, the printed header and year table)", "Soybeans Sep 3-Oct 12", "&ZS"),
    ("jbstb_zs_1224_1229_s20", "Soybeans key date · short Dec 24 to Dec 29, 2% close-only stop", -1.0, (12, 24), (12, 29), 2.0, "F|\"Jan Soybeans Sell Enter: 12/24 Exit: 12/29 Stop: 2\" (pdf p.500, the printed header and year table)", "Soybeans Dec 24-Dec 29", "&ZS"),
    ("jbstb_zw_0113_0202_s80", "Wheat key date · short Jan 13 to Feb 2, 8% close-only stop", -1.0, (1, 13), (2, 2), 8.0, "F|\"Mar Wheat Sell Enter: 01/13 Exit: 02/02 Stop: 8\" (pdf p.38, the printed header and year table)", "Wheat Jan 13-Feb 2", "&ZW"),
    ("jbstb_zw_0131_0203_s80", "Wheat key date · long Jan 31 to Feb 3, 8% close-only stop", 1.0, (1, 31), (2, 3), 8.0, "F|\"May Wheat Buy Enter: 01/31 Exit: 02/03 Stop: 8\" (pdf p.276, the printed header and year table)", "Wheat Jan 31-Feb 3", "&ZW"),
    ("jbstb_zw_0215_0219_s90", "Wheat key date · short Feb 15 to Feb 19, 9% close-only stop", -1.0, (2, 15), (2, 19), 9.0, "F|\"May Wheat Sell Enter: 02/15 Exit: 02/19 Stop: 9\" (pdf p.281, the printed header and year table)", "Wheat Feb 15-Feb 19", "&ZW"),
    ("jbstb_zw_0307_0311_s80", "Wheat key date · short Mar 7 to Mar 11, 8% close-only stop", -1.0, (3, 7), (3, 11), 8.0, "F|\"May Wheat Sell Enter: 03/07 Exit: 03/11 Stop: 8\" (pdf p.285, the printed header and year table)", "Wheat Mar 7-Mar 11", "&ZW"),
    ("jbstb_zw_0910_1024_s40", "Wheat key date · long Sep 10 to Oct 24, 4% close-only stop", 1.0, (9, 10), (10, 24), 4.0, "F|\"Dec Wheat Buy Enter: 09/10 Exit: 10/24 Stop: 4\" (pdf p.140, the printed header and year table)", "Wheat Sep 10-Oct 24", "&ZW"),
    ("jbstb_zw_1026_1105_s60", "Wheat key date · long Oct 26 to Nov 5, 6% close-only stop", 1.0, (10, 26), (11, 5), 6.0, "F|\"Dec Wheat Buy Enter: 10/26 Exit: 11/05 Stop: 6\" (pdf p.156, the printed header and year table)", "Wheat Oct 26-Nov 5", "&ZW"),
];
const NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340/#277 (5)/#423)] The book prints, for each setup, 'Enter: mm/dd Exit: mm/dd Stop: n' and a table of the contract's dates and prices by year (stop 'Stop Loss Close Only in %' as the report states it). The card buys or sells the close of the entry date, exits the close of the exit date and exits earlier on a close that is the stop percent or more against the entry price. Choices: (1) a date with no session moves to the next trading day and the stop fires on the first close at or beyond the level, filled at that close; (2) a year whose first bar on or after the entry date is not before the exit date takes no trade (an exit date before the entry date falls in the next year); (3) one unit, no costs. Adaptation: the book's table is one contract month a year; the card runs the same calendar window on the Norgate continuous contract of the market (back-adjusted; the stop percent on the entry day's unadjusted close). UNVERIFIED: the continuous series and the printed single-contract prices differ at roll dates, so profits are compared only as win/loss signs.";
const SHIFT: &str = "E|Enter on the close of the entry date; a date with no session moves to the next trading day";

pub fn catalogue() -> Vec<StrategyDef> {
    KD.iter().map(|k| StrategyDef { id: k.0, name: k.1, group: "Seasonal Trader's Bible · Key dates", session: 0, dir: if k.2 > 0.0 { "Long" } else { "Short" },
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: Box::leak(vec![k.6, SHIFT, "X|Exit on the close of the exit date (a date with no session: the next trading day)",
            "X|The stop loss in percent of the entry price, close only: exit on a close that is the listed percent or more against the entry"].into_boxed_slice()),
        notes: NOTE, claim: None }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    KD.iter().find(|k| k.0 == id).map(|k| ("jbstb_kd", "Key-date seasonals (Seasonal Trader's Bible)", k.7))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let k = KD.iter().find(|k| k.0 == id)?;
    key_date(x, from, to, k.2, k.3, k.4, k.5)
}

/// One key-date trade a year: in at the close of `entry` (month, day), out at the close of `exit` or on a close `stop_pct`
/// percent of the raw entry price against the trade. Shared with `jbeft_gold_kd`.
pub fn key_date(x: &Ctx, from: usize, to: usize, dir: f64, entry: (u32, u32), exit: (u32, u32), stop_pct: f64) -> Option<Vec<Trade>> {
    if from > to || to >= x.c.len() { return None; }
    let raw = crate::futures::raw_close(x)?;
    let stop = stop_pct / 100.0;
    let wrap = exit < entry;
    let key = |i: usize| -> (u32, u32) { let d = &x.r[i].date; (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) };
    let year = |i: usize| -> u32 { x.r[i].date[0..4].parse().unwrap_or(0) };
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        if let Some(e) = cur.as_ref().map(|c| c.1) {
            let due = (year(i), key(i)) >= (year(e) + wrap as u32, exit);
            let stopped = !due && dir * (x.c[i] - x.c[e]) <= -stop * raw[e]; // R4 #423: % of the entry contract's raw price
            if due || stopped { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, if due { "Exit date (close)" } else { "Close-only stop" })); }
            continue;
        }
        let first = key(i) >= entry && (wrap || key(i) < exit) && (year(i - 1) != year(i) || key(i - 1) < entry);
        if i < to && first { cur = Some((new_trade(dir, i, x.c[i], "close", i), i)); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, c: f64, raw: f64) -> (Row, f64) { (Row { ticker: "Swiss Franc (Norgate &6S)".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None }, raw) }
    #[test]
    fn stop_is_percent_of_raw_entry_and_dates_shift() {
        let v = vec![bar("2000-08-11", 50., 100.), bar("2000-08-14", 50., 100.), bar("2000-08-18", 49.01, 99.01), bar("2000-08-22", 49.5, 99.5),
            bar("2001-08-13", 50., 100.), bar("2001-08-14", 49., 99.), bar("2001-08-22", 60., 110.)];
        let (r, raw): (Vec<Row>, Vec<f64>) = v.into_iter().unzip();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), raw);
        let t = run("jbstb_6s_0813_0822_s10", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 3, 49.5));
        assert_eq!((t[1].legs[0].i, t[1].exit_i, t[1].exit_px), (4, 5, 49.));
    }
}
