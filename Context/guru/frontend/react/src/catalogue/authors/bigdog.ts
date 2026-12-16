import type {AuthorFile} from '../author-files';

export default {
  order: 2860,
  author: { id: "bigdog", name: "Big Dog (traderassist.com)", tagline: "TradeStation code · S&P 500 versus bonds", books: [
    { id: "bigdog", sourceIds: [], readerPaths: ["USB HDD 1/TradeStation Systems & Indicators/Big Dog for TS (traderassist.com)/Open Code.rar"], title: "%Big Dog (TradeStation code)", year: null, blurb: "traderassist.com · buy the S&P 500 under its 16-day average while bonds are over their 26-day average, five ATR exit stops; long only (SPX with the T-bond)" }] },
  identities: [],
  profile: {
    "kind": "collection",
    "mastery": [
      "System design & testing",
      "Index trading"
    ],
    "summary": "The %Big Dog system is distributed as open TradeStation EasyLanguage code by traderassist.com. This profile rests on the code itself.",
    "known_for": [
      "%Big Dog (TradeStation code)"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bigdog": {"type":"code_package","people":["traderassist.com"]},
  },
} satisfies AuthorFile;
