import type {AuthorFile} from '../author-files';

export default {
  order: 3401,
  author: { id: "girules", name: "Philip Jenks & Stephen Eckett (editors)", tagline: "The Global Investor Book of Investing Rules · bond, gold, yield-curve and credit-spread switches · MACD beyond the zero line", books: [
    { id: "girules", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Robert Z.Aliber - The Global Investor Book of Investing Rules/The Book of Investing Rules.pdf"], title: "The Global Investor Book of Investing Rules", year: 2002, blurb: "Jenks and Eckett (eds.), Prentice Hall 2002 · rules by many contributors; coded here: rules by Choudhry, Congdon, Murphy, O'Higgins and Warwick" }] },
  identities: ["Philip Jenks", "Stephen Eckett"],
  profile: {
    "kind": "collection",
    "mastery": ["Market timing"],
    "summary": "Philip Jenks and Stephen Eckett edited The Global Investor Book of Investing Rules (2002), short lists of investing rules by many contributors. This profile rests on that book only.",
    "known_for": ["The Global Investor Book of Investing Rules"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "girules": {"type":"book","people":["Philip Jenks","Stephen Eckett"]},
  },
} satisfies AuthorFile;
