import type {AuthorFile} from '../author-files';

export default {
  order: 3398,
  author: { id: "reilly", name: "Frank Reilly & Keith Brown", tagline: "Investment Analysis & Portfolio Management · contrary-opinion market rules", books: [
    { id: "rbiapm", sourceIds: ["D080615"], readerPaths: [], title: "Investment Analysis & Portfolio Management", year: 2012, blurb: "Reilly and Brown, 2012 · ch.15 contrary rules: CBOE put/call, NYSE upside/downside volume, share of stocks above the 200-day average · stated for the US market, other series are a declared application" }] },
  identities: ["Frank Reilly", "Keith Brown"],
  sourceReview: {
    "rbiapm": {"type":"book","people":["Frank Reilly","Keith Brown"]},
  },
} satisfies AuthorFile;
