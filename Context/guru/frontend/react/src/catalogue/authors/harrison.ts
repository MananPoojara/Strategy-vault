import type {AuthorFile} from '../author-files';

export default {
  order: 3176,
  author: { id: "harrison", name: "G. R. Harrison", tagline: "Market Balance Points · the balance-number day-trading rule", books: [
    { id: "mbpb", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/G.R.Harrison - Trading the Market Ballance Points/Harrison - Market Ballance Points.pdf"], title: "Trading the Market Balance Points: The M.B.P. Approach", year: 2002, blurb: "Harrison · count the bars of a run of closes, take half rounded up, find the lowest (highest) close within that many bars either side of the pivot and trade the first close beyond it with a 5-point target; coded on SPY 5-minute bars and held at five counted readings; the aggressive line, the bracket line and the retracement entry are not coded" },
  ] },
  identities: ["G. R. Harrison"],
  profile: {
    "kind": "person",
    "mastery": ["Intraday balance counting"],
    "summary": "G. R. Harrison wrote one book in this catalogue. This profile rests on that book only.",
    "known_for": ["Trading the Market Balance Points"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "mbpb": {"type":"book","people":["G. R. Harrison"]},
  },
} satisfies AuthorFile;
