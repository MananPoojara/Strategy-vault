import type {AuthorFile} from '../author-files';

export default {
  order: 3181,
  author: { id: "thstewart", name: "T. H. Stewart", tagline: "How Charts Can Make You Money · the Coppock System on the monthly index", books: [
    { id: "stwcp", sourceIds: [], readerPaths: ["D051331 How Charts Can Make You Money (T. H. Stewart), Ch.10 General market indicators, printed pp.103-104 (pdf pp.61-62 of the 62-page excerpt)"], title: "How Charts Can Make You Money", year: null, blurb: "T. H. Stewart, the Coppock System · monthly average of closes, 12-month change, ten-month weighted total; buy the first turn-up from below zero, sell on a downturn from above zero or 28 months after the buy; unverified: the book prints no result to compare" }] },
  identities: ["T. H. Stewart"],
  sourceReview: {
    "stwcp": {"type":"book","people":["T. H. Stewart"]},
  },
} satisfies AuthorFile;
