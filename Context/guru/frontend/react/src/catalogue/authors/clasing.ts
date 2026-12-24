import type {AuthorFile} from '../author-files';

export default {
  order: 2001,
  author: { id: "clasing", name: "Henry K. Clasing Jr.", tagline: "Market Barometer: trend breadth of large stocks, traded on the Dow (survivor sample, unverified)", books: [
    { id: "clmkb", sourceIds: [], title: "The Dow Jones-Irwin Guide to Put and Call Options", blurb: "Clasing · buy the Dow Industrials at the first improvement after fewer than 15% of 100 large stocks are in uptrends and more than half in downtrends; sell when uptrends drop back below 40% (pp.93-104). The six printed trades come back one for one, each late. Also two advised cycle oscillators (weekly and daily, pp.106-107): no printed result, unverified" }] },
  identities: ["Henry K. Clasing Jr.", "Henry Clasing"],
  profile: {
    "kind": "person",
    "mastery": ["Market breadth", "Market timing"],
    "summary": "Henry K. Clasing Jr. measures the share of large stocks whose 30-week average is rising or falling and times the Dow from the turn after a washed-out reading. This profile rests on the source itself.",
    "known_for": ["The Dow Jones-Irwin Guide to Put and Call Options", "Market Barometer"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "clmkb": {"type":"book","people":["Henry K. Clasing Jr."]},
  },
} satisfies AuthorFile;
