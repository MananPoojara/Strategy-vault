import type {AuthorFile} from '../author-files';

export default {
  order: 2906,
  author: { id: "gnoble", name: "Grant Noble", tagline: "The Trader's Edge · an 18-day moving average standard for futures", books: [
    { id: "nbte", sourceIds: [], readerPaths: ["Trading Books/Grant Noble - The Trader's Edge/Grant Noble - The Trader's Edge.pdf"], title: "The Trader's Edge (Grant Noble)", year: 1995, blurb: "Noble · the dull-but-successful standard: a future closing above its 18-day average is bought at the next open, below it sold (stop and reverse)" }] },
  identities: ["Grant Noble"],
  profile: {
    "kind": "person",
    "mastery": [
      "Futures",
      "Moving averages"
    ],
    "summary": "Grant Noble wrote The Trader's Edge, a futures trading book. This profile rests on the page of the book that proposes an 18-day moving average system as the standard every method should beat.",
    "known_for": [
      "The Trader's Edge"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "nbte": {"type":"book","people":["Grant Noble"]},
  },
} satisfies AuthorFile;
