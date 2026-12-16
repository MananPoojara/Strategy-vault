import type {AuthorFile} from '../author-files';

export default {
  order: 3110,
  author: { id: "fishermark", name: "Mark B. Fisher (The Logical Trader)", tagline: "The Logical Trader · the ACD opening-range method", books: [
    { id: "logtr", sourceIds: [], readerPaths: ["_Doubt/ALL OTHER STAFFs FOLDER/Aashaka Shah/Mark Fisher - The Logical Trader. Applying a Method to the Madness/The Logical Trader - Applying a Method to the Madness by Mark Fisher.pdf"], title: "The Logical Trader: Applying a Method to the Madness", year: 2002, blurb: "The ACD method: an opening range, an A point held for half the range time, the B stop, the C reversal and the D stop. Run here on SPX 1-minute bars." },
  ] },
  identities: ["Mark B. Fisher", "Mark Fisher"],
  profile: {
    "kind": "person",
    "mastery": [
      "Day trading",
      "Futures"
    ],
    "summary": "Mark B. Fisher is a futures floor trader and the author of The Logical Trader, which sets out the ACD method. This profile rests on that book only.",
    "known_for": [
      "The ACD method"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "logtr": {"type":"course_manual","people":["Mark B. Fisher"]},
  },
} satisfies AuthorFile;
