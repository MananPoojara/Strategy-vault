import type {AuthorFile} from '../author-files';

export default {
  order: 3361,
  author: { id: "mweiss", name: "Martin D. Weiss", tagline: "Crash Profits · a weekly signal for holding an inverse index fund; The Ultimate Safe Money Guide · 401(k) rotation", books: [
    { id: "mwcp", sourceIds: ["D012708"], readerPaths: ["Trading Books 1/Martin Weiss - Crash Profits. Make Money when Stocks Sink and Soar"], title: "Crash Profits: Make Money When Stocks Sink and Soar", year: 2003, blurb: "Martin D. Weiss · Crash Profits from Reverse Index Funds: once a week, buy the Rydex Ursa fund when it is above its 20-day average and its MACD (12,26) is above its 9-day average, sell when both are below, otherwise do nothing" },
    { id: "mwusmg", sourceIds: ["D044366"], readerPaths: ["Trading Knowledge I/Martin D.Weiss - The Ultimate Safe Money Guide"], title: "The Ultimate Safe Money Guide", year: 2002, blurb: "Martin D. Weiss · Approach 3, 401(k) rotation: drop funds with beta above 1.5, keep those above their 50-day average, hold the best 1-month fund while it stays number 1 or 2, sell at number 3 or a 5% loss (run on ETF stand-ins for the fund menu)" }] },
  identities: ["Martin D. Weiss", "Martin Weiss"],
  sourceReview: {
    "mwcp": {"type":"book","people":["Martin D. Weiss"]},
    "mwusmg": {"type":"book","people":["Martin D. Weiss"]},
  },
} satisfies AuthorFile;
