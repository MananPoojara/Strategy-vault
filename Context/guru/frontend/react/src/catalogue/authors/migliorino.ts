import type {AuthorFile} from '../author-files';

export default {
  order: 3172,
  author: { id: "migliorino", name: "Giuseppe Migliorino", tagline: "Italian day and short-term trading · the price-explosion system (open plus the previous day's volatility)", books: [
    { id: "migdt", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Guiuseppe Migliorino - Daytrade (Italian)/G. Migliorino - Daytrade (Italian).pdf"], title: "Day Trade: i segreti dello short-term trading e delle tecniche intraday", year: null, blurb: "Migliorino · chapter 10: buy or sell short when price passes the open plus (minus) the previous day's volatility, reverse on the first opposite signal, stop at 50 percent of the volatility; coded on SPY 1-minute bars only and WITHHELD (5.25 percent of its trades depend on the order inside a minute, over the 5 percent limit); the other chapters are descriptive set-ups" },
    { id: "ovmig", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Guiuseppe Migliorino - Timing (Italian)/Guiuseppe Migliorino - Timing (Italian).pdf"], title: "Timing - Gli oscillatori piu precisi per comprare e vendere in Borsa", year: null, blurb: "Migliorino · chapters 21-22, the volume oscillators (OVM): buy when the 10-day average of volume minus its 20-day average crosses above its 30-day average while the one-year volume cycle (volume minus its 100-day average, 25-day against 100-day average) is up, sell on the opposite cross; long only, run on ETFs and stocks with their own volume as a declared application (the cash indices SPX, NDX and DJI are not run); the other oscillator chapters (ROC, RSI, stochastic, directional indices) give definitions and warnings and are not coded" },
  ] },
  identities: ["Giuseppe Migliorino"],
  profile: {
    "kind": "person",
    "mastery": ["Short-term trading", "Day trading"],
    "summary": "Giuseppe Migliorino wrote an Italian book on short-term and intraday trading. This profile rests on that book only.",
    "known_for": ["Day Trade (Italian)"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "migdt": {"type":"book","people":["Giuseppe Migliorino"]},
    "ovmig": {"type":"book","people":["Giuseppe Migliorino"]},
  },
} satisfies AuthorFile;
