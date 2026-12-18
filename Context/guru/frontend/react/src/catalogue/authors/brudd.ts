import type {AuthorFile} from '../author-files';

export default {
  order: 3128,
  author: { id: "brudd", name: "Barry Rudd (Stock Patterns for Day Trading)", tagline: "NASDAQ day trading · reversal-bar setups, stops and the wiggle", books: [
    { id: "rudrev", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Barry Rudd - Stock Patterns for DayTrading I & II/Stock Patterns for Day Trading II by Barry Rudd.pdf"], title: "Stock Patterns for Day Trading I & II", year: 1998, blurb: "Rudd: the daily reversal-bar set-up with a day-3 entry band, the prior bar's high as target and a 1/4-point stop with a 5/8-point wiggle trail; the rule is coded but held (more than four counted choices; the point amounts need an invented price scaling)" }] },
  identities: ["Barry Rudd"],
  sourceReview: {
    "rudrev": {"type":"book","people":["Barry Rudd"]},
  },
} satisfies AuthorFile;
