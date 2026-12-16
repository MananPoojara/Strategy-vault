import type {AuthorFile} from '../author-files';

export default {
  order: 3162,
  author: { id: "kbutler", name: "Kevin Butler", tagline: "The Double Thrust Trading System · a pull back of 25-50% of a thrust, a reversal day, a trailing stop", books: [
    { id: "dthrust", sourceIds: [], readerPaths: ["Kevin Butler - The Double Thurst Stock Trading System (dt-stock-trading-system.com)/Double Thrust.pdf"], title: "The Double Thrust Trading System", year: null, blurb: "Kevin Butler (Logical Trades) · a thrust, a pull back of 25-50% of it on lighter volume, a reversal day on heavier volume, the next open, a stop of the 5-day average range trailed on the closes" }] },
  identities: ["Kevin Butler"],
  profile: {
    "kind": "person",
    "mastery": [
      "Stock trading systems"
    ],
    "summary": "Kevin Butler wrote The Double Thrust Trading System (Logical Trades eBook). This profile rests on that ebook only.",
    "known_for": [
      "The Double Thrust Trading System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dthrust": {"type":"book","people":["Kevin Butler"]},
  },
} satisfies AuthorFile;
