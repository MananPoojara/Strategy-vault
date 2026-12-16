import type {AuthorFile} from '../author-files';

export default {
  order: 3164,
  author: { id: "jschannep", name: "Jack Schannep", tagline: "Dow Theory for the 21st Century · official bull and bear markets as buy and sell signals", books: [
    { id: "schdt", sourceIds: [], readerPaths: [], title: "Dow Theory for the 21st Century: Technical Indicators for Improving Your Investment Results", year: 2008, blurb: "Jack Schannep · buy when the Dow and the S&P 500 are both 19% above their lows, sell when both are 16% below their highs; Tables 14.1 and 14.2" }] },
  identities: ["Jack Schannep"],
  profile: {
    "kind": "person",
    "mastery": [
      "Dow Theory"
    ],
    "summary": "Jack Schannep wrote Dow Theory for the 21st Century (Wiley, 2008). This profile rests on that book only.",
    "known_for": [
      "Dow Theory for the 21st Century: Technical Indicators for Improving Your Investment Results"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "schdt": {"type":"book","people":["Jack Schannep"]},
  },
} satisfies AuthorFile;
