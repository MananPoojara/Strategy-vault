import type {AuthorFile} from '../author-files';

export default {
  order: 3168,
  author: { id: "vidyamurthy", name: "Ganapathy Vidyamurthy", tagline: "Pairs Trading · quantitative methods and analysis", books: [
    { id: "vidpt", sourceIds: [], readerPaths: [], title: "Pairs Trading: Quantitative Methods and Analysis", year: 2004, blurb: "Vidyamurthy · chapters 5-8: long A and short B when the cointegration spread is Delta below its regression mean, unwound at Delta above it, Delta = 0.75 sigma for white noise · run on the vault's declared same-sector stock pairs on the SPY calendar (the pairs are the vault's choice, not the book's)" }] },
  identities: ["Ganapathy Vidyamurthy"],
  sourceReview: {
    "vidpt": {"type":"book","people":["Ganapathy Vidyamurthy"]},
  },
} satisfies AuthorFile;
