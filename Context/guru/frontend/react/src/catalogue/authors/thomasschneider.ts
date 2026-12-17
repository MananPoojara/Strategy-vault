import type {AuthorFile} from '../author-files';

export default {
  order: 3118,
  author: { id: "thomasschneider", name: "Thomas Kinsey Schneider", tagline: "Trading Futures: Only One Way to Win · STARS spread · run on the 5-year and 10-year T-note futures", books: [
    { id: "tfowt", sourceIds: [], readerPaths: ["Thomas Kinsey Schneider - Trading Futures/Trading Futures.pdf"], title: "Trading Futures: Only One Way to Win", year: 2004, blurb: "Thomas Kinsey Schneider · the STARS spread: 5 ZF against 3 ZN, no stop, close the spread at the win threshold and reverse; progressive capitalization and the by-eye thresholds are not coded" }] },
  identities: ["Thomas Kinsey Schneider"],
  profile: {
    "kind": "collection",
    "mastery": ["Treasury futures spreads"],
    "summary": "Thomas Kinsey Schneider wrote an e-book on trading a fixed-ratio Treasury-note futures spread. This profile rests on that book only.",
    "known_for": ["STARS spread method"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tfowt": {"type":"book","people":["Thomas Kinsey Schneider"]},
  },
} satisfies AuthorFile;
