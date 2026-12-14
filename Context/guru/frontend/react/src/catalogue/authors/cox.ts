import type {AuthorFile} from '../author-files';

export default {
  order: 3108,
  author: { id: "cox", name: "Jimmy S. Cox", tagline: "Nicolas Darvas Trading Secrets · the Classic Darvas box", books: [
    { id: "jcdbox", sourceIds: [], readerPaths: ["Trading Knowledge I/Jim Cox -  Nicolas Darvas Trading Secrets Home Study Course (nicolasdarvastrading.com)/Darvas-Manuscript.pdf"], title: "Nicolas Darvas Trading Secrets Home Study Course", year: 2007, blurb: "Cox · Classic Darvas box: 12-month high, three lower highs, buy the break of the box top, trailing stop at the box bottom; run on daily stock bars" }] },
  identities: ["Jimmy S. Cox"],
  profile: {
    "kind": "person",
    "mastery": [
      "Darvas box method"
    ],
    "summary": "Jimmy S. Cox wrote the Nicolas Darvas Trading Secrets course. This profile rests on that book only.",
    "known_for": [
      "Nicolas Darvas Trading Secrets Home Study Course"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "jcdbox": {"type":"book","people":["Jimmy S. Cox"]},
  },
} satisfies AuthorFile;
