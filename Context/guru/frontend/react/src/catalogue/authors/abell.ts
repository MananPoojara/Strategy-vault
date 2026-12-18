import type {AuthorFile} from '../author-files';

export default {
  order: 1320,
  author: { id: "abell", name: "Howard Abell", tagline: "Floor trader and author · day-trading patterns and futures spreads (held)", books: [
    { id: "haddt", sourceIds: ["title-c34b63ac910c13fd"], title: "Digital Day Trading", year: 1999, blurb: "Abell, 1999 · inside-day and constricted-range-day breakouts live on SPY (three counted readings); wide-range, swing-day and two-day tests held (judgement)" },
    { id: "haspr", sourceIds: ["title-327b1e8156c61ae5"], title: "Spread Trading", year: null, blurb: "Abell · futures spreads; held: needs futures prices (djvu copy not readable here)" },
    { id: "ha6mk", sourceIds: [], readerPaths: ["Trading Books/Howard Abell - The Sixth Market. The Electronic Investor Revolution/files/page_163.html"], title: "The Sixth Market: The Electronic Investor Revolution", year: null, blurb: "Abell · ch.13 TradeCast setups: the Wedge Buy / Wedge Sell are coded but HELD (decision #166: literal 1999 dollar amounts, 1/8-point entries and a 3-point target, on split-adjusted prices); the revival and smart setups stay held" }] },
  identities: ["Howard Abell"],
  sourceReview: {
    "haddt": {"type":"book","people":["Howard Abell"]},
    "haspr": {"type":"book","people":["Howard Abell"]},
    "ha6mk": {"type":"book","people":["Howard Abell"]},
  },
} satisfies AuthorFile;
