import type {AuthorFile} from '../author-files';

export default {
  order: 3402,
  author: { id: "dbtoe", name: "Guido J. Deboeck (editor)", tagline: "Trading on the Edge · moving-average composite, N-day fade and stochastic zone rules", books: [
    { id: "dbtoe", sourceIds: [], readerPaths: [], title: "Trading on the Edge: Neural, Genetic, and Fuzzy Systems for Chaotic Financial Markets", year: 1994, blurb: "Deboeck (ed.), Wiley 1994 · the simple trading rules of the opening chapter, printed as examples the book criticises" }] },
  identities: ["Guido J. Deboeck"],
  profile: {
    "kind": "collection",
    "mastery": ["Trading systems"],
    "summary": "Guido J. Deboeck edited Trading on the Edge (1994), a collection on neural, genetic and fuzzy trading systems. This profile rests on that book only.",
    "known_for": ["Trading on the Edge"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dbtoe": {"type":"book","people":["Guido J. Deboeck"]},
  },
} satisfies AuthorFile;
