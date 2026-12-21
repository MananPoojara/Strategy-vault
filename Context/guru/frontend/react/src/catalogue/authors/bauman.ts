import type {AuthorFile} from '../author-files';

export default {
  order: 3362,
  author: { id: "bauman", name: "Bauman (ed.)", tagline: "Forbidden Knowledge · Harry Browne's Permanent Portfolio", books: [
    { id: "fkpp", sourceIds: ["D016257"], readerPaths: [], title: "Forbidden Knowledge: Information They Don't Want You to Know", year: 2010, blurb: "Sovereign Society, ed. Bauman · Harry Browne interview: 25% each in stocks, long Treasury bonds, gold and T-bills, checked once a year and brought back to 25% each when any holding reaches 35% or falls to 15%" }] },
  identities: ["Bauman", "Sovereign Society"],
  sourceReview: {
    "fkpp": {"type":"book","people":["Harry Browne"]},
  },
} satisfies AuthorFile;
