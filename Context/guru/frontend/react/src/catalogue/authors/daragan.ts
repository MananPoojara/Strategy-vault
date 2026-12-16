import type {AuthorFile} from '../author-files';

export default {
  order: 3109,
  author: { id: "daragan", name: "Vladimir Daragan", tagline: "How to Win the Stock Market Game · D and T oversold stocks", books: [
    { id: "dwsmg", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 1/Vladimir Daragan - How to Win the Stock Market Game. Developing Short-Term Stock Trading Strategies"], title: "How to Win the Stock Market Game: Developing Short-Term Stock Trading Strategies", year: 2004, blurb: "Daragan · buy oversold and short overbought stocks by the 16-day deviation and trend parameters, hold four days; run on daily stock closes" }] },
  identities: ["Vladimir Daragan"],
  profile: {
    "kind": "person",
    "mastery": [
      "Short-term stock selection"
    ],
    "summary": "Vladimir Daragan wrote How to Win the Stock Market Game. This profile rests on that book only.",
    "known_for": [
      "How to Win the Stock Market Game"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dwsmg": {"type":"book","people":["Vladimir Daragan"]},
  },
} satisfies AuthorFile;
