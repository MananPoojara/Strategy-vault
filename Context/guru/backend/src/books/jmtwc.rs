//! Joe Marwood, "Trading with Candlesticks" (jbmarwood.com, 1st ed., 169 pp). Book id `jmtwc`, catalogue row D011969.
//! One card per pattern that has a printed formula and a printed result table (pdf pp.26-156); companion AFL
//! (42 - Candlestick-Exploration-AFL.txt). The Inverted Hammer is the pattern the book ranks first (p.159).
//! Generated table; reference authors/conv-1123/invham/ref_all.py (18 futures).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jmtwc";

struct Card { id: &'static str, label: &'static str, name: &'static str, dir: f64, dir_word: &'static str, rules: &'static [&'static str], notes: &'static str }

/// Order matters: `signal` matches on the index.
const CARDS: &[Card] = &[
    Card { id: "jmtwc_hanging_man", label: "Hanging Man", name: "Hanging Man: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(((H-L)>2*(O-C)) AND ((C-L)/(H-L)>= 0.66) AND ((O-L)/(H-L)>= 0.66)) AND Uptrend\" (pdf p.27); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|sold short at the close of the pattern's last bar (pdf p.27)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.27); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.07%, S&P 100 stocks +0.14% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 268 trades, 50.7% won, mean +0.09%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.02%). Taken as a mean of per-market means our sign is the opposite of the book's (-0.02% against +0.07%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_hammer", label: "Hammer", name: "Hammer: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(((H-L)>2*(O-C)) AND ((C-L)/(H-L)>0.66) AND ((O-L)/(H-L)>0.66)) and Downtrend\" (pdf p.33); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.33)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.33); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.01%, S&P 100 stocks +0.19% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 660 trades, 51.4% won, mean -0.10%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.08%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_inverted_hammer", label: "Inverted Hammer", name: "Inverted Hammer: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(((H-L)>2*(O-C)) AND ((H-C)/(H-L)>0.66) AND ((H-O)/(H-L)>0.66)) AND Downtrend\" (pdf p.38); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.38)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.38); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.44%, S&P 100 stocks +1.21% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 195 trades, 56.4% won, mean +0.90%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.87%). Size not reproduced: ours +0.90% against the book's +0.44%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_shooting_star", label: "Shooting Star", name: "Shooting Star: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(((H-L)>2*(O-C)) AND ((H-C)/(H-L)>= 0.66) AND ((H-O)/(H-L)>= 0.66)) AND Uptrend\" (pdf p.43); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back; the printed box ends \"AND Downtrend\", the rules beside it and the AFL say uptrend (used: a 10-day high)",
            "E|sold short at the close of the pattern's last bar (pdf p.43)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.43); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.28%, S&P 100 stocks -0.34% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 656 trades, 42.5% won, mean -0.43%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.46%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_morning_star", label: "Morning Star", name: "Morning Star: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O2>C2*1.01) AND (C>H1) AND C>O AND C>(((O2-C2)/2)+C2) AND Downtrend1\" (pdf p.48); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back; the 1% test depends on the back-adjusted price level, so futures counts differ by data date",
            "E|bought at the close of the pattern's last bar (pdf p.48)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.48); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.13%, S&P 100 stocks -0.15% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 405 trades, 52.6% won, mean -0.06%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.00%). Our sign is the opposite of the book's: ours a loss (-0.06% pooled, 405 trades), the book a gain (+0.13%); not reproduced. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_evening_star", label: "Evening Star", name: "Evening Star: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(C2>O2) AND ((O1>H2) AND (C1>H2)) AND (C1<O1) AND (C<L1) AND (C<O) AND Uptrend1\" (pdf p.53); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|sold short at the close of the pattern's last bar (pdf p.53)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.53); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.68%, S&P 100 stocks +0.14% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 63 trades, 54.0% won, mean +0.48%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.85%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_gravestone_doji", label: "Gravestone Doji", name: "Gravestone Doji: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(abs(O-C))/(H-L) < 0.2 AND C<=(L+((H-L)*0.2)) AND O<=(L+((H-L))*0.2) AND Uptrend\" (pdf p.58); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|sold short at the close of the pattern's last bar (pdf p.58)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.58); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.51%, S&P 100 stocks -0.34% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 151 trades, 43.7% won, mean -0.38%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.52%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_dragonfly_doji", label: "Dragonfly Doji", name: "Dragonfly Doji: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(abs(O-C))/(H-L) < 0.2 AND C>=(H-((H-L)*0.2)) AND O>=(H-((H-L))*0.2) AND Downtrend\" (pdf p.62); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.62)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.62); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.53%, S&P 100 stocks +0.17% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 146 trades, 47.9% won, mean -0.47%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.19%). Taken as a mean of per-market means our sign is the opposite of the book's (+0.19% against -0.53%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bullish_kicker", label: "Bullish Kicker", name: "Bullish Kicker: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O1>C1 AND (O1-C1)/(H1-L1)>.5) AND ((C>O) AND ((C-O)/(H-L)>.5)) AND L>H1\" (pdf p.67); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.67)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.67); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.19%, S&P 100 stocks +0.44% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 31 trades, 48.4% won, mean +1.27%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.89%). Size not reproduced: ours +1.27% against the book's +0.19%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bearish_kicker", label: "Bearish Kicker", name: "Bearish Kicker: shorted at the next open", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"((C1>O1) AND ((C1-O1)/(H1-L1)>.5)) AND (O>C AND (O-C)/(H-L)>.5) AND H<L1\" (pdf p.72); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|Our reading (pdf p.72 states no fill): sold short at the next bar's open",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.72); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.08%, S&P 100 stocks +0.48% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 38 trades, 44.7% won, mean +0.47%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.61%). Our sign is the opposite of the book's: ours a gain (+0.47% pooled, 38 trades), the book a loss (-0.08%); not reproduced. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bullish_engulfing", label: "Bullish Engulfing", name: "Bullish Engulfing: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(C1<O1) AND (C>O) AND O<C1 AND C>O1\" (pdf p.77); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.77)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.77); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.16%, S&P 100 stocks +0.35% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 2183 trades, 55.0% won, mean +0.24%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.25%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bearish_engulfing", label: "Bearish Engulfing", name: "Bearish Engulfing: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(C1>O1) AND (C<O) AND O>C1 AND C<O1\" (pdf p.82); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|sold short at the close of the pattern's last bar (pdf p.82)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.82); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.02%, S&P 100 stocks -0.46% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 2092 trades, 45.4% won, mean -0.20%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.20%). Size not reproduced: ours -0.20% against the book's -0.02%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bullish_harami", label: "Bullish Harami", name: "Bullish Harami: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O1>C1 AND (O1-C1)/(H1-L1)>.5) AND (C>O) AND (C<= O1) AND (C1<= O) AND ((C-O)<(O1-C1)) AND Downtrend1\" (pdf p.86); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.86)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.86); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.12%, S&P 100 stocks +0.49% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 946 trades, 48.0% won, mean -0.32%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.31%). Size not reproduced: ours -0.32% against the book's -0.12%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bearish_harami", label: "Bearish Harami", name: "Bearish Harami: shorted at the next open", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(C1>O1) AND ((C1-O1)/(H1-L1)>.5) AND (C<O) AND (O<= C1) AND (O1<= C) AND ((O-C)<(C1-O1)) AND Uptrend1\" (pdf p.91); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|Our reading (pdf p.91 states no fill): sold short at the next bar's open",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.91); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.07%, S&P 100 stocks -0.22% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 999 trades, 46.7% won, mean -0.21%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.19%). Size not reproduced: ours -0.21% against the book's -0.07%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bullish_spinning_top", label: "Bullish Spinning Top", name: "Bullish Spinning Top: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"((C>O) AND ((H-L)>(3*(C-O))) AND (((H-C)/(H-L))<.5) AND (((O-L)/(H-L))<.5)) AND Downtrend\" (pdf p.96); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.96)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.96); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.02%, S&P 100 stocks +0.69% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 351 trades, 50.7% won, mean -0.06%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.11%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bearish_spinning_top", label: "Bearish Spinning Top", name: "Bearish Spinning Top: shorted at the next open", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"((O>C) AND ((H-L)>(3*(O-C))) AND (((H-O)/(H-L))<.5) AND (((C-L)/(H-L))<.5)) AND Uptrend\" (pdf p.101); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|Our reading (pdf p.101 states no fill): sold short at the next bar's open",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.101); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.04%, S&P 100 stocks +0.10% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 500 trades, 44.6% won, mean -0.34%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.42%). Size not reproduced: ours -0.34% against the book's -0.04%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bullish_abandoned_baby", label: "Bullish Abandoned Baby", name: "Bullish Abandoned Baby: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O2>C2) AND (O1<C2) AND (abs(O1-C1) <= ((H1-L1)*0.1)) AND (C>O) AND (O>C1) AND (abs(O-C1)) > (C2-O1) AND Downtrend1\" (pdf p.106); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.106)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.106); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.34%, S&P 100 stocks +0.76% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 71 trades, 49.3% won, mean +0.80%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.79%). Size not reproduced: ours +0.80% against the book's +0.34%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_bearish_abandoned_baby", label: "Bearish Abandoned Baby", name: "Bearish Abandoned Baby: shorted at the next open", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(C2>O2) AND (O1>C2) AND (abs(O1-C1) <= ((H1-L1)*0.1)) AND (O>C) AND (O<C1) AND (abs(O-C1)) > (O1-C2) AND Uptrend1\" (pdf p.112); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|Our reading (pdf p.112 states no fill): sold short at the next bar's open",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.112); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.32%, S&P 100 stocks +0.13% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 82 trades, 47.6% won, mean +0.44%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.62%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_three_white_soldiers", label: "Three White Soldiers", name: "Three White Soldiers: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O>O1) AND (O<C1) AND (O1>O2) AND (O1<C2) AND (C>O) AND (C1>O1) AND (C2>O2) AND Downtrend2\" (pdf p.117); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.117)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.117); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.55%, S&P 100 stocks +0.04% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 85 trades, 57.6% won, mean +0.89%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +1.04%). Size not reproduced: ours +0.89% against the book's +0.55%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_three_black_crows", label: "Three Black Crows", name: "Three Black Crows: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(O<O1) AND (O>C1) AND (O1<O2) AND (O1>C2) AND (C<O) AND (C1<O1) AND (C2<O2) AND Uptrend2\" (pdf p.123); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|sold short at the close of the pattern's last bar (pdf p.123)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.123); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.50%, S&P 100 stocks -0.18% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 93 trades, 47.3% won, mean -0.26%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.73%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_three_black_crows_bought", label: "Three Black Crows, bought", name: "Three Black Crows, bought", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O<O1) AND (O>C1) AND (O1<O2) AND (O1>C2) AND (C<O) AND (C1<O1) AND (C2<O2) AND Uptrend2\" (pdf p.128); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back; the book turns this signal round and prints the result of buying it (pdf p.128)",
            "E|bought at the close of the pattern's last bar (pdf p.128)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.128); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.50%, S&P 100 stocks +0.18% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 93 trades, 52.7% won, mean +0.26%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.73%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_three_line_strike", label: "Bullish Three Line Strike", name: "Bullish Three Line Strike: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O3>C3) AND (O2>C2) AND (O1>C1) AND (L1<L2) AND (L2<L3) AND (O<C1) AND (C>O3)\" (pdf p.130); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.130)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.130); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.49%, S&P 100 stocks -0.29% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 44 trades, 52.3% won, mean +0.07%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.13%). Taken as a mean of per-market means our sign is the opposite of the book's (-0.13% against +0.49%). Size not reproduced: ours +0.07% against the book's +0.49%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_piercing_line", label: "Piercing Line", name: "Piercing Line: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(C1<O1) AND (((O1+C1)/2)<C) AND (O<C) AND (O<C1) AND (C<O1)\" (pdf p.135); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.135)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.135); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.00%, S&P 100 stocks +0.28% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 1021 trades, 52.7% won, mean +0.09%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.09%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_dark_cloud_cover", label: "Dark Cloud Cover", name: "Dark Cloud Cover: shorted at the next open", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(C1>O1) AND ((C1+O1)/2)>C AND (O>C) AND (O>C1) AND (C>O1) AND Uptrend\" (pdf p.139); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|Our reading (pdf p.139 states no fill): sold short at the next bar's open",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.139); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.53%, S&P 100 stocks -0.23% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 265 trades, 37.0% won, mean -0.78%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.90%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_tweezer_top", label: "Tweezer Top", name: "Tweezer Top: shorted at the close", dir: -1., dir_word: "Short",
        rules: &[
            "F|\"(C1>O1) ((C1-O1/(H1-L1)>.5) AND (H==H1) AND (C<C1) AND Uptrend1\" (pdf p.143); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back; the rules beside the box also ask open = previous close, the tested formula and AFL do not (formula used)",
            "E|sold short at the close of the pattern's last bar (pdf p.143)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.143); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets -0.29%, S&P 100 stocks -0.17% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 104 trades, 37.5% won, mean -0.52%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: -0.24%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_tweezer_bottom", label: "Tweezer Bottom", name: "Tweezer Bottom: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(C1<O1) ((O1-C1/(H1-L1)>.5) AND (L=L1) AND (C>C1) AND Downtrend1\" (pdf p.148); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back; the rules beside the box also ask open = previous close, the tested formula and AFL do not (formula used)",
            "E|bought at the close of the pattern's last bar (pdf p.148)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.148); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.70%, S&P 100 stocks +1.70% (author's Big table of Results). The stock figure is the one the text prints (pdf p.151); the author's spreadsheet shows 0.70%. 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 72 trades, 59.7% won, mean +1.07%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +0.88%). Size not reproduced: ours +1.07% against the book's +0.70%. On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
    Card { id: "jmtwc_loose_kicker", label: "Loose Kicker", name: "Loose Kicker: bought at the close", dir: 1., dir_word: "Long",
        rules: &[
            "F|\"(O1>C1 AND (O1-C1)/(H1-L1)>.2) AND ((C>O) AND ((C-O)/(H-L)>.2)) AND L>H1\" (pdf p.153); uptrend = a new 10-day high, downtrend = a new 10-day low, as the AFL \"H > Ref(HHV(H,10),-1)\" / \"L < Ref(LLV(L,10),-1)\"; 1/2 = the same test one/two bars back",
            "E|bought at the close of the pattern's last bar (pdf p.153)",
            "X|held 1, 3, 5 or 10 days and closed at that day's close (pdf p.153); default 10",
            "F|Read: a new signal while the position is open is ignored (one position at a time)"],
        notes: "Book 10-day averages a trade, 2000-01-01 to 2016-01-01, no costs: 21 futures/forex markets +0.79%, S&P 100 stocks +0.40% (author's Big table of Results). 3 of the book's 6 spot forex pairs run on the matching currency future in place of the spot pair, a labelled adaptation (&6E for EUR/USD, &6B for GBP/USD, &6A for AUD/USD). USD/JPY, USD/CHF and USD/CAD are not run: their futures are quoted the other way round, so an up candle there is a down candle in the book's pair. The CME Nikkei stands in for the book's Singapore contract. Ours on 18 futures, 2000-01-01 to 2016-01-01: 127 trades, 52.0% won, mean +0.61%. The book's average is the mean of the per-market means; ours pools all trades (as a mean of per-market means: +1.06%). On Crude Oil the run ends 2020-04-17 (negative price on 2020-04-20). No stop." },
];

/// The book's futures markets held, plus currency futures for 3 of its 6 spot pairs (R4 #603).
const FUTURES: &[&str] = &["&FESX", "&GC", "&HG", "&SI", "&SB", "&NG", "&NKD", "&FGBL", "&CL", "&LE", "&ZC", "&LFT", "&ZF", "&ZN", "&ES", "&6E", "&6B", "&6A"];

pub fn is_card(id: &str) -> bool { CARDS.iter().any(|c| c.id == id) }

pub fn futures_cards() -> impl Iterator<Item = (&'static str, &'static str)> {
    CARDS.iter().flat_map(|c| FUTURES.iter().map(move |&s| (c.id, s)))
}

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|c| StrategyDef { id: c.id, name: c.name, group: "Candlestick patterns", session: 0, dir: c.dir_word, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: c.rules, notes: c.notes, claim: None }).collect()
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    CARDS.iter().find(|c| c.id == id).map(|c| (BOOK, "Trading with Candlesticks (Marwood)", c.label))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let k = CARDS.iter().position(|c| c.id == id)?;
    let p = |key, label, max: f64| ParamDef { key, label, def: 0., min: 0., max, step: 1. };
    let mut v = vec![ParamDef { key: "hold", label: "Days held (book prints 1, 3, 5, 10)", def: 10., min: 1., max: 20., step: 1. }];
    // Pring's versions of the same patterns (D012176 p.357-377), all off by default.
    if (0..=3).contains(&k) { v.push(p("confirm", "1 = only after the next close confirms, entered at that close (Pring p.359, p.368)", 1.)); }
    if k <= 1 { v.push(p("close_half", "1 = close above half of the day's range, instead of the range test (Rotella pdf 321-322)", 1.));
        v.push(p("shadow", "1 = the lower shadow at least twice the body, instead of the range test (Pring p.359)", 1.)); }
    if k == 1 || k == 3 { v.push(p("range", "1 = only when the bar's range is above the average of the 20 bars before (Farley pdf 251; length ours)", 1.));
        v.push(p("stop", "1 = stop one tick outside the pattern bar (Farley pdf 251)", 1.)); }
    if k == 4 || k == 5 { v.push(p("doji", "1 = only with a doji star in the middle (Pring p.364-367)", 1.));
        v.push(p("stop", "1 = out at a close beyond the star (Pring p.364-367)", 1.)); }
    if k == 10 || k == 11 { v.push(p("move", "Only after a prolonged move: close beyond the close this many days before (0 = off; Pring p.362, length ours)", 60.)); }
    if k == 12 || k == 13 { v.push(p("cross", "1 = harami cross only: the second body at most 10% of its range (Pring p.375)", 1.));
        v.push(p("trigger", "0 = enter at the pattern close; stop entry beyond the 1 = tall bar, 2 = inside bar, 3 = inside bar's body, stop at its other side, order good 3 days (Farley pdf 163)", 3.)); }
    if k == 22 || k == 23 { v.push(p("pierce", "0 = enter at the pattern close; 1 or 2 = stop entry beyond the second candle's range within that many days (Farley pdf 165)", 2.)); }
    if k == 22 || k == 23 { v.push(p("gap", "1 = the open beyond the whole prior bar, not only its close (Pring p.360-362)", 1.)); }
    if k == 24 || k == 25 { v.push(p("loose", "1 = matching highs (lows) after a move, no body conditions (Pring p.370)", 1.)); }
    Some(v)
}

/// A new 10-day high / low at bar i.
fn up(x: &Ctx, i: usize) -> bool { i >= 10 && x.h[i - 10..i].iter().all(|&v| x.h[i] > v) }
fn down(x: &Ctx, i: usize) -> bool { i >= 10 && x.l[i - 10..i].iter().all(|&v| x.l[i] < v) }

/// Pattern `k` of CARDS completing on bar i (needs i >= 3). A zero-range bar gives NaN ratios, which are false.
fn signal(k: usize, x: &Ctx, i: usize) -> bool {
    let (o, h, l, c) = (x.o[i], x.h[i], x.l[i], x.c[i]);
    let (o1, h1, l1, c1) = (x.o[i - 1], x.h[i - 1], x.l[i - 1], x.c[i - 1]);
    let (o2, h2, l2, c2) = (x.o[i - 2], x.h[i - 2], x.l[i - 2], x.c[i - 2]);
    let (o3, l3, c3) = (x.o[i - 3], x.l[i - 3], x.c[i - 3]);
    let r = h - l;
    // R4 #924: ratios and levels within 1e-9 are equal; the printed operator then decides (NaN = no range: false)
    let gt = crate::connors::dm_gt;
    let above = |v: f64, t: f64| gt(v, t, t);
    let below = |v: f64, t: f64| gt(t, v, t);
    let at_least = |v: f64, t: f64| v.is_finite() && !gt(t, v, t);
    match k {
        0 => gt(r, 2. * (o - c), c) && at_least((c - l) / r, 0.66) && at_least((o - l) / r, 0.66) && up(x, i),
        1 => gt(r, 2. * (o - c), c) && above((c - l) / r, 0.66) && above((o - l) / r, 0.66) && down(x, i),
        2 => gt(r, 2. * (o - c), c) && above((h - c) / r, 0.66) && above((h - o) / r, 0.66) && down(x, i),
        3 => gt(r, 2. * (o - c), c) && at_least((h - c) / r, 0.66) && at_least((h - o) / r, 0.66) && up(x, i),
        4 => gt(o2, c2 * 1.01, o2) && c > h1 && c > o && gt(c, (o2 - c2) / 2. + c2, c) && down(x, i - 1),
        5 => c2 > o2 && o1 > h2 && c1 > h2 && c1 < o1 && c < l1 && c < o && up(x, i - 1),
        6 => below((o - c).abs() / r, 0.2) && !gt(c, l + r * 0.2, c) && !gt(o, l + r * 0.2, o) && up(x, i),
        7 => below((o - c).abs() / r, 0.2) && !gt(h - r * 0.2, c, c) && !gt(h - r * 0.2, o, o) && down(x, i),
        8 => o1 > c1 && above((o1 - c1) / (h1 - l1), 0.5) && c > o && above((c - o) / r, 0.5) && l > h1,
        9 => c1 > o1 && above((c1 - o1) / (h1 - l1), 0.5) && o > c && above((o - c) / r, 0.5) && h < l1,
        10 => c1 < o1 && c > o && o < c1 && c > o1,
        11 => c1 > o1 && c < o && o > c1 && c < o1,
        12 => o1 > c1 && above((o1 - c1) / (h1 - l1), 0.5) && c > o && c <= o1 && c1 <= o && gt(o1 - c1, c - o, c) && down(x, i - 1),
        13 => c1 > o1 && above((c1 - o1) / (h1 - l1), 0.5) && c < o && o <= c1 && o1 <= c && gt(c1 - o1, o - c, c) && up(x, i - 1),
        14 => c > o && gt(r, 3. * (c - o), c) && below((h - c) / r, 0.5) && below((o - l) / r, 0.5) && down(x, i),
        15 => o > c && gt(r, 3. * (o - c), c) && below((h - o) / r, 0.5) && below((c - l) / r, 0.5) && up(x, i),
        16 => o2 > c2 && o1 < c2 && !gt((o1 - c1).abs(), (h1 - l1) * 0.1, c1) && c > o && o > c1 && gt((o - c1).abs(), c2 - o1, c) && down(x, i - 1),
        17 => c2 > o2 && o1 > c2 && !gt((o1 - c1).abs(), (h1 - l1) * 0.1, c1) && o > c && o < c1 && gt((o - c1).abs(), o1 - c2, c) && up(x, i - 1),
        18 => o > o1 && o < c1 && o1 > o2 && o1 < c2 && c > o && c1 > o1 && c2 > o2 && down(x, i - 2),
        19 => o < o1 && o > c1 && o1 < o2 && o1 > c2 && c < o && c1 < o1 && c2 < o2 && up(x, i - 2),
        20 => o < o1 && o > c1 && o1 < o2 && o1 > c2 && c < o && c1 < o1 && c2 < o2 && up(x, i - 2),
        21 => o3 > c3 && o2 > c2 && o1 > c1 && l1 < l2 && l2 < l3 && o < c1 && c > o3,
        22 => c1 < o1 && gt(c, (o1 + c1) / 2., c) && o < c && o < c1 && c < o1,
        23 => c1 > o1 && gt((c1 + o1) / 2., c, c) && o > c && o > c1 && c > o1 && up(x, i),
        24 => c1 > o1 && above((c1 - o1) / (h1 - l1), 0.5) && h == h1 && c < c1 && up(x, i - 1),
        25 => c1 < o1 && above((o1 - c1) / (h1 - l1), 0.5) && l == l1 && c > c1 && down(x, i - 1),
        26 => o1 > c1 && above((o1 - c1) / (h1 - l1), 0.2) && c > o && above((c - o) / r, 0.2) && l > h1,
        _ => false,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let k = CARDS.iter().position(|c| c.id == id)?;
    if from >= to || to >= x.r.len() { return None; }
    let g = |key: &str| p.get(key).copied().unwrap_or(0.).round().max(0.);
    let hold = p.get("hold").copied().unwrap_or(10.).round().max(1.) as usize;
    let (dir, on, mv) = (CARDS[k].dir, |key: &str| g(key) >= 1., g("move") as usize);
    let small = |i: usize| (x.o[i] - x.c[i]).abs() <= 0.1 * (x.h[i] - x.l[i]);
    let found = |i: usize| {
        let base = if on("loose") {
            if dir < 0. { x.h[i] == x.h[i - 1] && up(x, i - 1) } else { x.l[i] == x.l[i - 1] && down(x, i - 1) }
        } else if on("close_half") {
            x.c[i] - x.l[i] > 0.5 * (x.h[i] - x.l[i]) && if k == 0 { up(x, i) } else { down(x, i) }
        } else if on("shadow") {
            x.o[i].min(x.c[i]) - x.l[i] >= 2. * (x.c[i] - x.o[i]).abs() && x.h[i] > x.l[i] && if k == 0 { up(x, i) } else { down(x, i) }
        } else { signal(k, x, i) };
        base && (mv == 0 || i > mv && dir * (x.c[i - mv] - x.c[i - 1]) > 0.)
            && (!on("range") || i >= 20 && x.h[i] - x.l[i] > (i - 20..i).map(|j| x.h[j] - x.l[j]).sum::<f64>() / 20.)
            && (!on("doji") || small(i - 1)) && (!on("cross") || small(i))
            && (!on("gap") || if dir < 0. { x.o[i] > x.h[i - 1] } else { x.o[i] < x.l[i - 1] })
    };
    let lag = on("confirm") as usize;
    let mut out: Vec<Trade> = Vec::new();
    let mut free = from.max(3);
    for i in from.max(3)..=to {
        let Some(sig) = i.checked_sub(lag).filter(|&s| s >= 3) else { continue };
        if i < free || !found(sig) || lag == 1 && !(dir * (x.c[i] - x.c[sig]) > 0.) { continue; }
        // Farley: a resting stop entry instead of the pattern close
        let (trig, pierce) = (g("trigger") as usize, g("pierce") as usize);
        if trig > 0 || pierce > 0 {
            let long = dir > 0.;
            let range = |b: usize| if long { (x.h[b], x.l[b]) } else { (x.l[b], x.h[b]) };
            let body = if long { (x.o[sig].max(x.c[sig]), x.o[sig].min(x.c[sig])) } else { (x.o[sig].min(x.c[sig]), x.o[sig].max(x.c[sig])) };
            let (level, back) = match trig { 1 => range(sig - 1), 3 => body, _ => range(sig) };
            let window = if trig > 0 { 3 } else { pierce };
            let Some(t) = (i + 1..=(i + window).min(to)).find(|&t| if long { crate::connors::dm_gt(x.h[t], level, level) } else { crate::connors::dm_gt(level, x.l[t], level) }) else { continue };
            let px = if long { x.o[t].max(level) } else { x.o[t].min(level) };
            // the stop is armed from the day after entry (daily bars do not show the order within the entry day); no stop is printed for `pierce`
            let hit = if trig > 0 { (t + 1..=(t + hold).min(to)).find(|&u| if long { x.l[u] < back } else { x.h[u] > back }) } else { None };
            let exit_i = hit.unwrap_or((t + hold).min(to));
            let exit_px = match hit { Some(u) => if long { x.o[u].min(back) } else { x.o[u].max(back) }, None => x.c[exit_i] };
            let open = hit.is_none() && t + hold > to;
            let reason = if hit.is_some() { "stop" } else if open { "open" } else { "held days" };
            out.push(Trade { dir, legs: vec![Leg { i: t, px, w: 1. }], exit_i, exit_px, reason: reason.into(), entry_kind: "stop", signal_i: sig, open, exits: vec![] });
            free = exit_i + 1;
            continue;
        }
        let star = if dir > 0. { x.l[sig - 1] } else { x.h[sig - 1] };
        // hammer / shooting star: a resting stop just outside the pattern bar, not a close beyond the star
        if on("stop") && (k == 1 || k == 3) {
            let level = if dir > 0. { x.l[sig] - x.dollars(sig, x.market_tick()) } else { x.h[sig] + x.dollars(sig, x.market_tick()) };
            let hit = (i + 1..=(i + hold).min(to)).find(|&t| if dir > 0. { x.l[t] <= level } else { x.h[t] >= level });
            let exit_i = hit.unwrap_or((i + hold).min(to));
            let exit_px = match hit { Some(t) => if dir > 0. { x.o[t].min(level) } else { x.o[t].max(level) }, None => x.c[exit_i] };
            let open = hit.is_none() && i + hold > to;
            let reason = if hit.is_some() { "stop" } else if open { "open" } else { "held days" };
            out.push(Trade { dir, legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i, exit_px, reason: reason.into(), entry_kind: "close", signal_i: sig, open, exits: vec![] });
            free = exit_i + 1;
            continue;
        }
        let hit = if on("stop") { (i + 1..=(i + hold).min(to)).find(|&t| dir * (x.c[t] - star) < 0.) } else { None };
        let exit_i = hit.unwrap_or((i + hold).min(to));
        let open = hit.is_none() && i + hold > to;
        let reason = if hit.is_some() { "star taken out" } else if open { "open" } else { "held days" };
        out.push(Trade { dir, legs: vec![Leg { i, px: x.c[i], w: 1. }], exit_i, exit_px: x.c[exit_i], reason: reason.into(), entry_kind: "close", signal_i: i, open, exits: vec![] });
        free = exit_i + 1;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn hammer_on_a_new_low_is_bought_at_the_close_and_held() {
        let rows: Vec<Row> = (0..30).map(|i| {
            let (o, h, l, c) = if i == 12 || i == 13 { (91., 100. - i as f64 + 12., 90. - i as f64 + 12., 91.) } else { (100., 101., 99., 100.) };
            let (o, h, l, c) = if i == 13 { (90., 99., 89., 90.) } else { (o, h, l, c) };
            Row { ticker: "T".into(), date: format!("2024-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }
        }).collect();
        let t = run("jmtwc_inverted_hammer", &Ctx::new(&rows, &rows, &[]), 0, 29, &Params::new()).unwrap();
        // bar 13 is a hammer too but falls inside the open position
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].open), (12, 91., 22, false));
    }
    #[test]
    fn harami_and_piercing_stop_entries_fill_beyond_the_printed_level_and_stop_on_the_other_side() {
        let bar = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("2024-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None };
        let mut rows: Vec<Row> = (0..30).map(|i| bar(i, 100., 101., 99., 100.)).collect();
        rows[11] = bar(11, 99., 100., 89., 90.); // tall bar to a new low
        rows[12] = bar(12, 92., 95., 91., 94.); // inside-body bar: bullish harami
        rows[13] = bar(13, 94., 96., 93., 95.); // above the inside bar (95), below the tall bar (100)
        rows[14] = bar(14, 95., 95., 90., 91.); // through the inside bar's low (91)
        let q = Params::from([("trigger".to_string(), 2.)]);
        let t = run("jmtwc_bullish_harami", &Ctx::new(&rows, &rows, &[]), 0, 29, &q).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (13, 95., 14, 91.));
        let q = Params::from([("trigger".to_string(), 1.)]);
        let t = run("jmtwc_bullish_harami", &Ctx::new(&rows, &rows, &[]), 0, 29, &q).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (15, 100.)); // only the later bar clears the tall bar's high
        rows[12] = bar(12, 88., 96., 87., 95.); // piercing: opens under the close, closes past the tall bar's middle
        rows[13] = bar(13, 95., 97., 94., 96.);
        let q = Params::from([("pierce".to_string(), 1.), ("hold".to_string(), 1.)]);
        let t = run("jmtwc_piercing_line", &Ctx::new(&rows, &rows, &[]), 0, 29, &q).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i), (13, 96., 14));
    }
    #[test]
    fn hammer_range_filter_and_stop_outside_the_bar() {
        let bar = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "SPY".into(), date: format!("2024-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None };
        let mut rows: Vec<Row> = (0..30).map(|i| bar(i, 100., 101., 99., 100.)).collect();
        rows[22] = bar(22, 98., 98.5, 90., 98.); // hammer on a new low, long range
        rows[24] = bar(24, 95., 96., 89., 95.);
        let p: Params = [("range".to_string(), 1.), ("stop".to_string(), 1.)].into_iter().collect();
        let t = run("jmtwc_hammer", &Ctx::new(&rows, &rows, &[]), 0, 29, &p).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].exit_i, (t[0].exit_px * 100.).round()), (22, 24, 8999.));
    }
    #[test]
    fn confirmation_enters_one_close_later_and_only_when_it_agrees() {
        let bar = |i: usize, o: f64, h: f64, l: f64, c: f64| Row { ticker: "T".into(), date: format!("2024-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None };
        let mut rows: Vec<Row> = (0..30).map(|i| bar(i, 100., 101., 99., 100.)).collect();
        rows[12] = bar(12, 91., 100., 90., 91.);
        rows[13] = bar(13, 92., 93., 91.5, 93.);
        let p: Params = [("confirm".to_string(), 1.)].into_iter().collect();
        let t = run("jmtwc_inverted_hammer", &Ctx::new(&rows, &rows, &[]), 0, 29, &p).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px), (13, 93.));
        rows[13] = bar(13, 92., 93., 89.5, 90.);
        assert!(run("jmtwc_inverted_hammer", &Ctx::new(&rows, &rows, &[]), 0, 29, &p).unwrap().iter().all(|t| t.signal_i != 13));
    }
    #[test]
    fn a_close_exactly_at_the_midpoint_is_not_above_it() {
        // midpoint of 100.02 and 100.00 is 100.01 exactly, binary gives 100.00999999999999
        let r = |o: f64, c: f64| Row { ticker: "T".into(), date: "2024-01-01".into(), open: o, high: o.max(c) + 1., low: o.min(c) - 1., close: c, volume: None };
        let met = |c: f64| { let rows = vec![r(100., 100.), r(100., 100.), r(100.02, 100.0), r(99.9, c)]; signal(22, &Ctx::new(&rows, &rows, &[]), 3) };
        assert!(!met(100.01));
        assert!(met(100.011));
    }
}
