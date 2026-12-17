import type {AuthorFile} from '../author-files';

export default {
  order: 3121,
  author: { id: "tonyoz", name: "Tony Oz", tagline: "Stock Trading Wizard · Long and Short Swing real-time scans · run on daily stock, ETF and index bars with volume", books: [
    { id: "stwiz", sourceIds: [], readerPaths: ["Tony Oz - Stock Trading Wizard/Stock Trading Wizard by Oz Tony.pdf"], title: "Stock Trading Wizard: Advanced Short-Term Trading Strategies for Swing and Daytrading", year: 1999, blurb: "Tony Oz · the Long Swing 1 and Short Swing scans (volume pace, 5/8 net change, close in the top or bottom 10 percent of the range), the 7/8 stop and the even stop, held 2-10 days; the discretionary chart plays and Level II methods are not coded" }] },
  identities: ["Tony Oz"],
  profile: {
    "kind": "collection",
    "mastery": ["Short-term stock trading"],
    "summary": "Tony Oz wrote a book on short-term swing and day trading of stocks. This profile rests on that book only.",
    "known_for": ["Stock Trading Wizard"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "stwiz": {"type":"book","people":["Tony Oz"]},
  },
} satisfies AuthorFile;
