import type {AuthorFile} from '../author-files';

export default {
  order: 3182,
  author: { id: "mleibovit", name: "Mark Leibovit", tagline: "The Trader's Book of Volume · the weekly A/D line and price against their 40-week averages", books: [
    { id: "ltbvo", sourceIds: [], readerPaths: ["D042201 The Trader's Book of Volume (Mark Leibovit, 2011), Ch.11 Trend Identification Volume Overlay pdf pp.424-426, A/D defined in Ch.9 pdf pp.250-251"], title: "The Trader's Book of Volume", year: 2011, blurb: "Mark Leibovit, Trend Identification Volume Overlay · long while the weekly Accumulation/Distribution line and the weekly close are both above their 40-week SMAs, out when both are below; unverified: the book shows the S&P 500 chart only, no trade list or result" }] },
  identities: ["Mark Leibovit"],
  sourceReview: {
    "ltbvo": {"type":"book","people":["Mark Leibovit"]},
  },
} satisfies AuthorFile;
