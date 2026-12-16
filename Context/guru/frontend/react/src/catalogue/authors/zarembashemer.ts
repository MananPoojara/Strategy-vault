import type {AuthorFile} from '../author-files';

export default {
  order: 2918,
  author: { id: "zarembashemer", name: "Adam Zaremba & Jacob 'Koby' Shemer", tagline: "Januaries, Mays, and Lunar Cycles · the cross-sectional same-calendar-month seasonality strategy, run on the vault's S&P 500 basket (labelled universe change)", books: [
    { id: "zsjml", sourceIds: [], readerPaths: ["D014866 Januaries, Mays, and Lunar Cycles: Stock Selection with Seasonal Anomalies (Zaremba, Shemer, 2018)"], title: "Januaries, Mays, and Lunar Cycles: Stock Selection with Seasonal Anomalies", year: 2018, blurb: "Zaremba and Shemer, 2018 · seasonality anomalies in global equities: the same-calendar-month 20-year average return sorts stocks into quintiles (top long, bottom short)" }] },
  identities: ["Adam Zaremba", "Jacob Shemer"],
  sourceReview: {
    "zsjml": {"type":"book","people":["Adam Zaremba","Jacob Shemer"]},
  },
} satisfies AuthorFile;
