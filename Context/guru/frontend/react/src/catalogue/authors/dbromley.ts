import type {AuthorFile} from '../author-files';

export default {
  order: 1806,
  author: { id: "dbromley", name: "David Bromley", tagline: "MODUS Trading · the DMAC double moving average crossover with an ATR protective stop, run on corn", books: [
    { id: "bmsos", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/David Bromley - MODUS Ten Golden Rules Deluxe (modustrading.com)/Seeds Of Success.pdf"], title: "Seeds of Success: A Commodity Trading Experience", year: 2006, blurb: "Bromley · DMAC: long while the 60-day average is above the 120-day average, short while below, 2 ATR protective stop; the printed corn run" }] },
  identities: ["David Bromley"],
  sourceReview: {
    "bmsos": {"type":"book","people":["David Bromley"]},
  },
} satisfies AuthorFile;
