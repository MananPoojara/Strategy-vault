import type {AuthorFile} from '../author-files';

export default {
  order: 3126,
  author: { id: "jthompson", name: "Jesse Thompson (ed.)", tagline: "Trend Dynamics Letter · Trading Plans 301: the Three Higher / Lower Closes mean-reversion system on daily continuous futures", books: [
    { id: "tdzit", sourceIds: [], readerPaths: ["Trend Dynamics Professional Trading Course (trenddynamics.com)/Volume 5/Trading In The Zone 405.pdf"], title: "Trading in the Zone 405: Leveraging Intraday Entries into Higher Timeframes", year: 2002, blurb: "Trend Dynamics LABs 1999-2002 · the two-close reversal ORB on 10% bars (fade a gap-driven opening bar, stop at the day extreme, 1x risk target), run on SPY minutes as a labelled adaptation; the other setups are discretionary" },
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
    "tdzit": {"type":"book","people":["Jesse Thompson"]},
    "tpl301": {"type":"book","people":["Jesse Thompson"]},
  },
} satisfies AuthorFile;
