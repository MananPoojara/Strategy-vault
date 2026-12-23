import type {AuthorFile} from '../author-files';

export default {
  order: 3369,
  author: { id: "esinger", name: "Eric T. Singer", tagline: "Congressional Effect · the market when Congress is away or distracted", books: [
    { id: "singce", sourceIds: [], readerPaths: ["D015251 Trade the Congressional Effect, ch.10 (lame ducks, impeachments, resignations, vetoes, litigated elections)"], title: "Trade the Congressional Effect", year: 2012, blurb: "Ch.10: hold the index through the lame duck period, from election day until the new Congress convenes; runs on the DJIA and S&P 500." },
  ] },
  identities: ["Eric Singer"],
  profile: {
    "kind": "individual",
    "mastery": ["Congressional calendar effects"],
    "summary": "Eric T. Singer wrote Trade the Congressional Effect. This profile rests on its chapter 10 only.",
    "known_for": ["The Congressional Effect"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "singce": {"type":"book","people":["Eric T. Singer"]},
  },
} satisfies AuthorFile;
