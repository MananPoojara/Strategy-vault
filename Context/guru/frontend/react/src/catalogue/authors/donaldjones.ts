import type {AuthorFile} from '../author-files';

export default {
  order: 3301,
  author: { id: "donaldjones", name: "Donald L. Jones", tagline: "Market Profile bracket trading \u00b7 the bracket and octant day rules are coded and held (about six unstated readings)", books: [
    { id: "vbpt", sourceIds: [], readerPaths: ["D057315 Value Based Power Trading (Donald L. Jones, 1993), Ch.5 printed pp.123, 130, 139-140"], title: "Value Based Power Trading", year: 1993, blurb: "Jones, 1993 \u00b7 5-day TPO bracket: a responsive trade when price returns across the octant with the bracket middle as target; held (about six unstated readings), no results published" },
  ] },
  identities: ["Donald L. Jones"],
  profile: {
    "kind": "person",
    "mastery": [
      "Market Profile and futures trading"
    ],
    "summary": "Donald L. Jones wrote Value Based Power Trading (1993), a method of trading futures from Market Profile style TPO brackets, value areas and commercial volume. This profile rests on the book itself.",
    "known_for": [
      "Value Based Power Trading"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "vbpt": {"type":"book","people":["Donald L. Jones"]},
  },
} satisfies AuthorFile;
