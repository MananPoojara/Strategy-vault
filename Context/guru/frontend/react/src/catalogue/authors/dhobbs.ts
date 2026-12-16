import type {AuthorFile} from '../author-files';

export default {
  order: 3130,
  author: { id: "dhobbs", name: "Derrik S. Hobbs (Fibonacci for the Active Trader)", tagline: "Fibonacci zones · the Triple Crown pullback", books: [
    { id: "hobtc", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Derrik S.Hobbs - Fibonacci for the Active Trader/Fibonacci For The Active Trader by Derrik S. Hobbs.pdf"], title: "Fibonacci for the Active Trader", year: 2003, blurb: "Hobbs: the Triple Crown, a buy above the previous high after a pullback into the Fibonacci zone, half off at the 1.272 extension trail; the rule is coded but held (more than four counted choices); the book's four worked trades are not shown as results" }] },
  identities: ["Derrik S. Hobbs"],
  sourceReview: {
    "hobtc": {"type":"book","people":["Derrik S. Hobbs"]},
  },
} satisfies AuthorFile;
