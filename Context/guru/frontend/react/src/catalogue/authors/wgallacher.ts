import type {AuthorFile} from '../author-files';

export default {
  order: 2430,
  author: { id: "wgallacher", name: "William Gallacher", tagline: "Winner Take All · PLODDER, the ten-day high/low stop-and-reverse system, on daily bars with two labelled readings (R4 #297) · The Options Edge, ATM straddle writing with a futures hedge, held (R4 #514)", books: [
    { id: "gwta", sourceIds: [], readerPaths: ["Trading Books/William Gallacher - Winner Take All (Revised Ed.)/William Gallacher - Winner Take All (Revised Ed.).pdf"], title: "Winner Take All (revised edition)", year: null, blurb: "Gallacher's commodity-trading book · ch.4 builds PLODDER (stop and reverse one tick beyond the previous ten days' high or low) and tests it on ten commodity futures over two and a half years in % of margin; the rest is industry commentary, fundamentals, money management and option writing" },
    { id: "opedge", sourceIds: [], readerPaths: ["Trading Books 1/William Gallacher - The Options Edge. Winning The Volatility Game With Options On Futures/William Gallacher - The Options Edge. Winning The Volatility Game With Options On Futures.pdf"], title: "The Options Edge", year: 1999, blurb: "Gallacher · Ch. 7-8 (pp.101-126): write an at-the-money straddle and defend it with the future; held (R4 #514): the book's commodity futures options are not held, the defensive-hedge liquidation and repeat leave more than four readings open, and the implied-volatility filter cannot be coded on the held chains" }] },
  identities: ["William Gallacher", "W. R. Gallacher"],
  sourceReview: {
    "gwta": {"type":"book","people":["William Gallacher"]},
    "opedge": {"type":"book","people":["William Gallacher"]},
  },
} satisfies AuthorFile;
