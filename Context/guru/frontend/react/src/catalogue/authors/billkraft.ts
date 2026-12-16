import type {AuthorFile} from '../author-files';

export default {
  order: 2914,
  author: { id: "billkraft", name: "Bill Kraft", tagline: "Trade Your Way to Wealth · the QQQQ 15/30 exponential average crossover", books: [
        { id: "tywew", sourceIds: [], readerPaths: [], title: "Trade Your Way to Wealth", year: 2008, blurb: "Bill Kraft · the QQQQ 15-day / 30-day exponential average crossover (ETF chapter)" },
  ], },
  identities: ["Bill Kraft"],
  profile: {
    "kind": "person",
    "mastery": [
      "Options",
      "Exchange-traded funds"
    ],
    "summary": "Bill Kraft writes on no-risk, low-risk and measured-risk strategies for stocks, options and ETFs. This profile rests on his Trade Your Way to Wealth book only.",
    "known_for": [
      "Trade Your Way to Wealth"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tywew": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
