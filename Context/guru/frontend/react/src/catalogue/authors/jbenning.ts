import type {AuthorFile} from '../author-files';

export default {
  order: 3127,
  author: { id: "jbenning", name: "Joseph F. Benning", tagline: "Trading Strategies for Capital Markets · the Dow / S&P 500 cointegration pair on the two-leg spread account (index adaptation)", books: [
    { id: "bnstc", sourceIds: [], readerPaths: ["VIKAS/Study Material/j/Joseph Benning - Trading Stategies for Capital Markets/Joseph Benning - Trading Stategies for Capital Markets.pdf"], title: "Trading Strategies for Capital Markets", year: 2007, blurb: "Benning · Pairs Trading ch.20: the log residual of the S&P 500 on the Dow (-4.573449 + 1.257573 ln Dow), enter at the 95th / 5th percentile, exit at the mean; the other chapters are not coded" }] },
  identities: ["Joseph F. Benning"],
  profile: {
    "kind": "person",
    "mastery": ["Pairs trading"],
    "summary": "Joseph F. Benning wrote a survey of trading strategies for capital markets. This profile rests on one book.",
    "known_for": ["Trading Strategies for Capital Markets"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bnstc": {"type":"book","people":["Joseph F. Benning"]},
  },
} satisfies AuthorFile;
