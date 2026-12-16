import type {AuthorFile} from '../author-files';

export default {
  order: 180,
  author: { id: 'bernstein', name: 'Jake Bernstein', tagline: 'Seasonals, moving-average channels and short-term momentum', books: [{ id: 'jb624', title: '6-2-4 Winning Strategies & Systems', year: 2006, blurb: 'Bernstein · MAC and momentum systems' }, { id: 'jbudt', title: 'The Ultimate Day Trader', year: 2009, blurb: 'Bernstein, 2009 · daily-bar day-trade rules; Stochastic POP on 5-minute bars' }, { id: 'jb30d', title: '30 Days to Market Mastery', year: 2007, blurb: 'Bernstein, 2007' }, { id: 'jbsmsw', title: 'Stock Market Strategies That Work', year: 2002, blurb: 'Bernstein · S&P key-date seasonals' }, { id: 'jbsea', title: 'Seasonality: Systems, Strategies, and Signals', year: 1998, blurb: 'Bernstein, 1998 \u00b7 critical month indicator: weekly close beyond the December (copper) or January (gold) range; unverified' }, { id: 'jbssf', title: 'How to Trade the New Single Stock Futures', year: 2002, blurb: 'Bernstein, 2002' }, { id: 'jbcdt', title: 'The Compleat Day Trader', year: 1995, blurb: 'Bernstein · CTOD, Stochastic POP and MAC on 5-minute bars; the gap trade on SPX minutes' }, { id: 'jbcdt2', title: "The Compleat Day Trader II", year: null, blurb: "Bernstein · day-of-week breakouts and S&P date trades; intraday rules need minute bars" }, { id: 'jbeft', title: "Strategies for the Electronic Futures Trader", year: null, blurb: "Bernstein · Friday–Monday and Wednesday–Thursday trades" }, { id: 'jbhsms', title: "Hot Stock Market Strategies", year: null, blurb: "Bernstein · S&P, Dow and US-stock key-date seasonals plus the IBM/EBAY gap trade" }, { id: 'jbcaf', title: "Cyclic Analysis in Futures Trading", year: null, blurb: "Bernstein · 25/75 slow stochastic and a two-close 10/8 channel" }, { id: 'jbtywr', title: "Trade Your Way to Riches Now! (seminar)", year: 1996, blurb: "Bernstein seminar binder · Dow key-date seasonals and a crude-oil outside-day pattern" }, { id: 'jbtifm', title: "Trading the International Futures Markets", year: 2000, blurb: "Bernstein · 2000ST range breakout and a 9/18 moving-average crossover from the printed TradeStation code" }, { id: 'jbstb', title: "Jake Bernstein's Seasonal Trader's Bible", year: 1996, blurb: 'Bernstein, 1996 · printed key-date trades (enter, exit and close-only stop) on futures', },{ id: 'jbhpp', title: "High Probability Patterns and Rule Based Trading (seminar)", year: 2010, blurb: "Bernstein seminar slides · a Dow key-date seasonal; its timing triggers are coded from his other books" },{ id: 'jbcop', title: "Cycles of Profit", year: 1991, blurb: "Bernstein, 1991 · chapter 11 Dual Exponential Moving Average: .213 and .108 averages, a .199 average of their difference, buy and sell on the closing crossovers; the cycle and stochastic chapters are read by eye" },
    { id: "pmfa", sourceIds: [], readerPaths: ["Jack Bernstein - Power Momentum Formula Advanced (trade-futures.com)/Power Momentum Formula.Jake Bernstein.pdf"], title: "Power Momentum Formula ADVANCED", year: 2004, blurb: "Jake Bernstein \u00b7 chapter 3: a key reversal up with a close-above-high trigger, held 1 to 5 days, tested on Swiss Franc futures" } ] },
  identities: ["Jake Bernstein"],
  profile: {
    "kind": "person",
    "mastery": [
      "Seasonality",
      "Futures",
      "Cycles"
    ],
    "summary": "Jake Bernstein is a futures market analyst and newsletter publisher, trained in psychology, who has written dozens of books on futures and stock trading. He is known mainly for seasonal and cyclic futures analysis and short-term day-trading methods.",
    "known_for": [
      "Seasonal futures trading",
      "The Compleat Day Trader",
      "Cyclic Analysis in Futures Trading"
    ],
    "sources": [
      "https://en.wikipedia.org/wiki/Jake_Bernstein_(market_analyst)"
    ],
    "confidence": "medium"
  },
  sourceReview: {
    "pmfa": {"type":"book","people":["Jake Bernstein"]},
    "jb624": {"type":"book","people":["Jake Bernstein"]},
    "jbstb": {"type":"book","people":["Jake Bernstein"]},
    "jbudt": {"type":"book","people":["Jake Bernstein"]},
    "jb30d": {"type":"book","people":["Jake Bernstein"]},
    "jbsmsw": {"type":"book","people":["Elliott Bernstein","Jake Bernstein"]},
    "jbssf": {"type":"book","people":["Jake Bernstein"]},
    "jbsea": {"type":"book","people":["Jake Bernstein"]},
    "jbcdt": {"type":"book","people":["Jake Bernstein"]},
    "jbcdt2": {"type":"book","people":["Jake Bernstein"]},
    "jbeft": {"type":"book","people":["Jake Bernstein"]},
    "jbhsms": {"type":"book","people":["Jake Bernstein"]},
    "jbcaf": {"type":"book","people":["Jake Bernstein"]},
    "jbtywr": {"type":"course_manual","people":["Jake Bernstein"]},
    "jbtifm": {"type":"book","people":["Jake Bernstein"]},
    "jbhpp": {"type":"course_manual","people":["Jake Bernstein"]},
    "jbcop": {"type":"book","people":["Jake Bernstein"]},
  },
} satisfies AuthorFile;
