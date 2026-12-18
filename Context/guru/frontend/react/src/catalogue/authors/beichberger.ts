import type {AuthorFile} from '../author-files';

export default {
  order: 3166,
  author: { id: "beichberger", name: "Burkhard Eichberger", tagline: "Handbook for Developing Trading Strategies · the RSI stop-and-reverse worked example on 10- and 20-minute bars", books: [
    { id: "eichb", sourceIds: [], readerPaths: ["TradeStation/_Profsoftware.com/Walk Forward Manager for TS_2.1q2/PSS_HBStrat.pdf"], title: "Handbook for Developing Trading Strategies", year: 2006, blurb: "Burkhard Eichberger (Professional Software Solutions) · the printed TradeStation example: buy next bar when RSI(14) crosses above 30, sell short when it crosses below 70, tested on E-mini S&P 500 10- and 20-minute bars" }] },
  identities: ["Burkhard Eichberger"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trading strategy development"
    ],
    "summary": "Burkhard Eichberger wrote the Handbook for Developing Trading Strategies for Professional Software Solutions (2004-2006). This profile rests on that handbook only.",
    "known_for": [
      "Handbook for Developing Trading Strategies"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "eichb": {"type":"book","people":["Burkhard Eichberger"]},
  },
} satisfies AuthorFile;
