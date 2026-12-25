import type {AuthorFile} from '../author-files';

export default {
  order: 1809,
  author: { id: "beykyn", name: "Bill Eykyn", tagline: "Price Action Trading · the Oops trade on the T-bond and the FTSE 100", books: [
    { id: "eykpa", sourceIds: [], readerPaths: ["VIKAS/Study Material/b/Bill Eykyn - Price Action Trading/Bill Eykyn - Price Action Trading.pdf"], title: "Price Action Trading: Day-Trading the T-Bonds off PAT", year: 2003, blurb: "Eykyn · the Oops trade: if the market opens below yesterday's low and trades back to it, buy yesterday's low, flat at the close" },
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
    "eykpa": {"type":"book","people":["Bill Eykyn"]},
    "pattb": {"type":"book","people":["Bill Eykyn"]},
  },
} satisfies AuthorFile;
