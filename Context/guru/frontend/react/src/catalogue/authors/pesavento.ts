import type {AuthorFile} from '../author-files';

export default {
  order: 3121,
  author: { id: "pesavento", name: "Pesavento & MacKay (The Opening Price Principle)", tagline: "Day trading · the .618 retracement from the opening price", books: [
    { id: "opprice", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Larry Pesavento - Opening Price Principle/Larry Pesavento - Opening Price Principle.pdf"], title: "The Opening Price Principle", year: 2000, blurb: "Pesavento & MacKay: trade the .618 retracement of the first swing away from the open, stop beyond the open, half off at one risk unit, rest at the close (worked examples only, no results table)" }] },
  identities: ["Larry Pesavento", "Leslie MacKay"],
  sourceReview: {
    "opprice": {"type":"book","people":["Larry Pesavento","Leslie MacKay"]},
  },
} satisfies AuthorFile;
