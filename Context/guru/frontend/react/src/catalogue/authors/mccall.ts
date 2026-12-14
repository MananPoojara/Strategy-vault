import type {AuthorFile} from '../author-files';

export default {
  order: 3106,
  author: { id: "mccall", name: "Matthew McCall and Mark Whistler", tagline: "The Swing Trader's Bible · RSI crossover and 21-EMA envelope reversals", books: [
    { id: "mcsb", sourceIds: [], readerPaths: ["Jitin Own Folder/#Jitin/Reference/Documents/Understanding Financial Markets/(Wiley Trading) Matthew McCall, Mark Whistler - The Swing Traders Bible_ Strategies to Profit from Market Volatility (Wiley Trading)-Wiley (2009).pdf"], title: "The Swing Trader's Bible: Strategies to Profit from Market Volatility", year: 2008, blurb: "McCall & Whistler · RSI crossover (RSIX) and 21-EMA envelope reversals; run on daily index bars" }] },
  identities: ["Matthew McCall", "Mark Whistler"],
  profile: {
    "kind": "person",
    "mastery": [
      "Swing trading",
      "Technical analysis"
    ],
    "summary": "Matthew McCall and Mark Whistler wrote The Swing Trader's Bible. This profile rests on that book only.",
    "known_for": [
      "The Swing Trader's Bible"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mcsb": {"type":"book","people":["Matthew McCall","Mark Whistler"]},
  },
} satisfies AuthorFile;
