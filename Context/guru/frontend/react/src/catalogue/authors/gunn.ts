import type {AuthorFile} from '../author-files';

export default {
  order: 3101,
  author: { id: "gunn", name: "Murray Gunn", tagline: "Trading regime analysis · a closing-channel Turtle type system", books: [
    { id: "gunnreg", sourceIds: [], readerPaths: ["Prasad/ALL BOOKS/Trading Regime Analysis - The Probability of Volatility  (2009).pdf"], title: "Trading Regime Analysis: The Probability of Volatility", year: 2009, blurb: "Gunn · Turtle type system: long on the highest close of 20 periods, short on the lowest; out on the 10-period closing low (long) or high (short); run on daily index closes" }] },
  identities: ["Murray Gunn"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trading regimes",
      "Trend following"
    ],
    "summary": "Murray Gunn is the author of Trading Regime Analysis. This profile rests on that book only.",
    "known_for": [
      "Trading Regime Analysis"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "gunnreg": {"type":"book","people":["Murray Gunn"]},
  },
} satisfies AuthorFile;
