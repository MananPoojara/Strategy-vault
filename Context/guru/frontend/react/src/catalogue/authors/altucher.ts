import type {AuthorFile} from '../author-files';

export default {
  order: 3105,
  author: { id: "altucher", name: "James Altucher", tagline: "Trade Like a Hedge Fund · gap, pullback, calendar and four-day systems · run on daily bars of the stocks and ETFs held", books: [
    { id: "tlhf", sourceIds: [], readerPaths: ["Jitin/#Manan/Book Record/unzipped/Share/Hedge Fund Collection-20210920T065949Z-001.zip [327aef]/Hedge Fund Collection/Trade Like a Hedge Fund (2004).pdf"], title: "Trade Like a Hedge Fund: 20 Successful Uncorrelated Strategies & Techniques to Winning Profits", year: 2004, blurb: "Altucher with Dan Kelly, Wiley 2004 · gap fills (2 and 5 percent), the 10 percent pullback, end of quarter short, end of month panic (the book's 13-trade QQQ list reproduced), outside month and four down / four up days" }] },
  identities: ["James Altucher"],
  profile: {
    "kind": "person",
    "mastery": ["Short-term trading systems"],
    "summary": "James Altucher ran a hedge-fund style trading practice and wrote Trade Like a Hedge Fund (2004), a book of tested short-term stock and index systems. This profile rests on that book only.",
    "known_for": ["Trade Like a Hedge Fund"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "tlhf": {"type":"book","people":["James Altucher","Dan Kelly"]},
  },
} satisfies AuthorFile;
