import type {AuthorFile} from '../author-files';

export default {
  order: 3392,
  author: { id: "jmerrill", name: "John F. Merrill", tagline: "Outperforming the Market · fixed model portfolios", books: [
    { id: "jfm", sourceIds: ["D056013"], readerPaths: [], title: "Outperforming the Market: Everyone's Guide to High-Profit, Low-Risk Investing", year: 1998, blurb: "Merrill · eight fixed stock, Treasury and T-bill mixes, rebalanced yearly · price only, dividends and interest excluded" }] },
  identities: ["John F. Merrill"],
  sourceReview: {
    "jfm": {"type":"book","people":["John F. Merrill"]},
  },
} satisfies AuthorFile;
