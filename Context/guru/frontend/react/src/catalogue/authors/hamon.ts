import type {AuthorFile} from '../author-files';

export default {
  order: 3111,
  author: { id: "hamon", name: "Hamon", tagline: "The Spike-35 System · high-points, low-points and the thirteen-day rule", books: [
    { id: "spk35", sourceIds: [], readerPaths: ["USB HDD 1/TradeStation Systems & Indicators/Dual Thrust System (tradefutures.com)/Side1-20.pdf"], title: "The Spike-35 System (2nd edition)", year: 1999, blurb: "Hamon · HIP/LOP change of trend, thirteen-day rule, two-close exit and four-close re-entry; run on daily futures" }] },
  identities: ["Hamon"],
  profile: {
    "kind": "person",
    "mastery": [
      "Trend-following futures systems"
    ],
    "summary": "The Spike-35 System manual (Hamon) is the only source of this profile. This profile rests on that book only.",
    "known_for": [
      "The Spike-35 System"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "spk35": {"type":"book","people":["Hamon"]},
  },
} satisfies AuthorFile;
