import type {AuthorFile} from '../author-files';

export default {
  order: 3193,
  author: { id: "dent", name: "Harry S. Dent Jr.", tagline: "Economic forecaster \u00b7 the midterm-year May-September switch out of the S&P 500 and the decennial switch are coded; his demographic cycles and sector models need his own forecasts", books: [
    { id: "dnbb", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/Harry S.Dent - The Next Great Bubble Boom/The Next Great Bubble Boom.pdf"], title: "The Next Great Bubble Boom", year: 2004, blurb: "Dent \u00b7 hold the S&P 500 and sit out May through September of every midterm year (the book prints $1 to $89.29 against $41.60 over 1952-2002, not reproducible on our data and without the T-bill return of the out months); four counted choices. Also the decennial switch: out for years 0, 1, half of 2 and August-October of year 7" },
  ] },
  identities: ["Harry S. Dent Jr."],
  profile: {
    "kind": "person",
    "mastery": [
      "Economic cycles",
      "Demographic forecasting"
    ],
    "summary": "Harry S. Dent Jr. is an economic forecaster whose books tie demographic spending waves and cycles to stock market booms and busts. This profile rests on the book itself.",
    "known_for": [
      "The Next Great Bubble Boom"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dnbb": {"type":"book","people":["Harry S. Dent Jr."]},
  },
} satisfies AuthorFile;
