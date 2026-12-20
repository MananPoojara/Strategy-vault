import type {AuthorFile} from '../author-files';

export default {
  order: 3352,
  author: { id: "alord", name: "J.L. Lord", tagline: "Option Greeks for Profit · the VIX FIX (VIX / its 200-day average) as a market-direction signal", books: [
    { id: "lovfx", sourceIds: [], readerPaths: ["#Process/Mastersheets/Readings/Research/VIKAS/Study Material/j/J.L.Lord - Option Greeks for Profit/J.L.Lord - Option Greeks for Profit-2006.pdf"], title: "Option Greeks for Profit", year: 2006, blurb: "Lord · VIX chapter pp.192-198: VIX FIX = VIX / its 200-day average; long the market at 1.70 or above, short at 0.80 or below, held 10 or 20 trading days (book table p.197: +5% / +7% and -5% / -9%); run on SPX and SPY with the VIX, NIFTY with India VIX as a declared adaptation" }] },
  identities: ["J.L. Lord"],
  sourceReview: {
    "lovfx": {"type":"book","people":["J.L. Lord"]},
  },
} satisfies AuthorFile;
