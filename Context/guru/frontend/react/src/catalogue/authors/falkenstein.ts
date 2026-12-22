import type {AuthorFile} from '../author-files';

export default {
  order: 3364,
  author: { id: "falkenstein", name: "Eric Falkenstein", tagline: "Finding Alpha · beta arbitrage (long the 100 lowest-beta stocks, short the 100 highest-beta at zero net beta, rebalanced every six months), run on the vault's S&P 500 basket (labelled universe change)", books: [
    { id: "falkfa", sourceIds: [], readerPaths: ["D001266 Finding Alpha: The Search for Alpha When Risk and Return Break Down (Falkenstein, 2009)"], title: "Finding Alpha: The Search for Alpha When Risk and Return Break Down", year: 2009, blurb: "Falkenstein, 2009 · long the lowest-beta and short the highest-beta stocks sized to zero net beta, rebalanced every six months (book results April 1998 - December 2008 not reproduced)" }] },
  identities: ["Eric Falkenstein"],
  sourceReview: {
    "falkfa": {"type":"book","people":["Eric Falkenstein"]},
  },
} satisfies AuthorFile;
