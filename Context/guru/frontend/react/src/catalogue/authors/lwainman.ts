import type {AuthorFile} from '../author-files';

export default {
  order: 3172,
  author: { id: "lwainman", name: "Linda Wainman", tagline: "Keep It Simple Day Trading System One · the 20-bar average test", books: [
    { id: "ksis", sourceIds: [], readerPaths: ["Trading Strategies/Linda Wainman - Keep it Simple DayTrading Systems (One & Two)"], title: "Keep It Simple Day Trading System: System One (S&P e-mini)", year: 2005, blurb: "Wainman · enter at the close of the candle that crosses to the sloping side of the 20-bar average, 4 tick stop, 8 tick target, stop to entry after 4 ticks · run on 1-minute SPY and NIFTY 50 / NIFTYBANK futures bars as a labelled adaptation of the e-mini rule; no profit figure is printed; the other coded reading of the same pages is the withheld lwksd" }] },
  identities: ["Linda Wainman"],
  sourceReview: {
    "ksis": {"type":"book","people":["Linda Wainman"]},
  },
} satisfies AuthorFile;
