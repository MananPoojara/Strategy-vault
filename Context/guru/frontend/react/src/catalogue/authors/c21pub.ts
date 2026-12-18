import type {AuthorFile} from '../author-files';

export default {
  order: 3132,
  author: { id: "c21pub", name: "21st Century Education / Publishing", tagline: "E-mini course handouts · the Purple Power Fade is coded and held", books: [
    { id: "pfade", sourceIds: [], readerPaths: ["Trading Knowledge I/How Investors Can Make 500 to 1000 a Day Trading Forex & Eminis with as Litle as 5k (21stcenturyforex.com.au)/Misc Articles/Power Fade trades.pdf", "Trading Knowledge I/How Investors Can Make 500 to 1000 a Day Trading Forex & Eminis with as Litle as 5k (21stcenturyforex.com.au)/Misc Articles/Power point signals.pdf"], title: "How Investors Can Make US$500 to US$1000 a Day Trading Forex and E-minis (2009) · Power Fade handouts", year: 2009, blurb: "21st Century Education, 2009 · the course's Power Points (3.5-point reversal levels) and the Purple Power Fade (after 4 same-side Power Points, a stop order 2 ticks before the opposite one, 6-tick stop, 8-12-tick target) are coded and held (five counted choices); the book's own T1/T2 pivot signal is not defined and the other two Power Fades depend on a checklist or a moderator" }] },
  identities: ["21st Century Education", "21st Century Publishing"],
  profile: {
    "kind": "organisation",
    "mastery": ["S&P e-mini day trading courses"],
    "summary": "21st Century Education sold an e-mini seminar course (2009). The course handouts define the Power Points and the Purple Power Fade; the book itself only describes a pivot and gap signal without its parameters.",
    "known_for": ["Power Points", "Power Fade trades"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "pfade": {"type":"other","people":["21st Century Education"]},
  },
} satisfies AuthorFile;
