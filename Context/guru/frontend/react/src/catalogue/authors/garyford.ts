import type {AuthorFile} from '../author-files';

export default {
  order: 2912,
  author: { id: "garyford", name: "Gary Ford", tagline: "Systems Trading for Spread Betting · the channel crossover", books: [
        { id: "ssbcc", sourceIds: [], readerPaths: ["Manan Pujara/Book-to-rust/Books/Gary Ford/Gary Ford - Systems Trading for Spread Betting.pdf"], title: "Systems Trading for Spread Betting", year: 2008, blurb: "Gary Ford · the Chapter 14 channel crossover (SMA of highs / lows with an EMA exit)" },
  ], },
  identities: ["Gary Ford"],
  profile: {
    "kind": "person",
    "mastery": [
      "Systematic trading",
      "Spread betting"
    ],
    "summary": "Gary Ford writes on building and back-testing spread betting systems. This profile rests on his Systems Trading for Spread Betting book only.",
    "known_for": [
      "Systems Trading for Spread Betting"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ssbcc": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
