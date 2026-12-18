import type {AuthorFile} from '../author-files';

export default {
  order: 3136,
  author: { id: "fessenden", name: "Ralph Fessenden & John McDivitt", tagline: "Interval Trading · the commodity grid with the sell-buy is coded on the continuous contracts", books: [
    { id: "fessi", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/Ralph J.Fessenden, John D.McDivitt - The Intelligent Speculator. A Unique Approach to Trading Commodities/The Intelligent Speculator.PDF"], title: "The Intelligent Speculator: A Unique Approach to Trading Commodities", year: 1996, blurb: "Fessenden & McDivitt · Interval Trading with the sell-buy on Wheat, Crude Oil, Gold, Orange Juice and Lean Hogs continuous futures (four counted choices, unverified); the book's single-contract-month tables are not compared" },
  ] },
  identities: ["Ralph J. Fessenden", "John D. McDivitt"],
  profile: {
    "kind": "person",
    "mastery": ["commodity futures speculation", "interval trading"],
    "summary": "Authors of a 1996 method for long-only commodity speculation that buys at fixed price intervals below an upper trading level and sells each contract at the next level up, with a sell-buy technique to shorten the interval in rallies.",
    "known_for": ["Interval Trading", "the sell-buy"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "fessi": {"type":"book","people":["Ralph J. Fessenden","John D. McDivitt"]},
  },
} satisfies AuthorFile;
