import type {AuthorFile} from '../author-files';

export default {
  order: 3205,
  author: { id: "ckirkpatrick", name: "Charles D. Kirkpatrick II", tagline: "Time the Markets · the dual filtered moving-average crossover on the S&P 500", books: [
    { id: "ckttm", sourceIds: [], readerPaths: ["Kripal Sir/KRIPAL OLD Hard Disk/Telegram Books/4_2930460481029792.epub"], title: "Time the Markets: Using Technical Analysis to Interpret Economic Data", year: 2012, blurb: "Kirkpatrick · chapter 9 and Table 9.2, chapter 4, Appendix C: two filtered moving-average crossover systems on monthly S&P 500 closes, buy when the close crosses above 1.02 x its 7-month average, sell short when the 8-month average crosses below 0.98 x the 18-month average, signals at the month end and fills at the next open, protective stops 6% long and 23% short and ATR trailing stops; run on SPY and the cash indices from the first real open as a declared application (the economic-indicator systems need series not held)" }] },
  identities: ["Charles D. Kirkpatrick II"],
  sourceReview: {
    "ckttm": {"type":"book","people":["Charles D. Kirkpatrick II"]},
  },
} satisfies AuthorFile;
