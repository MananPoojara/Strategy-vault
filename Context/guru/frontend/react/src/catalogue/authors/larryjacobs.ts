import type {AuthorFile} from '../author-files';

export default {
  order: 3113,
  author: { id: "larryjacobs", name: "Larry B. Jacobs", tagline: "Gann Trade Real Time · 1-day and 3-day swing charts · run on daily bars as a declared adaptation", books: [
    { id: "jbgtr", sourceIds: [], readerPaths: ["Larry B.Jacobs - Gann Trade Real Time/Larry Jacobs - Gann Trade Real Time.pdf"], title: "Gann Trade Real Time", year: 2004, blurb: "Larry B. Jacobs · Gann's 1-day and 3-day swing charts: enter on the 1-day turn in the 3-day trend, stop at the last swing point; the rest of the book is discretionary Gann geometry" }] },
  identities: ["Larry B. Jacobs"],
  profile: {
    "kind": "collection",
    "mastery": ["Gann methods"],
    "summary": "Larry B. Jacobs wrote a Gann trading book. This profile rests on that book only.",
    "known_for": ["Gann Trade Real Time"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "jbgtr": {"type":"book","people":["Larry B. Jacobs"]},
  },
} satisfies AuthorFile;
