import type {AuthorFile} from '../author-files';

export default {
  order: 2030,
  author: { id: "lbernut", name: "Laurent Bernut", tagline: "Regime definition for long/short books · breakout, turtle and moving-average regimes run here", books: [
    { id: "bsspy", sourceIds: [], title: "Algorithmic Short Selling with Python", year: 2021, blurb: "Bernut · the regime is the position: 252-day high/low breakout, turtle for dummies 50/20, SMA and EMA 50/200 (floor/ceiling regime not coded)" }] },
  identities: ["Laurent Bernut"],
  profile: {
    "kind": "person",
    "mastery": [
      "Short selling",
      "Regime detection"
    ],
    "summary": "Laurent Bernut wrote Algorithmic Short Selling with Python (Packt, 2021), on regime definition, the trading edge and long/short portfolio construction. This profile rests on the book itself.",
    "known_for": [
      "Algorithmic Short Selling with Python"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bsspy": {"type":"book","people":["Laurent Bernut"]},
  },
} satisfies AuthorFile;
