import type {AuthorFile} from '../author-files';

export default {
  order: 3291,
  author: { id: "jlong", name: "Jeanne Long", tagline: "Basic Astrotech \u00b7 heliocentric Mercury in Sagittarius on gold futures (four labelled readings)", books: [
    { id: "lgbat", sourceIds: [], readerPaths: ["D042681 Basic Astrotech: A New Technique for Trading Commodities Using Geocosmic Energy Fields with Technical Analysis (Jeanne Long), Trading Mercury in Sagittarius pp.25-33"], title: "Basic Astrotech (Jeanne Long)", year: 1988, blurb: "Jeanne Long, c.1988 \u00b7 trading heliocentric Mercury in Sagittarius on gold: buy at the ingress with two contracts, a 5-point target, a $1.50 stop, a 45-degree line and an exit before Mercury leaves; coded on the Norgate gold futures with Mercury computed from the JPL elements, with four labelled readings (KRD, 2DRD, the 45 degree line, the rule 4A reversal); the printed 1986-88 result (12 trades, $18,850) is not reproduced: ours is 15 trades and about $8,990 on back-adjusted bars; the aspect and trend-line systems of the same book are not coded" },
  ] },
  identities: ["Jeanne Long"],
  sourceReview: {
    "lgbat": {"type":"book","people":["Jeanne Long"]},
  },
} satisfies AuthorFile;
