import type {AuthorFile} from '../author-files';

export default {
  order: 2903,
  author: { id: "panini", name: "Radha Panini", tagline: "Stocks & Commodities · trading systems and fractals", books: [
    { id: "panini", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V25/C04"], title: "Trading Systems And Fractals (Panini, S&C V.25:3; Traders' Tips strategies)", year: 2007, blurb: "Panini · three simple systems (moving averages of highs and lows, an N-day breakout, an RSI 65/35 short) each with an optional fractal-dimension filter; the Traders' Tips pages print the TradeStation code" }] },
  identities: ["Radha Panini"],
  profile: {
    "kind": "person",
    "mastery": [
      "Fractals",
      "Trading systems"
    ],
    "summary": "Radha Panini wrote 'Trading Systems And Fractals' (Technical Analysis of Stocks & Commodities, March 2007). This profile rests on the Traders' Tips pages of the next issue that print the three strategies.",
    "known_for": [
      "Fractal dimension filter for trading systems"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "panini": {"type":"article","people":["Radha Panini"]},
  },
} satisfies AuthorFile;
