import type {AuthorFile} from '../author-files';

export default {
  order: 3120,
  author: { id: "pascalwillain", name: "Pascal Willain", tagline: "Value in Time · Effective Volume · run on daily stock, ETF and index bars as a declared adaptation", books: [
    { id: "vitwl", sourceIds: [], readerPaths: [], title: "Value in Time: Better Trading through Effective Volume", year: 2008, blurb: "Pascal Willain · chapter 5 sample strategy: buy above the nine-day average, 20 percent profit target and -10 percent stop, next-open fills; the Effective Volume, Active Boundaries and supply systems need 1-minute stock bars and are not coded" }] },
  identities: ["Pascal Willain"],
  profile: {
    "kind": "collection",
    "mastery": ["Volume analysis"],
    "summary": "Pascal Willain wrote a book on effective volume and trading performance. This profile rests on that book only.",
    "known_for": ["Effective Volume"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "vitwl": {"type":"book","people":["Pascal Willain"]},
  },
} satisfies AuthorFile;
