import type {AuthorFile} from '../author-files';

export default {
  order: 3177,
  author: { id: "conticommodity", name: "ContiCommodity Research", tagline: "Seasonality in Agricultural Futures Markets · the seasonal calendar", books: [
    { id: "scagf", sourceIds: [], readerPaths: ["Seasonality/Sources/files/78ed2131174e8b6082fe8b10bad087d50aa5974dda2d66a271e9bc1c167bbb28.pdf"], title: "Seasonality in Agricultural Futures Markets", year: 1983, blurb: "ContiCommodity · each outright is bought in its seasonal-low month and closed in the seasonal-high month (sold and covered in the reverse case), one contract a year; coded on twelve Norgate futures (three counted readings); the book's results are in-sample on 1971-80 and only 1978-81 overlap our data; spreads, crushes and the bull-year and bear-year variants are not coded" },
  ] },
  identities: ["ContiCommodity Research"],
  profile: {
    "kind": "organisation",
    "mastery": ["Seasonal futures calendars"],
    "summary": "ContiCommodity Research wrote one book in this catalogue. This profile rests on that book only.",
    "known_for": ["Seasonality in Agricultural Futures Markets"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "scagf": {"type":"book","people":["ContiCommodity Research"]},
  },
} satisfies AuthorFile;
