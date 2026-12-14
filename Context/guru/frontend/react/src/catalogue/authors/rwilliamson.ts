import type {AuthorFile} from '../author-files';

export default {
  order: 2916,
  author: { id: "rwilliamson", name: "Ryan Williamson", tagline: "Secret Forex Income · a 60-period average slope with the OSMA sign", books: [
    { id: "sfxinc", sourceIds: [], readerPaths: ["Trading Knowledge I/Ryan Williamson - Secret Forex Income Strategy (secretforexincome.com)/sfxforexrevolution.pdf"], title: "Secret Forex Income", year: null, blurb: "Williamson · Fire Away Pip Gainer: buy on an up-sloping 60-period average with a positive OSMA(14,24,8), sell on the mirror, exit on the first reverse slope (run on the currency futures); the Pip Predictor chapter has no unit for its ATR level" }] },
  identities: ["Ryan Williamson"],
  profile: {
    "kind": "person",
    "mastery": [
      "Foreign exchange",
      "Technical indicators"
    ],
    "summary": "Ryan Williamson wrote the Secret Forex Income e-book, a short forex course. This profile rests on that e-book only.",
    "known_for": [
      "Secret Forex Income"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "sfxinc": {"type":"course_manual","people":["Ryan Williamson"]},
  },
} satisfies AuthorFile;
