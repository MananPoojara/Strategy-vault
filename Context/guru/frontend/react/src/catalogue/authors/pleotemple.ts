import type {AuthorFile} from '../author-files';

export default {
  order: 3157,
  author: { id: "pleotemple", name: "Paul Leo and Peter Temple", tagline: "The Ultimate Technical Trading Software · Copsey's moving-average crossover", books: [
    { id: "utts", sourceIds: [], readerPaths: [], title: "The Ultimate Technical Trading Software: In Search of the Holy Grail", year: 2003, blurb: "Paul Leo and Peter Temple · appendix 1: Ian Copsey's 10/16 moving-average crossover with a 25-bar trailing stop on USD/JPY" }] },
  identities: ["Paul Leo", "Peter Temple"],
  profile: {
    "kind": "person",
    "mastery": [
      "Forex trading",
      "Technical analysis"
    ],
    "summary": "Paul Leo and Peter Temple wrote The Ultimate Technical Trading Software (Wiley Asia, 2003). This profile rests on that book only.",
    "known_for": [
      "The Ultimate Technical Trading Software: In Search of the Holy Grail"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "utts": {"type":"book","people":["Paul Leo","Peter Temple"]},
  },
} satisfies AuthorFile;
