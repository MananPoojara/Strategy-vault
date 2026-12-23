import type {AuthorFile} from '../author-files';

export default {
  order: 2010,
  author: { id: "jbmarwood", name: "JB Marwood", tagline: "Private trader and author · nine of the twenty chapter-6 systems run here as single-stock rules", books: [
    { id: "htbws", sourceIds: [], title: "How to Beat Wall Street", year: 2013, blurb: "Marwood · weekly 10/18 MA cross, four weeks up, trading the noise (long and long/short), 55/20 Donchian (plain and with EMA filter), 80/95 TEMA, daily RSI 70/30, weekly gap" },
    { id: "qvi", sourceIds: [], readerPaths: [], title: "Quantitative Value Investing: 10 Rules For Buying Stocks & Shares", year: 2016, blurb: "Marwood \u00b7 pp.98-99: the simple test of buying a new 20-day high and closing the trade on a new 20-day low; the value model itself needs fundamentals we do not hold" },
    { id: "jmtwc", sourceIds: [], readerPaths: [], title: "Trading with Candlesticks", year: 2016, blurb: "Marwood · 27 variants (26 patterns, one tested both ways), each entered at the close and held 10 days (the book ranks the Inverted Hammer first)" }] },
  identities: ["JB Marwood", "Joe Marwood"],
  profile: {
    "kind": "person",
    "mastery": [
      "Systematic stock trading",
      "Technical analysis"
    ],
    "summary": "JB (Joe) Marwood writes on trading and runs jbmarwood.com. How to Beat Wall Street (2013, updated 2015) covers fundamentals, risk, news and technical analysis and tests twenty AmiBroker systems on S&P 500 stocks. This profile rests on the book itself.",
    "known_for": [
      "How to Beat Wall Street"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "htbws": {"type":"book","people":["JB Marwood"]},
    "qvi": {"type":"book","people":["JB Marwood"]},
    "jmtwc": {"type":"book","people":["JB Marwood"]},
  },
} satisfies AuthorFile;
