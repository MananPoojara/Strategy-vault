import type {AuthorFile} from '../author-files';

export default {
  order: 3152,
  author: { id: "gwilson", name: "Glenn Wilson", tagline: "Bollinger Band Trading · bands 20/2 with RSI 14", books: [
    { id: "wilbb", sourceIds: [], readerPaths: ["Technical Analysis Collection/Bollinger Band Trading (2014)/Bollinger Band Trading_ How to - Glenn Wilson.epub"], title: "Bollinger Band Trading: How to Build a Profitable Trading System Using Bollinger Bands", year: 2014, blurb: "Glenn Wilson · chapter 9 system: buy at a lower-band touch with RSI(14) under 30, sell or go short at an upper-band touch with RSI over 70; the other chapters describe the bands without an exit" }] },
  identities: ["Glenn Wilson"],
  profile: {
    "kind": "person",
    "mastery": [
      "Bollinger Bands",
      "Technical indicators"
    ],
    "summary": "Glenn Wilson wrote Bollinger Band Trading (Zantrio, 2014). This profile rests on that book only.",
    "known_for": [
      "Bollinger Band Trading"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "wilbb": {"type":"book","people":["Glenn Wilson"]},
  },
} satisfies AuthorFile;
