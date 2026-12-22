import type {AuthorFile} from '../author-files';

export default {
  order: 3366,
  author: { id: "elton", name: "Edwin Elton & Martin Gruber", tagline: "Modern Portfolio Theory and Investment Analysis · Levy's relative strength rule (top 5 percent by price over its 27-week average), run on the vault's S&P 500 basket (labelled universe)", books: [
    { id: "elgr", sourceIds: [], readerPaths: ["D044811 Modern Portfolio Theory and Investment Analysis (Elton, Gruber, Brown, Goetzmann, 6th ed.)"], title: "Modern Portfolio Theory and Investment Analysis", year: 2003, blurb: "Elton, Gruber et al. · Levy's rule: buy the top 5 percent by relative strength, sell below the 70th percentile (Jensen and Bennington: no better than the full population after costs, book-reported)" }] },
  identities: ["Edwin Elton", "Martin Gruber"],
  sourceReview: {
    "elgr": {"type":"book","people":["Edwin Elton","Martin Gruber"]},
  },
} satisfies AuthorFile;
