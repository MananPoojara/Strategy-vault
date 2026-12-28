import type {AuthorFile} from '../author-files';

export default {
  order: 3396,
  author: { id: "bkm", name: "Bodie, Kane & Marcus", tagline: "Essentials of Investments · the age-based asset mix", books: [
    { id: "bkmei", sourceIds: ["D053741"], readerPaths: [], title: "Essentials of Investments", year: 2003, blurb: "Bodie, Kane & Marcus, 5th ed. · stocks, bonds and money market by age" },
  ] },
  identities: ["Zvi Bodie", "Alex Kane", "Alan J. Marcus"],
  profile: {
    "kind": "team",
    "mastery": ["Investments", "Asset allocation"],
    "summary": "Zvi Bodie, Alex Kane and Alan Marcus are finance professors who write widely used university textbooks on investments.",
    "known_for": ["Essentials of Investments", "Investments"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bkmei": {"type":"book","people":["Zvi Bodie","Alex Kane","Alan J. Marcus"]},
  },
} satisfies AuthorFile;
