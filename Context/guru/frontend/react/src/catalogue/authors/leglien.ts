import type {AuthorFile} from '../author-files';

export default {
  order: 3368,
  author: { id: "leglien", name: "Karyl Leggio & Donald Lien", tagline: "Journal study · is writing covered calls on the S&P 500 worth it", books: [
    { id: "leglien", sourceIds: [], readerPaths: ["D057804 Advances in Quantitative Analysis of Finance and Accounting, New Series Vol 2 (ed. Cheng-Few Lee), ch.11"], title: "Is Covered Call Investing Wise? (Advances in Quantitative Analysis of Finance and Accounting, Vol 2, ch.11)", year: 2005, blurb: "Ch.11 study: hold the S&P 500 and sell a one-month call just in the money, Tuesday to Tuesday; runs on SPY with real option prices." },
  ] },
  identities: ["Karyl B. Leggio", "Donald Lien"],
  profile: {
    "kind": "collection",
    "mastery": ["Covered call performance measurement"],
    "summary": "Leggio and Lien wrote the covered-call chapter in this edited volume. This profile rests on that chapter only.",
    "known_for": ["Is Covered Call Investing Wise?"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "leglien": {"type":"book","people":["Karyl B. Leggio","Donald Lien"]},
  },
} satisfies AuthorFile;
