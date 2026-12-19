import type {AuthorFile} from '../author-files';

export default {
  order: 3194,
  author: { id: "stein", name: "Ben Stein and Phil DeMuth", tagline: "Market valuation authors \u00b7 the year-end rule on the inflation-adjusted S&P 500 against its 15-year average is coded; the earnings, dividend and Tobin Q versions need series we do not hold", books: [
    { id: "sdytm", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/Ben Stein - Yes You Can Time the Market!/Yes You Can Time The Market.pdf"], title: "Yes, You Can Time the Market!", blurb: "Stein and DeMuth \u00b7 buy at the year end when the CPI-deflated S&P 500 is below its 15-year moving average and hold 10 years (the book tests 5 to 20); four counted choices; trades only from 1997 on our data" },
  ] },
  identities: ["Ben Stein and Phil DeMuth"],
  profile: {
    "kind": "person",
    "mastery": [
      "Market valuation"
    ],
    "summary": "Stein and DeMuth wrote Yes, You Can Time the Market!, which tests buying stocks when valuation measures such as the inflation-adjusted price, P/E and dividend yield are below their long moving averages. This profile rests on the book itself.",
    "known_for": [
      "Yes, You Can Time the Market!"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "sdytm": {"type":"book","people":["Ben Stein and Phil DeMuth"]},
  },
} satisfies AuthorFile;
