import type {AuthorFile} from '../author-files';

export default {
  order: 350,
  author: { id: 'clayburg', name: 'John Clayburg', tagline: 'Self-adaptive systems · a five-minute stochastic day system', books: [{ id: 'clday', sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V20/C03"], title: "If At First You Don't Succeed (Clayburg, S&C V.20:3)", year: 2002, blurb: 'Clayburg · a five-minute short day system printed with its rules: a stochastic filter and trigger arm a sell stop at the ten-bar low, out at the end of the day (run on NSE indices)' }, { id: 'clfs', title: 'Four Steps to Trading Success', year: 2001, blurb: 'Judged by eye on 1–2 minute charts' }, { id: 'clomw', title: 'Parallel Functions in Self-Adaptive Systems', year: 2000, blurb: 'Needs intraday bars' }] },
  identities: ["John Clayburg"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading",
      "System design & testing"
    ],
    "summary": "Dr. John F. Clayburg, a veterinarian by training, has developed trading systems for more than 20 years. He is known for the Cyclone S&P day-trading system, which Futures Truth often ranked near the top, and for Parallel User Function Technology, a self-adaptive system platform.",
    "known_for": [
      "Four Steps to Trading Success",
      "Cyclone S&P day-trading system",
      "Parallel (self-adaptive) functions"
    ],
    "sources": [
      "https://www.clayburg.com/four_steps_to_trading_success.htm"
    ],
    "confidence": "medium"
  },
  sourceReview: {
    "clfs": {"type":"book","people":["John Clayburg"]},
    "clday": {"type":"article","people":["John Clayburg"]},
    "clomw": {"type":"article","people":["John Clayburg"]},
  },
} satisfies AuthorFile;
