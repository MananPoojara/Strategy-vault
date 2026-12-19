import type {AuthorFile} from '../author-files';

export default {
  order: 3293,
  author: { id: "briese", name: "Stephen Briese", tagline: "The Commitments of Traders Bible · the COT Index and a crossover of two averages of the large-speculator COT Index (held)", books: [
    { id: "bscot", sourceIds: [], readerPaths: ["D053738 The Commitments of Traders Bible (Briese), Ch.9 The Trading Rules pp.98-101 and Table 9.1"], title: "The Commitments of Traders Bible", year: 2008, blurb: "Briese, 2008 · buy when the fast average of the large-speculator COT Index rises through the slow one, sell on the opposite cross, always in the market, no stop; run on the S&P 500 index (SPX) with the held S&P 500 report series, each report used from its Friday release; a declared adaptation, unverified" }] },
  identities: ["Stephen Briese"],
  sourceReview: {
    "bscot": {"type":"book","people":["Stephen Briese"]},
  },
} satisfies AuthorFile;
