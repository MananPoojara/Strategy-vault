import type {AuthorFile} from '../author-files';

export default {
  order: 3206,
  author: { id: "ebean", name: "Earik Bean", tagline: "Trading with Wave59 · the Balanced Centerline Indicator system", books: [
    { id: "w59tw", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Wave59 - Earik Beann - Trading with Wave59 (wave59.com)/Trading with Wave59.pdf"], title: "Trading with Wave59: Technicals", year: null, blurb: "Bean · Bonus Chapter, printed pp.117-119: BCI = square root of (high x low); the open above the prior day's BCI sells and below buys at the market, no stops, always in the market · run on the daily S&P 500, T-bond and soybean futures; the printed profits are not reproduced (about half), the chart-pattern and indicator chapters (exhaustion bars, momentum, action zones) are software tools shown on examples and not coded" }] },
  identities: ["Earik Bean"],
  sourceReview: {
    "w59tw": {"type":"book","people":["Earik Bean"]},
  },
} satisfies AuthorFile;
