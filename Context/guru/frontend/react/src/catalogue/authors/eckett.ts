import type {AuthorFile} from '../author-files';

export default {
  order: 3125,
  author: { id: "eckett", name: "Stephen Eckett", tagline: "UK Stock Market Almanac · calendar and MACD rules for the FTSE indices, run on actual indices as a labelled adaptation", books: [
    { id: "ukalm", sourceIds: [], readerPaths: ["NEW BOOKS/Download The UK Stock Market Almanac 2016 Seasonality analysis and studies of market anomalies to give you an edge in the year ahead by Stephen Eckett.pdf"], title: "The UK Stock Market Almanac (2014 and 2016 editions)", year: 2016, blurb: "Eckett · the Six-Month Strategy (in from the end of October to the end of April) with and without the MACD(24,52,18) exit, Tuesday reverses Monday and day-of-week switching on the FTSE indices; run on actual indices as a labelled adaptation, the sector, portfolio and political strategies are not coded" }] },
  identities: ["Stephen Eckett"],
  profile: {
    "kind": "person",
    "mastery": ["Seasonality"],
    "summary": "Stephen Eckett writes the yearly UK Stock Market Almanac on seasonality and market anomalies. This profile rests on the 2014 and 2016 editions.",
    "known_for": ["The UK Stock Market Almanac"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ukalm": {"type":"book","people":["Stephen Eckett"]},
  },
} satisfies AuthorFile;
