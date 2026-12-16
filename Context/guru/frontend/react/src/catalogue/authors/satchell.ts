import type {AuthorFile} from '../author-files';

export default {
  order: 2000,
  author: { id: "satchell", name: "Stephen Satchell (ed.) · Emmanuel Acar", tagline: "Portfolio construction · the currency AR(1) strategy of the hedge-fund chapter runs here", books: [
    { id: "satac", sourceIds: [], title: "Advances in Portfolio Construction and Implementation", year: 2003, blurb: "Satchell (ed.) · ch.8 Acar s.8.6: buy the currency after a monthly appreciation, sell after a depreciation (Euro FX and Yen futures stand in for the spot series)" }] },
  identities: ["Stephen Satchell", "Emmanuel Acar"],
  profile: {
    "kind": "collection",
    "mastery": [
      "Portfolio construction",
      "Currency markets"
    ],
    "summary": "Edited volume (Butterworth-Heinemann, 2003) on portfolio construction and implementation; chapter 8 by Emmanuel Acar models directional hedge funds and tests two currency forecasting rules. This profile rests on the book itself.",
    "known_for": [
      "Advances in Portfolio Construction and Implementation"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "satac": {"type":"book","people":["Stephen Satchell","Emmanuel Acar"]},
  },
} satisfies AuthorFile;
