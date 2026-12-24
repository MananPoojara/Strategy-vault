import type {AuthorFile} from '../author-files';

export default {
  order: 3381,
  author: { id: "brussee", name: "Warren Brussee", tagline: "S&P 500 price/dividend formula", books: [
    { id: "brus", sourceIds: [], title: "Getting Started in Investment Analysis", blurb: "Brussee · buy the S&P 500 at a price/dividend ratio of 17.2 or below, sell all above 28" },
  ] },
  identities: ["Warren Brussee"],
  profile: {
    "kind": "person",
    "mastery": ["Valuation", "Statistics"],
    "summary": "Warren Brussee applies spreadsheet statistics to investing and gives one mechanical rule from the S&P 500 price/dividend ratio.",
    "known_for": ["Getting Started in Investment Analysis"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "brus": {"type":"book","people":["Warren Brussee"]},
  },
} satisfies AuthorFile;
