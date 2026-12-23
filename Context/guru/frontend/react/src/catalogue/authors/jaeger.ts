import type {AuthorFile} from '../author-files';

export default {
  order: 3362,
  author: { id: "jaeger", name: "Robert Jaeger", tagline: "All About Hedge Funds · a 20-day moving-average system on Eurodollar futures", books: [
    { id: "jaeg", sourceIds: ["D054031"], readerPaths: [], title: "All About Hedge Funds", year: 2003, blurb: "Jaeger · long Eurodollar futures above the 20-day average, short below; the book's own example of a systematic trend follower" }] },
  identities: ["Robert A. Jaeger"],
  sourceReview: {
    "jaeg": {"type":"book","people":["Robert A. Jaeger"]},
  },
} satisfies AuthorFile;
