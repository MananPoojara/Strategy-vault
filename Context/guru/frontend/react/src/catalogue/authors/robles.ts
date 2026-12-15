import type {AuthorFile} from '../author-files';

export default {
  order: 3112,
  author: { id: "robles", name: "Cecil Robles", tagline: "The Forex Secret · the contrarian CCI trade", books: [
    { id: "frxsec", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Cecil Robles - The Forex Secret/The Forex Secret.pdf"], title: "The Forex Secret: Learn How to Combat the Ever-Shrinking Dollar", year: 2008, blurb: "Robles · the contrarian CCI trade: CCI(20) back above +100 and above its prior peak, candle stop, half at 1R, rest at 2R; run on daily currency futures" }] },
  identities: ["Cecil Robles"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trend-following futures systems"
    ],
    "summary": "Cecil Robles wrote The Forex Secret. This profile rests on that book only.",
    "known_for": [
      "The Forex Secret"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "frxsec": {"type":"book","people":["Cecil Robles"]},
  },
} satisfies AuthorFile;
