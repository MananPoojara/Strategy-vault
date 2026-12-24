import type {AuthorFile} from '../author-files';

export default {
  order: 3393,
  author: { id: "gibson", name: "Roger C. Gibson", tagline: "Shen's earnings-yield spread rule", books: [
    { id: "gibs", sourceIds: ["D053956"], title: "Asset Allocation: Balancing Financial Risk", blurb: "Gibson · out of the S&P 500 when its earnings yield less the T-bill yield is in its lowest tenth (Pu Shen's rule)" },
  ] },
  identities: ["Roger C. Gibson"],
  profile: {
    "kind": "person",
    "mastery": ["Asset allocation", "Portfolio management"],
    "summary": "Roger C. Gibson writes on asset allocation; the one mechanical rule in this book is Pu Shen's earnings-yield spread timing rule, which he reports.",
    "known_for": ["Asset Allocation: Balancing Financial Risk"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "gibs": {"type":"book","people":["Roger C. Gibson"]},
  },
} satisfies AuthorFile;
