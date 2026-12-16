import type {AuthorFile} from '../author-files';

export default {
  order: 3110,
  author: { id: "crane", name: "John Crane", tagline: "Unlocking Wealth · reaction swings and the TR-1 reversal", books: [
    { id: "jcrtr", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/John Crane - Unlocking Weatlh. Secret to Market Timing/Unlocking Wealth  Secret to Market Timing.pdf"], title: "Unlocking Wealth: Secret to Market Timing", year: 2007, blurb: "Crane · TR-1 trend reversal: closing pivots, 60 percent retracement window, Signal bar break and a stop ladder; run on daily futures" }] },
  identities: ["John Crane"],
  profile: {
    "kind": "person",
    "mastery": [
      "Swing-based market timing"
    ],
    "summary": "John Crane wrote Unlocking Wealth. This profile rests on that book only.",
    "known_for": [
      "Unlocking Wealth: Secret to Market Timing"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "jcrtr": {"type":"book","people":["John Crane"]},
  },
} satisfies AuthorFile;
