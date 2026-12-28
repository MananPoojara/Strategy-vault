import type {AuthorFile} from '../author-files';

export default {
  order: 3395,
  author: { id: "ddavis", name: "Dick Davis", tagline: "The Dick Davis Dividend · model portfolios and market sayings", books: [
    { id: "ddiv", sourceIds: ["D057475"], readerPaths: [], title: "The Dick Davis Dividend", year: 2008, blurb: "Davis, 2008 · printed fund mixes restored yearly, and holding the S&P 500 while its earnings are 10-25 % lower" },
  ] },
  identities: ["Dick Davis"],
  profile: {
    "kind": "person",
    "mastery": ["Passive investing", "Market commentary"],
    "summary": "Dick Davis, founder of the Dick Davis Digest, collects model portfolios and market observations from forty years of financial writing.",
    "known_for": ["The Dick Davis Dividend"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ddiv": {"type":"book","people":["Dick Davis"]},
  },
} satisfies AuthorFile;
