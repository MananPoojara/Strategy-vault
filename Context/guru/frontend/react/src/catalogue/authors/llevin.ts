import type {AuthorFile} from '../author-files';

export default {
  order: 3160,
  author: { id: "llevin", name: "Larry Levin", tagline: "Secrets of an Electronic Futures Trader · the Smallest Day in 8 Days on S&P futures", books: [
    { id: "lonr8", sourceIds: [], readerPaths: [], title: "Secrets of an Electronic Futures Trader and Advanced Techniques", year: 2006, blurb: "Larry Levin with Dan O'Brien · Advanced Techniques: when today's range is the smallest of the last 8 days, buy and sell the breakout of its range, the unfilled order the stop" }] },
  identities: ["Larry Levin"],
  profile: {
    "kind": "person",
    "mastery": [
      "Futures day trading"
    ],
    "summary": "Larry Levin (with Dan O'Brien) wrote Secrets of an Electronic Futures Trader and Advanced Techniques (Secrets of Traders, 2006). This profile rests on those books only.",
    "known_for": [
      "Secrets of an Electronic Futures Trader and Advanced Techniques"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "lonr8": {"type":"book","people":["Larry Levin"]},
  },
} satisfies AuthorFile;
