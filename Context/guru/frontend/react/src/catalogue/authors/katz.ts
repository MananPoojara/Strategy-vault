import type {AuthorFile} from '../author-files';

export default {
  order: 170,
  author: { id: 'katz', name: 'Katz & McCormick', tagline: 'Systematic tests of entry and exit models with one standard exit', books: [{ id: "kzex", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V16/C03/021EXIT.pdf", "Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V16/C04/032USE.pdf"], title: "Testing Exit Strategies (Katz & McCormick, S&C 1998)", year: 1998, blurb: "Countertrend system on the S&P 500: buy after three lower closes, sell after three higher, out after four days, no stops; the printed untouched system is compared on the S&P 500 continuous contract" }, { id: 'kets', title: 'The Encyclopedia of Trading Strategies', year: 2000, blurb: 'Katz & McCormick, 2000 · breakouts, oscillators, seasonality, lunar and cycle entries with the book’s ATR stop/target exit' }, { id: "sckzlun", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V15/C06/LUNARCY.pdf"], title: "Lunar Cycles And Trading (Katz, S&C V.15:6)", year: 1997, blurb: "Katz & McCormick · buy 1 bar after a full moon, short 1 bar after a new moon" }, { id: "sckzcyc", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V17/C02/010TRAD.pdf"], title: "Trading Stocks With A Cyclical System (Katz, S&C V.17:2)", year: 1999, blurb: "Katz & McCormick · follow a 3-day thrust of one quarter ago beyond 4 SDs, 10-bar exit" }, { id: "sckzthr", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V14/C12/ARULEBA.pdf"], title: "A Rule-Based Approach To Trading (Katz & McCormick, S&C V.14:12)", year: 1996, blurb: "Katz · thrust retracement limit entries on 15-minute S&P bars (30-minute option), half-thrust target, $350 stop (SPX)" }, { id: "kasun", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V15/C09/SUNSPOT.pdf"], title: "Sunspots and Market Activity (Katz & McCormick, S&C V.15:9)", year: 1997, blurb: "Katz · sell when the daily sunspot number spikes above its 40-day high, buy when it drops below its low, out after the hold count; run on US indices" }] },
  identities: [],
  profile: {
    "kind": "person",
    "mastery": [
      "System design & testing",
      "Quantitative research"
    ],
    "summary": "Jeffrey Owen Katz, PhD, and Donna McCormick wrote The Encyclopedia of Trading Strategies (2000), which backtests many entry types on the same futures markets: breakouts, moving averages, oscillators, seasonality, lunar and solar rhythms, cycles, neural networks and genetic algorithms. It also studies standard and improved exits.",
    "known_for": [
      "The Encyclopedia of Trading Strategies"
    ],
    "sources": [
      "https://books.google.com/books/about/The_Encyclopedia_of_Trading_Strategies.html?id=sx4NXPe4_qUC",
      "http://loc.gov/catdir/description/mh023/99045943.html",
      "http://www.scientific-consultants.com/books.html"
    ],
    "confidence": "high"
  },
  sourceReview: {
    "kets": {"type":"book","people":["Donna L. McCormick","Jeffrey Owen Katz"]},
    "sckzlun": {"type":"article","people":["Jeffrey Owen Katz", "Donna L. McCormick"]},
    "sckzcyc": {"type":"article","people":["Jeffrey Owen Katz", "Donna L. McCormick"]},
    "sckzthr": {"type":"article","people":["Jeffrey Owen Katz", "Donna L. McCormick"]},
    "kzex": {"type":"article","people":["Jeffrey Owen Katz", "Donna L. McCormick"]},
    "kasun": {"type":"article","people":["Jeffrey Owen Katz", "Donna L. McCormick"]},
  },
} satisfies AuthorFile;
