import type {AuthorFile} from '../author-files';

export default {
  order: 3117,
  author: { id: "shaundowney", name: "Shaun Downey", tagline: "Trading Time · Range Deviation Bands · run on daily soybean, natural gas and silver futures", books: [
    { id: "dtrdb", sourceIds: [], readerPaths: [], title: "Trading Time: New Methods in Technical Analysis", year: 2007, blurb: "Shaun Downey · Range Deviation Bands on daily charts: 3rd standard deviation band of the 25-day range around the open, close beyond it, stop and reverse; the 10-minute Bund Volatility Time Bands are not coded" }] },
  identities: ["Shaun Downey"],
  profile: {
    "kind": "collection",
    "mastery": ["Futures time and volatility bands"],
    "summary": "Shaun Downey wrote a book on time-based volatility bands for futures traders. This profile rests on that book only.",
    "known_for": ["Range Deviation Bands"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dtrdb": {"type":"book","people":["Shaun Downey"]},
  },
} satisfies AuthorFile;
