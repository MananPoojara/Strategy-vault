import type {AuthorFile} from '../author-files';

export default {
  order: 3166,
  author: { id: "henning", name: "Grant Henning", tagline: "The Value and Momentum Trader · the chapter 4 technical-momentum selection score (a cross-sectional ranking; not runnable until the stock-basket ranking engine is built)", books: [
    { id: "hnvmt", sourceIds: [], readerPaths: ["D012178 The Value and Momentum Trader: Dynamic Stock Selection Models to Beat the Market (Henning, 2009)"], title: "The Value and Momentum Trader: Dynamic Stock Selection Models to Beat the Market", year: 2009, blurb: "Grant Henning, Wiley Trading 2009 · chapter 4 technical-momentum score: price, volume, 52-week and 3-month screens, then one point each for percent lag, Inv Value, 3-month gain and Rank; the Rank is an Excel RANK across the screened universe, so the card needs the stock-basket ranking engine (not built yet)" }] },
  identities: ["Grant Henning"],
  sourceReview: {
    "hnvmt": {"type":"book","people":["Grant Henning"]},
  },
} satisfies AuthorFile;
