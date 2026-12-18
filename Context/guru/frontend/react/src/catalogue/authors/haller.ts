import type {AuthorFile} from '../author-files';

export default {
  order: 3178,
  author: { id: "haller", name: "Gilbert Haller", tagline: "The Haller Theory of Stock Market Trends · the strongest-stock concept: the Ultimate Weapon ranking of stocks by relative strength (a cross-sectional ranking run on the stock-basket ranking engine)", books: [
    { id: "hltm", sourceIds: [], readerPaths: ["D056840 The Haller Theory of Stock Market Trends (Haller, 1965)"], title: "The Haller Theory of Stock Market Trends", year: 1965, blurb: "Gilbert Haller, 1965 · Part II The Strongest Stock Concept, chapters 1-2 The Ultimate Weapon: the stock-ranking rule, run on the US stock basket ranking account; the rest of the book (the market-trend theory) is not coded" },
  ] },
  identities: ["Gilbert Haller"],
  sourceReview: {
    "hltm": {"type":"book","people":["Gilbert Haller"]},
  },
} satisfies AuthorFile;
