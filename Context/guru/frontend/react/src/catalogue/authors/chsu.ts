import type {AuthorFile} from '../author-files';

export default {
  order: 3158,
  author: { id: "chsu", name: "Chiente Hsu", tagline: "Rule Based Investing · G10 FX momentum, three-month against one-year return", books: [
    { id: "rbifx", sourceIds: [], readerPaths: [], title: "Rule Based Investing: Designing Effective Quantitative Strategies for Foreign Exchange, Interest Rates, Emerging Markets, Equity Indices, and Volatility", year: 2014, blurb: "Chiente Hsu · chapter 2 FX momentum: each month long the currencies against the dollar whose three-month return is above their one-year return, short the others; the carry, volatility and emerging-market rules need data we do not hold" }] },
  identities: ["Chiente Hsu"],
  profile: {
    "kind": "person",
    "mastery": [
      "Quantitative investing",
      "Foreign exchange"
    ],
    "summary": "Chiente Hsu wrote Rule Based Investing (FT Press, 2014). This profile rests on that book only.",
    "known_for": [
      "Rule Based Investing"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "rbifx": {"type":"book","people":["Chiente Hsu"]},
  },
} satisfies AuthorFile;
