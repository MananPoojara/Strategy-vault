import type {AuthorFile} from '../author-files';

export default {
  order: 1809,
  author: { id: "beykyn", name: "Bill Eykyn", tagline: "Price Action Trading · the Oops trade on the T-bond and the FTSE 100", books: [
    { id: "eykpa", sourceIds: [], readerPaths: ["VIKAS/Study Material/b/Bill Eykyn - Price Action Trading/Bill Eykyn - Price Action Trading.pdf"], title: "Price Action Trading: Day-Trading the T-Bonds off PAT", year: 2003, blurb: "Eykyn · the Oops trade: if the market opens below yesterday's low and trades back to it, buy yesterday's low, flat at the close" }] },
  identities: ["Bill Eykyn"],
  sourceReview: {
    "eykpa": {"type":"book","people":["Bill Eykyn"]},
  },
} satisfies AuthorFile;
