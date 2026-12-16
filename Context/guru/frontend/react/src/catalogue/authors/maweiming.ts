import type {AuthorFile} from '../author-files';

export default {
  order: 3150,
  author: { id: "maweiming", name: "James Ma Weiming", tagline: "Mastering Python for Finance · daily z-score mean reversion", books: [
    { id: "mpfin", sourceIds: [], readerPaths: ["Jitin Own Folder/#Jitin/Reference/Documents/Programming/Python/James Ma Weiming - Mastering Python for Finance (Packt 2019).pdf"], title: "Mastering Python for Finance, 2nd edition", year: 2019, blurb: "James Ma Weiming · the event-driven backtest chapter's MeanRevertingStrategy: z-score of the latest daily return over 20 closes, buy below -1.5, sell above +1.5, next-open fills; the EUR/USD tick traders in the same book run on forex ticks the vault does not hold" }] },
  identities: ["James Ma Weiming"],
  profile: {
    "kind": "author",
    "mastery": [
      "Python for finance",
      "Algorithmic trading platforms"
    ],
    "summary": "James Ma Weiming wrote Mastering Python for Finance (Packt). This profile rests on that book only.",
    "known_for": [
      "Mastering Python for Finance"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mpfin": {"type":"book","people":["James Ma Weiming"]},
  },
} satisfies AuthorFile;
