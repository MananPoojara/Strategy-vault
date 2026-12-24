import type {AuthorFile} from '../author-files';

export default {
  order: 3361,
  author: { id: "niederhoffer", name: "Victor Niederhoffer", tagline: "Practical Speculation · statistical tests of market folklore · the big-drop trades run on daily bars of the instruments held", books: [
    { id: "pspec", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Victor Niederhoffer, Laurel Kenner - Practical Speculation/Practical Speculation.PDF"], title: "Practical Speculation", year: 2003, blurb: "Niederhoffer and Kenner, Wiley 2003 · columns that test technical-analysis and earnings folklore; coded: buy IBM at the close after a 3 or 5 percent one-day drop, hold two days; buy the lower open after a 2 percent fall, sell the next open; buy the second year after a down year; the VIX 30 / 25 swing is an option of the Fontanills VXO card" }] },
  identities: ["Victor Niederhoffer", "Laurel Kenner"],
  profile: {
    "kind": "person",
    "mastery": ["Statistical testing of trading folklore"],
    "summary": "Victor Niederhoffer, with Laurel Kenner, wrote Practical Speculation (2003), a collection of columns that test popular market beliefs against data. This profile rests on that book only.",
    "known_for": ["Practical Speculation"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "pspec": {"type":"book","people":["Victor Niederhoffer","Laurel Kenner"]},
  },
} satisfies AuthorFile;
