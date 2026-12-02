import type {AuthorFile} from '../author-files';

export default {
  order: 2890,
  author: { id: "adamwhite", name: "Adam White", tagline: "Stocks & Commodities · the derivative moving average", books: [
    { id: "dmatai", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V15/C02/TRADERS.pdf"], title: "The derivative moving average (White, S&C June 1996; Traders' Tips V.15:2 code)", year: 1996, blurb: "White · buy when the 28-day average turns up from its 4-day low, sell when the Trend Analysis Index (the 5-day range of the average, in % of the close) falls under 0.4; long only (the Traders' Tips page prints the TradeStation code)" }] },
  identities: ["Adam White"],
  profile: {
    "kind": "person",
    "mastery": [
      "Moving averages",
      "System design & testing"
    ],
    "summary": "Adam White wrote 'The derivative moving average' (Technical Analysis of Stocks & Commodities, June 1996), which reads the turn of a moving average and a trend analysis index. This profile rests on the Traders' Tips page (V15:2) that prints the system's code.",
    "known_for": [
      "The derivative moving average"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dmatai": {"type":"article","people":["Adam White"]},
  },
} satisfies AuthorFile;
