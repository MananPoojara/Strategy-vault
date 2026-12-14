import type {AuthorFile} from '../author-files';

export default {
  order: 3102,
  author: { id: "mta", name: "Market Technicians Association", tagline: "CMT Level II · theory and analysis, trading systems chapter", books: [
    { id: "cmtl2", sourceIds: [], readerPaths: ["Prasad/ALL BOOKS/CMT 2-1.pdf"], title: "CMT Level II: Theory and Analysis", year: 2016, blurb: "MTA · Woodshedder ROC method: long while the 5-day rate of change sits below the 252-day rate of change for two days, out when it sits above for two days (run on index and ETF closes)" }] },
  identities: [],
  profile: {
    "kind": "collection",
    "mastery": [
      "Technical analysis",
      "Trading systems"
    ],
    "summary": "The Market Technicians Association publishes the CMT curriculum. This entry rests on the Level II text only.",
    "known_for": [
      "CMT curriculum"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "cmtl2": {"type":"book","people":[]},
  },
} satisfies AuthorFile;
