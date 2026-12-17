import type {AuthorFile} from '../author-files';

export default {
  order: 3153,
  author: { id: "jweiss", name: "M. Jerry Weiss", tagline: "Intuitive Stock Trading · three-bar breakout with a 2N stop", books: [
    { id: "jwist", sourceIds: [], readerPaths: ["Jerry Weiss - Intuitive Stock Trading - Beyhond Tehnical Analysis - Volume I"], title: "Intuitive Stock Trading: Beyond Technical Analysis, Volume I", year: 2002, blurb: "M. Jerry Weiss · Signal 2: trade the breakout of the highest high or lowest low of the last three bars as a group, protective stop at 2N (N = 15-day average true range), the opposite breakout exits and reverses" }] },
  identities: ["M. Jerry Weiss", "Jerry Weiss"],
  profile: {
    "kind": "person",
    "mastery": [
      "Stock trading",
      "Technical analysis"
    ],
    "summary": "M. Jerry Weiss wrote Intuitive Stock Trading: Beyond Technical Analysis (Lynix, 2002). This profile rests on that book only.",
    "known_for": [
      "Intuitive Stock Trading"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "jwist": {"type":"book","people":["M. Jerry Weiss"]},
  },
} satisfies AuthorFile;
