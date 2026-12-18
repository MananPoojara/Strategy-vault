import type {AuthorFile} from '../author-files';

export default {
  order: 3180,
  author: { id: "jstewart", name: "Jerry Stewart", tagline: "The Laws of Charts and Men · the registered section's 3-bar pivot reversal with limit entries", books: [
    { id: "jslcm", sourceIds: [], readerPaths: ["D044780 The Laws of Charts and Men (Stewart): The_Laws_of_Charts_and_Men.pdf, the registered section 24 (49 pages)"], title: "The Laws of Charts and Men", year: 2006, blurb: "Jerry Stewart, registered section · 3-bar pivot reversal: the pivot bar closes beyond the measuring bar, a standing limit order on the test of the pivot (the other side the swing), stop beyond the measuring bar, target the prior swing, 5-bar order window and 3-bar hold" }] },
  identities: ["Jerry Stewart"],
  sourceReview: {
    "jslcm": {"type":"course_manual","people":["Jerry Stewart"]},
  },
} satisfies AuthorFile;
