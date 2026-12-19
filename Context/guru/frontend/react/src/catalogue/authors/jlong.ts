import type {AuthorFile} from '../author-files';

export default {
  order: 3291,
  author: { id: "jlong", name: "Jeanne Long", tagline: "Basic Astrotech \u00b7 heliocentric Mercury in Sagittarius on gold futures (withheld: more than four readings)", books: [
    { id: "lgbat", sourceIds: [], readerPaths: ["D042681 Basic Astrotech: A New Technique for Trading Commodities Using Geocosmic Energy Fields with Technical Analysis (Jeanne Long), Trading Mercury in Sagittarius pp.25-33"], title: "Basic Astrotech (Jeanne Long)", year: 1988, blurb: "Jeanne Long, c.1988 \u00b7 trading heliocentric Mercury in Sagittarius on gold: buy at the ingress with two contracts, a 5-point target, a $1.50 stop, a 45-degree line and an exit before Mercury leaves; coded on the Norgate gold futures with Mercury computed from the JPL elements, but withheld (seven labelled readings) and the printed 1986-88 result is not reproduced; the aspect and trend-line systems of the same book are not coded" },
  ] },
  identities: ["Jeanne Long"],
  sourceReview: {
    "lgbat": {"type":"book","people":["Jeanne Long"]},
  },
} satisfies AuthorFile;
