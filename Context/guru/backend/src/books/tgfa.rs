//! Book id `tgfa`: "A Trader's Guide to Financial Astrology: Forecasting Market Cycles Using Planetary and Lunar Movements" (Wiley 2015; Larry Pesavento and Shane Smoleny; catalogue row D013608), Chapter 8 "Testing the Effect of the New Moon on the Market"
//! (PDF pp.134-137, Table 8.1): the efficiency test of the Dow Jones 1885-2013 around the New Moon (Sun conjunct Moon) finds the strongest
//! period "from -3 days before to +14 days after": "the buy signal occurs 3 days before the New Moon (-3), the sell signal occurs 14 days after the New Moon (+14), a long strategy", 17 days a month in the market.
//! Lane K3 (18 Dec 2026, TA category). Reference authors/conv-1123/K3/tgfa/tgfa_ref.py (own lunation computation).
use crate::books::ctcn::phase_jde;
use crate::books::sctraub::days;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tgfa";
const ID: &str = "tgfa_newmoon";
const SOLAR: &str = "tgfa_solar_seasons";
const BRADLEY: &str = "tgfa_bradley_dates";
const SUNMOON: &str = "tgfa_sunmoon_dates";
pub const DATE_IDS: &[&str] = &[SOLAR, BRADLEY, SUNMOON];

/// Table 10.1 (PDF p.182): the four spans printed "Bullish" as (month, day, buy?). All other days are cash (R4 #1329).
const SEASONS: [(u32, u32, bool); 8] = [(1, 7, false), (3, 28, true), (4, 16, false), (6, 26, true), (9, 4, false), (10, 27, true), (12, 8, false), (12, 20, true)];
/// Appendix B (PDF pp.210-219), B = buy, S = sell. Left out with their pair, never repaired (R4 #1329): 11.9.2015, 11.26.2015, 5.1.2.2017,
/// 14,12.2017, 9.8.9017, the second 3.3.2020, 27.2.2013, 15.4.2023, 22.12.2013.
const BRADLEY_DATES: &str = "B20141227 S20150404 B20150415 S20150426 B20150505 S20150511 B20150523 S20150610 B20150621 S20150630 B20150717 S20150724 \
B20150828 S20150913 B20150927 S20150929 B20151221 S20151226 B20160107 S20160114 B20160119 S20160206 B20160220 S20160225 \
B20160311 S20160326 B20160405 S20160414 B20160423 S20160511 B20160603 S20160615 B20160620 S20160706 B20160712 S20160720 \
B20160811 S20160819 B20160919 S20160930 B20161019 S20161103 B20161116 S20161209 B20161216 S20161229 B20170108 S20170121 \
B20170130 S20170212 B20170228 S20170307 B20170313 S20170317 B20170322 S20170329 B20170403 S20170420 B20170427 S20170513 \
B20170520 S20170602 B20170610 S20170621 B20170820 S20170826 B20171008 S20171108 B20171224 S20180104 B20180130 S20180226 \
B20180309 S20180316 B20180323 S20180426 B20180504 S20180518 B20180524 S20180529 B20180628 S20180722 B20180802 S20180806 \
B20180813 S20180823 B20180830 S20180906 B20180913 S20180917 B20181010 S20181025 B20181206 S20181219 B20190118 S20190208 \
B20190211 S20190220 B20190228 S20190319 B20190401 S20190412 B20190420 S20190423 B20190429 S20190517 B20190531 S20190604 \
B20190617 S20190705 B20190712 S20190724 B20190731 S20190808 B20190817 S20190824 B20191008 S20191019 B20191031 S20191111 \
B20191119 S20191130 B20191220 S20191230 B20200116 S20200202 B20200210 S20200217 B20200303 S20200318 B20200425 S20200510 \
B20200527 S20200630 B20200716 S20200724 B20200731 S20200819 B20200922 S20200926 B20201119 S20201126 S20210109 S20210403 \
B20210408 S20210421 B20210424 S20210501 B20210506 S20210512 B20210527 S20210605 B20210707 S20210715 B20210803 S20210807 \
B20210812 S20210818 B20210828 S20210831 B20210921 S20210927 B20211109 S20211129 B20211212 S20211226 B20220116 S20220305 \
B20220309 S20220326 B20220329 S20220501 B20220512 S20220521 B20220603 S20220618 B20220707 S20220717 B20220728 S20220805 \
B20220810 S20220819 B20220829 S20220912 B20220918 S20220924 B20221001 S20221019 B20221105 S20221116 B20221206 S20230106 \
B20230118 S20230201 B20230209 S20230220 B20230419 S20230502 B20230602 S20230608 B20230616 S20230622 B20230624 S20230702 \
B20230804 S20230812 B20230823 S20230906 B20231010 S20231021 B20231102 S20231113 B20240104 S20240113 B20240122 S20240129 \
B20240209 S20240213 B20240225 S20240526 B20240611 S20240629 B20240819 S20240829 B20240907 S20240914 B20240919 S20240927 \
B20241001 S20241005 B20241027 S20241102 B20241113 S20241125 B20241208 S20241218 B20241226";
/// Appendix C (PDF pp.221-265). Left out: Sell 28.06.2015 with its pair; 18, 23 and 29.06.2020 (R4 #1339).
const SUNMOON_DATES: &str = "S20150101 B20150109 S20150113 B20150118 S20150122 B20150128 S20150130 B20150208 S20150211 B20150215 S20150220 B20150226 \
S20150301 B20150309 S20150313 B20150318 S20150322 B20150328 S20150331 B20150408 S20150411 B20150415 S20150420 B20150427 \
S20150429 B20150507 S20150511 B20150514 S20150520 B20150527 S20150529 B20150606 S20150609 B20150614 S20150618 B20150705 \
S20150708 B20150713 S20150718 B20150725 S20150727 B20150803 S20150806 B20150812 S20150817 B20150824 S20150826 B20150902 \
S20150905 B20150910 S20150915 B20150922 S20150924 B20151001 S20151004 B20151010 S20151015 B20151021 S20151024 B20151030 \
S20151103 B20151109 S20151114 B20151120 S20151122 B20151129 S20151203 B20151207 S20151213 B20151219 S20151221 B20151229 \
S20160101 B20160107 S20160112 B20160118 S20160120 B20160128 S20160131 B20160206 S20160210 B20160216 S20160218 B20160226 \
S20160301 B20160305 S20160310 B20160316 S20160319 B20160327 S20160331 B20160405 S20160409 B20160415 S20160417 B20160426 \
S20160429 B20160503 S20160508 B20160514 S20160517 B20160525 S20160529 B20160601 S20160607 B20160613 S20160616 B20160624 \
S20160627 B20160702 S20160706 B20160713 S20160716 B20160723 S20160726 B20160731 S20160805 B20160812 S20160814 B20160821 \
S20160824 B20160828 S20160903 B20160910 S20160913 B20160920 S20160923 B20160928 S20161003 B20161010 S20161012 B20161019 \
S20161022 B20161028 S20161102 B20161108 S20161111 B20161117 S20161121 B20161126 S20161201 B20161208 S20161210 B20161217 \
S20161220 B20161226 S20161231 B20170106 S20170109 B20170116 S20170119 B20170125 S20170130 B20170205 S20170207 B20170214 \
S20170218 B20170224 S20170228 B20170306 S20170308 B20170316 S20170320 B20170324 S20170330 B20170404 S20170407 B20170415 \
S20170419 B20170424 S20170428 B20170504 S20170506 B20170515 S20170518 B20170522 S20170527 B20170602 S20170605 B20170613 \
S20170617 B20170620 S20170626 B20170702 S20170704 B20170713 S20170716 B20170721 S20170725 B20170731 S20170803 B20170811 \
S20170814 B20170819 S20170823 B20170830 S20170902 B20170909 S20170913 B20170916 S20170922 B20170929 S20171002 B20171009 \
S20171012 B20171017 S20171022 B20171029 S20171031 B20171107 S20171110 B20171114 S20171120 B20171127 S20171130 B20171206 \
S20171210 B20171215 S20171220 B20171227 S20171229 B20180105 S20180108 B20180114 S20180119 B20180126 S20180128 B20180204 \
S20180207 B20180213 S20180218 B20180224 S20180226 B20180305 S20180309 B20180315 S20180319 B20180325 S20180328 B20180404 \
S20180408 B20180413 S20180418 B20180423 S20180426 B20180504 S20180507 B20180513 S20180517 B20180523 S20180525 B20180602 \
S20180606 B20180610 S20180615 B20180621 S20180624 B20180702 S20180706 B20180709 S20180714 B20180721 S20180723 B20180801 \
S20180804 B20180809 S20180813 B20180819 S20180822 B20180830 S20180902 B20180907 S20180911 B20180918 S20180920 B20180928 \
S20181002 B20181005 S20181011 B20181018 S20181020 B20181028 S20181031 B20181105 S20181109 B20181116 S20181119 B20181126 \
S20181129 B20181203 S20181209 B20181216 S20181219 B20181226 S20181229 B20190103 S20190108 B20190115 S20190117 B20190124 \
S20190127 B20190202 S20190207 B20190214 S20190216 B20190222 S20190226 B20190304 S20190309 B20190315 S20190317 B20190324 \
S20190327 B20190402 S20190407 B20190413 S20190416 B20190423 S20190426 B20190502 S20190507 B20190513 S20190515 B20190522 \
S20190526 B20190530 S20190605 B20190611 S20190613 B20190621 S20190625 B20190630 S20190704 B20190710 S20190712 B20190721 \
S20190724 B20190728 S20190803 B20190808 S20190811 B20190819 S20190823 B20190828 S20190901 B20190907 S20190909 B20190918 \
S20190921 B20190925 S20190930 B20191006 S20191009 B20191017 S20191021 B20191024 S20191030 B20191105 S20191108 B20191116 \
S20191119 B20191124 S20191128 B20191205 S20191208 B20191215 S20191218 B20191222 S20191228 B20200104 S20200107 B20200114 \
S20200117 B20200122 S20200127 B20200203 S20200205 B20200212 S20200215 B20200221 S20200226 B20200304 S20200306 B20200312 \
S20200316 B20200321 S20200326 B20200402 S20200404 B20200411 S20200414 B20200420 S20200425 B20200501 S20200504 B20200510 \
S20200514 B20200520 S20200525 B20200531 S20200602 B20200609 S20200612 S20200701 B20200709 S20200712 \
B20200718 S20200722 B20200728 S20200730 B20200807 S20200811 B20200815 S20200821 B20200826 S20200829 B20200906 S20200910 \
B20200915 S20200919 B20200925 S20200927 B20201006 S20201009 B20201013 S20201018 B20201024 S20201027 B20201104 S20201108 \
B20201113 S20201117 B20201123 S20201126 B20201204 S20201207 B20201212 S20201216 B20201223 S20201225 B20210102 S20210106 \
B20210109 S20210115 B20210122 S20210124 B20210201 S20210204 B20210209 S20210214 B20210221 S20210223 B20210302 S20210305 \
B20210309 S20210315 B20210322 S20210325 B20210401 S20210404 B20210409 S20210414 B20210421 S20210423 B20210430 S20210503 \
B20210509 S20210514 B20210520 S20210523 B20210529 S20210602 B20210607 S20210612 B20210619 S20210621 B20210628 S20210701 \
B20210707 S20210712 B20210718 S20210720 B20210727 S20210731 B20210806 S20210810 B20210816 S20210818 B20210826 S20210830 \
B20210904 S20210909 B20210914 S20210917 B20210925 S20210928 B20211004 S20211008 B20211014 S20211016 B20211024 S20211028 \
B20211101 S20211106 B20211112 S20211115 B20211123 S20211127 B20211202 S20211206 B20211212 S20211214 B20211223 S20211226 \
B20211230 S20220104 B20220111 S20220113 B20220122 S20220125 B20220130 S20220203 B20220209 S20220212 B20220220 S20220223 \
B20220228 S20220304 B20220311 S20220314 B20220321 S20220324 B20220328 S20220403 B20220410 S20220413 B20220420 S20220423 \
B20220428 S20220503 B20220510 S20220512 B20220519 S20220522 B20220526 S20220601 B20220608 S20220611 B20220617 S20220620 \
B20220626 S20220701 B20220708 S20220710 B20220717 S20220720 B20220726 S20220731 B20220806 S20220808 B20220815 S20220818 \
B20220824 S20220829 B20220904 S20220907 B20220914 S20220917 B20220923 S20220928 B20221004 S20221006 B20221013 S20221017 \
B20221023 S20221027 B20221102 S20221104 B20221112 S20221116 B20221120 S20221125 B20221201 S20221204 B20221212 S20221216 \
B20221221 S20221225 B20221231 S20230102 B20230111 S20230114 B20230118 S20230123 B20230129 S20230201 B20230209 S20230213 \
B20230218 S20230222 B20230228 S20230303 B20230311 S20230314 B20230319 S20230323 B20230330 S20230402 B20230409 S20230413 \
B20230416 S20230422 B20230429 S20230501 B20230509 S20230512 B20230517 S20230521 B20230528 S20230531 B20230607 S20230610 \
B20230615 S20230620 B20230627 S20230630 B20230706 S20230709 B20230715 S20230720 B20230727 S20230729 B20230805 S20230808 \
B20230813 S20230818 B20230825 S20230827 B20230903 S20230906 B20230912 S20230917 B20230923 S20230926 B20231002 S20231006 \
B20231012 S20231017 B20231023 S20231025 B20231101 S20231105 B20231109 S20231115 B20231121 S20231123 B20231201 S20231204 \
B20231210 S20231215 B20231220 S20231223 B20231231 S20240103 B20240109 S20240113 B20240119 S20240121 B20240129 S20240202 \
B20240206 S20240211 B20240217 S20240220 B20240228 S20240303 B20240308 S20240312 B20240318 S20240321 B20240329 S20240401 \
B20240405 S20240410 B20240417 S20240419 B20240427 S20240501 B20240504 S20240510 B20240516 S20240519 B20240527 S20240530 \
B20240604 S20240608 B20240615 S20240618 B20240625 S20240628 B20240703 S20240708 B20240715 S20240717 B20240724 S20240727 \
B20240731 S20240806 B20240813 S20240816 B20240823 S20240826 B20240831 S20240905 B20240912 S20240914 B20240921 S20240924 \
B20240930 S20241005 B20241011 S20241014 B20241020 S20241024 B20241028 S20241103 B20241110 S20241112 B20241119 S20241122 \
B20241128 S20241203 B20241209 S20241211 B20241219 S20241222 B20241228";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 3 counted unstated readings (#339/#400)] Printed (Ch.8, PDF pp.134-137, Table 8.1): the New Moon (Sun conjunct Moon) coincides with the market bottom and the Full Moon 15 days later with the peak; the efficiency test on the Dow Jones 1885-2013 (1,583 cycles) gives the strongest long period from 3 days before to 14 days after the New Moon: buy 3 days before the New Moon, sell 14 days after, 17 days a month (56.7 percent of the time) in the market, 887 winners (56 percent) and 696 losers, largest winner 27.87 percent, largest loser 32.2 percent, efficiency test profit $21,426 (2,142.6 percent) against a buy-and-hold profit of $450,740 (45,074 percent) (the book itself says buy-and-hold was better by a factor of 22). The vault holds the Dow Jones only from 1970, so the printed table is not reproduced; the rule runs on the index and ETF series we hold. Unstated: (1) the days are calendar days from the New Moon date in UT (the instant computed with the Meeus phase series, accurate to minutes), and a date that is not a trading day is taken as the first trading day on or after it, for the buy and for the sell; (2) trades are at the close of the day, as the book charts closing prices; (3) a run ends with an open trade marked at the last close if the sell date is after the data. One unit, no costs, long only. The solar and lunar cycle oscillators of Chapters 10-11 fit their own swings to the data and are not coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Long from 3 days before to 14 days after each New Moon (Trader's Guide to Financial Astrology)", group: "Financial astrology · lunar cycle", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|The New Moon is the Sun conjunct Moon; \"the New Moon coincides with the market bottom ... +15 days after the New Moon the market peaks on the Full Moon\" (pdf p.135)",
            "E|\"The buy signal occurs 3 days before the New Moon (-3).\" (pdf p.135, Table 8.1: Buy Days before Aspect -3)",
            "X|\"The sell signal occurs 14 days after the New Moon (+14). The strategy is a long strategy.\" (pdf p.135-136, Table 8.1: Sell Days after Aspect 14; 17 days a month, 56.7 percent)"],
        notes: NOTE, claim: None },
        date_def(SOLAR, "Long through the four bullish seasons of the solar cycle table (Pesavento and Smoleny)",
            &["E|Buy at the close of 28 March, 26 June, 27 October and 20 December (\"Seasonal Dates of the Solar Cycle\", Table 10.1, pdf p.182; \"trades will happen at the market close\", p.183)",
              "X|Sell to cash at the close of 16 April, 4 September, 8 December and 7 January; long only (p.183). A date without trading takes the next close; the days outside the four bullish spans are cash (R4 #1329)."],
            "[1 unstated choice: a date without trading = the next close] Printed for the Dow Jones 1885-2013 (Table 10.2, p.183), but its profit table rests on cycle swings the book does not define, so it is not compared. The rows Bearish in Table 10.1 are not sold short."),
        date_def(BRADLEY, "Bradley barometer: the printed buy and sell dates 2015-2024 (Pesavento and Smoleny)",
            &["E|Buy at the close on each printed Buy date (Appendix B, pdf pp.210-219, Day/Month/Year)",
              "X|Sell to cash at the close on the next printed Sell date. A date without trading takes the next close.",
              "F|Unstated, chosen here: S&P 500 (the appendix names no market), long only, close fills."],
            "[3 unstated choices: market = S&P 500, long only, close fills with a non-trading date on the next close] Dates that cannot exist or break the time order are left out together with their pair and never repaired: 11.9.2015, 11.26.2015, 5.1.2.2017, 14,12.2017, 9.8.9017, a second 3.3.2020, 27.2.2013, 15.4.2023, 22.12.2013. Only the printed years 2015-2024 run: a position still held is sold at the last close of 2024. The book was printed in 2015. No results are printed."),
        date_def(SUNMOON, "Sun/Moon lunar cycle: the printed S&P 500 buy and sell dates 2015-2024 (Pesavento and Smoleny)",
            &["E|Buy at the close on each printed Buy date (\"Sun/Moon Lunar Cycle for S&P 500\", Appendix C, pdf pp.221-265, Day/Month/Year)",
              "X|Sell to cash at the close on the next printed Sell date. A date without trading takes the next close.",
              "F|Unstated, chosen here: long only, close fills."],
            "[2 unstated choices: long only, close fills with a non-trading date on the next close] Left out with its pair: Sell 28.06.2015, printed out of time order. Also left out: 18.06.2020, 23.06.2020 and 29.06.2020, because a stray \"]\" in the June 2020 column (pdf p.245) makes their side uncertain. Only the printed years 2015-2024 run: a position still held is sold at the last close of 2024. The book was printed in 2015. No results are printed.")]
}

fn date_def(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Financial astrology · printed dates", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }
}

/// (days since 1970, buy?) in time order
fn events(id: &str, d0: i64, d1: i64) -> Vec<(i64, bool)> {
    if id == SOLAR {
        let y0 = 1969 + d0 / 366;
        return (y0..=1971 + d1 / 365).flat_map(|y| SEASONS.iter().map(move |&(m, d, buy)| (days(&format!("{y:04}-{m:02}-{d:02}")), buy))).collect();
    }
    let list = if id == BRADLEY { BRADLEY_DATES } else { SUNMOON_DATES };
    let mut ev: Vec<(i64, bool)> = list.split_whitespace().map(|t| (days(&format!("{}-{}-{}", &t[1..5], &t[5..7], &t[7..9])), t.starts_with('B'))).collect();
    ev.push((days("2024-12-31"), false)); // R4 #1329: the printed years only, nothing is carried past 2024
    ev
}

/// Long from a buy date's close to the next sell date's close; a date without a bar acts at the next close (the last one on a bar wins).
fn dated(x: &Ctx, from: usize, to: usize, ev: &[(i64, bool)]) -> Vec<Trade> {
    let dd: Vec<i64> = x.r[..=to].iter().map(|r| days(&r.date)).collect();
    let mut at: Vec<(usize, bool)> = Vec::new();
    for &(d, buy) in ev {
        let i = dd.partition_point(|&v| v < d);
        if d < dd[from] || i > to { continue; }
        match at.last_mut() { Some(l) if l.0 == i => l.1 = buy, _ => at.push((i, buy)) }
    }
    let mk = |e: usize, t: usize, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    let (mut out, mut entry) = (Vec::new(), None);
    for (i, buy) in at {
        match entry {
            None if buy && i < to => entry = Some(i),
            Some(e) if !buy => { out.push(mk(e, i, "sold on the printed sell date", false)); entry = None; }
            _ => {}
        }
    }
    if let Some(e) = entry { out.push(mk(e, to, "open", true)); }
    out
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("tgfa_newmoon", "New Moon window", "buy 3 days before, sell 14 days after the New Moon")),
    SOLAR => Some(("tgfa_solar_seasons", "Solar seasons", "four bullish spans")),
    BRADLEY => Some(("tgfa_bradley_dates", "Bradley barometer dates", "2015-2024")),
    SUNMOON => Some(("tgfa_sunmoon_dates", "Sun/Moon dates", "2015-2024")),
    _ => None,
}  }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("before", "Buy days before the New Moon (printed 3)", 3., 0., 14., 1.), p("after", "Sell days after the New Moon (printed 14)", 14., 1., 29., 1.)])
}

/// UT dates (days since 1970-01-01) of the New Moons from `d0` to `d1`
fn new_moons(d0: i64, d1: i64) -> Vec<i64> {
    let k0 = ((d0 as f64 / 365.2425 + 1970. - 2000.) * 12.3685).floor() as i64 - 2;
    let k1 = ((d1 as f64 / 365.2425 + 1970. - 2000.) * 12.3685).ceil() as i64 + 2;
    (k0..=k1).map(|k| (phase_jde(k as f64, false) - 2440587.5).floor() as i64).collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if DATE_IDS.contains(&id) { return Some(dated(x, from, to, &events(id, days(&x.r[from].date), days(&x.r[to].date)))); }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round() as i64;
    let (before, after) = (g("before", 3.), g("after", 14.));
    let dd: Vec<i64> = x.r.iter().map(|r| days(&r.date)).collect();
    let first_on_or_after = |d: i64| dd.partition_point(|&v| v < d);
    let mut out: Vec<Trade> = Vec::new();
    for nm in new_moons(dd[from], dd[to]) {
        if nm - before < dd[0] { continue; } // R4 #933 ADD.2 / #957 (4): the buy day lies before the data, the signal is not taken
        let (b, s) = (first_on_or_after(nm - before), first_on_or_after(nm + after));
        if b < from || b > to || (!out.is_empty() && b <= out.last().unwrap().exit_i) { continue; }
        let mk = |e: usize, t: usize, why: &str, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: x.c[e], w: 1.0 }], exit_i: t, exit_px: x.c[t], reason: why.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
        if s <= to && s > b { out.push(mk(b, s, "sold 14 days after the New Moon", false)); }
        else if s > to { out.push(mk(b, to, "open", true)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn meeus_new_moons_match_the_books_printed_table() {
        // New Moons printed in the book's Appendix A (Eastern Daylight Time converted to UT by +4 h), within 6 minutes (printed seconds, Meeus series in ephemeris time)
        let unix = |y: i64, m: u32, d: u32, h: f64| (crate::books::sctraub::days(&format!("{:04}-{:02}-{:02}", y, m, d)) as f64) + h / 24.0 + 2440587.5;
        for (y, m, d, h) in [(2015, 1, 20, 13. + 12. / 60. + 53. / 3600.), (2015, 2, 18, 23. + 46. / 60. + 24. / 3600.), (2015, 3, 20, 9. + 35. / 60. + 20. / 3600.), (2024, 12, 1, 6. + 20. / 60. + 21. / 3600.), (2024, 12, 30, 22. + 25. / 60. + 43. / 3600.)] {
            let target = unix(y, m, d, h);
            let k = ((target - 2451550.09766) / 29.530588861).round();
            let got = phase_jde(k, false);
            assert!((got - target).abs() * 1440. < 6.0, "{y}-{m}-{d}: {} minutes", (got - target).abs() * 1440.);
        }
    }
    #[test]
    fn printed_dates_trade_at_the_next_close() {
        for id in [BRADLEY, SUNMOON] { let e = events(id, 0, 0); assert!(e.windows(2).all(|w| w[0].0 < w[1].0), "{id}"); }
        // weekdays of 2015-03-25 .. 2015-04-30: buy Sat 28 March = Mon 30 March, sell Thu 16 April
        let r: Vec<Row> = (25..=61).filter(|i| i % 7 >= 2).map(|i| { let (m, d) = if i <= 31 { (3, i) } else { (4, i - 31) }; Row { ticker: "T".into(), date: format!("2015-{m:02}-{d:02}"), open: 100., high: 101., low: 99., close: 100. + i as f64, volume: None } }).collect();
        let t = run(SOLAR, &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(r[t[0].legs[0].i].date.as_str() >= "2015-03-28" && r[t[0].exit_i].date == "2015-04-16" && !t[0].open);
    }
    #[test]
    fn new_moon_window_on_known_dates() {
        // new moon 2000-01-06 (18:14 UT): buy 3 Jan, sell 20 Jan; new moon 2000-02-05 (13:03 UT): buy 2 Feb, sell 19 Feb
        let r: Vec<Row> = (0..60).map(|i| { let d = 1 + i; let (m, dd) = if d <= 31 { (1, d) } else { (2, d - 31) }; Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", m, dd), open: 100., high: 101., low: 99., close: 100. + i as f64, volume: None } }).filter(|r| r.date.as_str() <= "2000-02-29").collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        let ds = |i: usize| r[i].date.as_str();
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "2000-01-03" && ds(t.exit_i) == "2000-01-20"));
        assert!(t.iter().any(|t| ds(t.legs[0].i) == "2000-02-02" && ds(t.exit_i) == "2000-02-19"));
        assert!(run("x", &x, 0, 5, &Params::new()).is_none());
        // data starting after the buy day (3 Jan): that New Moon is not traded
        let late: Vec<Row> = r.iter().filter(|r| r.date.as_str() >= "2000-01-05").cloned().collect();
        let t = run(ID, &Ctx::new(&late, &late, &[]), 0, late.len() - 1, &Params::new()).unwrap();
        assert_eq!(late[t[0].legs[0].i].date, "2000-02-02");
    }
}
