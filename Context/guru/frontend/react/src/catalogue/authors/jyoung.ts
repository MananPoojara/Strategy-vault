import type {AuthorFile} from '../author-files';

export default {
  order: 2908,
  author: { id: "jyoung", name: "Jimmy Young", tagline: "FXTE Trade Tactics · a daily euro system with a 60-day average", books: [
    { id: "jyfxt", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Jimmy Young - FXTE Trade Tactics Coaching Course Manual (fxte.com)/Jimmy Young - FXTE Trade Tactics Coaching.pdf"], title: "FXTE Trade Tactics Coaching Course Manual", year: 2005, blurb: "Young · daily euro stop-and-reverse: bought 100 points above the 60-day average, sold 100 points below it (run on the Euro FX futures)" }] },
  identities: ["Jimmy Young"],
  profile: {
    "kind": "person",
    "mastery": [
      "Foreign exchange",
      "Trend following"
    ],
    "summary": "Jimmy Young is the author of the FXTE Trade Tactics coaching course on currency trading. This profile rests on that course workbook only.",
    "known_for": [
      "FXTE Trade Tactics Coaching"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "jyfxt": {"type":"course_manual","people":["Jimmy Young"]},
  },
} satisfies AuthorFile;
