import type {AuthorFile} from '../author-files';

export default {
  order: 3361,
  author: { id: "barberis", name: "Barberis / Thaler", tagline: "A Survey of Behavioral Finance · the De Bondt-Thaler long-term reversal", books: [
    { id: "brbthl", sourceIds: [], readerPaths: ["D044735 Handbook of the Economics of Finance, Vol. 1B (Elsevier, 2003), ch.18"], title: "Handbook of the Economics of Finance, Vol. 1B", year: 2003, blurb: "Barberis and Thaler · every three years buy the 35 stocks that fell most over the prior three years and hold them three years; runs on the S&P 500 stock basket as a declared application" }] },
  identities: ["Nicholas Barberis", "Richard Thaler"],
  sourceReview: {
    "brbthl": {"type":"book","people":["Nicholas Barberis","Richard Thaler"]},
  },
} satisfies AuthorFile;
