import type {AuthorFile} from '../author-files';

export default {
  order: 1811,
  author: { id: "rburns", name: "Robbie Burns (Mr Naked Trader)", tagline: "The Naked Trader · the December to January FTSE 100 trade", books: [
    { id: "bntnt", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Robbie Burns - The Naked Trader (2nd Ed.)/1905641516.pdf"], title: "The Naked Trader, 2nd Edition: How Anyone Can Make Money Trading Shares", year: 2007, blurb: "Burns · buy the FTSE 100 in mid December (15 December in the example) and sell in early January (12 January); run on the FTSE 100 future" }] },
  identities: ["Robbie Burns"],
  sourceReview: {
    "bntnt": {"type":"book","people":["Robbie Burns"]},
  },
} satisfies AuthorFile;
