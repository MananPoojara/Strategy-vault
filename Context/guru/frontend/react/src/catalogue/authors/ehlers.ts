import type {AuthorFile} from '../author-files';

export default {
  order: 190,
  author: { id: 'ehlers', name: 'John Ehlers', tagline: 'Cycle analysis and DSP filters · MESA, MAMA, SineTrend', books: [{ id: 'ehcat', title: 'Cycle Analytics for Traders: Advanced Technical Trading Concepts', year: 2013, blurb: 'Ehlers, 2013 · the two-pole Stochastic (roofing filter, Super Smoother, Stochastic) with the anticipation rule: long when it crosses below 20 percent, reverse short above 80 percent, entry the day after, 10-bar length as printed; run on the S&P futures; the cycle measurement chapters are not coded' }, { id: 'ehrs', title: 'Rocket Science for Traders', year: 2001, blurb: 'Ehlers, 2001 · SineTrend and CycPart systems from the book’s code' }, { id: 'ehrspm', readerPaths: ["Trading Books/John Ehlers - Rocket Science for Traders/John Ehlers - Rocket Science for Traders.pdf"], title: 'Rocket Science for Traders: Predictive Moving Average (Ch.20)', year: 2001, blurb: 'Ehlers, 2001 · the printed predictive moving average (Predict vs Trigger lines) read as a stop-and-reverse crossover; the book prints no trading rule or result, four unstated details labelled, unverified' }, { id: 'ehitl', sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V24/C08"], title: 'Modeling the market (Ehlers, S&C V.24:8; Traders\u2019 Tips strategy)', year: 2006, blurb: 'Ehlers \u00b7 the instantaneous trendline against its two-bar delay: stop and reverse at the next open (the Traders\u2019 Tips pages print the TradeStation strategy)' }, { id: 'ehmd', title: 'MESA articles and MAMA', year: 2001, blurb: 'Ehlers · MAMA/FAMA crossover, Laguerre RSI, LMS predictor' }, { id: 'ehmtc', title: 'MESA and Trading Market Cycles', year: 1992, blurb: 'Ehlers, 1992 · needs the MESA program’s dominant cycle; no code given' }, { id: 'ehpred', sourceIds: [], readerPaths: ['USB HDD 1/TradeStation Systems & Indicators/R-MESA 5 (mesasoftware.com)/_Old Mesa versions/Mesa 98  4.1 for TS & Manual/Mesa98 v4.1 - Powerpoint Tutorial & Word documents/Powerpoint Tuturiol/PREDICT.ppt'], title: 'Predictive Indicators (Mesa98 seminar slides)', year: null, blurb: 'Ehlers · the simple predictive system: close + (close − EMA) crossing the EMA, stop and reverse (his own warning: too many whipsaws)' }, { id: "scehmacd", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V09/C10/MACDREV.PDF"], title: "The MACD Indicator Revisited (Ehlers, S&C V.9:10)", year: 1991, blurb: "Ehlers · inverse MACD 4/12 (EMA12 - EMA4) crossing its 12-day signal, always in" }, { id: "scehzl", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities 2010 -2011 (traders.com)/SC2010-11.pdf"], title: "Zero Lag (Well, Almost) (Ehlers & Way, S&C Nov 2010)", year: 2010, blurb: "Ehlers & Way · error-correcting EMA crossing the EMA with a least-error threshold, always in" }, { id: "scehift", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V22/C05/095EHLR.pdf"], title: "The Inverse Fisher Transform (S&C V.22:5)", year: 2004, blurb: "Inverse Fisher transform of RSI(5), level-cross reversals" }, { id: "scehfish", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V20/C11/130fish.pdf"], title: "Using The Fisher Transform (S&C V.20:11)", year: 2002, blurb: "Fisher transform of the 10-bar (H+L)/2 channel crossing its one-bar trigger, stop and reverse at the next open (2 labelled readings)" }] },
  identities: ["John Ehlers"],
  profile: {
    "kind": "person",
    "mastery": [
      "Cycles",
      "Indicators"
    ],
    "summary": "John Ehlers is an electrical engineer who retired from Raytheon as a Senior Engineering Fellow and applies digital signal processing to trading. He adapted Maximum Entropy spectrum analysis into MESA to measure market cycles and has written four Wiley books and over 75 Stocks & Commodities articles.",
    "known_for": [
      "MESA (Maximum Entropy Spectrum Analysis)",
      "MAMA adaptive moving average",
      "Rocket Science for Traders"
    ],
    "sources": [
      "https://www.mesasoftware.com/"
    ],
    "confidence": "high"
  },
  sourceReview: {
    "ehcat": {"type":"book","people":["John F. Ehlers"]},
    "scehfish": {"type":"article","people":["John F. Ehlers"]},
    "scehift": {"type":"article","people":["John F. Ehlers"]},
    "ehrs": {"type":"book","people":["John F. Ehlers"]},
    "ehrspm": {"type":"book","sameWorkAs":"ehrs","people":["John F. Ehlers"]},
    "ehitl": {"type":"article","people":["John F. Ehlers"]},
    "ehmd": {"type":"article","people":["John F. Ehlers"]},
    "ehmtc": {"type":"book","people":["John F. Ehlers"]},
    "ehpred": {"type":"other","people":["John F. Ehlers"]},
    "scehmacd": {"type":"article","people":["John F. Ehlers"]},
    "scehzl": {"type":"article","people":["John F. Ehlers", "Ric Way"]},
  },
} satisfies AuthorFile;
