import type {AuthorFile} from '../author-files';

export default {
  order: 3360,
  author: { id: "adamodaran", name: "Aswath Damodaran", tagline: "Investment Fables · the DeBondt-Thaler loser portfolio quoted in the contrarian chapter", books: [
    { id: "dbthl", sourceIds: [], readerPaths: ["D058027 Investment Fables: Tall Tales about Stocks (Damodaran, 2004)"], title: "Investment Fables: Tall Tales about Stocks", year: 2004, blurb: "Damodaran, 2004 · ch.8 the 35 stocks that fell most in the prior year, bought at each year end and followed for 60 months (DeBondt and Thaler); runs on the S&P 500 stock basket as a declared application" }] },
  identities: ["Aswath Damodaran"],
  sourceReview: {
    "dbthl": {"type":"book","people":["Aswath Damodaran"]},
  },
} satisfies AuthorFile;
