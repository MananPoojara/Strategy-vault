import type {AuthorFile} from '../author-files';

export default {
  order: 2052,
  author: { id: "ajankk", name: "Ajan K K", tagline: "Beginner's Guide To AmiBroker AFL Programming · the printed MACD and ADX back test runs here on single stocks", books: [
    { id: "ajafl", sourceIds: [], title: "Beginner's Guide To AmiBroker AFL Programming", year: null, blurb: "Ajan K K · the section 9.4 back test: MACD crosses its signal line while ADX is above 30, 6% stop, 10% target, 12-bar exit" },
  ]},
  identities: ["Ajan K K"],
  profile: {
    "kind": "person",
    "mastery": [
      "AmiBroker programming",
      "Back testing"
    ],
    "summary": "Ajan K K wrote a beginner's guide to AmiBroker AFL programming. This profile covers the worked MACD and ADX back test of section 9.4.",
    "known_for": [
      "Beginner's Guide To AmiBroker AFL Programming"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ajafl": {"type":"book","people":["Ajan K K"]},
  },
} satisfies AuthorFile;
