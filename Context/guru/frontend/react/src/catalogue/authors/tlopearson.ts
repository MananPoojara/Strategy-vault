import type {AuthorFile} from '../author-files';

export default {
  order: 3155,
  author: { id: "tlopearson", name: "Teresa Lo and Victoria Pearson", tagline: "trendVUE Technical Trader's Handbook · the Holy Grail retracement setup", books: [
    { id: "tvhg", sourceIds: [], readerPaths: ["TeresaLo - Trendvue Technical Traders Handbook/handbook_final.doc"], title: "trendVUE Technical Trader's Handbook", year: 2001, blurb: "Teresa Lo and Victoria Pearson · the Holy Grail: ADX(14) above 30 and rising, a pullback to the 20 EMA, a buy stop above the previous bar's high, stop at the pullback low, target the swing high" }] },
  identities: ["Teresa Lo", "Victoria Pearson"],
  profile: {
    "kind": "person",
    "mastery": [
      "Retracement trading",
      "Technical analysis"
    ],
    "summary": "Teresa Lo and Victoria Pearson wrote the trendVUE Technical Trader's Handbook (2001). This profile rests on that book only.",
    "known_for": [
      "trendVUE Technical Trader's Handbook"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tvhg": {"type":"book","people":["Teresa Lo","Victoria Pearson"]},
  },
} satisfies AuthorFile;
