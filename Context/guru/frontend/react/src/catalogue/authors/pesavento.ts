import type {AuthorFile} from '../author-files';

export default {
  order: 1410,
  author: { id: "pesavento", name: "Larry Pesavento", tagline: "Fibonacci pattern trader · Gartley, AB=CD and butterfly ratio patterns, the opening price principle, astro cycles", books: [
    { id: "pesai", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Larry Pesavento - Artificial Intelligence/Artificial Intelligence by Larry Pesavento.pdf"], title: "Artificial Intelligence: New Era of Technical Analysis", year: 1995, blurb: "Pesavento, 1995 · Tomahawk neural-net diary of 21 S&P days; the printed Volatility Stop & Reverse (5-minute, 7-bar range x 2.5) is coded and held (five counted choices, the neural-net gate is not reproducible); the harmonic and Gartley material has no complete rule" },
    { id: "lppps", sourceIds: ["title-a6a6e5fbd863df33"], title: "Profitable Patterns for Stock Trading", year: 1999, blurb: "Pesavento · Gartley 222, AB=CD, butterfly; held: swing points chosen on the chart" },
    { id: "lpopp", sourceIds: ["title-0414f04cbc84d8db"], title: "The Opening Price Principle (with Peggy MacKay)", year: 2000, blurb: "Pesavento & MacKay, 2000 · the open is near the day's high or low ~70% of the time; held: used with judgement" },
    { id: "lprmc", sourceIds: ["title-bcdb3406527f189c"], title: "The Ruth Miller Method of Trading Corn", year: null, blurb: "Miller & Pesavento · Moon-Uranus aspects and Square of Nine for corn futures; needs data" },
    { id: "lpastro", sourceIds: ["title-a069962e404f8eb3"], title: "Astro Cycles: The Trader's Viewpoint", year: null, blurb: "Pesavento · planetary cycles; no trading rule" },
    { id: "tgfa", sourceIds: [], readerPaths: ["Jitin/Astrology/AstroTalk/Books/A Trader's Guide to Financial Astrology_ Forecasting Market -- Larry Pesavento & Shane Smoleny.pdf"], title: "A Trader's Guide to Financial Astrology", year: 2015, blurb: "Pesavento and Smoleny · chapter 8 New Moon window: buy 3 days before the New Moon, sell 14 days after (long only), tested on the Dow Jones 1885-2013 in the book; run on the index series we hold, a declared adaptation; the Moon dates come from the Meeus phase series and agree with the book appendix table to 3.4 minutes; also the printed calendar dates: the four bullish solar seasons (Table 10.1), the Bradley barometer and Sun/Moon buy and sell dates 2015-2024 (Appendices B and C); the cycle oscillators themselves are not coded" },
    { id: "twyopr", sourceIds: [], readerPaths: ["Trading Books 2/Larry Pesavento, Leslie Jouflas - Trade What You See How To Profit from Pattern Recognition/Larry Pesavento, Leslie Jouflas - Trade What You See How To Profit from Pattern Recognition.pdf"], title: "Trade What You See", year: 2007, blurb: "Pesavento & Jouflas, 2007 \u00b7 Opening Price Retracement (entry at the .618 or .786 retracement of the move off the open, stop beyond the day extreme, exits at a swing retracement and a Butterfly 1.27 extension) and Gartley / AB=CD completion entries (two patterns, one card; the same rule as held lppps_patterns); held: seven counted unstated choices for the opening setup and chart-chosen swing points for the patterns, three worked stock examples and no results published" },
    { id: "opprice", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Larry Pesavento - Opening Price Principle/Larry Pesavento - Opening Price Principle.pdf"], title: "The Opening Price Principle (worked rule)", year: 2000, blurb: "Pesavento & MacKay: trade the .618 retracement of the first swing away from the open, stop beyond the open, half off at one risk unit, rest at the close (worked examples only, no results table)" }] },
  identities: ["Larry Pesavento", "Leslie Jouflas", "Leslie MacKay"],
  profile: {
    "kind": "person",
    "mastery": [
      "Fibonacci ratios",
      "Pattern recognition"
    ],
    "summary": "Larry Pesavento trades Fibonacci ratio patterns (Gartley 222, AB=CD, butterfly) and wrote on the opening price and on market cycles. The patterns start from swing points chosen on the chart, so no complete mechanical rule is given. This profile rests on the books themselves.",
    "known_for": [
      "Profitable Patterns for Stock Trading",
      "Fibonacci Ratios with Pattern Recognition",
      "The Opening Price Principle"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "pesai": {"type":"book","people":["Larry Pesavento"]},
    "twyopr": {"type":"book","people":["Larry Pesavento","Leslie Jouflas"]},
    "lppps": {"type":"book","people":["Larry Pesavento"]},
    "lpopp": {"type":"book","people":["Larry Pesavento"]},
    "lprmc": {"type":"book","people":["Larry Pesavento"]},
    "lpastro": {"type":"book","people":["Larry Pesavento"]},
    "tgfa": {"type":"book","people":["Larry Pesavento","Shane Smoleny"]},
    "opprice": {"type":"book","people":["Larry Pesavento","Leslie MacKay"]},
  },
} satisfies AuthorFile;
