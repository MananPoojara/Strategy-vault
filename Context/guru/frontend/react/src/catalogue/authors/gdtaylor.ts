import type {AuthorFile} from '../author-files';

export default {
  order: 3124,
  author: { id: "gdtaylor", name: "George Douglass Taylor", tagline: "The Taylor Trading Technique · the three-day swing method on daily bars of stocks, ETFs and indices (labelled adaptation)", books: [
    { id: "gdtay", sourceIds: [], readerPaths: ["VIKAS/Study Material/g/George Douglass Taylor - The Taylor Trading Technique/George Douglass Taylor - The Taylor Trading Technique.pdf"], title: "The Taylor Trading Technique", year: 1950, blurb: "Taylor · the Three Day Method: a fixed Buying Day, Selling Day, Short Sale Day rotation, buy at the previous low on the Buying Day, sell at the Selling Day high on the Short Sale Day (long side); the daily Book method is tape reading and is not coded" }] },
  identities: ["George Douglass Taylor"],
  profile: {
    "kind": "person",
    "mastery": ["Swing trading"],
    "summary": "George Douglass Taylor described a book method of trading grains and stocks in three-day swings. This profile rests on one book.",
    "known_for": ["The Taylor Trading Technique"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "gdtay": {"type":"book","people":["George Douglass Taylor"]},
  },
} satisfies AuthorFile;
