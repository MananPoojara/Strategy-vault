import type {AuthorFile} from '../author-files';

export default {
  order: 2996,
  author: { id: "ilmer", name: "Antti Ilmanen", tagline: "Expected Returns · commodity trend following against a 12-month average", books: [
    { id: "ilmer", sourceIds: ["D080923"], readerPaths: [], title: "Expected Returns (Ilmanen)", year: 2011, blurb: "Ilmanen · each month go long or short each of nine commodity futures by whether it is above or below its 12-month moving average" }] },
  identities: ["Antti Ilmanen"],
  profile: {
    "kind": "person",
    "mastery": [
      "Commodity futures",
      "Trend following"
    ],
    "summary": "Antti Ilmanen wrote Expected Returns (Wiley, 2011). This profile rests on section 14.2 of the book, which tests a 12-month moving-average rule on nine commodity futures.",
    "known_for": [
      "Expected Returns"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ilmer": {"type":"book","people":["Antti Ilmanen"]},
  },
} satisfies AuthorFile;
