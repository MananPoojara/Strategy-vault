import type {AuthorFile} from '../author-files';

export default {
  order: 3290,
  author: { id: "kahn", name: "Michael N. Kahn", tagline: "Technical Analysis Plain and Simple \u00b7 the moving-average envelope of the 50-day averages of the highs and lows (run on the Norgate soybean futures)", books: [
    { id: "kahnta", sourceIds: [], readerPaths: ["D080858 Technical Analysis Plain and Simple (Kahn, 3rd ed. 2010), ch.8 pp.60-61", "D044341 Technical Analysis Plain and Simple, Third Edition (Kahn), ch.8 pp.60-61"], title: "Technical Analysis Plain and Simple (Kahn)", year: 2010, blurb: "Kahn, 3rd edition 2010 \u00b7 chapter 8, the moving-average envelope: a close above the 50-day average of the highs is a breakout higher, a close below the 50-day average of the lows a new decline; run on the Norgate soybean futures (the book's CBT soybeans), a declared adaptation, unverified (the book prints a chart and no statistics); the other chapters are not coded" },
  ] },
  identities: ["Michael N. Kahn"],
  sourceReview: {
    "kahnta": {"type":"book","people":["Michael N. Kahn"]},
  },
} satisfies AuthorFile;
