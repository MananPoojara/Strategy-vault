import type {AuthorFile} from '../author-files';

export default {
  order: 3143,
  author: { id: "tradertalk", name: "TraderTalk (Technical Tutorial)", tagline: "A web trading tutorial \u00b7 the DI crossover with a rising ADX is coded on daily bars", books: [
    { id: "ttdms", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/TraderTalk Technical Tutorial Full/Trader Talk Full Tutorial.pdf"], title: "TraderTalk Technical Tutorial", year: 2001, blurb: "TraderTalk \u00b7 the DI+/DI- crossover taken with a rising ADX, stop at the crossover bar's extreme, exit when the ADX turns down above both DI lines (three counted choices); the rest of the tutorial is glossary, chart-pattern and cycle teaching" },
  ] },
  identities: ["TraderTalk (Technical Tutorial)"],
  profile: {
    "kind": "organisation",
    "mastery": [],
    "summary": "Online trading community whose technical tutorial was printed in 2001.",
    "known_for": [],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ttdms": {"type":"book","people":["TraderTalk (Technical Tutorial)"]},
  },
} satisfies AuthorFile;
