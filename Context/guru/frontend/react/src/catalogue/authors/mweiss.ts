import type {AuthorFile} from '../author-files';

export default {
  order: 3361,
  author: { id: "mweiss", name: "Martin D. Weiss", tagline: "Crash Profits · a weekly signal for holding an inverse index fund", books: [
    { id: "mwcp", sourceIds: ["D012708"], readerPaths: ["Trading Books 1/Martin Weiss - Crash Profits. Make Money when Stocks Sink and Soar"], title: "Crash Profits: Make Money When Stocks Sink and Soar", year: 2003, blurb: "Martin D. Weiss · Crash Profits from Reverse Index Funds: once a week, buy the Rydex Ursa fund when it is above its 20-day average and its MACD (12,26) is above its 9-day average, sell when both are below, otherwise do nothing" }] },
  identities: ["Martin D. Weiss", "Martin Weiss"],
  sourceReview: {
    "mwcp": {"type":"book","people":["Martin D. Weiss"]},
  },
} satisfies AuthorFile;
