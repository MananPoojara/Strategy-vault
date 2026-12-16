import type {AuthorFile} from '../author-files';

export default {
  order: 3159,
  author: { id: "anduril", name: "Anduril Analytics", tagline: "Forex calendar trading patterns · August USD/JPY and December Monday GBP/USD", books: [
    { id: "fxcal", sourceIds: [], readerPaths: [], title: "Opportunities in Forex Calendar Trading Patterns", year: 2006, blurb: "Anduril Analytics · special research report: sell USD/JPY from the start to the end of August, buy GBP/USD on Mondays in December, with the printed pip results" }] },
  identities: ["Anduril Analytics"],
  profile: {
    "kind": "organisation",
    "mastery": [
      "Forex seasonality",
      "Calendar patterns"
    ],
    "summary": "Anduril Analytics published the special research report Opportunities in Forex Calendar Trading Patterns (2006). This profile rests on that report only.",
    "known_for": [
      "Opportunities in Forex Calendar Trading Patterns"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "fxcal": {"type":"other","people":["Anduril Analytics"]},
  },
} satisfies AuthorFile;
