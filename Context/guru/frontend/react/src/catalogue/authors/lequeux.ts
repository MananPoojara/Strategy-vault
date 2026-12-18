import type {AuthorFile} from '../author-files';

export default {
  order: 3179,
  author: { id: "lequeux", name: "Acar and Lequeux (ed.)", tagline: "Financial Markets Tick by Tick · trading rules profits and the underlying time series properties", books: [
    { id: "ticbt", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Pierre Lequeux - Financial Markets Tick by Tick/Financial_Markets_Tick_By_Tick.pdf"], title: "Financial Markets Tick by Tick", year: 1998, blurb: "Acar and Lequeux · moving-average stop-and-reverse on log prices, simple S(m) and typical T(m) variants, 30-minute to 8-hour bars · the book tests spot USD/DEM and USD/YEN; run here on SPY and NIFTY 50 futures minutes as a declared adaptation" }] },
  identities: ["Emmanuel Acar", "Pierre Lequeux"],
  sourceReview: {
    "ticbt": {"type":"book","people":["Emmanuel Acar","Pierre Lequeux"]},
  },
} satisfies AuthorFile;
