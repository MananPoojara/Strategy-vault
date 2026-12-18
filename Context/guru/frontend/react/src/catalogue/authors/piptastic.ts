import type {AuthorFile} from '../author-files';

export default {
  order: 3124,
  author: { id: "piptastic", name: "Damon Elliott (Piptastic)", tagline: "FTSE day trading · pivot-line breaks with the MACD histogram", books: [
    { id: "pipt", sourceIds: [], readerPaths: ["Trading Knowledge I/Damon Elliott - FTSE Evening Trader System/FTSE Evening Trader.pdf"], title: "Piptastic!: FTSE Evening Trader", year: 2009, blurb: "Elliott: a 5-minute candle breaking a daily pivot line with a MACD(12,26,7) histogram colour change, entry on the next candle, 10 points target, 15 points stop behind the line (worked trades only, no results table)" },
    { id: "piptfs", sourceIds: [], readerPaths: ["Trading Knowledge I/Damon Elliott - FTSE Trading Strategies Exposed/FTSE Strategies Exposed v1.3.pdf"], title: "Piptastic!: Your Friendly Guide to What Works & What Doesn't", year: 2009, blurb: "Elliott: the same pivot-break and MACD histogram rule as the Evening Trader (one card, pipt_pivot_macd); the previous-day high/low breakout in the companion file is not coded" }] },
  identities: ["Damon Elliott"],
  sourceReview: {
    "pipt": {"type":"book","people":["Damon Elliott"]},
    "piptfs": {"type":"book","people":["Damon Elliott"]},
  },
} satisfies AuthorFile;
