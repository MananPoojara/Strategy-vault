import type {AuthorFile} from '../author-files';

export default {
  order: 2909,
  author: { id: "chenderson", name: "Callum Henderson", tagline: "Currency Strategy · a three-average currency trend hedge", books: [
    { id: "hndcs", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Callum Henderson - Currency Strategy/Currency Strategy - The practitioners guide to currency investing hedging and forecasting.pdf"], title: "Currency Strategy (Callum Henderson)", year: 2002, blurb: "Henderson · Lequeux-Acar trend hedge: fully hedged above the 32, 61 and 117-day averages, one third above two of them (run on currency futures)" }] },
  identities: ["Callum Henderson"],
  profile: {
    "kind": "person",
    "mastery": [
      "Foreign exchange",
      "Currency hedging"
    ],
    "summary": "Callum Henderson wrote Currency Strategy, a practitioner's guide to currency investing, hedging and forecasting. This profile rests on that book only.",
    "known_for": [
      "Currency Strategy"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hndcs": {"type":"book","people":["Callum Henderson"]},
  },
} satisfies AuthorFile;
