import type {AuthorFile} from '../author-files';

export default {
  order: 2902,
  author: { id: "sepiashvili", name: "David Sepiashvili", tagline: "Stocks & Commodities · the self-adjusting RSI", books: [
    { id: "sarsi", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V24/C02"], title: "The Self-Adjusting RSI (Sepiashvili, S&C V.24:2; Traders' Tips strategy)", year: 2006, blurb: "Sepiashvili · RSI with bands that adjust to its own volatility (50 ± K standard deviations): RSI crossing back over the lower band buys, under the upper band sells short, always in the market (the Traders' Tips pages print the TradeStation strategy)" }] },
  identities: ["David Sepiashvili"],
  profile: {
    "kind": "person",
    "mastery": [
      "Indicators",
      "RSI"
    ],
    "summary": "David Sepiashvili wrote 'The Self-Adjusting RSI' (Technical Analysis of Stocks & Commodities, February 2006). This profile rests on the Traders' Tips pages of that issue that print the indicator and a crossing strategy.",
    "known_for": [
      "The Self-Adjusting RSI"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "sarsi": {"type":"article","people":["David Sepiashvili"]},
  },
} satisfies AuthorFile;
