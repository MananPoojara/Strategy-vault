import type {AuthorFile} from '../author-files';

export default {
  order: 230,
  author: { id: 'hirsch', name: 'Yale & Jeffrey Hirsch', tagline: 'Stock Trader’s Almanac · calendar and seasonal rules', books: [
    { id: "hirsld", sourceIds: [], readerPaths: [], title: "Don't Sell Stocks on Monday", year: 1986, blurb: "Yale Hirsch · the Labor Day week rule: buy after a rising week, hold thirty days" },
    { id: "hsta25", sourceIds: [], title: "Stock Trader's Almanac 2025", year: 2025, blurb: "Hirsch · the Thanksgiving to Santa Claus rally trade" },
    { id: "hca13", sourceIds: [], title: "Commodity Trader's Almanac 2013", year: 2012, blurb: "Hirsch & Person · one card holding the thirty-seven dated seasonal trades of the month-by-month text as its rule list (p.trade picks one), each with its own printed record (euro, silver, cocoa, bonds, pound, copper, coffee, sugar and more)" },
    { id: "hcta12", sourceIds: [], title: "Commodity Trader's Almanac 2012", year: 2012, blurb: "Hirsch & Person · the January short S&P 500 trade: 2nd trading day, hold 12 days" },
    { id: "hsst", sourceIds: [], readerPaths: [], title: "Seasonal Sector Trades: 2014 Q2 Strategies", year: 2014, blurb: "Hirsch & Person · fourteen dated seasonal trades with the book's own win counts (corn, soybeans, sugar, silver, bonds, the pound and more)" },
    { id: "hcta12m", sourceIds: [], readerPaths: ["Seasonality Top Reads/13-Commodity-Trader-s-Almanac-2012/Reading.epub"], title: "Commodity Trader's Almanac 2012 · three further seasonal trade boxes", year: 2012, blurb: "Hirsch & Person · the three Almanac 2012 boxes that differ from the 2010 edition: February long crude oil (day 10, 60 days), June long sugar (day 11, 32 days), December long wheat (day 5, 20 days), on their Norgate continuous contracts" },
{ id: 'hsta', title: 'Stock Trader’s Almanac (2005, 2008, 2010)', year: 2010, blurb: 'Best Six Months (with MACD), Santa Claus rally, Super-8 days, Thanksgiving, first trading day, election-year months' }, { id: 'hcta', title: 'Commodity Trader’s Almanac 2010', year: 2010, blurb: 'Hirsch & Person, 2010 · the four S&P 500 calendar trades run on indices, ETFs and stocks (declared application); commodity seasonals need futures data' }] },
  identities: ["Jeffrey Hirsch","Yale Hirsch"],
  profile: {
    "kind": "person",
    "mastery": [
      "Seasonality",
      "Market timing",
      "Cycles"
    ],
    "summary": "Yale Hirsch created the Stock Trader's Almanac, published every year since 1968, a compilation of seasonal market tendencies laid out as a calendar. His son Jeffrey Hirsch took over as editor-in-chief in 2001. The Almanac popularised the January Barometer, Santa Claus Rally, Best Six Months and Presidential Election Cycle.",
    "known_for": [
      "Stock Trader's Almanac",
      "January Barometer",
      "Santa Claus Rally",
      "Best Six Months strategy"
    ],
    "sources": [
      "https://www.stocktradersalmanac.com/aboutus.aspx",
      "https://cmtassociation.org/presenter/yale-hirsch/",
      "https://cmtassociation.org/presenter/jeffrey-hirsch/"
    ],
    "confidence": "high"
  },
  sourceReview: {
    "hirsld": {"type":"book","people":["Yale Hirsch"]},
    "hsta25": {"type":"book","people":["Jeffrey A. Hirsch"]},
    "hca13": {"type":"book","people":["Jeffrey A. Hirsch","John L. Person"]},
    "hcta12": {"type":"book","people":["Jeffrey A. Hirsch","John L. Person"]},
    "hcta12m": {"type":"book","people":["Jeffrey A. Hirsch","John L. Person"]},
    "hsst": {"type":"book","people":["Jeffrey A. Hirsch","John L. Person"]},
    "hsta": {"type":"book","people":["Jeffrey A. Hirsch","Yale Hirsch"]},
    "hcta": {"type":"book","people":["Jeffrey A. Hirsch","John L. Person"]},
  },
} satisfies AuthorFile;
