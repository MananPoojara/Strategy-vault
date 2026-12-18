import type {AuthorFile} from '../author-files';

export default {
  order: 3140,
  author: { id: "dlukeman", name: "Josh Lukeman", tagline: "The Market Maker's Edge \u00b7 the previous-day-high breakout is coded on stocks", books: [
    { id: "lkmme", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/Josh Lukeman - The Market Maker's Edge/Market Maker's Edge Day Trading Tactics.pdf"], title: "The Market Maker's Edge: Day Trading Tactics from a Wall Street Insider", year: 2000, blurb: "Lukeman \u00b7 buy above the previous day's high (sell below the low) with 1/8-point, break-even and 2.5 percent half-profit steps and the 8-day trend break (four counted choices) on stocks" },
  ] },
  identities: ["Josh Lukeman"],
  profile: {
    "kind": "person",
    "mastery": [],
    "summary": "Former market maker and author of a day-trading method for stocks.",
    "known_for": [],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "lkmme": {"type":"book","people":["Josh Lukeman"]},
  },
} satisfies AuthorFile;
