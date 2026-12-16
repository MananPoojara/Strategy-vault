import type {AuthorFile} from '../author-files';

export default {
  order: 3104,
  author: { id: "hgrail", name: "James Windsor", tagline: "The Holy Grail Trading System · GBP/USD 8 am bracket breakout · run on daily index/ETF bars as a declared adaptation", books: [
    { id: "hgrail", sourceIds: [], readerPaths: ["Futures and Forex Collection/The Holy Grail Trading System (2013)/The Holy Grail Trading System.pdf"], title: "The Holy Grail Trading System", year: 2013, blurb: "James Windsor ('Soultrader') · a year-long GBP/USD spread-betting diary and the whole system in Appendix 1: buy/sell stops 40 pips either side of the 8 am price, stop 80, target 240, trail 60, flat at 6 pm" }] },
  identities: ["James Windsor","Soultrader"],
  profile: {
    "kind": "person",
    "mastery": ["Forex day trading"],
    "summary": "James Windsor, who trades under the name Soultrader, wrote a diary of a GBP/USD spread-betting experiment that used one bracket-breakout rule. This profile rests on that book only.",
    "known_for": ["The Holy Grail Trading System"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hgrail": {"type":"book","people":["James Windsor"]},
  },
} satisfies AuthorFile;
