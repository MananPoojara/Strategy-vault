import type {AuthorFile} from '../author-files';

export default {
  order: 3182,
  author: { id: "mleibovit", name: "Mark Leibovit", tagline: "The Trader's Book of Volume · volume-indicator setups and the weekly A/D overlay", books: [
    { id: "ltbvo", sourceIds: [], readerPaths: ["D042201 The Trader's Book of Volume (Mark Leibovit, 2011), Ch.7-10 indicator setups pdf pp.154-409 and Ch.11 Trend Identification Volume Overlay pdf pp.424-426"], title: "The Trader's Book of Volume", year: 2011, blurb: "Mark Leibovit, Trend Identification Volume Overlay · long while the weekly Accumulation/Distribution line and the weekly close are both above their 40-week SMAs, out when both are below; plus 17 indicator setups from Ch.7-10 (volume oscillators, NYSE up/down volume, volume trend filters with an oscillator trigger); unverified: the book shows charts only, no trade lists or results" }] },
  identities: ["Mark Leibovit"],
  sourceReview: {
    "ltbvo": {"type":"book","people":["Mark Leibovit"]},
  },
} satisfies AuthorFile;
