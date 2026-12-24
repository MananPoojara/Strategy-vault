import type {AuthorFile} from '../author-files';

export default {
  order: 3394,
  author: { id: "hassett", name: "Kevin A. Hassett", tagline: "P/E against its own history, tested year by year", books: [
    { id: "hasb", sourceIds: [], title: "Bubbleology", blurb: "Hassett · hold the S&P 500 when its P/E is below the average so far, checked once a year" },
  ] },
  identities: ["Kevin Hassett", "Kevin A. Hassett"],
  profile: {
    "kind": "person",
    "mastery": ["Economics", "Valuation"],
    "summary": "Kevin A. Hassett, an economist, tests a yearly price/earnings switch against buy and hold to question valuation timing.",
    "known_for": ["Bubbleology"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hasb": {"type":"book","people":["Kevin A. Hassett"]},
  },
} satisfies AuthorFile;
