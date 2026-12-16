import type {AuthorFile} from '../author-files';

export default {
  order: 3163,
  author: { id: "rnarang", name: "Rishi K. Narang", tagline: "Inside the Black Box · Donchian's two-week closing-channel rule, quoted", books: [
    { id: "ibbb", sourceIds: [], readerPaths: [], title: "Inside the Black Box: The Simple Truth About Quantitative Trading", year: 2009, blurb: "Rishi K. Narang · quotes Richard Donchian's rule: buy above the highest close of the past two weeks, sell short below the lowest, hold in between; no figures printed" }] },
  identities: ["Rishi K. Narang"],
  profile: {
    "kind": "person",
    "mastery": [
      "Quantitative trading"
    ],
    "summary": "Rishi K. Narang wrote Inside the Black Box (Wiley, 2009). This profile rests on that book only.",
    "known_for": [
      "Inside the Black Box: The Simple Truth About Quantitative Trading"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ibbb": {"type":"book","people":["Rishi K. Narang"]},
  },
} satisfies AuthorFile;
