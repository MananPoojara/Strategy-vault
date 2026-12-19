import type {AuthorFile} from '../author-files';

export default {
  order: 3292,
  author: { id: "ftam", name: "Fred Tam", tagline: "Investing in KLSE Stocks and Futures with Japanese Candlestick Charting \u00b7 the confirmed engulfing pattern with a moving-average trend filter", books: [
    { id: "tamjc", sourceIds: [], readerPaths: ["D057170 Investing in KLSE Stocks and Futures with Japanese Candlestick Charting Techniques (Fred Tam), pdf pp.90-92, 199-200, 223"], title: "Investing in KLSE Stocks and Futures with Japanese Candlestick Charting Techniques", year: null, blurb: "Tam \u00b7 bullish / bearish engulfing confirmed by a third candle closing beyond candles 1-2, taken only with the trend of the 24-day average, stop at the extreme of candles 1-2; chart examples only, no results" }
  ] },
  identities: ["Fred Tam"],
  sourceReview: {
    "tamjc": {"type":"book","people":["Fred Tam"]},
  },
} satisfies AuthorFile;
