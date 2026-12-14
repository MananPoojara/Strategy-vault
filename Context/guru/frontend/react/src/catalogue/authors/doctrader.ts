import type {AuthorFile} from '../author-files';

export default {
  order: 2910,
  author: { id: "doctrader", name: "Doctrader", tagline: "Harmonic Stock Clock · a moving average line cross for index futures", books: [
    { id: "hcsc", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Harmonic Stock Clock (doctrader.com)/Harmonic Clock Book.pdf"], title: "Doctrader's Harmonic Stock Clock", year: 2005, blurb: "Doctrader · daily 9 / 45 / 189 signal lines, trade the green 9-day line cross with the trend filter (run on the index futures); the harmonic time-zone count and candle exits are judgement without a rule" }] },
  identities: ["Doctrader"],
  profile: {
    "kind": "collection",
    "mastery": [
      "Index futures",
      "Technical indicators"
    ],
    "summary": "Doctrader.com sold a harmonic clock method for index futures. This profile rests on that course e-book only.",
    "known_for": [
      "Harmonic Stock Clock"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hcsc": {"type":"course_manual","people":[]},
  },
} satisfies AuthorFile;
