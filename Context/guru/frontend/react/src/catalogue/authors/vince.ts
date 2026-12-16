import type {AuthorFile} from '../author-files';

export default {
  order: 1999,
  author: { id: "vince", name: "Ralph Vince", tagline: "Money management and optimal f · the one system the book prints, a 20-day channel breakout, runs here", books: [
    { id: "vmmm", sourceIds: [], title: "The Mathematics of Money Management: Risk Analysis Techniques for Traders", year: 1992, blurb: "Vince · ch.1 example system: 20-day channel breakout, stop entries, always in the market (the options half of the example is not coded)" }] },
  identities: ["Ralph Vince"],
  profile: {
    "kind": "person",
    "mastery": [
      "Money management",
      "Position sizing"
    ],
    "summary": "Ralph Vince is the author of Portfolio Management Formulas (1990) and The Mathematics of Money Management (1992), on optimal f and fixed-fractional sizing. This profile rests on the book itself.",
    "known_for": [
      "The Mathematics of Money Management",
      "Optimal f"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "vmmm": {"type":"book","people":["Ralph Vince"]},
  },
} satisfies AuthorFile;
