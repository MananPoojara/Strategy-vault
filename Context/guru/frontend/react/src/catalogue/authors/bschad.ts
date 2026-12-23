import type {AuthorFile} from '../author-files';

export default {
  order: 3368,
  author: { id: "bschad", name: "Brian Schad", tagline: "The 3 Dimensional Trading Breakthrough \u00b7 volatility expansion breakouts with the 10-week trend", books: [
    { id: "bschad", sourceIds: [], readerPaths: [], title: "The 3 Dimensional Trading Breakthrough", year: 1999, blurb: "Brian Schad \u00b7 futures breakouts taken only with the 10-week average, after a %R pullback." },
  ], },
  identities: ["Brian Schad"],
  profile: {
    "kind": "person",
    "mastery": ["Futures trading", "Breakouts"],
    "summary": "Brian Schad wrote on futures trading with options used as insurance. This profile rests on this one book only.",
    "known_for": ["The 3 Dimensional Trading Breakthrough"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bschad": {"type":"book","people":["Brian Schad"]},
  },
} satisfies AuthorFile;
