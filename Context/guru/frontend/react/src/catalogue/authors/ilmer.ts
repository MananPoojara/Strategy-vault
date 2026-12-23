import type {AuthorFile} from '../author-files';

export default {
  order: 2996,
  author: { id: "ilmer", name: "Antti Ilmanen", tagline: "Expected Returns · commodity trend following against a 12-month average", books: [
    { id: "ilmer", sourceIds: ["D080923"], readerPaths: [], title: "Expected Returns (Ilmanen)", year: 2011, blurb: "Ilmanen · each month long or short by the 12-month moving average, on six of the book's nine commodity futures, each market on its own; crude oil, natural gas and wheat (its best three by Sharpe: 0.54, 0.45, 0.50) are not run" }] },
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
