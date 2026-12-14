import type {AuthorFile} from '../author-files';

export default {
  order: 3106,
  author: { id: "kratter", name: "Matthew R. Kratter", tagline: "Bear Market Trading Strategies · the Monday panic / Wednesday recovery system · run on daily index and ETF bars", books: [
    { id: "bmts", sourceIds: [], readerPaths: ["#Pre Final Folder/Short Selling_Harsh Hrishit System/Trash/Matthew R. Kratter - Bear Market Trading Strategies (2020, Trader University) - libgen.lc.pdf"], title: "Bear Market Trading Strategies (2nd edition)", year: 2020, blurb: "Kratter, Trader University, 2020 · Chapter 4: buy the Monday close when 3-day %R is 10 or below, sell the Wednesday close (annual returns 2000-2017 listed in the book)" }] },
  identities: ["Matthew R. Kratter"],
  profile: {
    "kind": "person",
    "mastery": ["Index trading"],
    "summary": "Matthew R. Kratter runs Trader University and wrote Bear Market Trading Strategies (2020). This profile rests on that book only.",
    "known_for": ["Bear Market Trading Strategies"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bmts": {"type":"book","people":["Matthew R. Kratter"]},
  },
} satisfies AuthorFile;
