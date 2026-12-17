import type {AuthorFile} from '../author-files';

export default {
  order: 3114,
  author: { id: "flupperman", name: "Floyd Upperman", tagline: "Commitments of Traders · plunger patterns · run on daily bars as a declared adaptation", books: [
    { id: "uppl", sourceIds: [], readerPaths: ["Commitments of Traders Strategies for Tracking the Market and Trading Profitably (2006)"], title: "Commitments of Traders: Strategies for Tracking the Market and Trading Profitably", year: 2006, blurb: "Floyd Upperman · the plunger pattern (10-day extreme reversal day, three-day follow-through entry, close stop, 18-day two-day trailing exit); the COT-based IMPA method is proprietary and not coded" }] },
  identities: ["Floyd Upperman"],
  profile: {
    "kind": "collection",
    "mastery": ["Commitments of Traders analysis"],
    "summary": "Floyd Upperman wrote a Commitments of Traders trading book. This profile rests on that book only.",
    "known_for": ["Commitments of Traders"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "uppl": {"type":"book","people":["Floyd Upperman"]},
  },
} satisfies AuthorFile;
