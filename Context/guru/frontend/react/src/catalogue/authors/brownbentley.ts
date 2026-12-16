import type {AuthorFile} from '../author-files';

export default {
  order: 3151,
  author: { id: "brownbentley", name: "David L. Brown and Kassandra Bentley", tagline: "All About Stock Market Strategies · momentum investing with a 9-bar RSI 50 line", books: [
    { id: "absms", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/David L.Brown - All About Stock Market Strategies/All About Stock Market Strategies.pdf"], title: "All About Stock Market Strategies: The Easy Way to Get Started", year: 2002, blurb: "Brown and Bentley · chapter 6 momentum investing: buy when a 9-bar Wilder RSI crosses above 50, sell when it crosses below (an adaptation of Alvim's 50 percent Stochastics rule); the other chapters describe styles and screens without a mechanical rule" }] },
  identities: ["David L. Brown", "Kassandra Bentley"],
  profile: {
    "kind": "collection",
    "mastery": [
      "Investing styles",
      "Momentum investing"
    ],
    "summary": "David L. Brown and Kassandra Bentley wrote All About Stock Market Strategies (McGraw-Hill). This profile rests on that book only.",
    "known_for": [
      "All About Stock Market Strategies"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "absms": {"type":"book","people":["David L. Brown","Kassandra Bentley"]},
  },
} satisfies AuthorFile;
