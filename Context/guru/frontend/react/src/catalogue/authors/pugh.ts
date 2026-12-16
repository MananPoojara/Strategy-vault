import type {AuthorFile} from '../author-files';

export default {
  order: 3174,
  author: { id: "pugh", name: "Burton H. Pugh", tagline: "Triple Zone Trading System · stocks and grain", books: [
    { id: "tzone", sourceIds: [], readerPaths: ["Trading Knowledge I/Burton H.Pugh - A Better Way To Make Money/A Better Way To Make Money (Burton H. Pugh).pdf"], title: "A Better Way to Make Money", year: 1940, blurb: "Pugh · the Triple Zone System: centre line and normal zone of the last major advance, buy below the zone and sell above it; coded on one daily stock at a time (nearest-dollar centre line, three lots; the major advances are drawn by eye, four counted readings), the scale-in, the wheat stop and the market filter are not coded" },
  ] },
  identities: ["Burton H. Pugh"],
  profile: {
    "kind": "person",
    "mastery": ["Stock and grain market zones"],
    "summary": "Burton H. Pugh wrote one book in this catalogue. This profile rests on that book only.",
    "known_for": ["A Better Way to Make Money"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tzone": {"type":"book","people":["Burton H. Pugh"]},
  },
} satisfies AuthorFile;
