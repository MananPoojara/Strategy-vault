import type {AuthorFile} from '../author-files';

export default {
  order: 3135,
  author: { id: "gtorr", name: "Giuseppe Torreggiani (Migliorino)", tagline: "Italian Fib30 day trading · the hops is coded and held", books: [
    { id: "mtorr", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/Guiuseppe Migliorino - Il Metodo Torreggiani (Italian)/Migliorino G. - Il Metodo Torreggiani .pdf"], title: "Il Metodo Torreggiani", year: 2003, blurb: "Migliorino · the hops (200-point rise from the open, 100-point pullback, buy stop 35-40 points above the high, 100-point stop and target, 5 minutes) on SPY minutes: seven counted choices, so coded and held with no result; the Battleplan / Pitagora cycle methods need a visually fitted cycle and are not coded" },
  ] },
  identities: ["Giuseppe Torreggiani", "Giuseppe Migliorino"],
  profile: {
    "kind": "person",
    "mastery": ["Fib30 index-future day trading", "cycle analysis"],
    "summary": "Italian trading educator (borsari.it). The book teaches moving-average and cycle timing on the Fib30 future and gives one fully numeric intraday pattern, the hops.",
    "known_for": ["the hops", "Battleplan cycles", "Pitagora"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mtorr": {"type":"other","people":["Giuseppe Migliorino"]},
  },
} satisfies AuthorFile;
