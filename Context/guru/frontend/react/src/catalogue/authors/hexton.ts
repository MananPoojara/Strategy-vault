import type {AuthorFile} from '../author-files';

export default {
  order: 2913,
  author: { id: "hexton", name: "Richard Hexton", tagline: "Technical Analysis in the Options Market · three moving averages with a signal delay", books: [
        { id: "hxidx", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Richard Hexton - Technical Analysis in the Options Market/Technical Analysis in the Options Market.PDF"], title: "Technical Analysis in the Options Market", year: 1994, blurb: "Richard Hexton · the three moving averages with a two-day signal delay (INDEXIA II Plus chapter)" },
  ], },
  identities: ["Richard Hexton"],
  profile: {
    "kind": "person",
    "mastery": [
      "Technical analysis",
      "Options"
    ],
    "summary": "Richard Hexton writes on technical analysis and traded options on the FTSE 100. This profile rests on his Technical Analysis in the Options Market book only.",
    "known_for": [
      "Technical Analysis in the Options Market"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hxidx": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
