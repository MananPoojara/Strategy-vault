import type {AuthorFile} from '../author-files';

export default {
  order: 2020,
  author: { id: "rkelly", name: "Roy Kelly", tagline: "Turn-point ABC method · the percent-filter entry, stop and target run here, long and short", books: [
    { id: "rkwtm", sourceIds: [], title: "The Trading Method That Can Make You Rich", year: null, blurb: "Kelly · percentage-filtered turn points A, B, C; entry C + (B-A)/4, stop two ticks beyond C, target (B-A) + C (short mirrored)" }] },
  identities: ["Roy Kelly"],
  profile: {
    "kind": "person",
    "mastery": [
      "Chart patterns",
      "Swing trading"
    ],
    "summary": "Roy Kelly published The Trading Method That Can Make You Rich (roykelly.info), a turn-point (ABC) swing method with percentage filters, Fibonacci and trend-line support. This profile rests on the e-book itself.",
    "known_for": [
      "The Trading Method That Can Make You Rich"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "rkwtm": {"type":"book","people":["Roy Kelly"]},
  },
} satisfies AuthorFile;
