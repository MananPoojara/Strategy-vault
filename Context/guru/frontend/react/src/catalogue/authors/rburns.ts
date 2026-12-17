import type {AuthorFile} from '../author-files';

export default {
  order: 3137,
  author: { id: "rburns", name: "Robbie Burns", tagline: "The Naked Trader \u00b7 the festive FTSE trade is coded on indices and index ETFs", books: [
    { id: "nktrd", sourceIds: [], readerPaths: ["/mnt/office-share/Jitin/#Manan/Book Record/Master Traders Collection/The Naked Trader (2014)/The Naked Trader_ How anyone ca - Robbie Burns.epub"], title: "The Naked Trader: How Anyone Can Make Money Trading Shares", year: 2014, blurb: "Burns, 2014 \u00b7 the December-to-January FTSE trade with a 10 percent stop (three counted choices) on indices and index ETFs; the rest of the book is discretionary share picking" },
  ] },
  identities: ["Robbie Burns"],
  profile: {
    "kind": "person",
    "mastery": [],
    "summary": "UK private trader and author; the book's one mechanical rule is the seasonal FTSE 100 trade he makes most years.",
    "known_for": [],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "nktrd": {"type":"book","people":["Robbie Burns"]},
  },
} satisfies AuthorFile;
