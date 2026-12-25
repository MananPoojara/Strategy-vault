import type {AuthorFile} from '../author-files';

export default {
  order: 3397,
  author: { id: "bgraham", name: "Benjamin Graham", tagline: "The defensive investor's 50-50 formula", books: [
    { id: "bgii", sourceIds: ["D001508"], title: "The Intelligent Investor", blurb: "Graham · half stocks, half bonds, restored to halves when stocks reach 55% or 45%" },
  ] },
  identities: ["Benjamin Graham"],
  profile: {
    "kind": "person",
    "mastery": ["Value investing", "Portfolio policy"],
    "summary": "Benjamin Graham's book for the lay investor proposes one simple mechanical portfolio rule: equal parts stocks and bonds, restored when the split drifts.",
    "known_for": ["The Intelligent Investor", "Security Analysis"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bgii": {"type":"book","people":["Benjamin Graham"]},
  },
} satisfies AuthorFile;
