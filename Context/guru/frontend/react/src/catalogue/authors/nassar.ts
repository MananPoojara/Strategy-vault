import type {AuthorFile} from '../author-files';

export default {
  order: 3116,
  author: { id: "nassar", name: "Nassar (Ordinary People, Extraordinary Profits)", tagline: "Day trading · the daily pivot cross with R1/S1 targets", books: [
    { id: "nasspiv", sourceIds: [], readerPaths: ["/mnt/research/USB HDD 2/tRADING KNO-2/David Nassar - Ordinary People, Extraordinary Profits/Ordinary People, Extraordinary Profits-How To Make A Living As An Independent Stock, Options, And Futures Trader.pdf"], title: "Ordinary People, Extraordinary Profits", year: 2006, blurb: "Nassar: buy a cross of the prior session's pivot, stop just beyond it, first target R1 (short: S1), stop to breakeven after a small move (no performance figures printed)" }] },
  identities: ["David S. Nassar"],
  sourceReview: {
    "nasspiv": {"type":"book","people":["David S. Nassar"]},
  },
} satisfies AuthorFile;
