import type {AuthorFile} from '../author-files';

export default {
  order: 3202,
  author: { id: "tplummer", name: "Tony Plummer", tagline: "Forecasting Financial Markets · the hourly MACD system of chapter 27", books: [
    { id: "ptffm", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 1/Tony Plummer  - Forecasting Financial Markets The Psychology of Successful Investing/Tony Plummer  - Forecasting Financial Markets The Psychology of Successful Investing 5th edition.pdf"], title: "Forecasting Financial Markets: The Psychology of Successful Investing", year: null, blurb: "HELD, not testable (more than four unstated choices, no figures published) · Plummer · chapter 27, the hourly system: MACD with 13- and 34-hour averages and an 8-hour signal line, confirmed by the close crossing its 26-hour average, filtered by the 21-day average, out on the opposite MACD cross · run on the NIFTY 50 and NIFTYBANK futures and SPY as 60-minute bars, a labelled adaptation, the stop loss is not coded; the wave, cycle and golden ratio chapters are read by eye and not coded" }] },
  identities: ["Tony Plummer"],
  sourceReview: {
    "ptffm": {"type":"book","people":["Tony Plummer"]},
  },
} satisfies AuthorFile;
