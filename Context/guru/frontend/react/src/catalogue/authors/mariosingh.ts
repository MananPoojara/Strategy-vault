import type {AuthorFile} from '../author-files';

export default {
  order: 3110,
  author: { id: "mariosingh", name: "Mario Singh", tagline: "17 Proven Currency Trading Strategies · Good Morning Asia · run on the yen future as a declared adaptation", books: [
    { id: "msgma", sourceIds: [], readerPaths: ["Futures and Forex Collection/17 Proven Currency Trading Strategies (2013)"], title: "17 Proven Currency Trading Strategies: How to Profit in the Forex Market", year: 2013, blurb: "Mario Singh · Strategy 17 Good Morning Asia: previous daily USD/JPY candle sets the side, next-open entry, 30-pip minimum stop, half-stop target; the other sixteen strategies are intraday or need swap, oil-chart or news-calendar data; Strategy 13: Dollar Index break leads gold, 2 ATR stop, 3 to 1 target" }] },
  identities: ["Mario Singh"],
  profile: {
    "kind": "collection",
    "mastery": ["Forex strategy books"],
    "summary": "Mario Singh wrote a forex strategy book. This profile rests on that book only.",
    "known_for": ["17 Proven Currency Trading Strategies"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "msgma": {"type":"book","people":["Mario Singh"]},
  },
} satisfies AuthorFile;
