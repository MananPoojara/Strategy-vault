import type {AuthorFile} from '../author-files';

export default {
  order: 3112,
  author: { id: "bamcdowell", name: "Bennett A. McDowell", tagline: "The ART of Trading · Pyramid Trading Point · run on daily bars as a declared adaptation", books: [
    { id: "mcart", sourceIds: [], readerPaths: ["The ART of Trading Combining the Science of Technical Analysis with the Art of Reality-Based Trading (2008)"], title: "The ART of Trading: Combining the Science of Technical Analysis with the Art of Reality-Based Trading", year: 2008, blurb: "HELD (nine unstated choices, over the four allowed) · Bennett A. McDowell · the Pyramid Trading Point: stop entry one tick beyond the apex, stop one tick beyond the base leg; the book's software selection and the other ART signals are not printed as rules" }] },
  identities: ["Bennett A. McDowell"],
  profile: {
    "kind": "collection",
    "mastery": ["Reality-based trading"],
    "summary": "Bennett A. McDowell wrote a trading-system book. This profile rests on that book only.",
    "known_for": ["The ART of Trading"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mcart": {"type":"book","people":["Bennett A. McDowell"]},
  },
} satisfies AuthorFile;
