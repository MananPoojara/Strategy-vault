import type {AuthorFile} from '../author-files';

export default {
  order: 3141,
  author: { id: "brooksr", name: "Al Brooks (Trading Price Action Trading Ranges)", tagline: "Price action \u00b7 the first gap bar after 20 gap bars is coded and held", books: [
    { id: "brgap", sourceIds: [], readerPaths: ["/mnt/office-share/Manan Pujara/Objective rule based biblography/Al Brooks/Trading Price Action Trading Ranges - verified full edition.pdf"], title: "Trading Price Action Trading Ranges: Technical Analysis of Price Charts Bar by Bar for the Serious Trader", year: 2012, blurb: "Brooks \u00b7 the first moving-average gap bar after twenty gap bars (buy stop one tick over the signal bar, stop one tick under it, target the trend extreme); five counted choices, so held; the rest of the book is discretionary price reading" },
  ] },
  identities: ["Al Brooks"],
  profile: {
    "kind": "person",
    "mastery": [],
    "summary": "Price-action trader and author.",
    "known_for": [],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "brgap": {"type":"book","people":["Al Brooks"]},
  },
} satisfies AuthorFile;
