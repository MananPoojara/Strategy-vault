import type {AuthorFile} from '../author-files';

export default {
  order: 3395,
  author: { id: "winston", name: "Wayne L. Winston", tagline: "15-month moving average on the S&P 500", books: [
    { id: "winston", sourceIds: [], title: "Microsoft Excel Data Analysis and Business Modeling", blurb: "Winston · buy the S&P 500 above its average of the 15 months before, sell below it" },
  ] },
  identities: ["Wayne L. Winston"],
  profile: {
    "kind": "person",
    "mastery": ["Statistics", "Spreadsheet modelling"],
    "summary": "Wayne L. Winston teaches business modelling in Excel; one worked example tests a 15-month moving-average rule on the S&P index.",
    "known_for": ["Microsoft Excel Data Analysis and Business Modeling"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "winston": {"type":"book","people":["Wayne L. Winston"]},
  },
} satisfies AuthorFile;
