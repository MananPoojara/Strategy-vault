import type {AuthorFile} from '../author-files';

export default {
  order: 3367,
  author: { id: "optecp", name: "The Options Institute (ed.)", tagline: "CBOE course text · insure a small-cap index with three-month puts", books: [
    { id: "optecp", sourceIds: [], readerPaths: ["D012659 The Options Institute, Options: Essential Concepts and Trading Strategies (2nd ed, 1995)"], title: "Options: Essential Concepts and Trading Strategies", year: 1995, blurb: "Ch. 10 case study: hold the Russell 2000 and buy a three-month at-the-money put each quarter; runs on IWM with real option prices." },
  ] },
  identities: ["The Options Institute"],
  profile: {
    "kind": "collection",
    "mastery": ["Option strategies for institutions"],
    "summary": "The Options Institute, the education arm of the CBOE, edited this multi-author options course. This profile rests on that book only.",
    "known_for": ["Options: Essential Concepts and Trading Strategies"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "optecp": {"type":"book","people":["The Options Institute"]},
  },
} satisfies AuthorFile;
