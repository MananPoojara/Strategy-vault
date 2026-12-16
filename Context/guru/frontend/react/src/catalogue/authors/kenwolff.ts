import type {AuthorFile} from '../author-files';

export default {
  order: 3119,
  author: { id: "kenwolff", name: "Ken Wolff", tagline: "Trading on Momentum · momentum investing in the QQQ · run on daily stock, ETF and index bars as a declared adaptation", books: [
    { id: "trmom", sourceIds: [], readerPaths: ["Ken Wolff - Trading on Momentum/Trading on Momentum.PDF"], title: "Trading on Momentum: Advanced Techniques for High-Percentage Day Trading", year: 2002, blurb: "Ken Wolff with Chris Schumacher and Jeff Tappan · chapter 14 yellow-alert rule: buy the strong close after a two-day pullback in a climbing market, exit on two yellow alerts in a row; the news and Level 2 day-trading patterns are discretionary and not coded" }] },
  identities: ["Ken Wolff"],
  profile: {
    "kind": "collection",
    "mastery": ["Momentum day trading"],
    "summary": "Ken Wolff wrote a book on momentum day trading of Nasdaq stocks. This profile rests on that book only.",
    "known_for": ["Trading on Momentum"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "trmom": {"type":"book","people":["Ken Wolff"]},
  },
} satisfies AuthorFile;
