import type {AuthorFile} from '../author-files';

export default {
  order: 3340,
  author: { id: "lazylarry", name: "Lazy Larry", tagline: "Lazy Larry Forex \u00b7 the Awesome Oscillator and MACD(4,6,4) system", books: [
    { id: "llfx", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/Lazy Larry Forex, $27 (lazylarryforex.com)/LLarryFX.pdf"], title: "Lazy Larry Forex", year: 2011, blurb: "HELD (not testable) \u00b7 Lazy Larry \u00b7 Awesome Oscillator direction filter, MACD(4,6,4) dip below and back above zero, stop-entry beyond the signal candle, stop beyond the entry candle, 1.5:1 target; EURUSD chart examples only, no results table" }
  ] },
  identities: ["Lazy Larry"],
  sourceReview: {
    "llfx": {"type":"book","people":["Lazy Larry"]},
  },
} satisfies AuthorFile;
