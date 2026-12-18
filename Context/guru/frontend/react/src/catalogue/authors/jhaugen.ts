import type {AuthorFile} from '../author-files';

export default {
  order: 3138,
  author: { id: "jhaugen", name: "Robert Haugen and Josef Lakonishok", tagline: "The Incredible January Effect \u00b7 the Clark-Ziemba January spread is coded on SPY and IWM", books: [
    { id: "hljei", sourceIds: [], readerPaths: ["/mnt/office-share/Jitin/#Manan/Seasonality/Sources/files/198ce8937cf39d0044abe1c1d977f71b0419dbb0ff03a43bd53d1c1226417c86.pdf"], title: "The Incredible January Effect: The Stock Market's Unsolved Mystery", year: 1988, blurb: "Haugen & Lakonishok, 1988 \u00b7 the January small-cap spread of Clark and Ziemba (long small caps, short the S&P 500, 15 December to 15 January; two counted choices) on SPY with IWM as the small-cap leg" },
  ] },
  identities: ["Robert Haugen and Josef Lakonishok"],
  profile: {
    "kind": "person",
    "mastery": [],
    "summary": "Finance professors who documented the January effect in small-cap stocks.",
    "known_for": [],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "hljei": {"type":"book","people":["Robert Haugen and Josef Lakonishok"]},
  },
} satisfies AuthorFile;
