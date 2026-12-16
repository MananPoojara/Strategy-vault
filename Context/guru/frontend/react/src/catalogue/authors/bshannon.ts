import type {AuthorFile} from '../author-files';

export default {
  order: 3131,
  author: { id: "bshannon", name: "Brian Shannon", tagline: "Technical Analysis Using Multiple Timeframes · the trend-alignment trade runs on SPY minutes (four counted choices)", books: [
    { id: "tamnt", sourceIds: [], readerPaths: ["Trading Knowledge I/Brian Shannon - Technincal Analysis Using Multiple Timeframes (technicalanalysisbook.com)/Technical Analysis Using Multiple Timeframeswm.pdf"], title: "Technical Analysis Using Multiple Timeframes", year: 2008, blurb: "Shannon, 2008 · daily 10>20>50 rising averages, buy the first 10-minute higher high through resistance, stop under the latest 30-minute higher low, exit on a 10-minute higher-low break or the 20/50 average cross; runs on SPY minutes, long side only" }] },
  identities: ["Brian Shannon"],
  sourceReview: {
    "tamnt": {"type":"book","people":["Brian Shannon"]},
  },
} satisfies AuthorFile;
