import type {AuthorFile} from '../author-files';

export default {
  order: 2919,
  author: { id: "grayvogel", name: "Wesley Gray & Jack Vogel", tagline: "Quantitative Momentum · the five-step momentum screen with the frog-in-the-pan path filter, run on the vault's S&P 500 basket (labelled universe change)", books: [
    { id: "qmgv", sourceIds: [], readerPaths: ["D012167 Quantitative Momentum: A Practitioner's Guide to Building a Momentum-Based Stock Selection System (Gray, Vogel, 2016)"], title: "Quantitative Momentum: A Practitioner's Guide to Building a Momentum-Based Stock Selection System", year: 2016, blurb: "Gray and Vogel, 2016 · top-decile 12-2 momentum, the smoothest half by the frog-in-the-pan (FIP) score, equal weight, rebalanced at the end of February, May, August and November" }] },
  identities: ["Wesley Gray", "Jack Vogel"],
  sourceReview: {
    "qmgv": {"type":"book","people":["Wesley Gray","Jack Vogel"]},
  },
} satisfies AuthorFile;
