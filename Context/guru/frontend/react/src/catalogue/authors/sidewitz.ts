import type {AuthorFile} from '../author-files';

export default {
  order: 3364,
  author: { id: "sidewitz", name: "R. M. Sidewitz", tagline: "S&P 500 option credit spreads · monthly put and call spreads at 94.5 and 106.5 percent of the last month-end close", books: [
    { id: "sdwcs", sourceIds: [], readerPaths: ["D054404 Sidewitz, How I Double My Money Annually in the Market"], title: "How I Double My Money Annually in the Market", year: 1998, blurb: "Sidewitz · Tying It All Together pp.57-60: each month sell the put at 94.5 percent (call at 106.5 percent) of the previous month-end close, buy the strike 10 points further out, collect at least 2 points, close if the index reaches the short strike; run on SPY options as a declared stand-in for the S&P 500 index options (SPY option data 2008-2025). The both-sides spread is not run" }] },
  identities: ["R. M. Sidewitz"],
  profile: {
    "kind": "collection",
    "mastery": ["S&P 500 index option credit spreads"],
    "summary": "R. M. Sidewitz wrote How I Double My Money Annually in the Market on selling monthly S&P 500 index option credit spreads. This profile rests on that book only.",
    "known_for": ["How I Double My Money Annually in the Market"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "sdwcs": {"type":"book","people":["R. M. Sidewitz"]},
  },
} satisfies AuthorFile;
