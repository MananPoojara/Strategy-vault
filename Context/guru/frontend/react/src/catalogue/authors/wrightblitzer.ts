import type {AuthorFile} from '../author-files';

export default {
  order: 3109,
  author: { id: "wrightblitzer", name: "David Wright (The Blitzer)", tagline: "The Blitzer · the day trend from the first 13-minute bar", books: [
    { id: "blitz", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/David Wright - The Blitzer Trading Method/Blitzer.pdf"], title: "The Blitzer! A Unique Day Trading Strategy", year: 2001, blurb: "A day trade on the S&P e-mini: the first 13-minute bar against the last 2 minutes of the day before sets the trend, one entry at that bar's close, a second lot a few points better, a 5-point target and a 7-point stop. Run here on the SPX 1-minute bars." },
  ] },
  identities: ["David Wright"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading",
      "Index futures"
    ],
    "summary": "David Wright self-published The Blitzer, a day-trading e-book for bond, note and index futures. This profile rests on that e-book only.",
    "known_for": [
      "The Blitzer"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "blitz": {"type":"course_manual","people":["David Wright"]},
  },
} satisfies AuthorFile;
