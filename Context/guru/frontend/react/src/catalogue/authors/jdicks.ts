import type {AuthorFile} from '../author-files';

export default {
  order: 2440,
  author: { id: "jdicks", name: "James Dicks", tagline: "Forex Trading Secrets · EMA crosses, Bollinger double bottom and a two-bar pattern, on daily bars with labelled readings", books: [
    { id: "jdfts", sourceIds: [], readerPaths: ["Trading Knowledge I/James Dicks - Forex Trading Secrets. Trading Strategies for the Forex Market/James Dicks - Forex Trading Secrets. Trading Strategies for the Forex Market.pdf"], title: "Forex Trading Secrets: Trading Strategies for the Forex Market", year: 2009, blurb: "Dicks (McGraw-Hill 2009) · forex primer; ch.15 'My favorite ways to trade': 50 EMA + RSI/MACD, EMA 5/13 cross, gap fade, daily high-low; coded on daily bars: the 50 EMA cross with MACD, the Bollinger double bottom/top and the two-bar DBHLC/DBLHC pattern (the 5/13 cross duplicates a live card)" },
    { id: "fxmeb", sourceIds: [], readerPaths: ["James Dicks - Forex Made Easy/FOREX Made Easy.pdf"], title: "FOREX Made Easy: 6 Ways to Trade the Dollar", year: 2004, blurb: "James Dicks \u00b7 chapter 9: 10 and 25 day EMA crossover with an 89-day average as the trend filter, closed at the opposite cross" } ] },
  identities: ["James Dicks"],
  sourceReview: {
    "fxmeb": {"type":"book","people":["James Dicks"]},
    "jdfts": {"type":"book","people":["James Dicks"]},
  },
} satisfies AuthorFile;
