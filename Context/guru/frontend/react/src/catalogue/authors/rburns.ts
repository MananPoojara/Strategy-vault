import type {AuthorFile} from '../author-files';

export default {
  order: 1811,
  author: { id: "rburns", name: "Robbie Burns (Mr Naked Trader)", tagline: "The Naked Trader · the December to January FTSE 100 trade", books: [
    { id: "bntnt", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Robbie Burns - The Naked Trader (2nd Ed.)/1905641516.pdf"], title: "The Naked Trader, 2nd Edition: How Anyone Can Make Money Trading Shares", year: 2007, blurb: "Burns · buy the FTSE 100 in mid December (15 December in the example) and sell in early January (12 January); run on the FTSE 100 future" },
    { id: "nktrd", sourceIds: [], readerPaths: ["/mnt/office-share/Jitin/#Manan/Book Record/Master Traders Collection/The Naked Trader (2014)/The Naked Trader_ How anyone ca - Robbie Burns.epub"], title: "The Naked Trader: How Anyone Can Make Money Trading Shares (4th edition)", year: 2014, blurb: "Burns, 2014 \u00b7 the 4th-edition variant of the festive trade: buy in week 51, sell in early January with a 10 percent stop (three counted choices), on the FTSE 100 future and, as a declared adaptation, on indices and index ETFs; the 2nd-edition card is bntnt_ftse_dec_jan" },
  ] },
  identities: ["Robbie Burns"],
  sourceReview: {
    "bntnt": {"type":"book","people":["Robbie Burns"]},
    "nktrd": {"type":"book","people":["Robbie Burns"]},
  },
} satisfies AuthorFile;
