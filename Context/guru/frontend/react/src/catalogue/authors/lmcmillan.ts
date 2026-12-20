import type {AuthorFile} from '../author-files';

export default {
  order: 3351,
  author: { id: "lmcmillan", name: "Lawrence G. McMillan", tagline: "McMillan on Options · late-October and late-January seasonal buy points on the S&P 500", books: [
    { id: "mcmop", sourceIds: ["D016961"], readerPaths: ["option books/McMillan_On_Options.pdf"], title: "McMillan on Options", year: 2004, blurb: "McMillan · Ch.5 seasonal buy points: long the S&P at the close of October 27 and out on November 2; long the close of the 18th trading day of January and out four or five days later" }] },
  identities: ["Lawrence G. McMillan", "Larry McMillan"],
  profile: {
    "kind": "person",
    "mastery": ["Options", "Seasonality"],
    "summary": "Lawrence G. McMillan is an options strategist and the author of McMillan on Options. This profile rests on that book only.",
    "known_for": ["McMillan on Options"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mcmop": {"type":"book","people":["Lawrence G. McMillan"]},
  },
} satisfies AuthorFile;
