import type {AuthorFile} from '../author-files';

export default {
  order: 2916,
  author: { id: "bradenglett", name: "Braden Glett", tagline: "Five Minute Investing · the Reverse Scale Strategy", books: [
        { id: "fmirs", sourceIds: [], readerPaths: [], title: "Five Minute Investing", year: 2005, blurb: "Braden Glett (Investopedia University) · Chapter 7: equal-dollar purchases at every 50 percent higher decision point, sold on a retreat to the previous decision point" },
  ], },
  identities: ["Braden Glett"],
  profile: {
    "kind": "person",
    "mastery": [
      "Stock investing",
      "Position scaling"
    ],
    "summary": "Braden Glett wrote the Five Minute Investing course for Investopedia University. This profile rests on Chapter 7 only.",
    "known_for": [
      "Five Minute Investing"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "fmirs": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
