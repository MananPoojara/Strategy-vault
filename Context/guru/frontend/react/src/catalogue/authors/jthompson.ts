import type {AuthorFile} from '../author-files';

export default {
  order: 3126,
  author: { id: "jthompson", name: "Jesse Thompson (ed.)", tagline: "Trend Dynamics Letter · Trading Plans 301: the Three Higher / Lower Closes mean-reversion system on daily continuous futures", books: [
    { id: "tpl301", sourceIds: [], readerPaths: ["Trend Dynamics Professional Trading Course (trenddynamics.com)/Volume 4/Trading Plans 301.pdf"], title: "Trading Plans 301: How to Develop Robust Trading Plans", year: 1999, blurb: "Trend Dynamics Letter · Three Higher / Lower Closes: after three closes in a row beyond the one before and an open further out on the fourth day, fade that open with a stop at the 10-day average range and exit at the next open (Table 10 trade counts compared); the Crabel NR4 + ORB and the dollar-stop 7/65 crossover are not coded" }] },
  identities: ["Jesse Thompson"],
  profile: {
    "kind": "collection",
    "mastery": ["Trend following"],
    "summary": "Trading Plans 301 is a volume of the Trend Dynamics course edited by Jesse Thompson. This profile rests on that one volume.",
    "known_for": ["Trading Plans 301"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tpl301": {"type":"book","people":["Jesse Thompson"]},
  },
} satisfies AuthorFile;
