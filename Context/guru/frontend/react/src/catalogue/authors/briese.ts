import type {AuthorFile} from '../author-files';

export default {
  order: 3293,
  author: { id: "briese", name: "Stephen Briese", tagline: "The Commitments of Traders Bible · the COT Index and a crossover of two averages of the large-speculator COT Index (held)", books: [
    { id: "bscot", sourceIds: [], readerPaths: ["D053738 The Commitments of Traders Bible (Briese), Ch.9 The Trading Rules pp.98-101 and Table 9.1"], title: "The Commitments of Traders Bible", year: 2008, blurb: "Briese, 2008 · buy when the fast average of the large-speculator COT Index rises through the slow one, sell on the opposite cross, always in the market, no stop; HELD: the S&P 500 report series is held and the rule is coded, but the book's 137 S&P trades are not reproduced (daily and weekly averages both far off); no results published" }] },
  identities: ["Stephen Briese"],
  sourceReview: {
    "bscot": {"type":"book","people":["Stephen Briese"]},
  },
} satisfies AuthorFile;
