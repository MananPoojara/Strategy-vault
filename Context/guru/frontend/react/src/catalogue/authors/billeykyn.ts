import type {AuthorFile} from '../author-files';

export default {
  order: 3111,
  author: { id: "billeykyn", name: "Bill Eykyn", tagline: "Price Action Trading · the Oops trade · run on daily FTSE 100 and T-bond futures as a declared adaptation", books: [
    { id: "pattb", sourceIds: [], readerPaths: ["Price Action Trading Day-Trading the T-Bonds off PAT (2003)"], title: "Price Action Trading: Day-Trading the T-Bonds off PAT", year: 2003, blurb: "Bill Eykyn · the Oops trade as printed (open below yesterday's low, buy yesterday's low, long only); the book's stops and exits are chart support and resistance" }] },
  identities: ["Bill Eykyn"],
  profile: {
    "kind": "collection",
    "mastery": ["Price action day trading"],
    "summary": "Bill Eykyn wrote a price action day-trading book on the FTSE 100 and T-bonds. This profile rests on that book only.",
    "known_for": ["Price Action Trading: Day-Trading the T-Bonds off PAT"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "pattb": {"type":"book","people":["Bill Eykyn"]},
  },
} satisfies AuthorFile;
