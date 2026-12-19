import type {AuthorFile} from '../author-files';

export default {
  order: 3201,
  author: { id: "cciana", name: "Cesar Ciana (ed.)", tagline: "New Frontiers in Technical Analysis · RSI against its average", books: [
    { id: "ncfta", sourceIds: [], readerPaths: ["Jitin/#Manan/Book Record/unzipped/Share/Technical Analysis Collection-20210920T070010Z-001.zip [67657e]/Technical Analysis Collection/New Frontiers in Technical Analysis (2011).pdf"], title: "New Frontiers in Technical Analysis", year: 2011, blurb: "Ciana (ed.), Bloomberg 2011 · chapter 4 by Cynthia Kase, her 30-minute example: 14-period RSI against its 9-period average, short on the cross below, reversed long on the cross above · run on the NIFTY 50 and NIFTYBANK futures and SPY as 30-minute bars, a labelled adaptation of the Google illustration; the relative rotation, Erlanger, KaseStatWare and market profile chapters are proprietary or discretionary and not coded" }] },
  identities: ["Cesar Ciana"],
  sourceReview: {
    "ncfta": {"type":"book","people":["Cesar Ciana"]},
  },
} satisfies AuthorFile;
