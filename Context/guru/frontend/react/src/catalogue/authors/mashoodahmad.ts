import type {AuthorFile} from '../author-files';

export default {
  order: 3123,
  author: { id: "mashoodahmad", name: "Mashood Ahmad & Syed Babar Ali", tagline: "Technical Analysis in the Stock Markets of Pakistan · MACD and dual moving average rules on daily bars of US stocks, ETFs and indices (labelled adaptation)", books: [
    { id: "mabta", sourceIds: [], readerPaths: ["Sources/files/dd45d41e947d1a425e8657cb16989d0f047838a689bf6af97f7b0979227e0593.pdf"], title: "Technical Analysis in the Stock Markets of Pakistan: A Case of Commercial Banks (MPRA Paper 64521)", year: 2008, blurb: "Mashood Ahmad and Syed Babar Ali · long-only MACD(12,26) with a 9-day signal cross, and the 10/50-day dual average rule; the Karachi bank results are not held, so the rules run on US daily bars as a labelled adaptation" }] },
  identities: ["Mashood Ahmad", "Syed Babar Ali"],
  profile: {
    "kind": "collection",
    "mastery": ["Technical analysis"],
    "summary": "Mashood Ahmad and Syed Babar Ali tested MACD and moving average rules on Karachi commercial bank stocks. This profile rests on one working paper.",
    "known_for": ["Technical analysis in Pakistan"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mabta": {"type":"book","people":["Mashood Ahmad","Syed Babar Ali"]},
  },
} satisfies AuthorFile;
