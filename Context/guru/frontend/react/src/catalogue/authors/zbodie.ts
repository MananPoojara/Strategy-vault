import type {AuthorFile} from '../author-files';

export default {
  order: 3398,
  author: { id: "zbodie", name: "Bodie, Kane and Marcus", tagline: "Essentials of Investments \u00b7 Barron's confidence index as a market timer (unverified)", books: [
    { id: "bkmei", sourceIds: ["D053741"], readerPaths: [], title: "Essentials of Investments", year: 2003, blurb: "Bodie, Kane & Marcus, 5th ed. \u00b7 ch.19: long while Barron's confidence index (top-rated over intermediate bond yields, here Moody's Aaa over Baa) is rising" },
  ] },
  identities: ["Bodie, Kane and Marcus"],
  profile: {
    "kind": "person",
    "mastery": [],
    "summary": "Authors of a university investments textbook; this entry rests on its technical analysis chapter only.",
    "known_for": ["Essentials of Investments"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bkmei": {"type":"book","people":["Bodie, Kane and Marcus"]},
  },
} satisfies AuthorFile;
