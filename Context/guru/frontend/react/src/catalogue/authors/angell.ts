import type {AuthorFile} from '../author-files';

export default {
  order: 1290,
  author: { id: "angell", name: "George Angell", tagline: "Futures day trader and author · Taylor-book levels, LSS 3-day cycle, small caps, options (held)", books: [
    { id: "gasnw", sourceIds: ["title-9057d8a9e126225f", "title-03762f250c91daef"], title: "Sniper Trading Workbook", year: 2002, blurb: "Angell, 2002 · buy/sell envelopes and range projections for S&P and bond futures; held: levels need judgement, intraday" },
    { id: "gassp", sourceIds: ["title-ffe1b82681a825b6"], title: "Small Stocks for Big Profits", year: 2008, blurb: "Angell, 2008 · small-cap selection and chart reading; held" },
    { id: "gasto", sourceIds: ["title-756076f4305a0b14", "title-f3b8782982320c88"], title: "Sure-Thing Options Trading", year: 1983, blurb: "Angell · option strategies; held" },
    { id: "gacdt", sourceIds: ["title-4cb0eba9141bebe1"], title: "George Angell's Complete Day-Trading Course", year: null, blurb: "Angell · course manual: the one-day overbought/oversold day trade (buy the next open at 30% or less, sell at 70% or more, out at the close) is tested; gap rules, envelopes and the one- and four-day percent method held (no exit in the text / chapter missing from the copy)" },
    { id: "anglss", sourceIds: [], readerPaths: ["Manan Pujara/books download/codex-recovery/workbook-mcp/incoming/12364-bc3141cddfdf.pdf"], title: "Sniper Trading: Correlazione prezzo-tempo e livelli d'intervento", year: 2002, blurb: "Angell: Monday and Friday buy, Wednesday sell, at the LSS breakout pivot when the 5-day strength and oscillator pass the book's tests; 50% stop, 65% trail, out at the close (the book's futures tests are not reproduced)" }] },
    { id: "awsw", sourceIds: [], readerPaths: ["#Process/Mastersheets/Readings/Research/VIKAS/Study Material/g/George Angell - West of Wall Street/George Angell - West of Wall Street.pdf"], title: "West of Wall Street (with Haigh)", year: 1987, blurb: "Angell and Haigh \u00b7 the 20-Point Rule: after a Dow close up (down) 20 points buy (sell) a lower (higher) next open, double up beyond the open, stop beyond the open, target beyond the previous day's high (low); run on SPY 1-minute bars with the amounts as percentages of the 1986 levels" }] },
  identities: ["George Angell"],
  sourceReview: {
    "gasnw": {"type":"book","people":["George Angell"]},
    "gassp": {"type":"book","people":["George Angell"]},
    "gasto": {"type":"book","people":["George Angell"]},
    "gacdt": {"type":"course_manual","people":["George Angell"]},
    "anglss": {"type":"book","people":["George Angell"]},
    "awsw": {"type":"book","people":["George Angell"]},
  },
} satisfies AuthorFile;
