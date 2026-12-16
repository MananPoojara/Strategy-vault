import type {AuthorFile} from '../author-files';

export default {
  order: 3107,
  author: { id: "andrews", name: "Scott Andrews", tagline: "Understanding Gaps · fading the opening gap", books: [
    { id: "andgap", sourceIds: [], readerPaths: ["Trading Knowledge I/Scott Andrews - Understanding Gaps/Understanding_Gaps_-_Profiting_from_The_Opening_Gap_by_Scott_Andrews.pdf"], title: "Understanding Gaps: Profiting from the Opening Gap", year: 2009, blurb: "Andrews · baseline opening-gap fade, target the gap fill; run on daily index bars" }] },
  identities: ["Scott Andrews"],
  profile: {
    "kind": "person",
    "mastery": [
      "Gap trading"
    ],
    "summary": "Scott Andrews wrote Understanding Gaps. This profile rests on that book only.",
    "known_for": [
      "Understanding Gaps: Profiting from the Opening Gap"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "andgap": {"type":"book","people":["Scott Andrews"]},
  },
} satisfies AuthorFile;
