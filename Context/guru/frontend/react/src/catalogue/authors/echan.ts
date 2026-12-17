import type {AuthorFile} from '../author-files';

export default {
  order: 3161,
  author: { id: "echan", name: "Ernest P. Chan", tagline: "Machine Trading · the SPY regression-tree rule on daily returns", books: [
    { id: "chmt", sourceIds: [], readerPaths: [], title: "Machine Trading: Deploying Computer Algorithms to Conquer the Markets", year: 2017, blurb: "Ernest P. Chan · chapter on regression trees: buy SPY when the 2-day return is under 1.53% and the 1-day return under -1.39%, short when the 2-day return is 1.53% or more, hold one day" }] },
  identities: ["Ernest P. Chan"],
  profile: {
    "kind": "person",
    "mastery": [
      "Quantitative trading"
    ],
    "summary": "Ernest P. Chan wrote Machine Trading (Wiley, 2017). This profile rests on that book only.",
    "known_for": [
      "Machine Trading: Deploying Computer Algorithms to Conquer the Markets"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "chmt": {"type":"book","people":["Ernest P. Chan"]},
  },
} satisfies AuthorFile;
