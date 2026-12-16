import type {AuthorFile} from '../author-files';

export default {
  order: 3104,
  author: { id: "lee", name: "Robert T.H. Lee and Peter A. Tryde", tagline: "Timing solutions for swing traders · a lunar buy-sell strategy", books: [
    { id: "ltsws", sourceIds: [], readerPaths: ["Harshit sir/HARSHIT SIR_old share/study/Timing Solutions for Swing Traders _ a Novel Approach to Successful Trading Using Technical Analysis and Financial Astrology ( PDFDrive ).pdf"], title: "Timing Solutions for Swing Traders: Successful Trading Using Technical Analysis and Financial Astrology", year: 2012, blurb: "Lee & Tryde · lunar buy-sell: buy at the new moon, sell at the next full moon; run on daily index closes" }] },
  identities: ["Robert T.H. Lee", "Peter A. Tryde"],
  profile: {
    "kind": "person",
    "mastery": [
      "Swing trading",
      "Financial astrology"
    ],
    "summary": "Robert T.H. Lee and Peter A. Tryde wrote Timing Solutions for Swing Traders. This profile rests on that book only.",
    "known_for": [
      "Timing Solutions for Swing Traders"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "ltsws": {"type":"book","people":["Robert T.H. Lee","Peter A. Tryde"]},
  },
} satisfies AuthorFile;
