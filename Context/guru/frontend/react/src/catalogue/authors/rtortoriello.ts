import type {AuthorFile} from '../author-files';

export default {
  order: 3128,
  author: { id: "rtortoriello", name: "Richard Tortoriello", tagline: "Quantitative Strategies for Achieving Alpha · the price-momentum quintiles of ch.9 (52-week price range, 7-month relative strength) on the vault's S&P 500 basket (labelled universe change); the fundamental factors need Compustat data we do not hold", books: [
    { id: "tortor", sourceIds: [], readerPaths: [], title: "Quantitative Strategies for Achieving Alpha", year: 2009, blurb: "Tortoriello, 2009 · Compustat quintile backtests 1987-2006: top quintile by 52-week price range or 7-month rate of change, bought each December, equal weight, held 12 months; fundamental, RSI and multi-factor blocks are not coded" }] },
  identities: ["Richard Tortoriello"],
  sourceReview: {
    "tortor": {"type":"book","people":["Richard Tortoriello"]},
  },
} satisfies AuthorFile;
