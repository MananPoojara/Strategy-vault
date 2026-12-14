import type {AuthorFile} from '../author-files';

export default {
  order: 3111,
  author: { id: "crispmts", name: "Momentum Trading System (Mts.pdf)", tagline: "Momentum Trading System · volume surge, all-time high, three-day pivots", books: [
    { id: "mtsys", sourceIds: [], readerPaths: ["Manan Pujara/Book-to-rust/Books/Mark Crisp/Mts.pdf"], title: "Momentum Trading System", year: 2002, blurb: "A momentum system for shares: a volume surge, a new all-time high, then the three-day high and low pivots to buy, add and trail the stop." },
  ] },
  identities: [],
  profile: {
    "kind": "person",
    "mastery": [
      "Momentum trading",
      "Stocks"
    ],
    "summary": "The PDF names no author; the research folder is labelled Mark Crisp. This entry rests on that one manual only.",
    "known_for": [
      "The pivot momentum system"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mtsys": {"type":"course_manual","people":[]},
  },
} satisfies AuthorFile;
