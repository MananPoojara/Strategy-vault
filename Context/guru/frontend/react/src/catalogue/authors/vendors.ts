import type {AuthorFile} from '../author-files';

export default {
  order: 1440,
  author: { id: 'vendors', name: "Arnold & Elm Trader", tagline: "Timing newsletters and calendar index systems", books: [{ id: 'mcnyo', sourceIds: [], readerPaths: ["Trading Knowledge II/@TradingMarkets.com & TradersLibrary.com/Lawrence G.McMillan - New Option Strategy Course (Video & Manual 3.64 GB)/Course Manual/New Option Strategies Course - McMillan.pdf"], title: "McMillan: New Option Strategies Course (NYSE Oscillator)", year: null, blurb: "McMillan · NYSE advance / decline oscillator: sold on the way back from overbought, bought on the way back from oversold, stopped on a new alert (run on a US index)" }, { id: 'mcsem', title: "McMillan: Practical Options Trading seminar (index day trading systems)", year: null, blurb: "Previous-daily-range triggers with a pullback entry and trailing stop, scaled to percentages; run on NIFTY 1-minute bars; unverified, printed frequency not reproduced" }, { id: 'ftrut', title: "Futures Truth: Russell Day-trader (George Pruitt)", year: 2011, blurb: "20% of the 10-day ATR off the open on small-range days, two-contract scale-out, scaled to percentages; run on NIFTY 1-minute bars in 5-minute candles; unverified, printed Russell figures not comparable" }, { id: 'sbank', title: "The S&P BankBook Day Trading System", year: null, blurb: "Opening high-low rule: first 30-minute bar breakout in the direction of open vs previous close, 10-point stop and 20-point trail, scaled to percentages; run on NIFTY 1-minute bars; unverified, no printed result" }, { id: 'stafn', title: "Stafford Trading Newsletter: Opening Range Breakout", year: 2005, blurb: "6-point open breakout with a 3-point stop, scaled to a percentage of the open; run on NIFTY 1-minute bars; unverified, printed S&P table not comparable" }, { id: 'trong', title: "Trading In Restrictive Intraday Price Ranges (Trongone, TASC 2006)", year: 2006, blurb: "Eight stagnant 15-minute bars then a one-hour long; run on NIFTY 1-minute bars with the NQ point limit scaled; unverified, no comparable result" }, { id: 'ifp', title: "Instant Futures Profits (Trade With Success)", year: 2003, blurb: "ES 30-minute CCI / ADX / XMA trend filter in the first 2.5 hours; run on NIFTY 1-minute bars in 30-minute candles; unverified, no results printed" }, { id: 'fcarrot', title: "Forex Carrot Scalper (TradeStation code)", year: null, blurb: "5/9 average cross with an RSI filter and a stepping trailing stop; run on NIFTY 1-minute bars in 5-minute candles; unverified, no results printed" }, { id: 'outsider', title: "The Outsider Method (X-Trader)", year: null, blurb: "15-minute 9-EMA candle pattern with a 2 x body target; run on NIFTY 1-minute bars; unverified, no results printed" }, { id: 'utz', title: "Ultimate Trading Zones (course)", year: 2007, blurb: "30-minute zone range trades on S&P E-mini; run on NIFTY 1-minute bars with the points scaled; unverified, no results printed" }, { id: 'capttm', title: "Timing the Market (Curtis Arnold)", year: null, blurb: "Arnold · 14/50 crossover and price-vs-both-averages; sentiment series need data" }, { id: 'elmts4', title: "Dow TS4 (Elm Trader)", year: 2005, blurb: "Elm Trader · month-turn Dow trade; 49 of 49 trades in the same months as the book" }, { id: 'mjthir', title: "Thirteen system (Mark Johnson)", year: null, blurb: "Johnson · MACD(13,130) system from thirteen.go" }, { id: 'pwabal', title: "Abalone (Peter Waite)", year: null, blurb: "Waite · from the manual’s TradeStation code" }, { id: 'pwpeg', title: "Pegasus (Peter Waite)", year: null, blurb: "Waite · open TradeStation code: Abalone's rising averages plus a 100-day 1-SD band, three exits; the $3,000 risk cap is held" }, { id: 'jwbent', title: "Bent Nail (James Wolf)", year: null, blurb: "Wolf · stop-and-reverse at the close" }, { id: 'fcfail', readerPaths: ["USB HDD 1/MetaStock/@Systems & Indicators/Failure Swing for MS/Failure Swing.rar"], title: "TL-Failure Swing (Corrias)", year: null, blurb: "Corrias · long and short, short exit as printed" }, { id: 'kfaber', title: "Aberration (third-party code)", year: null, blurb: "Third-party TradeStation copy, labelled; Fitschen’s original is not on the drive" }, { id: 'ubvma', title: "Uncle Bill timing system", year: null, blurb: "Held: five unstated choices in the entry and exit rules; no results published" }, { id: 'gcplad', title: "PLAD (Greg Cook)", year: null, blurb: "Rules only in a compressed binary file" }, { id: 'ltan1', title: "Anomaly I (longtermtrading.com)", year: null, blurb: "Futures portfolio with dollar stops, needs futures data" }, { id: 'ltrsg', title: "Ready-Set-Go (longtermtrading.com)", year: null, blurb: "Futures portfolio with dollar stops, needs futures data" }, { id: 'cpgap', title: "Gap Fill and Gap Continue (Capstone)", year: null, blurb: "Needs 1-minute E-mini bars" }, { id: 'ltan2', title: "Anomaly 2 (longtermtrading.com)", year: null, blurb: "Futures portfolio with dollar stops, needs futures data" }] },
  identities: [],
  profile: {
    "kind": "collection",
    "mastery": [
      "System design & testing",
      "Market timing",
      "Pattern recognition"
    ],
    "summary": "Commercial vendor trading systems and Curtis Arnold's Timing the Market. It includes named black-box or semi-published systems such as Dow TS4, Thirteen, Abalone, Bent Nail, Aberration, PLAD and gap-fill/continue rules. Rules come from vendor code or manuals and vary in completeness.",
    "known_for": [
      "Timing the Market (Curtis Arnold)",
      "Aberration",
      "Gap Fill and Gap Continue (Capstone)"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "utz": {"type":"course_manual","people":[]},
    "outsider": {"type":"article","people":[]},
    "fcarrot": {"type":"code_package","people":[]},
    "ifp": {"type":"course_manual","people":[]},
    "trong": {"type":"article","people":["Anthony Trongone"]},
    "stafn": {"type":"newsletter","people":[]},
    "sbank": {"type":"course_manual","people":[]},
    "ftrut": {"type":"article","people":["George Pruitt"]},
    "mcsem": {"type":"course_manual","people":["Lawrence G. McMillan"]},
    "mcnyo": {"type":"course_manual","people":["Lawrence G. McMillan"]},
    "capttm": {"type":"book","people":["Curtis M. Arnold"]},
    "elmts4": {"type":"code_package","people":[]},
    "mjthir": {"type":"code_package","people":["Mark Johnson"]},
    "pwabal": {"type":"code_package","people":["Peter B. Waite"]},
    "pwpeg": {"type":"code_package","people":["Peter B. Waite"]},
    "jwbent": {"type":"code_package","people":["James Wolf"]},
    "fcfail": {"type":"code_package","people":[]},
    "kfaber": {"type":"code_package","people":[]},
    "ubvma": {"type":"code_package","people":[]},
    "gcplad": {"type":"code_package","people":["Greg Cook"]},
    "ltan1": {"type":"code_package","people":["Alan Pryor"]},
    "ltrsg": {"type":"code_package","people":["Alan Pryor"]},
    "cpgap": {"type":"book","people":[]},
    "ltan2": {"type":"code_package","people":["Alan Pryor"]},
  },
} satisfies AuthorFile;
