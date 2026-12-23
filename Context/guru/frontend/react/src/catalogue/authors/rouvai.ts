import type {AuthorFile} from '../author-files';

export default {
  order: 2997,
  author: { id: "rouvai", name: "Fabrice Rouah and Gregory Vainberg", tagline: "Option Pricing Models · a daily rebalanced zero-beta straddle", books: [
    { id: "rouvai", sourceIds: ["D057237"], readerPaths: [], title: "Option Pricing Models and Volatility Using Excel-VBA", year: 2007, blurb: "Rouah & Vainberg · buy the near-the-money zero-beta straddle each day and sell it the next; run on NIFTY options" }] },
  identities: ["Fabrice Douglas Rouah", "Gregory Vainberg"],
  profile: {
    "kind": "person",
    "mastery": [
      "Options",
      "Volatility"
    ],
    "summary": "Fabrice Rouah and Gregory Vainberg wrote Option Pricing Models and Volatility Using Excel-VBA (Wiley, 2007). This profile rests on chapter 13, which rebalances a zero-beta straddle daily.",
    "known_for": [
      "Option Pricing Models and Volatility Using Excel-VBA"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "rouvai": {"type":"book","people":["Fabrice Douglas Rouah","Gregory Vainberg"]},
  },
} satisfies AuthorFile;
