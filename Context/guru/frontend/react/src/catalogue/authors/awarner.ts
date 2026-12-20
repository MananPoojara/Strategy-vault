import type {AuthorFile} from '../author-files';

export default {
  order: 3352,
  author: { id: "awarner", name: "Adam Warner", tagline: "Options Volatility Trading · the TradingMarkets 5% VIX rule", books: [
    { id: "awovt", sourceIds: [], readerPaths: ["Options Volatility Trading (Warner, 2010) epub, research share catalogue D080911"], title: "Options Volatility Trading: Strategies for Profiting from Market Swings (Ch.15, the TradingMarkets 5% Rule)", year: 2010, blurb: "Buy the index when the VIX closes 5% or more above its 10-day SMA and hold five trading days, with the CXO thinning (no new signal within five days); four unstated details labelled; SPX and SPY with the VIX, NIFTY 50 with India VIX (labelled adaptation); printed signal count (1,246) agrees with ours (1,254) but the printed means and thinned count do not, the book's window is not printed; unverified" }] },
  identities: ["Adam Warner"],
  sourceReview: {
    "awovt": {"type":"book","people":["Adam Warner"]},
  },
} satisfies AuthorFile;
